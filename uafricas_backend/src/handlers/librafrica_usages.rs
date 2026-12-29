//! Librafrica, étape 7 (migration 109) : « C'est mon travail », « Il nous a
//! servi », « Adopter ».
//!
//! Le code part à l'adresse que l'équipe a relevée, jamais à une adresse donnée
//! par celui qui le demande : la personne prouve qu'elle lit ce courrier. Faux,
//! expiré, épuisé ou déjà utilisé, il ne donne aucun droit. Le bon code ne met
//! rien en ligne : l'auteur signe ensuite l'accord, comme pour tout dépôt.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{membre_actif, paragraphe};
use crate::handlers::librafrica_acces::{NOM, REF};
use crate::handlers::librafrica_depot::{borne, echapper, envoyer_plus_tard, invalide, ok, page, CODE_ESSAIS, CODE_MINUTES, ENVOIS_MAX, PAGE};
use crate::handlers::librafrica_questions::propre;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification::{creer_notification, creer_notification_de};
use crate::services::coffre::empreinte;
use crate::services::librafrica_depot as regle;

const GESTES_PAR_JOUR: i64 = 10;
const SIGNALEMENTS_POUR_MASQUER: i64 = 3;
/// Une institution raconte ce que sa promesse a donné six mois après.
pub(crate) const PROMESSE_MOIS: i32 = 6;

/// Le titre en ligne et son auteur (celui qui a signé), ou 404.
pub(crate) async fn en_ligne(pool: &PgPool, id: Uuid) -> Result<(Option<Uuid>, String, String), ApiErreur> {
    sqlx::query_as(&format!(
        "SELECT CASE WHEN l.auteur_accord_le IS NOT NULL THEN l.cree_par END, COALESCE(l.titre_court, l.titre), {REF}
           FROM media_content.livre l WHERE l.id = $1 AND l.etat = 'publie' AND l.deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ce titre n’est pas dans la bibliothèque.".into()))
}

/// Un texte public d'une ligne : ni lien, ni courriel, ni numéro.
pub(crate) fn phrase(texte: &str, max: usize, manque: &str) -> Result<String, ApiErreur> {
    let t = borne(&paragraphe(texte), max, "Ce texte est trop long.")?.ok_or_else(|| invalide(manque))?;
    if propre(&t) { Ok(t) } else { Err(invalide("Ce texte est public : sans lien, courriel ni numéro de téléphone.")) }
}

// ── La vie d'un titre ───────────────────────────────────────────────────────

/// `GET /api/librafrica/titres/{id}/vie` : à quoi il a servi, qui l'a adopté.
pub async fn vie(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), extraire_utilisateur_id(&req));
    en_ligne(p, id).await?;
    let (usages, promesses, avis, voix, a_reconnaitre): (Value, Value, Value, Value, bool) = sqlx::query_as(&format!(
        "SELECT COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'qui', {NOM}, 'lieu', x.lieu, 'texte', x.texte, 'le', x.created_at,
                          'mien', x.membre_id IS NOT DISTINCT FROM $2) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_usage x JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE x.livre_id = $1 AND x.masque_le IS NULL AND x.retire_le IS NULL AND u.deleted_at IS NULL), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'par', {NOM}, 'qui', x.qui, 'nom', x.nom, 'promesse', x.promesse,
                          'resultat', x.resultat, 'le', x.created_at, 'mien', x.membre_id IS NOT DISTINCT FROM $2) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_promesse x JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE x.livre_id = $1 AND x.masque_le IS NULL AND x.retire_le IS NULL AND u.deleted_at IS NULL), '[]'),
                -- Le dernier avis de chaque membre : le compte est celui des personnes.
                (SELECT jsonb_build_object('oui', COUNT(*) FILTER (WHERE x.avis = 'oui'), 'non', COUNT(*) FILTER (WHERE x.avis = 'non'),
                        'nsp', COUNT(*) FILTER (WHERE x.avis = 'nsp'),
                        'mien', MAX(x.avis) FILTER (WHERE x.membre_id = $2 AND x.annee = EXTRACT(YEAR FROM NOW() AT TIME ZONE 'UTC')),
                        'textes', COALESCE(jsonb_agg(jsonb_build_object('id', x.id, 'qui', x.qui, 'texte', x.texte, 'le', x.created_at,
                                  'mien', x.membre_id IS NOT DISTINCT FROM $2) ORDER BY x.created_at DESC) FILTER (WHERE x.texte IS NOT NULL), '[]'))
                   FROM (SELECT DISTINCT ON (x.membre_id) x.*, {NOM} AS qui FROM media_content.librafrica_avis x JOIN iam.utilisateur u ON u.id = x.membre_id
                          WHERE x.livre_id = $1 AND x.masque_le IS NULL AND x.retire_le IS NULL AND u.deleted_at IS NULL
                          ORDER BY x.membre_id, x.annee DESC) x),
                -- Dans d'autres langues : seulement ce que l'auteur a accepté.
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'qui', {NOM}, 'langue', x.langue, 'texte', x.texte, 'son', x.fichier IS NOT NULL,
                          'mien', x.membre_id IS NOT DISTINCT FROM $2) ORDER BY x.decide_le DESC)
                  FROM media_content.librafrica_voix x JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE x.livre_id = $1 AND x.etat = 'acceptee' AND x.masque_le IS NULL AND x.retire_le IS NULL AND u.deleted_at IS NULL), '[]'),
                (SELECT NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = $1 AND d.remplace_le IS NULL))"
    ))
    .bind(id)
    .bind(moi)
    .fetch_one(p)
    .await?;
    Ok(ok(json!({ "usages": usages, "promesses": promesses, "avis": avis, "voix": voix, "rencontres": crate::handlers::librafrica_rencontre::de_la_fiche(p, id).await?, "a_reconnaitre": a_reconnaitre })))
}

