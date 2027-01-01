//! Relecture d'Afroconnect par l'équipe : fiches « Sous le baobab » et
//! souvenirs des membres. Une fiche ne paraît qu'ici, relue par une personne
//! dont le nom et la date sont gardés.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::retrouve_amis::baobab::{theme_connu, GENRES};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::afroconnect::{decor_connu, plat, propre};
use crate::services::audit;
use crate::verifier_permission;
use crate::ApiResponse;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Serialize, sqlx::FromRow)]
struct FicheAdmin {
    id: Uuid,
    genre: String,
    slug: String,
    nom: String,
    sous_titre: Option<String>,
    pays_code: Option<String>,
    theme: String,
    theme_2: Option<String>,
    allie: bool,
    resume: String,
    decor: Option<String>,
    contenu: serde_json::Value,
    source: Option<String>,
    verifie: bool,
    verifie_le: Option<DateTime<Utc>>,
    relecteur: Option<String>,
    propose_par: Option<String>,
    refuse_le: Option<DateTime<Utc>>,
    motif_refus: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct Filtres {
    genre: Option<String>,
    /// a_relire, en_ligne, refusee.
    etat: Option<String>,
    recherche: Option<String>,
    page: Option<i64>,
    par_page: Option<i64>,
}

/// GET /api/admin/afroconnect/fiches
pub async fn lister_fiches(admin: AdminUtilisateur, pool: web::Data<PgPool>, f: web::Query<Filtres>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "voir");
    let page = f.page.unwrap_or(1).max(1);
    let par_page = f.par_page.unwrap_or(25).clamp(1, 100);
    let ou = "($1::text IS NULL OR f.genre = $1)
        AND CASE $2::text WHEN 'a_relire' THEN NOT f.verifie AND f.refuse_le IS NULL WHEN 'en_ligne' THEN f.verifie WHEN 'refusee' THEN f.refuse_le IS NOT NULL ELSE TRUE END
        AND ($3::text IS NULL OR unaccent(lower(f.nom || ' ' || COALESCE(f.sous_titre, ''))) LIKE '%' || $3 || '%')";
    let q = f.recherche.as_deref().map(plat).filter(|q| !q.is_empty());
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM retrouve_amis.baobab_fiche f WHERE {ou}")).bind(&f.genre).bind(&f.etat).bind(&q).fetch_one(pool.get_ref()).await?;
    let fiches: Vec<FicheAdmin> = sqlx::query_as(&format!(
        "SELECT f.id, f.genre, f.slug, f.nom, f.sous_titre, lower(f.pays_code) AS pays_code, f.theme, f.theme_2, f.allie, f.resume, f.decor, f.contenu, f.source,
                f.verifie, f.verifie_le, concat_ws(' ', v.prenom, v.nom) AS relecteur, CASE WHEN m.id IS NOT NULL THEN concat_ws(' ', m.prenom, m.nom) END AS propose_par,
                f.refuse_le, f.motif_refus, f.created_at
           FROM retrouve_amis.baobab_fiche f LEFT JOIN iam.utilisateur v ON v.id = f.verifie_par LEFT JOIN iam.utilisateur m ON m.id = f.propose_par
          WHERE {ou} ORDER BY (f.propose_par IS NOT NULL AND NOT f.verifie) DESC, f.genre, f.nom LIMIT {par_page} OFFSET {}",
        (page - 1) * par_page
    ))
    .bind(&f.genre)
    .bind(&f.etat)
    .bind(&q)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "fiches": fiches, "pagination": { "page": page, "par_page": par_page, "total": total, "pages": (total + par_page - 1) / par_page } })))
}

#[derive(Deserialize)]
pub struct SaisieFiche {
    nom: String,
    sous_titre: Option<String>,
    pays_code: Option<String>,
    theme: String,
    theme_2: Option<String>,
    #[serde(default)]
    allie: bool,
    resume: String,
    decor: Option<String>,
    contenu: serde_json::Value,
    source: Option<String>,
}

/// PUT /api/admin/afroconnect/fiches/{id} : corriger retire la vérification,
/// car elle portait sur l'ancien texte.
pub async fn modifier_fiche(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>, body: web::Json<SaisieFiche>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "modifier");
    let id = path.into_inner();
    let b = body.into_inner();
    let genre: String = sqlx::query_scalar("SELECT genre FROM retrouve_amis.baobab_fiche WHERE id = $1").bind(id).fetch_optional(pool.get_ref()).await?.ok_or_else(|| ApiErreur::NonTrouve("Fiche introuvable.".into()))?;
    let nom = propre(Some(b.nom), 120).ok_or_else(|| ApiErreur::Validation("Donnez un nom.".into()))?;
    if !GENRES.contains(&genre.as_str()) || !theme_connu(&genre, &b.theme) || b.theme_2.as_deref().is_some_and(|t| !t.is_empty() && !theme_connu(&genre, t)) {
        return Err(ApiErreur::Validation("Thème inconnu.".into()));
    }
    if !b.contenu.is_object() {
        return Err(ApiErreur::Validation("Contenu illisible.".into()));
    }
    sqlx::query(
        "UPDATE retrouve_amis.baobab_fiche SET nom = $2, sous_titre = $3, pays_code = NULLIF(upper(left(COALESCE($4, ''), 2)), ''), theme = $5, theme_2 = NULLIF($6, ''),
                allie = $7, resume = left($8, 600), decor = $9, contenu = $10, source = $11, verifie = FALSE, verifie_par = NULL, verifie_le = NULL, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(nom)
    .bind(propre(b.sous_titre, 160))
    .bind(b.pays_code)
    .bind(&b.theme)
    .bind(b.theme_2)
    .bind(b.allie)
    .bind(b.resume.trim())
    .bind(b.decor.filter(|d| decor_connu(d)))
    .bind(&b.contenu)
    .bind(propre(b.source, 400))
    .execute(pool.get_ref())
    .await?;
    noter(&pool, &admin, &req, "baobab_fiche", id, "corriger").await;
    Ok(ok(serde_json::json!({ "id": id })))
}

