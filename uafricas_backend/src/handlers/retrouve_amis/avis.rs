//! CRUD des avis (Afroconnect) : chercher quelqu'un, dire merci, raconter une
//! rencontre. Un avis s'écrit en JSON (champ `donnees`), avec au plus deux
//! photos : la personne cherchée, floutée ici même, et l'auteur « à l'époque ».

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{Datelike, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::models::retrouve_amis::*;
use crate::services::afroconnect as regles;
use crate::services::{audit, image_validation};
use crate::ApiResponse;

use super::commun::*;

const PHOTO_MAX: usize = 8 * 1024 * 1024;
const AVIS_ACTIFS_MAX: i64 = 10;

/// Ce que le formulaire « Annoncer » envoie. Rien n'est cru sur parole.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SaisieAvis {
    nature: String,
    titre: Option<String>,
    prenom: Option<String>,
    nom: Option<String>,
    surnom: Option<String>,
    lien: Option<String>,
    portrait: Option<serde_json::Value>,
    decor: Option<String>,
    lieu: Option<String>,
    ville: Option<String>,
    /// Code ISO2.
    pays: Option<String>,
    annee_debut: Option<i32>,
    annee_fin: Option<i32>,
    mots: Option<String>,
    comment: Option<String>,
    detail: Option<String>,
    question: Option<String>,
    /// Lue une fois, hachée, jamais gardée ni rendue.
    reponse: Option<String>,
    anonyme: bool,
    /// « Cette personne est adulte » : Afroconnect ne cherche pas d'enfant.
    adulte: bool,
}

/// L'avis contrôlé, prêt à écrire.
struct AvisPropre {
    nature: &'static str,
    titre: Option<String>,
    nom: String,
    prenom: Option<String>,
    surnom: Option<String>,
    lien: &'static str,
    portrait: Option<serde_json::Value>,
    decor: Option<String>,
    lieu: String,
    ville: Option<String>,
    pays: Option<String>,
    debut: Option<i32>,
    fin: Option<i32>,
    mots: Option<String>,
    comment: Option<String>,
    detail: Option<String>,
    question: Option<String>,
    reponse: Option<String>,
    anonyme: bool,
}

fn refus<T>(m: &str) -> Result<T, ApiErreur> {
    Err(ApiErreur::Validation(m.into()))
}