pub(crate) async fn pas_trop(pool: &PgPool, table: &str, moi: Uuid) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM media_content.{table} WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'"
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if n >= GESTES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup écrit aujourd’hui. Réessayez demain.".into()));
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Usage {
    lieu: String,
    texte: String,
}

/// `POST /api/librafrica/titres/{id}/usages` : « Il nous a servi ». L'auteur est prévenu.
pub async fn servir(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Usage>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, titre, _) = en_ligne(p, id).await?;
    if auteur == Some(moi) {
        return Err(invalide("Ce travail est le vôtre : laissez les autres dire à quoi il a servi."));
    }
    let lieu = phrase(&corps.lieu, 120, "Dites où il a servi.")?;
    let texte = phrase(&corps.texte, 260, "Dites pour quoi faire.")?;
    pas_trop(p, "librafrica_usage", moi).await?;
    let neuf = sqlx::query("INSERT INTO media_content.librafrica_usage (livre_id, membre_id, lieu, texte) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(moi)
        .bind(&lieu)
        .bind(&texte)
        .execute(p)
        .await?
        .rows_affected();
    if neuf == 0 {
        return Err(ApiErreur::Conflit("Vous l’avez déjà dit pour ce titre.".into()));
    }
    if let Some(a) = auteur {
        let m = format!("Votre travail « {titre} » a servi : {lieu}. « {texte} »");
        creer_notification_de(p, a, moi, "librafrica.servi", &m, Some(&format!("{PAGE}?vue=contributions"))).await;
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct Promesse {
    qui: String,
    nom: String,
    promesse: String,
    /// « Je parle au nom de cette institution. »
    au_nom: bool,
}

/// `POST /api/librafrica/titres/{id}/promesses` : une institution adopte un travail.
pub async fn promettre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Promesse>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, titre, r) = en_ligne(p, id).await?;
    if !["mairie", "universite", "ecole", "radio", "association", "cooperative"].contains(&corps.qui.as_str())
        || !["catalogue", "reunion", "essai", "inviter", "feuille"].contains(&corps.promesse.as_str())
    {
        return Err(invalide("Choisissez qui adopte, et ce qu’elle promet."));
    }
    let nom = phrase(&corps.nom, 160, "Donnez le nom de l’institution.")?;
    if !corps.au_nom {
        return Err(invalide("Dites que vous parlez au nom de cette institution."));
    }
    pas_trop(p, "librafrica_promesse", moi).await?;
    let neuf = sqlx::query(
        "INSERT INTO media_content.librafrica_promesse (livre_id, membre_id, qui, nom, promesse) VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(moi)
    .bind(&corps.qui)
    .bind(&nom)
    .bind(&corps.promesse)
    .execute(p)
    .await?
    .rows_affected();
    if neuf == 0 {
        return Err(ApiErreur::Conflit("Cette institution a déjà adopté ce travail.".into()));
    }
    if let Some(a) = auteur.filter(|a| *a != moi) {
        let m = format!("{nom} adopte votre travail « {titre} ».");
        creer_notification_de(p, a, moi, "librafrica.adopte", &m, Some(&format!("{PAGE}?titre={r}"))).await;
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct Resultat {
    texte: String,
}

/// `POST /api/librafrica/promesses/{id}/resultat` : ce que la promesse a donné.
pub async fn raconter(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Resultat>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let texte = phrase(&corps.texte, 600, "Racontez ce que cela a donné.")?;
    let (livre, nom): (Uuid, String) = sqlx::query_as(
        "UPDATE media_content.librafrica_promesse SET resultat = $3, resultat_le = NOW()
          WHERE id = $1 AND membre_id = $2 AND retire_le IS NULL AND masque_le IS NULL RETURNING livre_id, nom",
    )
    .bind(id)
    .bind(moi)
    .bind(&texte)
    .fetch_optional(p)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette promesse n’existe pas.".into()))?;
    if let Ok((Some(a), titre, r)) = en_ligne(p, livre).await {
        if a != moi {
            let m = format!("{nom} raconte ce que votre travail « {titre} » a donné.");
            creer_notification_de(p, a, moi, "librafrica.adopte", &m, Some(&format!("{PAGE}?titre={r}"))).await;
        }
    }
    Ok(ok(json!({})))
}

/// Table et mot de chaque geste public qu'on peut retirer ou signaler.
fn geste(genre: &str) -> Result<(&'static str, &'static str), ApiErreur> {
    match genre {
        "usage" => Ok(("librafrica_usage", "texte")),
        "promesse" => Ok(("librafrica_promesse", "nom")),
        "avis" => Ok(("librafrica_avis", "COALESCE(texte, avis)")),
        "voix" => Ok(("librafrica_voix", "COALESCE(texte, langue)")),
        "recherche" => Ok(("librafrica_recherche", "texte")),
        "annonce" => Ok(("librafrica_annonce", "qui")),
        _ => Err(ApiErreur::NonTrouve("Rien ici.".into())),
    }
}

/// `DELETE /api/librafrica/gestes/{genre}/{id}` : retirer ce que j'ai écrit.
pub async fn retirer(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let (genre, id) = chemin.into_inner();
    let moi = membre_actif(pool.get_ref(), &req).await?;
    if genre == "voix" {
        // Le son s'efface avec elle.
        return super::librafrica_lecture::retirer_voix(pool, req, web::Path::from(id)).await;
    }
    let (table, _) = geste(&genre)?;
    let n = sqlx::query(&format!("UPDATE media_content.{table} SET retire_le = NOW() WHERE id = $1 AND membre_id = $2 AND retire_le IS NULL"))
        .bind(id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Rien à retirer.".into()));
    }
    Ok(ok(json!({})))
}

/// `POST /api/librafrica/gestes/{genre}/{id}/signaler` : trois signalements masquent.
pub async fn signaler(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (genre, id) = chemin.into_inner();
    let moi = membre_actif(p, &req).await?;
    let (table, mot) = geste(&genre)?;
    let (de, texte): (Uuid, String) =
        sqlx::query_as(&format!("SELECT membre_id, {mot}::TEXT FROM media_content.{table} WHERE id = $1 AND retire_le IS NULL AND masque_le IS NULL"))
            .bind(id)
            .fetch_optional(p)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Rien à signaler.".into()))?;
    if de == moi {
        return Err(invalide("C’est vous qui l’avez écrit : vous pouvez le retirer."));
    }
    sqlx::query("INSERT INTO media_content.librafrica_abus (genre, cible_id, membre_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(&genre)
        .bind(id)
        .bind(moi)
        .execute(p)
        .await?;
    let masque = sqlx::query(&format!(
        "UPDATE media_content.{table} SET masque_le = NOW() WHERE id = $1 AND masque_le IS NULL
            AND (SELECT COUNT(*) FROM media_content.librafrica_abus WHERE genre = $2 AND cible_id = $1) >= $3"
    ))
    .bind(id)
    .bind(&genre)
    .bind(SIGNALEMENTS_POUR_MASQUER)
    .execute(p)
    .await?
    .rows_affected()
        > 0;
    if masque {
        let m = format!("Votre message « {texte} » a été signalé trois fois : il est masqué.");
        creer_notification(p, de, "librafrica.masque", &m, Some(PAGE)).await;
    }
    Ok(ok(json!({ "masque": masque })))
}

/// `GET /api/librafrica/recus` : à quoi mes travaux ont servi, et mes promesses.
pub async fn recus(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (usages, promesses, miennes): (Value, Value, Value) = sqlx::query_as(&format!(
        "SELECT COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'qui', {NOM}, 'lieu', x.lieu, 'texte', x.texte, 'le', x.created_at,
                          'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_usage x JOIN media_content.livre l ON l.id = x.livre_id JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE l.cree_par = $1 AND l.auteur_accord_le IS NOT NULL AND l.deleted_at IS NULL AND x.masque_le IS NULL AND x.retire_le IS NULL), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'par', {NOM}, 'nom', x.nom, 'promesse', x.promesse, 'resultat', x.resultat, 'le', x.created_at,
                          'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_promesse x JOIN media_content.livre l ON l.id = x.livre_id JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE l.cree_par = $1 AND l.auteur_accord_le IS NOT NULL AND l.deleted_at IS NULL AND x.masque_le IS NULL AND x.retire_le IS NULL), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'nom', x.nom, 'promesse', x.promesse, 'resultat', x.resultat, 'le', x.created_at,
                          'mur', x.created_at + make_interval(months => $2) <= NOW(), 'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_promesse x JOIN media_content.livre l ON l.id = x.livre_id
                 WHERE x.membre_id = $1 AND l.deleted_at IS NULL AND l.etat = 'publie' AND x.masque_le IS NULL AND x.retire_le IS NULL), '[]')"
    ))
    .bind(moi)
    .bind(PROMESSE_MOIS)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(json!({ "usages": usages, "promesses": promesses, "mes_promesses": miennes, "mercis": super::librafrica_reponse::mercis_recus(pool.get_ref(), moi).await? })))
}

/// Six mois après, une seule relance : `rappel_le` est posé avant l'envoi.
pub(crate) async fn relancer(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let dues: Vec<(Uuid, String, String)> = sqlx::query_as(
        "UPDATE media_content.librafrica_promesse x SET rappel_le = NOW()
           FROM media_content.livre l
          WHERE l.id = x.livre_id AND l.etat = 'publie' AND l.deleted_at IS NULL AND x.rappel_le IS NULL AND x.resultat IS NULL
            AND x.retire_le IS NULL AND x.masque_le IS NULL AND x.created_at + make_interval(months => $1) <= NOW()
          RETURNING x.membre_id, x.nom, COALESCE(l.titre_court, l.titre)",
    )
    .bind(PROMESSE_MOIS)
    .fetch_all(pool)
    .await?;
    for (membre, nom, titre) in &dues {
        let m = format!("Il y a six mois, {nom} a adopté « {titre} ». Qu’est-ce que cela a donné ?");
        creer_notification(pool, *membre, "librafrica.promesse", &m, Some(&format!("{PAGE}?vue=contributions"))).await;
    }
    Ok(dues.len())
}

// ── C'est mon travail ───────────────────────────────────────────────────────

#[derive(FromRow)]
struct Fiche {
    id: Uuid,
    titre: String,
    auteurs: Option<String>,
    annee: Option<i16>,
    publie: bool,
    courriel: Option<String>,
    signe: bool,
    cree_par: Uuid,
    reconnu: bool,
}

/// Un titre caché n'existe que pour qui a reçu son lien : sans adresse d'auteur, 404.
async fn fiche(pool: &PgPool, id: Uuid) -> Result<Fiche, ApiErreur> {
    let f: Option<Fiche> = sqlx::query_as(
        "SELECT l.id, l.titre, l.auteurs, l.annee, l.etat = 'publie' AS publie, l.auteur_courriel AS courriel, l.cree_par,
                l.auteur_reconnu_le IS NOT NULL AS reconnu,
                EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = l.id AND d.remplace_le IS NULL) AS signe
           FROM media_content.livre l WHERE l.id = $1 AND l.deleted_at IS NULL AND l.etat IN ('publie', 'brouillon')",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    f.filter(|f| f.publie || f.courriel.is_some()).ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’existe pas.".into()))
}

