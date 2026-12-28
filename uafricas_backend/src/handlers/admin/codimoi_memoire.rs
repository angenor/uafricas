//! Codimoi côté équipe (migration 103), sous `/api/admin/codimoi-memoire` :
//!
//!   GET  /?file=relecture|suspendus|toutes&rubrique=&q=&page=
//!   GET  /signalements, GET /corrections
//!   POST /                                    une fiche de l'équipe (multipart)
//!   PUT  /{id}                                classer, sourcer, corriger une fiche publique
//!   POST /{id}/decision                       { publier, motif }
//!   POST /signalements/{cible}/{id}           { fonde, motif }
//!   POST /corrections/{id}                    { acceptee, reponse }
//!
//! L'équipe ne voit jamais un souvenir privé, sauf s'il lui a été signalé.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::codimoi_memoire::{lire_envoi, Fichiers};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::codimoi::{self as regle, Ligne};
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::{audit, publication};
use crate::{verifier_permission, ApiResponse};

const PAR_PAGE: i64 = 25;

fn ok(data: Value) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}
fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}
fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Souvenir introuvable".into())
}
async fn journaliser(pool: &PgPool, req: &HttpRequest, admin: Uuid, action: &str, quoi: &str, id: Uuid, apres: Value) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(admin), action, "culture", quoi, Some(id), None, Some(apres), ip.as_deref(), ua.as_deref()).await;
}

#[derive(Deserialize)]
pub struct Filtre {
    file: Option<String>,
    rubrique: Option<String>,
    q: Option<String>,
    page: Option<i64>,
}

pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>, f: web::Query<Filtre>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let pool = pool.get_ref();
    let etat = match f.file.as_deref() {
        Some("suspendus") => "suspendu",
        Some("toutes") => "publie",
        _ => "relecture",
    };
    let page = f.page.unwrap_or(1).clamp(1, 10_000);
    let q = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()).map(|q| format!("%{}%", regle::simplifier(q).replace(['%', '_', '\\'], " ")));
    let rubrique = f.rubrique.as_deref().filter(|r| !r.is_empty());
    let condition = "c.deleted_at IS NULL AND c.etat = $1 AND ($2::text IS NULL OR c.rubrique = $2)
        AND ($3::text IS NULL OR LOWER(public.unaccent(CONCAT_WS(' ', c.contenu, c.explication, c.lieu, c.sujet, c.groupe_ethnique))) LIKE $3)";
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM culture.codimoi c WHERE {condition}")).bind(etat).bind(rubrique).bind(&q).fetch_one(pool).await?;
    let ordre = if etat == "publie" { "DESC" } else { "ASC" };
    let lignes: Vec<Ligne> = sqlx::query_as(&format!(
        "SELECT {} FROM culture.codimoi c WHERE {condition} ORDER BY c.created_at {ordre} LIMIT {PAR_PAGE} OFFSET ($4 - 1) * {PAR_PAGE}",
        regle::colonnes()
    ))
    .bind(etat)
    .bind(rubrique)
    .bind(&q)
    .bind(page)
    .fetch_all(pool)
    .await?;
    let (souvenirs, membres) = regle::assembler(pool, lignes, Some(admin.id), true).await?;
    ok(json!({ "souvenirs": souvenirs, "membres": membres, "total": total, "page": page, "par_page": PAR_PAGE }))
}