/// `question_gardee` : une modification sans nouvelle question garde l'ancienne.
fn controler(s: SaisieAvis, question_gardee: bool) -> Result<AvisPropre, ApiErreur> {
    use regles::propre;
    let Some(nature) = regles::NATURES.into_iter().find(|n| *n == s.nature) else { return refus("Nature d’avis inconnue.") };
    let rencontre = nature == "rencontre";
    let titre = propre(s.titre, 80);
    let (prenom, nom, surnom) = (propre(s.prenom, 100), propre(s.nom, 100), propre(s.surnom, 100));
    if !s.adulte {
        return refus("Afroconnect ne sert qu’entre adultes. Pour un enfant disparu, adressez-vous aux autorités ou à la Croix-Rouge.");
    }
    let lien = match nature {
        "merci" => "bienfaiteurs",
        "rencontre" => "rencontres",
        _ => match s.lien.as_deref().and_then(|l| regles::LIENS.into_iter().find(|x| *x == l)) {
            Some("rencontres") | None => return refus("Dites qui est cette personne pour vous."),
            Some(l) => l,
        },
    };
    if nature == "recherche" && prenom.is_none() && surnom.is_none() {
        return refus("Donnez un prénom ou un surnom.");
    }
    if nature != "recherche" && titre.is_none() {
        return refus("Donnez un titre à votre avis.");
    }
    // La base refuserait aussi : une rencontre ne décrit jamais l'apparence.
    if rencontre && (s.portrait.is_some() || s.detail.as_deref().is_some_and(|d| !d.trim().is_empty()) || nom.is_some() || prenom.is_some()) {
        return refus("Une rencontre ne porte ni nom, ni portrait, ni description physique.");
    }
    let portrait = match s.portrait {
        Some(p) => Some(regles::portrait_valide(&p).ok_or_else(|| ApiErreur::Validation("Portrait illisible.".into()))?),
        None => None,
    };
    let decor = s.decor.filter(|d| regles::decor_connu(d));
    let (lieu, ville) = (propre(s.lieu, 200), propre(s.ville, 200));
    let Some(lieu) = lieu.or_else(|| ville.clone()) else { return refus("Donnez un lieu, même approximatif.") };
    let pays = s.pays.map(|p| p.trim().to_uppercase()).filter(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()));
    let cette_annee = Utc::now().year();
    for a in [s.annee_debut, s.annee_fin].into_iter().flatten() {
        if !(1920..=cette_annee).contains(&a) {
            return refus("Écrivez l’année sur quatre chiffres.");
        }
    }
    if let Some(f) = s.annee_fin
        && s.annee_debut.is_none_or(|d| d > f)
    {
        return refus("Vérifiez les deux années : la fin vient après le début.");
    }
    let (mots, comment, detail) = (propre(s.mots, 1200), propre(s.comment, 400), propre(s.detail, 400));
    let (question, reponse) = (propre(s.question, 160), propre(s.reponse, 80));
    if question.is_some() != reponse.is_some() || (question.is_none() && !question_gardee) {
        return refus("Écrivez votre question et sa réponse.");
    }
    if reponse.as_deref().is_some_and(|r| regles::reponse_normalisee(r).is_empty()) {
        return refus("Écrivez une réponse avec des lettres ou des chiffres.");
    }
    let publics = [&titre, &prenom, &nom, &surnom, &ville, &mots, &comment, &detail, &question];
    if publics.into_iter().flatten().any(|t| regles::porte_des_coordonnees(t)) || regles::porte_des_coordonnees(&lieu) {
        return refus("Retirez le numéro, l’adresse e-mail ou le lien : tout le monde pourrait le lire. Le contact s’ouvrira en privé.");
    }
    let nom = match nature {
        "recherche" => nom.or_else(|| prenom.clone()).or_else(|| surnom.clone()),
        _ => titre.as_ref().map(|t| t.chars().take(100).collect()),
    }
    .unwrap_or_default();
    Ok(AvisPropre {
        nature,
        titre: titre.filter(|_| nature != "recherche"),
        nom,
        prenom: prenom.filter(|_| nature == "recherche"),
        surnom: surnom.filter(|_| nature == "recherche"),
        lien,
        portrait,
        decor,
        lieu,
        ville,
        pays,
        debut: s.annee_debut,
        fin: s.annee_fin.filter(|f| Some(*f) != s.annee_debut),
        mots,
        comment,
        detail,
        question,
        reponse,
        anonyme: s.anonyme,
    })
}

struct Envoi {
    saisie: SaisieAvis,
    photo: Option<Vec<u8>>,
    photo_moi: Option<Vec<u8>>,
}

async fn lire_envoi(mut payload: Multipart) -> Result<Envoi, ApiErreur> {
    let (mut saisie, mut photo, mut photo_moi) = (None, None, None);
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Envoi illisible : {e}")))?;
        let nom = champ.name().unwrap_or_default().to_string();
        let mut octets = Vec::new();
        let max = if nom == "donnees" { 64 * 1024 } else { PHOTO_MAX };
        while let Some(m) = champ.next().await {
            let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi illisible : {e}")))?;
            if octets.len() + m.len() > max {
                return refus("La photo dépasse 8 Mo.");
            }
            octets.extend_from_slice(&m);
        }
        match nom.as_str() {
            "donnees" => saisie = Some(serde_json::from_slice(&octets).map_err(|e| ApiErreur::Validation(format!("Avis illisible : {e}")))?),
            "photo" if !octets.is_empty() => photo = Some(octets),
            "photo_moi" if !octets.is_empty() => photo_moi = Some(octets),
            _ => {}
        }
    }
    Ok(Envoi { saisie: saisie.ok_or_else(|| ApiErreur::Validation("Avis vide.".into()))?, photo, photo_moi })
}

