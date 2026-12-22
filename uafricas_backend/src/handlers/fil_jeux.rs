//! Les jeux joués dans la carte du fil (fil v2, étape 6). Voir
//! `services/fil_jeux.rs` : la question part sans sa réponse.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::services::fil_jeux;
use crate::ApiResponse;

#[derive(Deserialize)]
pub struct SaufQuery {
    pub sauf: Option<String>,
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// GET /api/fil/jeux/langue?sauf= : une question « Langue d'Afrique ».
pub async fn question_langue(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<SaufQuery>) -> Result<HttpResponse, ApiErreur> {
    let sauf = q.sauf.as_deref().and_then(|s| Uuid::parse_str(s).ok());
    let question = fil_jeux::question_langue(pool.get_ref(), joueur_optionnel(&req), sauf).await?;
    Ok(ok(question))
}

#[derive(Deserialize)]
pub struct ReponseLangue {
    pub pays: Vec<String>,
}

/// POST /api/fil/jeux/langue/{epreuve_id} : `{ pays: ["tz", "ke"] }`.
pub async fn repondre_langue(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<ReponseLangue>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let correction = fil_jeux::repondre_langue(pool.get_ref(), uid, chemin.into_inner(), body.into_inner().pays).await?;
    crate::services::jeu::noter_activite(pool.get_ref(), uid).await;
    Ok(ok(correction))
}

/// GET /api/fil/jeux/cuisine?sauf= : un plat et son étal, sans les rôles.
pub async fn marche_cuisine(pool: web::Data<PgPool>, q: web::Query<SaufQuery>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(fil_jeux::marche_cuisine(pool.get_ref(), q.sauf.as_deref()).await?))
}

#[derive(Deserialize)]
pub struct Panier {
    pub ingredients: Vec<String>,
}

/// POST /api/fil/jeux/cuisine/{slug} : `{ ingredients: [3 slugs] }`. Sans
/// score (le marché d'« En cuisine » n'en a pas) ; ouvert aux visiteurs.
pub async fn verifier_panier(
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
    body: web::Json<Panier>,
) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(fil_jeux::verifier_panier(pool.get_ref(), &chemin.into_inner(), body.into_inner().ingredients).await?))
}