async fn noter(pool: &PgPool, admin: &AdminUtilisateur, req: &HttpRequest, table: &str, id: Uuid, action: &str) {
    audit::log_action(
        pool, Some(admin.id), "UPDATE", "retrouve_amis", table, Some(id), None, Some(serde_json::json!({ "action": action })),
        audit::extraire_ip(req).as_deref(), audit::extraire_user_agent(req).as_deref(),
    )
    .await;
}

#[derive(Deserialize)]
pub struct DecisionFiche {
    /// verifier, retirer, refuser.
    action: String,
    motif: Option<String>,
}

/// POST /api/admin/afroconnect/fiches/{id}/decider
pub async fn decider_fiche(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>, body: web::Json<DecisionFiche>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "modifier");
    let id = path.into_inner();
    let motif = propre(body.motif.clone(), 400);
    let (genre, nom, source, membre): (String, String, Option<String>, Option<Uuid>) =
        sqlx::query_as("SELECT genre, nom, source, propose_par FROM retrouve_amis.baobab_fiche WHERE id = $1").bind(id).fetch_optional(pool.get_ref()).await?.ok_or_else(|| ApiErreur::NonTrouve("Fiche introuvable.".into()))?;
    let message = match body.action.as_str() {
        "verifier" => {
            if genre != "lieu" && source.as_deref().is_none_or(|s| s.trim().is_empty()) {
                return Err(ApiErreur::Validation("Ajoutez une source avant de mettre en ligne.".into()));
            }
            if membre == Some(admin.id) {
                return Err(ApiErreur::AccesInterdit("Une autre personne de l’équipe doit relire votre proposition.".into()));
            }
            sqlx::query("UPDATE retrouve_amis.baobab_fiche SET verifie = TRUE, verifie_par = $2, verifie_le = NOW(), refuse_le = NULL, motif_refus = NULL WHERE id = $1").bind(id).bind(admin.id).execute(pool.get_ref()).await?;
            // Le premier souvenir d'un lieu proposé paraît avec lui.
            if genre == "lieu" {
                sqlx::query("UPDATE retrouve_amis.baobab_souvenir SET etat = 'publie' WHERE fiche_id = $1 AND membre_id = $2 AND etat = 'en_attente'").bind(id).bind(membre).execute(pool.get_ref()).await?;
            }
            Some(format!("« {nom} » est en ligne sous le baobab. Merci !"))
        }
        "retirer" => {
            sqlx::query("UPDATE retrouve_amis.baobab_fiche SET verifie = FALSE, verifie_par = NULL, verifie_le = NULL WHERE id = $1").bind(id).execute(pool.get_ref()).await?;
            None
        }
        "refuser" => {
            let Some(m) = &motif else { return Err(ApiErreur::Validation("Donnez un motif.".into())) };
            sqlx::query("UPDATE retrouve_amis.baobab_fiche SET verifie = FALSE, verifie_par = NULL, verifie_le = NULL, refuse_le = NOW(), motif_refus = $2 WHERE id = $1").bind(id).bind(m).execute(pool.get_ref()).await?;
            Some(format!("« {nom} » n’a pas été retenue : {m}"))
        }
        _ => return Err(ApiErreur::Validation("Action inconnue.".into())),
    };
    if let (Some(m), Some(t)) = (membre, message) {
        notification::creer_notification(&pool, m, "afroconnect.baobab", &t, Some("/retrouve-amis/baobab")).await;
    }
    noter(&pool, &admin, &req, "baobab_fiche", id, &body.action).await;
    Ok(ok(serde_json::json!({ "id": id })))
}

#[derive(Serialize, sqlx::FromRow)]
struct SouvenirAdmin {
    id: Uuid,
    fiche: String,
    decennie: i32,
    texte: String,
    etat: String,
    auteur: String,
    created_at: DateTime<Utc>,
}