/// Réencode (et floute) hors du fil d'exécution, écrit sous `uploads/retrouve-amis/`.
async fn ranger_photo(upload_dir: &str, octets: Vec<u8>, floue: bool) -> Result<String, ApiErreur> {
    let jpeg = web::block(move || if floue { image_validation::photo_floutee(&octets) } else { image_validation::image_profil(&octets, 600, 680) })
        .await
        .map_err(|e| ApiErreur::Upload(e.to_string()))?
        .map_err(|e| ApiErreur::Validation(e.message()))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    let dossier = std::path::Path::new(upload_dir).join("retrouve-amis");
    let ecrire = |e: std::io::Error| ApiErreur::Upload(format!("Photo non enregistrée : {e}"));
    tokio::fs::create_dir_all(&dossier).await.map_err(ecrire)?;
    tokio::fs::write(dossier.join(&nom), jpeg).await.map_err(ecrire)?;
    Ok(format!("/uploads/retrouve-amis/{nom}"))
}

async fn id_du_pays(pool: &PgPool, iso: Option<&str>) -> Result<Option<Uuid>, ApiErreur> {
    let Some(iso) = iso else { return Ok(None) };
    Ok(sqlx::query_scalar("SELECT id FROM shared.pays WHERE code_iso2 = $1 AND actif").bind(iso).fetch_optional(pool).await?)
}

/// Les profils et les avis qui ressemblent à celui-ci : une correspondance
/// chacun, et les deux personnes prévenues. Rend le nombre trouvé.
async fn rapprocher(pool: &PgPool, avis_id: Uuid, auteur: Uuid) -> Result<i64, ApiErreur> {
    // Deux récits d'une même rencontre : même pays, un an d'écart au plus, lieu proche.
    let trouves: Vec<CorrespondanceResultat> = sqlx::query_as(
        "SELECT cible_type::text AS type_cible, cible_id, score_total::float8 AS score_total, details
           FROM retrouve_amis.calculer_correspondances($1) WHERE score_total >= 60
         UNION ALL
         SELECT 'avis', b.id, 80::float8, jsonb_build_object('source', 'rencontre', 'ville', 15, 'periode', 15)
           FROM retrouve_amis.avis_recherche a
           JOIN retrouve_amis.avis_recherche b ON b.nature = 'rencontre' AND b.id <> a.id AND b.auteur_id <> a.auteur_id
            AND b.pays_id = a.pays_id AND abs(b.periode_debut - a.periode_debut) <= 1
            AND b.etat = 'actif' AND b.deleted_at IS NULL AND b.nouvelles_at > NOW() - INTERVAL '6 months'
            AND similarity(unaccent(lower(concat_ws(' ', a.localite_rencontre, a.ville))), unaccent(lower(concat_ws(' ', b.localite_rencontre, b.ville)))) > 0.5
          WHERE a.id = $1 AND a.nature = 'rencontre'
            AND NOT EXISTS (SELECT 1 FROM retrouve_amis.blacklist l
                 WHERE l.utilisateur_a_id = LEAST(a.auteur_id, b.auteur_id) AND l.utilisateur_b_id = GREATEST(a.auteur_id, b.auteur_id))
            AND NOT EXISTS (SELECT 1 FROM retrouve_amis.correspondance c
                 WHERE (c.avis_id = a.id AND c.cible_avis_id = b.id) OR (c.avis_id = b.id AND c.cible_avis_id = a.id))",
    )
    .bind(avis_id)
    .fetch_all(pool)
    .await?;
    let mut n = 0;
    for c in &trouves {
        let cible: Option<Uuid> = if c.type_cible == "avis" {
            sqlx::query_scalar("SELECT auteur_id FROM retrouve_amis.avis_recherche WHERE id = $1").bind(c.cible_id).fetch_optional(pool).await?
        } else {
            Some(c.cible_id)
        };
        let Some(cible) = cible else { continue };
        if crate::services::messagerie_directe::bloques(pool, auteur, cible).await? {
            continue;
        }
        let correspondance: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO retrouve_amis.correspondance (avis_id, type_cible, cible_avis_id, cible_utilisateur_id, score, details_score, expire_at)
             VALUES ($1, $2::retrouve_amis.type_cible, CASE WHEN $2 = 'avis' THEN $3 END, CASE WHEN $2 = 'profil' THEN $3 END, $4, $5, NOW() + INTERVAL '30 days')
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(avis_id)
        .bind(&c.type_cible)
        .bind(c.cible_id)
        .bind(c.score_total)
        .bind(&c.details)
        .fetch_optional(pool)
        .await?;
        let Some(correspondance) = correspondance else { continue };
        sqlx::query(
            "INSERT INTO retrouve_amis.notification_retrouve (utilisateur_id, correspondance_id, type)
             SELECT u, $1, 'nouvelle_correspondance' FROM unnest($2::uuid[]) u",
        )
        .bind(correspondance)
        .bind(vec![auteur, cible])
        .execute(pool)
        .await?;
        n += 1;
    }
    Ok(n)
}