/// « a…e@uac.bj » : assez pour reconnaître son adresse, pas pour l'apprendre.
fn masquer(courriel: &str) -> String {
    let (nom, hote) = courriel.split_once('@').unwrap_or((courriel, ""));
    let mut c = nom.chars();
    let premier = c.next().unwrap_or('*');
    let fin = c.next_back().filter(|_| nom.chars().count() > 3).map(String::from).unwrap_or_default();
    format!("{premier}…{fin}@{hote}")
}

/// `GET /api/librafrica/reconnaissances/{livre}` : ce que « C'est moi » peut faire.
/// Reconnu, l'auteur reçoit la fiche entière pour la relire avant de signer.
pub async fn lire(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let f = fiche(p, chemin.into_inner()).await?;
    let a_moi = f.reconnu && !f.signe && extraire_utilisateur_id(&req).is_some_and(|m| m == f.cree_par);
    let remplie: Option<Value> = if a_moi {
        sqlx::query_scalar(
            "SELECT jsonb_build_object('titre', l.titre, 'auteurs', l.auteurs, 'annee', l.annee, 'type', l.type_cle, 'commandee_par', l.commandee_par,
                    'domaine', l.domaine_cle, 'domaine_libre', l.domaine_libre, 'echelle', l.echelle, 'lieu', l.lieu, 'garde_a', l.garde_a,
                    'lien', l.lien, 'probleme', l.probleme, 'trouve', l.trouve, 'en_faire', l.en_faire, 'limite', l.limite,
                    'pays', (SELECT t.code FROM media_content.livre_territoire t WHERE t.livre_id = l.id ORDER BY t.rang LIMIT 1),
                    'metiers', COALESCE((SELECT jsonb_agg(jsonb_build_object('metier', m.metier, 'texte', m.texte))
                                 FROM media_content.livre_ligne_metier m WHERE m.livre_id = l.id AND m.ecrite_par IS NULL), '[]'))
               FROM media_content.livre l WHERE l.id = $1",
        )
        .bind(f.id)
        .fetch_optional(p)
        .await?
    } else {
        None
    };
    let etat = if f.signe { "signe" } else if a_moi { "a_vous" } else if f.courriel.is_some() { "possible" } else { "sans_adresse" };
    Ok(ok(json!({
        "titre": f.titre, "auteurs": f.auteurs, "annee": f.annee, "etat": etat,
        "courriel": f.courriel.as_deref().filter(|_| etat == "possible").map(masquer), "fiche": remplie,
    })))
}

