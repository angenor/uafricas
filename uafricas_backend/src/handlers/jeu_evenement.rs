//! Les événements (feature 019), côté public et membre : Journée d'un pays et
//! Fresque d'Afrique.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::joueur_optionnel;
use crate::services::jeu_journee as journees;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ─── Journée d'un pays ───────────────────────────────────────────────────────

/// GET /api/jeu/journees
pub async fn lister_journees(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(journees::lister(pool.get_ref()).await?))
}

/// GET /api/jeu/journees/{id}
pub async fn obtenir_journee(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(journees::detail(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

// ─── Fresque d'Afrique ───────────────────────────────────────────────────────

use crate::handlers::jeu::garde_joueur;
use crate::models::jeu_evenement::PoseRequest;
use crate::services::jeu_fresque as fresques;

#[derive(Debug, serde::Deserialize)]
pub struct RattrapageQuery {
    pub depuis: Option<i64>,
}

/// GET /api/jeu/fresques
pub async fn lister_fresques(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(fresques::lister(pool.get_ref()).await?))
}

/// GET /api/jeu/fresques/{id} — l'image entière, la silhouette et le curseur.
pub async fn obtenir_fresque(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(fresques::complete(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// GET /api/jeu/fresques/{id}/poses?depuis=<curseur> — relu toutes les 3 s.
pub async fn rattraper_fresque(pool: web::Data<PgPool>, chemin: web::Path<Uuid>, query: web::Query<RattrapageQuery>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(fresques::rattraper(pool.get_ref(), chemin.into_inner(), query.depuis.unwrap_or(0).max(0)).await?))
}

/// POST /api/jeu/fresques/{id}/poses — `{ x, y, couleur }` ; 429 avant le délai.
pub async fn poser_pixel(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<PoseRequest>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(fresques::poser(pool.get_ref(), uid, chemin.into_inner(), corps.x, corps.y, corps.couleur).await?))
}