/// POST /api/retrouve-amis/avis (multipart : `donnees` en JSON, `photo`, `photo_moi`)
pub async fn creer_avis(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    jwt: web::Data<JwtConfig>,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let envoi = lire_envoi(payload).await?;
    if envoi.saisie.nature == "rencontre" && (envoi.photo.is_some() || envoi.photo_moi.is_some()) {
        return refus("Une rencontre ne porte jamais de photo.");
    }
    let a = controler(envoi.saisie, false)?;
    let actifs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM retrouve_amis.avis_recherche WHERE auteur_id = $1 AND etat = 'actif' AND deleted_at IS NULL",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if actifs >= AVIS_ACTIFS_MAX {
        return Err(ApiErreur::LimiteAtteinte("Vous avez déjà dix avis en cours. Refermez-en un pour en publier un autre.".into()));
    }
    let id = Uuid::new_v4();
    let floue = match envoi.photo { Some(p) => Some(ranger_photo(&upload_dir, p, true).await?), None => None };
    let photo_moi = match envoi.photo_moi { Some(p) => Some(ranger_photo(&upload_dir, p, false).await?), None => None };
    // L'adresse ne porte jamais le nom de famille.
    let slug = generer_slug_avis(&regles::nom_public(a.titre.as_deref(), a.prenom.as_deref(), a.surnom.as_deref(), &a.nom), None);
    sqlx::query(
        "INSERT INTO retrouve_amis.avis_recherche
            (id, auteur_id, nature, titre, nom_recherche, prenom_recherche, surnom, lien, portrait, decor,
             ecole, localite_rencontre, ville, pays_id, periode_debut, periode_fin, description, comment_connu,
             description_physique, question, reponse_hachee, est_anonyme, photo_floue_url, photo_moi_url,
             est_public, slug, date_publication_publique)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, CASE WHEN $8 = 'camarades' THEN $11 END, $11, $12, $13, $14, $15,
                 $16, $17, $18, $19, $20, $21, $22, $23, TRUE, $24, NOW())",
    )
    .bind(id)
    .bind(moi)
    .bind(a.nature)
    .bind(&a.titre)
    .bind(&a.nom)
    .bind(&a.prenom)
    .bind(&a.surnom)
    .bind(a.lien)
    .bind(&a.portrait)
    .bind(&a.decor)
    .bind(&a.lieu)
    .bind(&a.ville)
    .bind(id_du_pays(&pool, a.pays.as_deref()).await?)
    .bind(a.debut)
    .bind(a.fin)
    .bind(&a.mots)
    .bind(&a.comment)
    .bind(&a.detail)
    .bind(&a.question)
    .bind(a.reponse.as_deref().map(|r| regles::hacher_reponse(&jwt.secret, id, r)))
    .bind(a.anonyme)
    .bind(&floue)
    .bind(&photo_moi)
    .bind(&slug)
    .execute(pool.get_ref())
    .await?;
    let trouvees = rapprocher(&pool, id, moi).await?;
    super::liens::signaler_avis_paru(&pool, id).await?;
    audit::log_action(
        pool.get_ref(), Some(moi), "INSERT", "retrouve_amis", "avis_recherche", Some(id), None,
        Some(serde_json::json!({ "nature": a.nature, "correspondances_trouvees": trouvees })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(CreerAvisResponse { id, etat: "actif".to_string(), slug, correspondances_trouvees: trouvees }),
        error: None,
    }))
}

