//! Ligues, série et titres (feature 017) : tableau du joueur, page d'une
//! ligue, titres d'un module et d'un membre.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::services::jeu_ligue;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// GET /api/jeu/moi/tableau : ligue en cours, semaine précédente, série.
pub async fn mon_tableau(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let mut tableau = jeu_ligue::tableau_joueur(pool.get_ref(), uid).await?;
    tableau.griot = crate::services::jeu_alliance::griot_semaine(pool.get_ref()).await.unwrap_or(None);
    Ok(ok(tableau))
}

/// GET /api/jeu/ligues/{id}
pub async fn ligue(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(jeu_ligue::ligue_detail(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// GET /api/jeu/modules/{code}/titres : Champion et Légende locale (90 jours).
pub async fn titres_module(pool: web::Data<PgPool>, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(jeu_ligue::titres_module(pool.get_ref(), &chemin.into_inner()).await?))
}

/// GET /api/jeu/titres/{utilisateur_id} : titres détenus par un membre.
pub async fn titres_membre(pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = chemin.into_inner();
    let mut titres = jeu_ligue::titres_membre(pool.get_ref(), uid).await?;
    if let Some(g) = crate::services::jeu_alliance::griot_semaine(pool.get_ref()).await.unwrap_or(None) {
        if g.utilisateur_id == uid {
            titres.push(crate::models::jeu_ligue::TitreMembre {
                titre: "griot", module: None, libelle: "Griot de la semaine".into(),
            });
        }
    }
    Ok(ok(titres))
}
