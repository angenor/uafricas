//! Ligues entre amis et notifications du jeu (feature 024).
//! - `GET    /api/jeu/ligue/amis` (membre)
//! - `GET    /api/jeu/ligues-privees` · `POST /api/jeu/ligues-privees` (membre)
//! - `POST   /api/jeu/ligues-privees/rejoindre` (membre)
//! - `GET    /api/jeu/ligues-privees/{id}` · `PATCH` · `DELETE` (membre ; créateur pour modifier)
//! - `POST   /api/jeu/ligues-privees/{id}/quitter` (membre)
//! - `GET`/`PUT /api/jeu/notifications/preferences` (membre)
//! - `POST   /api/jeu/notifications/desabonnement` (public, par jeton)

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::garde_joueur;
use crate::services::jeu_ligue_amis as amis;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

pub async fn classement_amis(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(amis::classement_amis(pool.get_ref(), uid).await?))
}

pub async fn mes_ligues(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(amis::mes_ligues(pool.get_ref(), uid).await?))
}

#[derive(Debug, Deserialize)]
pub struct NomRequest {
    pub nom: String,
}

#[derive(Debug, Deserialize)]
pub struct CodeRequest {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct ModifierRequest {
    pub nom: Option<String>,
    #[serde(default)]
    pub nouveau_code: bool,
}

pub async fn creer(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<NomRequest>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let id = amis::creer(pool.get_ref(), uid, &body.nom).await?;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(amis::detail(pool.get_ref(), uid, id).await?),
        error: None,
    }))
}

pub async fn rejoindre(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<CodeRequest>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let id = amis::rejoindre(pool.get_ref(), uid, &body.code).await?;
    Ok(ok(amis::detail(pool.get_ref(), uid, id).await?))
}

pub async fn detail(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(amis::detail(pool.get_ref(), uid, path.into_inner()).await?))
}

pub async fn modifier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<ModifierRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let id = path.into_inner();
    amis::modifier(pool.get_ref(), uid, id, body.nom.as_deref(), body.nouveau_code).await?;
    Ok(ok(amis::detail(pool.get_ref(), uid, id).await?))
}

pub async fn supprimer(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    amis::supprimer(pool.get_ref(), uid, path.into_inner()).await?;
    Ok(ok(serde_json::json!({ "supprimee": true })))
}

pub async fn quitter(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    amis::quitter(pool.get_ref(), uid, path.into_inner()).await?;
    Ok(ok(serde_json::json!({ "quittee": true })))
}

// ─── Préférences de notification ─────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PreferenceRequest {
    pub emails_jeu: bool,
}

#[derive(Debug, Deserialize)]
pub struct DesabonnementRequest {
    pub jeton: Uuid,
}

pub async fn preferences(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let emails_jeu: bool = sqlx::query_scalar(
        "INSERT INTO jeu.preference_notification (utilisateur_id) VALUES ($1)
         ON CONFLICT (utilisateur_id) DO UPDATE SET utilisateur_id = EXCLUDED.utilisateur_id
         RETURNING emails_jeu",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "emails_jeu": emails_jeu })))
}

pub async fn modifier_preferences(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<PreferenceRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    sqlx::query(
        "INSERT INTO jeu.preference_notification (utilisateur_id, emails_jeu) VALUES ($1, $2)
         ON CONFLICT (utilisateur_id) DO UPDATE SET emails_jeu = EXCLUDED.emails_jeu, updated_at = NOW()",
    )
    .bind(uid)
    .bind(body.emails_jeu)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "emails_jeu": body.emails_jeu })))
}

/// Lien de désabonnement des e-mails : sans connexion, par le jeton propre
/// au membre. Toujours la même réponse, que le jeton existe ou non : on ne
/// confirme pas l'existence d'un compte.
pub async fn desabonnement(pool: web::Data<PgPool>, body: web::Json<DesabonnementRequest>) -> Result<HttpResponse, ApiErreur> {
    sqlx::query(
        "UPDATE jeu.preference_notification SET emails_jeu = FALSE, updated_at = NOW()
          WHERE jeton_desabonnement = $1",
    )
    .bind(body.jeton)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "desabonne": true })))
}