/// Un de mes avis : ce que tout le monde voit, plus ce que moi seul relis.
/// La réponse secrète n'en fait pas partie : elle n'est gardée nulle part.
#[derive(sqlx::FromRow)]
struct MonAvisRow {
    #[sqlx(flatten)]
    carte: AvisCarteRow,
    nom_prive: String,
    prenom_prive: Option<String>,
    comment: Option<String>,
    detail: Option<String>,
    question: Option<String>,
    en_pause: bool,
    en_veille: bool,
    pistes: i64,
    pistes_non_lues: i64,
    rapprochements: i64,
}

#[derive(serde::Serialize)]
struct MonAvis {
    #[serde(flatten)]
    carte: AvisCarte,
    nom_prive: String,
    prenom_prive: Option<String>,
    comment: Option<String>,
    detail: Option<String>,
    question: Option<String>,
    anonyme: bool,
    /// Mis en pause depuis « Vos données ».
    en_pause: bool,
    /// Plus de six mois sans nouvelles : l'avis ne se voit plus.
    en_veille: bool,
    pistes: i64,
    pistes_non_lues: i64,
    rapprochements: i64,
}

async fn mes_avis(pool: &PgPool, moi: Uuid, id: Option<Uuid>) -> Result<Vec<MonAvis>, ApiErreur> {
    let lignes: Vec<MonAvisRow> = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES}, a.nom_recherche AS nom_prive, a.prenom_recherche AS prenom_prive,
                a.comment_connu AS comment, a.description_physique AS detail, a.question,
                a.pause_at IS NOT NULL AS en_pause, a.nouvelles_at <= NOW() - INTERVAL '6 months' AS en_veille,
                (SELECT COUNT(*) FROM retrouve_amis.reponse_publique r WHERE r.avis_id = a.id) AS pistes,
                (SELECT COUNT(*) FROM retrouve_amis.reponse_publique r WHERE r.avis_id = a.id AND r.lu_at IS NULL) AS pistes_non_lues,
                (SELECT COUNT(*) FROM retrouve_amis.correspondance c WHERE c.avis_id = a.id AND c.etat::text NOT IN ('declinee', 'archivee')) AS rapprochements
           FROM {AVIS_CARTE_SOURCES}
          WHERE a.auteur_id = $1 AND a.deleted_at IS NULL AND ($2::uuid IS NULL OR a.id = $2)
          ORDER BY (a.etat = 'actif') DESC, a.created_at DESC LIMIT 100"
    ))
    .bind(moi)
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|l| MonAvis {
            anonyme: l.carte.est_anonyme,
            carte: l.carte.en_carte(),
            nom_prive: l.nom_prive,
            prenom_prive: l.prenom_prive,
            comment: l.comment,
            detail: l.detail,
            question: l.question,
            en_pause: l.en_pause,
            en_veille: l.en_veille,
            pistes: l.pistes,
            pistes_non_lues: l.pistes_non_lues,
            rapprochements: l.rapprochements,
        })
        .collect())
}