/// GET /api/admin/afroconnect/souvenirs : ceux qui attendent, puis les derniers.
pub async fn lister_souvenirs(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "voir");
    let l: Vec<SouvenirAdmin> = sqlx::query_as(
        "SELECT s.id, f.nom AS fiche, s.decennie, s.texte, s.etat, concat_ws(' ', u.prenom, u.nom) AS auteur, s.created_at
           FROM retrouve_amis.baobab_souvenir s JOIN retrouve_amis.baobab_fiche f ON f.id = s.fiche_id JOIN iam.utilisateur u ON u.id = s.membre_id
          ORDER BY (s.etat = 'en_attente') DESC, s.created_at DESC LIMIT 200",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(l))
}

#[derive(Deserialize)]
pub struct DecisionSouvenir {
    publier: bool,
}

/// POST /api/admin/afroconnect/souvenirs/{id}/decider
pub async fn decider_souvenir(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>, body: web::Json<DecisionSouvenir>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "modifier");
    let id = path.into_inner();
    let etat = if body.publier { "publie" } else { "refuse" };
    sqlx::query("UPDATE retrouve_amis.baobab_souvenir SET etat = $2 WHERE id = $1").bind(id).bind(etat).execute(pool.get_ref()).await?;
    noter(&pool, &admin, &req, "baobab_souvenir", id, etat).await;
    Ok(ok(serde_json::json!({ "etat": etat })))
}

#[derive(Serialize, sqlx::FromRow)]
struct PhotoAdmin {
    id: Uuid,
    fiche: String,
    slug: String,
    url: String,
    vignette_url: String,
    credit: String,
    etat: String,
    auteur: String,
    created_at: DateTime<Utc>,
}

/// GET /api/admin/afroconnect/photos : celles qui attendent, puis les dernières.
pub async fn lister_photos(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "voir");
    let l: Vec<PhotoAdmin> = sqlx::query_as(
        "SELECT p.id, f.nom AS fiche, f.slug, p.url, p.vignette_url, p.credit, p.etat, concat_ws(' ', u.prenom, u.nom) AS auteur, p.created_at
           FROM retrouve_amis.baobab_photo p JOIN retrouve_amis.baobab_fiche f ON f.id = p.fiche_id JOIN iam.utilisateur u ON u.id = p.membre_id
          ORDER BY (p.etat = 'en_attente') DESC, p.created_at DESC LIMIT 200",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(l))
}

#[derive(Deserialize)]
pub struct DecisionPhoto {
    /// publier, retirer, refuser (efface la ligne et les fichiers).
    action: String,
}

/// POST /api/admin/afroconnect/photos/{id}/decider
pub async fn decider_photo(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, upload_dir: web::Data<String>, path: web::Path<Uuid>, body: web::Json<DecisionPhoto>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "retrouve_amis", "modifier");
    let id = path.into_inner();
    let mut tx = pool.begin().await?;
    let (fiche, slug, nom, membre, url, vignette, etat): (Uuid, String, String, Uuid, String, String, String) = sqlx::query_as(
        "SELECT f.id, f.slug, f.nom, p.membre_id, p.url, p.vignette_url, p.etat FROM retrouve_amis.baobab_photo p
           JOIN retrouve_amis.baobab_fiche f ON f.id = p.fiche_id WHERE p.id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Photo introuvable.".into()))?;
    let message = match body.action.as_str() {
        "publier" => {
            // Une fiche ne montre qu'une photo : la précédente se retire, son fichier reste.
            sqlx::query("UPDATE retrouve_amis.baobab_photo SET etat = 'retire' WHERE fiche_id = $1 AND etat = 'publie' AND id <> $2").bind(fiche).bind(id).execute(&mut *tx).await?;
            sqlx::query("UPDATE retrouve_amis.baobab_photo SET etat = 'publie', decide_par = $2, decide_le = NOW() WHERE id = $1").bind(id).bind(admin.id).execute(&mut *tx).await?;
            Some(format!("Votre photo est sur la fiche « {nom} ». Merci !"))
        }
        "retirer" => {
            sqlx::query("UPDATE retrouve_amis.baobab_photo SET etat = 'retire', decide_par = $2, decide_le = NOW() WHERE id = $1").bind(id).bind(admin.id).execute(&mut *tx).await?;
            None
        }
        "refuser" => {
            if etat == "publie" {
                return Err(ApiErreur::Validation("Retirez d’abord la photo de la fiche.".into()));
            }
            sqlx::query("DELETE FROM retrouve_amis.baobab_photo WHERE id = $1").bind(id).execute(&mut *tx).await?;
            (etat == "en_attente").then(|| format!("Votre photo pour « {nom} » n’a pas été retenue."))
        }
        _ => return Err(ApiErreur::Validation("Action inconnue.".into())),
    };
    tx.commit().await?;
    if body.action == "refuser" {
        for u in [&url, &vignette] {
            if let Some(f) = u.strip_prefix("/uploads/") {
                let _ = tokio::fs::remove_file(std::path::Path::new(upload_dir.as_str()).join(f)).await;
            }
        }
    }
    if let Some(t) = message {
        notification::creer_notification(&pool, membre, "afroconnect.baobab", &t, Some(&format!("/retrouve-amis/baobab/{slug}"))).await;
    }
    noter(&pool, &admin, &req, "baobab_photo", id, &body.action).await;
    Ok(ok(serde_json::json!({ "id": id })))
}
