//! Back-office des événements (feature 019) : Journées d'un pays et Fresques
//! d'Afrique. Permission `jeu.gerer` ; toute mutation est auditée (principe VII).

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::jeu_evenement::*;
use crate::services::{audit, jeu_journee as journees};
use crate::{verifier_permission, ApiResponse};

async fn auditer(pool: &PgPool, req: &HttpRequest, admin_id: Uuid, action: &str, table: &str,
                 record_id: Option<Uuid>, apres: Option<serde_json::Value>) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin_id), action, "jeu", table, record_id, None, apres, ip.as_deref(), ua.as_deref()).await;
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Traduit la violation de l'unicité « une journée publiée par date ».
fn conflit_date(e: sqlx::Error) -> ApiErreur {
    match &e {
        sqlx::Error::Database(d) if d.constraint() == Some("uq_journee_publiee") =>
            ApiErreur::Conflit("Une journée est déjà publiée à cette date".into()),
        _ => e.into(),
    }
}

// ─── Journées d'un pays ──────────────────────────────────────────────────────

const FROM_JOURNEE: &str = "FROM jeu.journee_pays j JOIN shared.pays p ON p.id = j.pays_id";

async fn journee(pool: &PgPool, id: Uuid) -> Result<JourneeRow, ApiErreur> {
    journees::charger(pool, id).await?.ok_or_else(|| ApiErreur::NonTrouve("Journée introuvable".into()))
}

fn valider_journee(b: &JourneeRequest) -> Result<(String, String, i16), ApiErreur> {
    let (titre, accroche) = (b.titre.trim().to_string(), b.accroche.trim().to_string());
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    if accroche.is_empty() || accroche.chars().count() > 300 {
        return Err(ApiErreur::Validation("L'accroche est obligatoire (300 caractères au plus)".into()));
    }
    let m = b.multiplicateur.unwrap_or(2);
    if !(2..=3).contains(&m) {
        return Err(ApiErreur::Validation("Le multiplicateur vaut 2 ou 3".into()));
    }
    if b.jour < journees::aujourdhui() {
        return Err(ApiErreur::Validation("La date ne peut pas être passée".into()));
    }
    Ok((titre, accroche, m))
}