/// GET /api/retrouve-amis/avis : mes avis, les plus récents d'abord.
pub async fn lister_avis(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req)?;
    let avis = mes_avis(&pool, moi, None).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(avis), error: None }))
}

/// GET /api/retrouve-amis/avis/{id} : un de mes avis, pour le relire ou le modifier.
pub async fn detail_avis(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req)?;
    let avis = mes_avis(&pool, moi, Some(path.into_inner())).await?.pop().ok_or_else(|| ApiErreur::NonTrouve("Avis introuvable.".into()))?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(avis), error: None }))
}

/// PUT /api/retrouve-amis/avis/{id} : même envoi qu'à la création. Une photo
/// absente garde l'ancienne ; sans question, l'ancienne question reste.
pub async fn modifier_avis(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    jwt: web::Data<JwtConfig>,
    path: web::Path<Uuid>,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let avant: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT etat::text, nature, question FROM retrouve_amis.avis_recherche WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?;
    let (etat, nature, question) = avant.ok_or_else(|| ApiErreur::NonTrouve("Avis introuvable.".into()))?;
    if etat != "actif" {
        return refus("Seul un avis en cours se modifie.");
    }
    let mut envoi = lire_envoi(payload).await?;
    // La nature ne change pas : un merci ne devient pas une recherche.
    envoi.saisie.nature = nature;
    if envoi.saisie.nature == "rencontre" && (envoi.photo.is_some() || envoi.photo_moi.is_some()) {
        return refus("Une rencontre ne porte jamais de photo.");
    }
    // Un avis d'avant Afroconnect n'a pas de question : on ne l'exige pas.
    let _ = question;
    let a = controler(envoi.saisie, true)?;
    let floue = match envoi.photo { Some(p) => Some(ranger_photo(&upload_dir, p, true).await?), None => None };
    let photo_moi = match envoi.photo_moi { Some(p) => Some(ranger_photo(&upload_dir, p, false).await?), None => None };
    sqlx::query(
        "UPDATE retrouve_amis.avis_recherche SET
            titre = $2, nom_recherche = $3, prenom_recherche = $4, surnom = $5, lien = $6, portrait = $7, decor = $8,
            ecole = CASE WHEN $6 = 'camarades' THEN $9 END, localite_rencontre = $9, ville = $10, pays_id = $11,
            periode_debut = $12, periode_fin = $13, description = $14, comment_connu = $15, description_physique = $16,
            question = COALESCE($17, question), reponse_hachee = COALESCE($18, reponse_hachee), est_anonyme = $19,
            photo_floue_url = COALESCE($20, photo_floue_url), photo_moi_url = COALESCE($21, photo_moi_url),
            nouvelles_at = NOW(), relance_at = NULL, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(&a.titre)
    .bind(&a.nom)
    .bind(&a.prenom)
    .bind(&a.surnom)
    .bind(a.lien)
    .bind(&a.portrait)
    .bind(&a.decor)
    .bind(&a.lieu)
    .bind(&a.ville)
    .bind(id_du_pays(&pool, a.pays.as_deref()).await?)
    .bind(a.debut)
    .bind(a.fin)
    .bind(&a.mots)
    .bind(&a.comment)
    .bind(&a.detail)
    .bind(&a.question)
    .bind(a.reponse.as_deref().map(|r| regles::hacher_reponse(&jwt.secret, id, r)))
    .bind(a.anonyme)
    .bind(&floue)
    .bind(&photo_moi)
    .execute(pool.get_ref())
    .await?;
    // Les rapprochements automatiques sont refaits ; une réponse de membre reste.
    sqlx::query(
        "DELETE FROM retrouve_amis.correspondance c WHERE c.avis_id = $1 AND c.etat = 'en_attente'
            AND NOT EXISTS (SELECT 1 FROM retrouve_amis.reponse_publique r WHERE r.correspondance_id = c.id)",
    )
    .bind(id)
    .execute(pool.get_ref())
    .await?;
    let trouvees = rapprocher(&pool, id, moi).await?;
    audit::log_action(
        pool.get_ref(), Some(moi), "UPDATE", "retrouve_amis", "avis_recherche", Some(id), None,
        Some(serde_json::json!({ "correspondances_trouvees": trouvees })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(ModifierAvisResponse { id, correspondances_trouvees: trouvees }), error: None }))
}