pub async fn signalements(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(x ORDER BY x.premier), '[]') FROM (
            SELECT s.cible, s.cible_id AS id, MAX(s.codimoi_id::text) AS souvenir, COUNT(*) AS nombre, MIN(s.created_at) AS premier,
                   array_remove(array_agg(DISTINCT s.motif), NULL) AS motifs,
                   CASE s.cible
                     WHEN 'parole' THEN (SELECT contenu FROM culture.codimoi_commentaire t WHERE t.id = s.cible_id)
                     WHEN 'repere' THEN (SELECT texte FROM culture.codimoi_repere t WHERE t.id = s.cible_id)
                     WHEN 'regard' THEN (SELECT texte FROM culture.codimoi_regard t WHERE t.id = s.cible_id)
                     WHEN 'royaume' THEN (SELECT royaume || ' : ' || texte FROM culture.codimoi_royaume_mot t WHERE t.id = s.cible_id)
                     ELSE (SELECT contenu || COALESCE(E'\\n' || explication, '') FROM culture.codimoi t WHERE t.id = s.cible_id) END AS texte,
                   (SELECT etat FROM culture.codimoi t WHERE t.id = s.cible_id) AS etat
              FROM culture.codimoi_signalement s WHERE s.etat = 'ouvert' GROUP BY s.cible, s.cible_id ORDER BY MIN(s.created_at) LIMIT 200) x",
    )
    .fetch_one(pool.get_ref())
    .await?;
    let ids: Vec<Uuid> = l
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| matches!(x["cible"].as_str(), Some("souvenir" | "photo")))
        .filter_map(|x| x["id"].as_str()?.parse().ok())
        .collect();
    let lignes: Vec<Ligne> = sqlx::query_as(&format!("SELECT {} FROM culture.codimoi c WHERE c.id = ANY($1) AND c.deleted_at IS NULL", regle::colonnes()))
        .bind(&ids)
        .fetch_all(pool.get_ref())
        .await?;
    let (souvenirs, membres) = regle::assembler(pool.get_ref(), lignes, Some(admin.id), true).await?;
    ok(json!({ "signalements": l, "souvenirs": souvenirs, "membres": membres }))
}

pub async fn corrections(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', k.id, 'souvenir', k.codimoi_id, 'titre', c.contenu, 'explication', c.explication,
                    'texte', k.texte, 'source', k.source, 'le', k.created_at, 'membre', btrim(CONCAT_WS(' ', u.prenom, u.nom))) ORDER BY k.created_at), '[]')
           FROM culture.codimoi_correction k JOIN culture.codimoi c ON c.id = k.codimoi_id AND c.deleted_at IS NULL AND c.etat <> 'prive'
           JOIN iam.utilisateur u ON u.id = k.membre_id WHERE k.etat = 'ouverte'",
    )
    .fetch_one(pool.get_ref())
    .await?;
    ok(l)
}

#[derive(Deserialize)]
pub struct Decision {
    publier: bool,
    motif: Option<String>,
}

fn motif_exige(m: &Option<String>) -> Result<String, ApiErreur> {
    let m = m.as_deref().map(str::trim).unwrap_or("");
    if !(5..=300).contains(&m.chars().count()) {
        return Err(invalide("Donnez un motif, de 5 à 300 caractères : l’auteur le lira."));
    }
    Ok(m.to_string())
}

/// L'état après décision : ce que l'auteur avait choisi, ou refusé.
async fn decider(pool: &PgPool, admin: Uuid, id: Uuid, publier: bool, motif: Option<&str>) -> Result<Uuid, ApiErreur> {
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE culture.codimoi SET etat = CASE WHEN NOT $2 THEN 'refuse' WHEN acces = 'public' THEN 'publie' ELSE 'prive' END,
                motif_refus = $3, decide_par = $4, decide_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL AND (etat IN ('relecture', 'suspendu') OR ($2 IS FALSE AND etat = 'publie'))
          RETURNING cree_par",
    )
    .bind(id)
    .bind(publier)
    .bind(motif)
    .bind(admin)
    .fetch_optional(pool)
    .await?;
    let auteur = auteur.ok_or_else(|| ApiErreur::Conflit("Ce souvenir n’attend plus de décision.".into()))?;
    let (genre, texte) = match motif {
        Some(m) if !publier => ("codimoi.refuse", format!("Votre souvenir n’est pas publié. Motif : {m}")),
        _ => ("codimoi.publie", "Votre souvenir est relu : il est en ligne.".to_string()),
    };
    notification::creer_notification(pool, auteur, genre, &texte, Some(&format!("/codi-moi?s={id}"))).await;
    Ok(auteur)
}