/// GET /api/admin/jeu/journees
pub async fn lister_journees(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, JourneeRow>(&format!(
        "SELECT {COLONNES_JOURNEE} {FROM_JOURNEE} ORDER BY j.jour DESC LIMIT 200"
    ))
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

/// GET /api/admin/jeu/journees/{id}
pub async fn obtenir_journee(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    Ok(ok(journee(pool.get_ref(), chemin.into_inner()).await?))
}

/// POST /api/admin/jeu/journees
pub async fn creer_journee(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<JourneeRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (titre, accroche, m) = valider_journee(&corps)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.journee_pays (pays_id, jour, titre, accroche, multiplicateur, concours_id, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(corps.pays_id)
    .bind(corps.jour)
    .bind(&titre)
    .bind(&accroche)
    .bind(m)
    .bind(corps.concours_id)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "JOURNEE_CREEE", "journee_pays", Some(id),
            Some(serde_json::json!({ "titre": titre, "jour": corps.jour }))).await;
    Ok(ok(journee(pool.get_ref(), id).await?))
}

/// PUT /api/admin/jeu/journees/{id} — tant que le jour n'est pas passé.
pub async fn modifier_journee(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<JourneeRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let j = journee(pool.get_ref(), id).await?;
    if j.etat == "annulee" || journees::phase(&j) != "a_venir" {
        return Err(ApiErreur::Conflit("Une journée commencée, passée ou annulée ne se modifie plus".into()));
    }
    let (titre, accroche, m) = valider_journee(&corps)?;
    sqlx::query(
        "UPDATE jeu.journee_pays SET pays_id = $2, jour = $3, titre = $4, accroche = $5, multiplicateur = $6,
                concours_id = $7, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(corps.pays_id)
    .bind(corps.jour)
    .bind(&titre)
    .bind(&accroche)
    .bind(m)
    .bind(corps.concours_id)
    .execute(pool.get_ref())
    .await
    .map_err(conflit_date)?;
    auditer(pool.get_ref(), &req, admin.id, "JOURNEE_MODIFIEE", "journee_pays", Some(id), None).await;
    Ok(ok(journee(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/journees/{id}/publier
pub async fn publier_journee(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let j = journee(pool.get_ref(), id).await?;
    if j.etat != "brouillon" || journees::phase(&j) == "passee" {
        return Err(ApiErreur::Conflit("Seule une journée en brouillon, pas encore passée, se publie".into()));
    }
    sqlx::query("UPDATE jeu.journee_pays SET etat = 'publiee', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await
        .map_err(conflit_date)?;
    auditer(pool.get_ref(), &req, admin.id, "JOURNEE_PUBLIEE", "journee_pays", Some(id), None).await;
    Ok(ok(journee(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/journees/{id}/annuler — même le jour J : le doublement cesse.
pub async fn annuler_journee(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let j = journee(pool.get_ref(), id).await?;
    if j.etat == "annulee" || journees::phase(&j) == "passee" {
        return Err(ApiErreur::Conflit("Cette journée est passée ou déjà annulée".into()));
    }
    sqlx::query("UPDATE jeu.journee_pays SET etat = 'annulee', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "JOURNEE_ANNULEE", "journee_pays", Some(id), None).await;
    Ok(ok(journee(pool.get_ref(), id).await?))
}

// ─── Fresques d'Afrique ──────────────────────────────────────────────────────

use crate::services::jeu_fresque as fresques;
use chrono::Utc;

const SELECT_FRESQUE_ADMIN: &str = "SELECT f.id, f.titre, f.debut_at, f.duree_heures, f.delai_pose_s, f.largeur, f.hauteur,
        f.etat, f.close_at,
        (SELECT COUNT(*) FROM jeu.pose_fresque p WHERE p.fresque_id = f.id AND NOT p.effacement) AS poses,
        (SELECT COUNT(DISTINCT p.auteur_id) FROM jeu.pose_fresque p WHERE p.fresque_id = f.id AND NOT p.effacement) AS participants
   FROM jeu.fresque f WHERE f.deleted_at IS NULL";

async fn fresque_admin(pool: &PgPool, id: Uuid) -> Result<FresqueAdmin, ApiErreur> {
    sqlx::query_as::<_, FresqueAdmin>(&format!("{SELECT_FRESQUE_ADMIN} AND f.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Fresque introuvable".into()))
}

fn valider_fresque(b: &FresqueRequest) -> Result<(String, i16, i16, Vec<u8>), ApiErreur> {
    let titre = b.titre.trim().to_string();
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    let duree = b.duree_heures.unwrap_or(72);
    if !(1..=168).contains(&duree) {
        return Err(ApiErreur::Validation("La durée va de 1 à 168 heures".into()));
    }
    let delai = b.delai_pose_s.unwrap_or(60);
    if !(10..=600).contains(&delai) {
        return Err(ApiErreur::Validation("Le délai entre deux pixels va de 10 à 600 secondes".into()));
    }
    if !(50..=300).contains(&b.largeur) || !(50..=300).contains(&b.hauteur) {
        return Err(ApiErreur::Validation("Les dimensions vont de 50 à 300 cases".into()));
    }
    if b.debut_at <= Utc::now() {
        return Err(ApiErreur::Validation("Le début doit être dans le futur".into()));
    }
    let masque = fresques::decoder_masque(&b.masque, b.largeur, b.hauteur)?;
    Ok((titre, duree, delai, masque))
}

/// GET /api/admin/jeu/fresques
pub async fn lister_fresques(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, FresqueAdmin>(&format!("{SELECT_FRESQUE_ADMIN} ORDER BY f.debut_at DESC LIMIT 100"))
        .fetch_all(pool.get_ref())
        .await?;
    Ok(ok(liste))
}

/// GET /api/admin/jeu/fresques/{id}
pub async fn obtenir_fresque(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    Ok(ok(fresque_admin(pool.get_ref(), chemin.into_inner()).await?))
}

/// POST /api/admin/jeu/fresques
pub async fn creer_fresque(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<FresqueRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (titre, duree, delai, masque) = valider_fresque(&corps)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.fresque (titre, debut_at, duree_heures, delai_pose_s, largeur, hauteur, masque, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(&titre)
    .bind(corps.debut_at)
    .bind(duree)
    .bind(delai)
    .bind(corps.largeur)
    .bind(corps.hauteur)
    .bind(&masque)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "FRESQUE_CREEE", "fresque", Some(id),
            Some(serde_json::json!({ "titre": titre, "debut_at": corps.debut_at }))).await;
    Ok(ok(fresque_admin(pool.get_ref(), id).await?))
}

async fn fresque_avant_ouverture(pool: &PgPool, id: Uuid) -> Result<FresqueAdmin, ApiErreur> {
    let f = fresque_admin(pool, id).await?;
    if f.debut_at <= Utc::now() || f.etat == "annulee" {
        return Err(ApiErreur::Conflit("Cette fresque est ouverte, passée ou annulée".into()));
    }
    Ok(f)
}

/// PUT /api/admin/jeu/fresques/{id} — avant l'ouverture seulement.
pub async fn modifier_fresque(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<FresqueRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    fresque_avant_ouverture(pool.get_ref(), id).await?;
    let (titre, duree, delai, masque) = valider_fresque(&corps)?;
    sqlx::query(
        "UPDATE jeu.fresque SET titre = $2, debut_at = $3, duree_heures = $4, delai_pose_s = $5, largeur = $6,
                hauteur = $7, masque = $8, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(&titre)
    .bind(corps.debut_at)
    .bind(duree)
    .bind(delai)
    .bind(corps.largeur)
    .bind(corps.hauteur)
    .bind(&masque)
    .execute(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "FRESQUE_MODIFIEE", "fresque", Some(id), None).await;
    Ok(ok(fresque_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/fresques/{id}/publier
pub async fn publier_fresque(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let f = fresque_avant_ouverture(pool.get_ref(), id).await?;
    if f.etat != "brouillon" {
        return Err(ApiErreur::Conflit("Cette fresque est déjà publiée".into()));
    }
    sqlx::query("UPDATE jeu.fresque SET etat = 'publiee', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "FRESQUE_PUBLIEE", "fresque", Some(id), None).await;
    Ok(ok(fresque_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/fresques/{id}/annuler — avant l'ouverture.
pub async fn annuler_fresque(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    fresque_avant_ouverture(pool.get_ref(), id).await?;
    sqlx::query("UPDATE jeu.fresque SET etat = 'annulee', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "FRESQUE_ANNULEE", "fresque", Some(id), None).await;
    Ok(ok(fresque_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/fresques/{id}/effacer — `{ x, y, largeur, hauteur }`.
pub async fn effacer_zone(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<EffacementRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    if corps.largeur <= 0 || corps.hauteur <= 0 || corps.largeur > 300 || corps.hauteur > 300 {
        return Err(ApiErreur::Validation("Zone invalide".into()));
    }
    let n = fresques::effacer(pool.get_ref(), admin.id, id, &corps).await?;
    auditer(pool.get_ref(), &req, admin.id, "FRESQUE_ZONE_EFFACEE", "fresque", Some(id),
            Some(serde_json::json!({ "x": corps.x, "y": corps.y, "largeur": corps.largeur, "hauteur": corps.hauteur, "cases": n }))).await;
    Ok(ok(serde_json::json!({ "cases_effacees": n })))
}