/// PATCH /api/retrouve-amis/avis/{id}/nouvelles : « Je cherche toujours ».
/// L'avis repart pour six mois.
pub async fn donner_nouvelles(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let n = sqlx::query(
        "UPDATE retrouve_amis.avis_recherche SET nouvelles_at = NOW(), relance_at = NULL
          WHERE id = $1 AND auteur_id = $2 AND etat = 'actif' AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(moi)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Avis introuvable.".into()));
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id })), error: None }))
}

/// PATCH /api/retrouve-amis/avis/{id}/cloturer
/// Clôturer un avis de recherche
pub async fn cloturer_avis(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req)?;
    let avis_id = path.into_inner();

    let result = sqlx::query(
        "UPDATE retrouve_amis.avis_recherche SET etat = 'cloture'
         WHERE id = $1 AND auteur_id = $2 AND etat = 'actif' AND deleted_at IS NULL"
    )
    .bind(avis_id)
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;

    if result.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve(
            "Avis introuvable ou non modifiable".into(),
        ));
    }

    // Ceux qui le suivaient l'apprennent une fois, sans autre détail.
    let suiveurs: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT s.membre_id, a.slug FROM retrouve_amis.avis_suivi s JOIN retrouve_amis.avis_recherche a ON a.id = s.avis_id WHERE a.id = $1",
    )
    .bind(avis_id)
    .fetch_all(pool.get_ref())
    .await?;
    for (membre, slug) in suiveurs {
        crate::models::notification::creer_notification(&pool, membre, "afroconnect.suivi", "Un avis que vous suiviez vient d’être refermé", Some(&format!("/retrouve-amis/public/{slug}"))).await;
    }

    audit::log_action(
        pool.get_ref(),
        Some(utilisateur_id),
        "UPDATE",
        "retrouve_amis",
        "avis_recherche",
        Some(avis_id),
        None,
        Some(serde_json::json!({"etat": "cloture"})),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    ).await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({"id": avis_id, "etat": "cloture"})),
        error: None,
    }))
}

/// DELETE /api/retrouve-amis/avis/{id}
/// Supprimer un avis de recherche (soft delete)
pub async fn supprimer_avis(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req)?;
    let avis_id = path.into_inner();

    // Verifier que l'avis existe et appartient a l'auteur
    let result = sqlx::query(
        "UPDATE retrouve_amis.avis_recherche SET deleted_at = NOW(), updated_at = NOW()
         WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL"
    )
    .bind(avis_id)
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;

    if result.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve(
            "Avis introuvable ou deja supprime".into(),
        ));
    }

    // Supprimer les correspondances en_attente liees
    sqlx::query(
        "DELETE FROM retrouve_amis.correspondance WHERE avis_id = $1 AND etat = 'en_attente'"
    )
    .bind(avis_id)
    .execute(pool.get_ref())
    .await?;

    audit::log_action(
        pool.get_ref(),
        Some(utilisateur_id),
        "DELETE",
        "retrouve_amis",
        "avis_recherche",
        Some(avis_id),
        None,
        Some(serde_json::json!({"soft_delete": true})),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    ).await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({"id": avis_id, "supprime": true})),
        error: None,
    }))
}