pub async fn decision(req: HttpRequest, admin: AdminUtilisateur, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<Decision>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let id = id.into_inner();
    let motif = if corps.publier { None } else { Some(motif_exige(&corps.motif)?) };
    decider(pool.get_ref(), admin.id, id, corps.publier, motif.as_deref()).await?;
    let action = if corps.publier { "publication" } else { "refus" };
    journaliser(pool.get_ref(), &req, admin.id, action, "codimoi", id, json!({ "motif": motif })).await;
    ok(json!({}))
}

#[derive(Deserialize)]
pub struct Verdict {
    fonde: bool,
    motif: Option<String>,
}

pub async fn trancher(req: HttpRequest, admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>, corps: web::Json<Verdict>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let pool = pool.get_ref();
    let (cible, id) = chemin.into_inner();
    let motif = if corps.fonde { Some(motif_exige(&corps.motif)?) } else { None };
    let table = match cible.as_str() {
        "souvenir" | "photo" => None,
        "parole" => Some(("culture.codimoi_commentaire", "cree_par")),
        "repere" => Some(("culture.codimoi_repere", "membre_id")),
        "regard" => Some(("culture.codimoi_regard", "membre_id")),
        "royaume" => Some(("culture.codimoi_royaume_mot", "membre_id")),
        _ => return Err(introuvable()),
    };
    let n = sqlx::query(
        "UPDATE culture.codimoi_signalement SET etat = CASE WHEN $3 THEN 'fonde' ELSE 'infonde' END, decide_par = $4, decide_le = NOW()
          WHERE cible = $1 AND cible_id = $2 AND etat = 'ouvert'",
    )
    .bind(&cible)
    .bind(id)
    .bind(corps.fonde)
    .bind(admin.id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("Ce signalement est déjà tranché.".into()));
    }
    match table {
        Some((t, auteur)) => {
            let sql = if corps.fonde {
                format!("UPDATE {t} SET deleted_at = COALESCE(deleted_at, NOW()) WHERE id = $1 RETURNING {auteur}")
            } else {
                format!("UPDATE {t} SET masque = FALSE WHERE id = $1 RETURNING {auteur}")
            };
            let auteur: Option<Uuid> = sqlx::query_scalar(&sql).bind(id).fetch_optional(pool).await?;
            if let (Some(a), Some(m)) = (auteur, &motif) {
                notification::creer_notification(pool, a, "codimoi.refuse", &format!("Une de vos paroles a été retirée. Motif : {m}"), Some("/codi-moi")).await;
            }
        }
        None => {
            // Déjà retiré par son auteur, ou jamais masqué : rien d'autre à faire.
            let suspendu: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM culture.codimoi WHERE id = $1 AND deleted_at IS NULL AND (etat = 'suspendu' OR ($2 AND etat IN ('publie', 'relecture'))))")
                .bind(id)
                .bind(corps.fonde)
                .fetch_one(pool)
                .await?;
            if suspendu {
                decider(pool, admin.id, id, !corps.fonde, motif.as_deref()).await?;
            }
        }
    }
    journaliser(pool, &req, admin.id, if corps.fonde { "signalement_fonde" } else { "signalement_ecarte" }, &format!("codimoi_{cible}"), id, json!({ "motif": motif })).await;
    ok(json!({}))
}

#[derive(Deserialize)]
pub struct Reponse {
    acceptee: bool,
    reponse: String,
}