/// `POST /api/librafrica/reconnaissances/{livre}/code` : sans compte, car
/// l'auteur peut vouloir seulement retirer sa fiche. Trois codes par jour et par titre.
pub async fn demander_code(pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let f = fiche(p, chemin.into_inner()).await?;
    if f.signe {
        return Err(ApiErreur::Conflit("L’auteur a déjà signé pour ce titre.".into()));
    }
    let vers = f.courriel.ok_or_else(|| invalide("Nous n’avons pas d’adresse pour l’auteur de ce titre."))?;
    let id = Uuid::new_v4();
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    let mut tx = p.begin().await?;
    sqlx::query("SELECT 1 FROM media_content.livre WHERE id = $1 FOR UPDATE").bind(f.id).execute(&mut *tx).await?;
    let n = sqlx::query(
        "INSERT INTO media_content.librafrica_reconnaissance (id, livre_id, code_hash, expire_at)
         SELECT $1, $2, $3, NOW() + make_interval(mins => $4)
          WHERE (SELECT COUNT(*) FROM media_content.librafrica_reconnaissance WHERE livre_id = $2 AND created_at > NOW() - INTERVAL '24 hours') < $5",
    )
    .bind(id)
    .bind(f.id)
    .bind(empreinte(format!("{id}{code}").as_bytes()))
    .bind(CODE_MINUTES)
    .bind(i64::from(ENVOIS_MAX))
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::LimiteAtteinte("Trois codes sont déjà partis aujourd’hui. Réessayez demain.".into()));
    }
    tx.commit().await?;
    let html = format!(
        "<p>Bonjour,</p><p>Quelqu’un dit être l’auteur de « {} » sur Librafrica. Si c’est vous, voici votre code : <strong style=\"font-size:22px\">{code}</strong></p>\
         <p>Il est valable {CODE_MINUTES} minutes. Il donne la fiche à celui qui l’écrit, ou la retire : ne le partagez pas. Si vous n’avez rien demandé, ignorez ce message.</p><p>L’équipe AfricanS</p>",
        echapper(&f.titre)
    );
    crate::email::envoyer_html(&smtp, &vers, "Votre code Librafrica", html).await.map_err(|e| {
        log::error!("Librafrica : code d'auteur non envoyé : {e}");
        ApiErreur::BaseDeDonnees("Le courriel n’est pas parti. Réessayez.".into())
    })?;
    Ok(ok(json!({ "demande": id })))
}

