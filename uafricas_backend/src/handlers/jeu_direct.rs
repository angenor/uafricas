//! Le direct (feature 018), côté public et membre : Match en direct et Grand Quiz.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{Duration, Utc};
use livekit_api::access_token::{AccessToken, VideoGrants};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::LivekitConfig;
use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::models::jeu_direct::*;
use crate::services::jeu_direct as direct;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Nom de la salle LiveKit d'un match vidéo.
pub fn salle_direct(id: Uuid) -> String {
    format!("jeu-direct-{id}")
}

// ─── Match en direct ─────────────────────────────────────────────────────────

/// GET /api/jeu/directs
pub async fn lister_matchs(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(direct::lister_matchs(pool.get_ref()).await?))
}

/// GET /api/jeu/directs/{id}
pub async fn obtenir_match(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(direct::detail_match(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// GET /api/jeu/directs/{id}/etat — relu toutes les 3 secondes.
pub async fn etat_match(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(direct::etat_match(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// POST /api/jeu/directs/{id}/voter
pub async fn voter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<VoteDirectRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(direct::voter(pool.get_ref(), uid, chemin.into_inner(), corps.camp.trim()).await?))
}

/// GET /api/jeu/directs/{id}/jeton — jeton LiveKit scopé à la salle du match.
/// Seuls les deux créateurs (non exclus) publient, de 15 min avant le début à
/// la fin ; tout autre membre ne fait que regarder.
pub async fn jeton(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    cfg: web::Data<LivekitConfig>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let id = chemin.into_inner();
    let m = direct::match_a_jour(pool.get_ref(), id).await?;
    if !direct::fenetre_video_ouverte(&m, Utc::now()) {
        return Err(ApiErreur::Conflit("La vidéo de ce match n'est pas ouverte".into()));
    }
    let exclus: Vec<Uuid> = sqlx::query_scalar("SELECT createurs_exclus FROM jeu.match_direct WHERE id = $1")
        .bind(id)
        .fetch_one(pool.get_ref())
        .await?;
    let peut_publier = (m.createur_a_id == Some(uid) || m.createur_b_id == Some(uid)) && !exclus.contains(&uid);
    let nom: String = sqlx::query_scalar(
        "SELECT TRIM(COALESCE(prenom, '') || ' ' || COALESCE(nom, '')) FROM iam.utilisateur WHERE id = $1",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    let salle = salle_direct(id);
    let jeton = AccessToken::with_api_key(&cfg.api_key, &cfg.api_secret)
        .with_identity(&uid.to_string())
        .with_name(&nom)
        .with_ttl(std::time::Duration::from_secs(
            (direct::fin_match(&m) - Utc::now() + Duration::minutes(5)).num_seconds().max(60) as u64,
        ))
        .with_grants(VideoGrants {
            room_join: true,
            room: salle.clone(),
            can_publish: peut_publier,
            can_subscribe: true,
            can_publish_data: false,
            ..Default::default()
        })
        .to_jwt()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("Génération du jeton LiveKit : {e}")))?;
    Ok(ok(JetonDirect { url: cfg.url.clone(), jeton, salle, peut_publier }))
}

// ─── Grand Quiz ──────────────────────────────────────────────────────────────

/// GET /api/jeu/quiz
pub async fn lister_quiz(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(direct::lister_quiz(pool.get_ref()).await?))
}

/// GET /api/jeu/quiz/{id}/etat — relu chaque seconde.
pub async fn etat_quiz(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(direct::etat_quiz(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// POST /api/jeu/quiz/{id}/inscription
pub async fn inscrire(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let id = chemin.into_inner();
    direct::inscrire(pool.get_ref(), uid, id).await?;
    Ok(ok(direct::etat_quiz(pool.get_ref(), id, Some(uid)).await?))
}

/// POST /api/jeu/quiz/{id}/repondre
pub async fn repondre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<ReponseQuizRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    direct::repondre(pool.get_ref(), uid, chemin.into_inner(), corps.numero, corps.proposition).await?;
    Ok(ok(serde_json::json!({ "enregistree": true })))
}