pub async fn repondre_correction(req: HttpRequest, admin: AdminUtilisateur, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<Reponse>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let id = id.into_inner();
    let reponse = motif_exige(&Some(corps.reponse.clone()))?;
    let l: Option<(Uuid, Uuid)> = sqlx::query_as(
        "UPDATE culture.codimoi_correction SET etat = CASE WHEN $2 THEN 'acceptee' ELSE 'refusee' END, reponse = $3, decide_par = $4, decide_le = NOW()
          WHERE id = $1 AND etat = 'ouverte' RETURNING membre_id, codimoi_id",
    )
    .bind(id)
    .bind(corps.acceptee)
    .bind(&reponse)
    .bind(admin.id)
    .fetch_optional(pool.get_ref())
    .await?;
    let (membre, souvenir) = l.ok_or_else(|| ApiErreur::Conflit("Cette correction est déjà traitée.".into()))?;
    let debut = if corps.acceptee { "Votre correction est retenue" } else { "Votre correction n’est pas retenue" };
    notification::creer_notification(pool.get_ref(), membre, "codimoi.correction", &format!("{debut} : {reponse}"), Some(&format!("/codi-moi?s={souvenir}"))).await;
    journaliser(pool.get_ref(), &req, admin.id, "correction", "codimoi_correction", id, json!({ "acceptee": corps.acceptee })).await;
    ok(json!({}))
}

#[derive(Deserialize)]
pub struct Classement {
    titre: String,
    texte: Option<String>,
    rubrique: String,
    sujet: Option<String>,
    lieu: Option<String>,
    epoque: Option<String>,
    sobre: bool,
    /// La source est contrôlée par l'équipe.
    verifiee: bool,
    source_libelle: Option<String>,
    source_url: Option<String>,
}

struct Classe {
    sujet: Option<String>,
    lieu: Option<String>,
    epoque: Option<String>,
    source: Option<String>,
    url: Option<String>,
    texte: Option<String>,
}

fn vide(v: &Option<String>, max: usize) -> Result<Option<String>, ApiErreur> {
    let t = v.as_deref().map(str::trim).filter(|t| !t.is_empty());
    match t {
        Some(t) if t.chars().count() > max => Err(ApiErreur::Validation(format!("{max} caractères au plus."))),
        t => Ok(t.map(str::to_string)),
    }
}

impl Classement {
    fn controler(&self) -> Result<Classe, ApiErreur> {
        let rub = regle::rubrique(&self.rubrique).ok_or_else(|| invalide("Rubrique inconnue"))?;
        if !(3..=600).contains(&self.titre.trim().chars().count()) {
            return Err(invalide("Le titre fait entre 3 et 600 caractères."));
        }
        let c = Classe {
            sujet: vide(&self.sujet, 160)?,
            lieu: vide(&self.lieu, 80)?,
            epoque: vide(&self.epoque, 40)?,
            source: vide(&self.source_libelle, 200)?,
            url: vide(&self.source_url, 500)?,
            texte: vide(&self.texte, 4000)?,
        };
        if c.sujet.as_ref().is_some_and(|s| !rub.sujets.contains(s)) {
            return Err(invalide("Ce sujet n’est pas dans la rubrique."));
        }
        if c.epoque.as_deref().is_some_and(|e| !regle::EPOQUES.contains(&e)) {
            return Err(invalide("Époque inconnue"));
        }
        if c.url.as_deref().is_some_and(|u| !lien_https_valide(u)) {
            return Err(invalide("Le lien de la source commence par https://."));
        }
        if self.verifiee && c.source.is_none() {
            return Err(invalide("Une fiche vérifiée porte sa source."));
        }
        Ok(c)
    }
}