#[derive(Deserialize)]
pub struct Reconnaissance {
    demande: Uuid,
    code: String,
    /// « reprendre » (avec un compte) ou « retirer ».
    choix: String,
}

/// `POST /api/librafrica/reconnaissances/{livre}` : le bon code, puis le choix de l'auteur.
pub async fn reconnaitre(
    pool: web::Data<PgPool>, upload_dir: web::Data<String>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Reconnaissance>,
) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let f = fiche(p, chemin.into_inner()).await?;
    let reprendre = match corps.choix.as_str() {
        "reprendre" => true,
        "retirer" => false,
        _ => return Err(invalide("Choisissez ce que vous voulez faire.")),
    };
    // Le compte se vérifie avant le code : un essai ne se perd pas.
    let membre = if reprendre { Some(membre_actif(p, &req).await?) } else { None };
    // L'essai est compté avant de comparer : des envois simultanés n'en gagnent aucun.
    let attendu: String = sqlx::query_scalar(
        "UPDATE media_content.librafrica_reconnaissance SET essais = essais + 1
          WHERE id = $1 AND livre_id = $2 AND expire_at > NOW() AND essais < $3 AND utilise_le IS NULL RETURNING code_hash::TEXT",
    )
    .bind(corps.demande)
    .bind(f.id)
    .bind(CODE_ESSAIS)
    .fetch_optional(p)
    .await?
    .ok_or_else(|| invalide("Ce code n’est plus valable. Demandez-en un autre."))?;
    if empreinte(format!("{}{}", corps.demande, corps.code.trim()).as_bytes()) != attendu {
        return Err(invalide("Ce code n’est pas le bon."));
    }
    let mut tx = p.begin().await?;
    let servi = sqlx::query("UPDATE media_content.librafrica_reconnaissance SET utilise_le = NOW() WHERE id = $1 AND utilise_le IS NULL")
        .bind(corps.demande)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    // Signé entre-temps : la fiche appartient à celui qui a signé.
    let libre: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT document_pdf_url, fichier FROM media_content.livre l WHERE l.id = $1 AND l.deleted_at IS NULL
            AND NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = l.id AND d.remplace_le IS NULL) FOR UPDATE",
    )
    .bind(f.id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((document, fichier)) = libre.filter(|_| servi == 1) else {
        return Err(invalide("Ce code n’est plus valable. Demandez-en un autre."));
    };
    if let Some(m) = membre {
        sqlx::query("UPDATE media_content.livre SET cree_par = $2, auteur_reconnu_le = NOW(), updated_at = NOW() WHERE id = $1")
            .bind(f.id)
            .bind(m)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query(
            "UPDATE media_content.livre SET deleted_at = NOW(), etat = 'supprime', auteur_courriel = NULL, document_pdf_url = NULL, fichier = NULL, updated_at = NOW()
              WHERE id = $1",
        )
        .bind(f.id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    if !reprendre {
        if let Some(n) = fichier {
            regle::effacer(&n);
        }
        effacer_public(p, &upload_dir, document.as_deref()).await;
        log::info!("Librafrica : fiche {} retirée par son auteur", f.id);
    }
    Ok(ok(json!({ "choix": corps.choix })))
}

/// Efface l'ancien fichier public d'un titre, sauf si un autre titre s'en sert.
pub(crate) async fn effacer_public(pool: &PgPool, upload_dir: &str, document: Option<&str>) {
    let Some(nom) = document.and_then(|d| d.strip_prefix("/uploads/documents/")) else { return };
    if nom.is_empty() || nom.contains(['/', '\\']) || nom.contains("..") {
        return;
    }
    let sert: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media_content.livre WHERE document_pdf_url = $1 AND deleted_at IS NULL)")
        .bind(document)
        .fetch_one(pool)
        .await
        .unwrap_or(true);
    if !sert {
        let _ = std::fs::remove_file(std::path::Path::new(upload_dir).join("documents").join(nom));
    }
}

// ── L'équipe : l'adresse de l'auteur ────────────────────────────────────────

#[derive(FromRow, serde::Serialize)]
struct Adresse {
    courriel: Option<String>,
    source: Option<String>,
    ecrit_le: Option<DateTime<Utc>>,
    reconnu_le: Option<DateTime<Utc>>,
    signe: bool,
}

/// `GET /api/admin/librafrica/titres/{id}/auteur`
pub async fn adresse_lire(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    crate::verifier_permission!(admin, "livre", "modifier");
    let a: Adresse = sqlx::query_as(
        "SELECT auteur_courriel AS courriel, auteur_source AS source, auteur_ecrit_le AS ecrit_le, auteur_reconnu_le AS reconnu_le,
                EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = livre.id AND d.remplace_le IS NULL) AS signe
           FROM media_content.livre WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(chemin.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Livre non trouvé".into()))?;
    Ok(ok(a))
}

#[derive(Deserialize)]
pub struct AdresseRecue {
    courriel: String,
    source: String,
    /// Prévenir l'auteur : une seule fois par adresse.
    #[serde(default)]
    ecrire: bool,
}

/// `PUT /api/admin/librafrica/titres/{id}/auteur` : l'adresse lue dans le document.
pub async fn adresse_ecrire(
    admin: AdminUtilisateur, pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<AdresseRecue>,
) -> Result<HttpResponse, ApiErreur> {
    crate::verifier_permission!(admin, "livre", "modifier");
    let (p, id) = (pool.get_ref(), chemin.into_inner());
    let courriel = corps.courriel.trim().to_lowercase();
    if !courriel.is_empty() && !regle::courriel_plausible(&courriel) {
        return Err(invalide("Cette adresse n’est pas valable."));
    }
    let source = borne(&corps.source, 300, "La source est trop longue.")?;
    if !courriel.is_empty() && source.is_none() {
        return Err(invalide("Dites où cette adresse a été lue."));
    }
    let mut tx = p.begin().await?;
    let avant: Option<(Option<String>, String)> = sqlx::query_as(
        "SELECT auteur_courriel, titre FROM media_content.livre l WHERE id = $1 AND deleted_at IS NULL
            AND NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = l.id AND d.remplace_le IS NULL) FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (ancienne, titre) = avant.ok_or_else(|| ApiErreur::Conflit("L’auteur a déjà signé pour ce titre.".into()))?;
    let change = ancienne.as_deref().unwrap_or("") != courriel;
    if change {
        // Un code parti à l'ancienne adresse ne vaut plus rien.
        sqlx::query("UPDATE media_content.librafrica_reconnaissance SET expire_at = NOW() WHERE livre_id = $1 AND expire_at > NOW()").bind(id).execute(&mut *tx).await?;
    }
    let deja: Option<DateTime<Utc>> = sqlx::query_scalar(
        "UPDATE media_content.livre SET auteur_courriel = NULLIF($2, ''), auteur_source = $3, auteur_ecrit_le = CASE WHEN $4 THEN NULL ELSE auteur_ecrit_le END, updated_at = NOW()
          WHERE id = $1 RETURNING auteur_ecrit_le",
    )
    .bind(id)
    .bind(&courriel)
    .bind(&source)
    .bind(change)
    .fetch_one(&mut *tx)
    .await?;
    let ecrire = corps.ecrire && deja.is_none() && !courriel.is_empty();
    if ecrire {
        sqlx::query("UPDATE media_content.livre SET auteur_ecrit_le = NOW() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    if ecrire {
        let html = format!(
            "<p>Bonjour,</p><p>Vous avez écrit <strong>{}</strong>. Nous aimerions que ce travail serve aussi chez ceux dont il parle.</p>\
             <p>Librafrica est la bibliothèque numérique gratuite d’AfricanS. Seul l’auteur y met son travail en ligne : rien ne paraît sans vous. Nous avons préparé une fiche, que personne ne voit. Vous pouvez la reprendre, la corriger et choisir qui peut lire, ou la faire retirer tout de suite.</p>\
             <p><a href=\"{}\">Voir ma fiche</a></p><p>Si vous n’êtes pas intéressé, vous n’avez rien à faire : nous ne vous écrirons plus.</p><p>L’équipe AfricanS</p>",
            echapper(&titre), page(&smtp, &format!("reprendre={id}")),
        );
        envoyer_plus_tard(&smtp, courriel, "Votre travail et Librafrica".into(), html);
    }
    crate::services::audit::log_action(
        p, Some(admin.id), "UPDATE", "media_content", "livre", Some(id), None, None,
        crate::services::audit::extraire_ip(&req).as_deref(), crate::services::audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(json!({ "ecrit": ecrire })))
}

#[cfg(test)]
mod tests {
    use super::masquer;
    #[test]
    fn une_adresse_masquee_ne_s_apprend_pas() {
        assert_eq!(masquer("amina.toure@uac.bj"), "a…e@uac.bj");
        assert_eq!(masquer("abc@x.org"), "a…@x.org");
        assert_eq!(masquer("a@x.org"), "a…@x.org");
    }
}