pub async fn classer(req: HttpRequest, admin: AdminUtilisateur, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<Classement>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let id = id.into_inner();
    let c = corps.controler()?;
    let pays = c.lieu.as_deref().map(regle::pays_du_lieu).unwrap_or_default();
    // Les mots d'un membre restent les siens : l'équipe n'y change que le classement.
    let n = sqlx::query(
        "UPDATE culture.codimoi SET contenu = CASE WHEN cle_idempotence IS NULL THEN $2 ELSE contenu END,
                explication = CASE WHEN cle_idempotence IS NULL THEN $3 ELSE explication END,
                rubrique = $4, sujet = $5, lieu = $6, pays_iso = CASE WHEN cardinality($7::text[]) > 0 THEN $7::text[]::char(2)[] ELSE pays_iso END,
                epoque = $8, sobre = $9 OR $4 = ANY($13), verifie_le = CASE WHEN $10 THEN COALESCE(verifie_le, NOW()) END,
                source_libelle = $11, source_url = $12, updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL AND etat IN ('publie', 'relecture', 'suspendu', 'brouillon')",
    )
    .bind(id)
    .bind(corps.titre.trim())
    .bind(&c.texte)
    .bind(&corps.rubrique)
    .bind(&c.sujet)
    .bind(&c.lieu)
    .bind(&pays)
    .bind(&c.epoque)
    .bind(corps.sobre)
    .bind(corps.verifiee)
    .bind(&c.source)
    .bind(&c.url)
    .bind(regle::RUBRIQUES_SOBRES.to_vec())
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(introuvable());
    }
    journaliser(pool.get_ref(), &req, admin.id, "classement", "codimoi", id, json!({ "rubrique": corps.rubrique, "sujet": c.sujet, "verifiee": corps.verifiee })).await;
    ok(json!({}))
}

#[derive(Deserialize)]
pub struct FicheEquipe {
    #[serde(flatten)]
    classement: Classement,
    format: String,
    /// Photos : une légende et un crédit chacune, dans l'ordre.
    #[serde(default)]
    photos: Vec<LegendePhoto>,
    choix: Option<Vec<String>>,
    bon: Option<usize>,
    explication: Option<String>,
    le: Option<chrono::NaiveDate>,
    heure: Option<String>,
    lien: Option<String>,
}
#[derive(Deserialize)]
pub struct LegendePhoto {
    legende: Option<String>,
    credit: String,
}

/// Les données propres au format, contrôlées.
fn donnees(f: &FicheEquipe, photos: usize) -> Result<Value, ApiErreur> {
    let attendu = |n: std::ops::RangeInclusive<usize>, quoi: &str| if n.contains(&photos) { Ok(()) } else { Err(invalide(quoi)) };
    match f.format.as_str() {
        "temps" => attendu(2..=2, "« Deux époques » demande deux photos : avant, puis après.").map(|_| json!({})),
        "photos" => attendu(1..=10, "Ajoutez une à dix photos.").map(|_| json!({})),
        "mystere" | "son" => attendu(1..=1, "Ce format demande une photo.").map(|_| json!({})),
        "parole" | "alliance" | "recueil" => attendu(0..=0, "Ce format n’a pas de photo.").map(|_| json!({})),
        "vote" => {
            attendu(0..=1, "Une photo au plus.")?;
            let choix: Vec<String> = f.choix.iter().flatten().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
            let explication = vide(&f.explication, 600)?.ok_or_else(|| invalide("Expliquez la bonne réponse."))?;
            match f.bon {
                Some(b) if (2..=6).contains(&choix.len()) && b < choix.len() => Ok(json!({ "choix": choix, "bon": b, "explication": explication })),
                _ => Err(invalide("Deux à six choix, dont le bon.")),
            }
        }
        "rendezvous" => {
            attendu(0..=1, "Une photo au plus.")?;
            let le = f.le.ok_or_else(|| invalide("Donnez la date du rendez-vous."))?;
            Ok(json!({ "le": le, "heure": vide(&f.heure, 20)? }))
        }
        "conte" => {
            attendu(1..=1, "Un conte demande une image.")?;
            // Un conte du site : jamais une adresse extérieure.
            let lien = vide(&f.lien, 200)?.filter(|l| l.starts_with("/activites/contes"));
            Ok(json!({ "lien": lien.ok_or_else(|| invalide("Le lien commence par /activites/contes."))? }))
        }
        _ => Err(invalide("Format inconnu")),
    }
}

pub async fn creer(req: HttpRequest, admin: AdminUtilisateur, pool: web::Data<PgPool>, payload: actix_multipart::Multipart) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "codimoi", "moderer");
    let envoi = lire_envoi(payload).await?;
    let f: FicheEquipe = serde_json::from_str(envoi.champs.get("fiche").map(String::as_str).unwrap_or(""))
        .map_err(|e| ApiErreur::Validation(format!("Fiche illisible : {e}")))?;
    let c = f.classement.controler()?;
    let donnees = donnees(&f, envoi.photos.len())?;
    if f.photos.len() != envoi.photos.len() || f.photos.iter().any(|p| p.credit.trim().is_empty() || p.credit.chars().count() > 200) {
        return Err(invalide("Chaque photo porte son crédit : auteur et licence."));
    }
    let pays = c.lieu.as_deref().map(regle::pays_du_lieu).unwrap_or_default();
    let mut ecrits = Fichiers(Vec::new());
    std::fs::create_dir_all(regle::dossier()).map_err(|e| ApiErreur::Upload(format!("Dossier des fichiers : {e}")))?;
    let mut tx = pool.begin().await?;
    let rubrique = f.classement.rubrique.as_str();
    let genre = match rubrique {
        "proverbes" => "proverbe_adage",
        "citations" => "citation",
        _ => "souvenir",
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO culture.codimoi (type, contenu, explication, etat, cree_par, format, rubrique, sujet, lieu, pays_iso, epoque, sobre, mystere,
                verifie_le, source_libelle, source_url, donnees, motif)
         VALUES ($1::culture.type_codimoi, $2, $3, 'publie', $4, $5, $6, $7, $8, $9::text[]::char(2)[], $10, $11 OR $6 = ANY($12), $5 = 'mystere',
                CASE WHEN $13 THEN NOW() END, $14, $15, $16, CASE WHEN $17 THEN NULL ELSE 'bogolan' END) RETURNING id",
    )
    .bind(genre)
    .bind(f.classement.titre.trim())
    .bind(&c.texte)
    .bind(admin.id)
    .bind(&f.format)
    .bind(rubrique)
    .bind(&c.sujet)
    .bind(&c.lieu)
    .bind(&pays)
    .bind(&c.epoque)
    .bind(f.classement.sobre)
    .bind(regle::RUBRIQUES_SOBRES.to_vec())
    .bind(f.classement.verifiee)
    .bind(&c.source)
    .bind(&c.url)
    .bind(&donnees)
    .bind(!envoi.photos.is_empty())
    .fetch_one(&mut *tx)
    .await?;
    for (rang, (octets, l)) in envoi.photos.into_iter().zip(&f.photos).enumerate() {
        let p = web::block(move || publication::photo_propre(&octets))
            .await
            .map_err(|e| ApiErreur::BaseDeDonnees(format!("Photo interrompue : {e}")))?
            .map_err(ApiErreur::Validation)?;
        let nom = format!("{}.jpg", Uuid::new_v4());
        ecrits.0.push(nom.clone());
        std::fs::write(regle::dossier().join(&nom), &p.octets).map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la photo : {e}")))?;
        sqlx::query("INSERT INTO culture.codimoi_media (codimoi_id, rang, fichier, largeur, hauteur, legende, credit) VALUES ($1, $2, $3, $4, $5, $6, $7)")
            .bind(id)
            .bind(rang as i16)
            .bind(&nom)
            .bind(p.largeur as i32)
            .bind(p.hauteur as i32)
            .bind(vide(&l.legende, 60)?)
            .bind(l.credit.trim())
            .execute(&mut *tx)
            .await?;
        if rang == 0 {
            sqlx::query("UPDATE culture.codimoi SET image_couverture_url = $2 WHERE id = $1").bind(id).bind(regle::adresse(id, &nom, true, None)).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    ecrits.0.clear();
    journaliser(pool.get_ref(), &req, admin.id, "creation", "codimoi", id, json!({ "format": f.format, "rubrique": f.classement.rubrique })).await;
    ok(json!({ "id": id }))
}
