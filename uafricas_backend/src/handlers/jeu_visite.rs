//! Routes des visites guidées (feature 023).
//!
//! Les handlers ne font qu'authentifier, ouvrir la transaction et la valider :
//! toutes les règles vivent dans `services::jeu_visite`. Les effets
//! d'engagement (0 point, badges « Visiteur ») partent APRÈS le COMMIT, comme
//! pour le Tour d'Afrique : ils prennent le pool et ne doivent jamais faire
//! échouer une visite.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::garde_joueur;
use crate::models::jeu_visite::VisePayload;
use crate::services::{engagement, jeu_visite};
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// POST /api/jeu/visites/{id}/tentatives — reprend ou ouvre une tentative.
pub async fn commencer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut tx = pool.begin().await?;
    let t = jeu_visite::ouvrir_ou_reprendre(&mut tx, chemin.into_inner(), utilisateur_id).await?;
    let etat = jeu_visite::etat_tentative(&mut tx, &t).await?;
    tx.commit().await?;
    Ok(ok(etat))
}

/// POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/viser
pub async fn viser(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<VisePayload>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (tentative_id, arret_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let resultat =
        jeu_visite::viser(&mut tx, tentative_id, arret_id, utilisateur_id, corps.u, corps.v).await?;
    tx.commit().await?;
    Ok(ok(resultat))
}

/// POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/points/{pid}/passer
pub async fn passer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (tentative_id, arret_id, point_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let etat = jeu_visite::passer_point(&mut tx, tentative_id, arret_id, point_id, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(etat))
}

/// POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/quiz
///
/// Un quiz servi puis abandonné est compté sans réponse : cette écriture doit
/// être validée MÊME si la route répond 409, sinon recharger la page
/// permettrait de revoir la question.
pub async fn quiz(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (tentative_id, arret_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    match jeu_visite::servir_quiz(&mut tx, tentative_id, arret_id, utilisateur_id).await {
        Ok(servi) => {
            tx.commit().await?;
            Ok(ok(servi))
        }
        Err(ApiErreur::Conflit(m)) if m.contains("comptée sans réponse") => {
            tx.commit().await?;
            Err(ApiErreur::Conflit(m))
        }
        Err(e) => Err(e),
    }
}

/// POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/franchir
pub async fn franchir(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (tentative_id, arret_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let etat = jeu_visite::franchir(&mut tx, tentative_id, arret_id, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(etat))
}

/// POST /api/jeu/visites/tentatives/{tid}/terminer
pub async fn terminer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut tx = pool.begin().await?;
    let (bilan, premiere) = jeu_visite::terminer(&mut tx, chemin.into_inner(), utilisateur_id).await?;
    tx.commit().await?;

    if premiere {
        engagement::attribuer(
            pool.get_ref(),
            utilisateur_id,
            "jeu_visite_terminee",
            Some("visite"),
            Some(bilan.visite_id),
            &format!("visite:terminee:{utilisateur_id}:{}", bilan.visite_id),
        )
        .await;
    }
    Ok(ok(bilan))
}

// ─── Lecture publique (visiteur compris) ─────────────────────────────────────

#[derive(serde::Deserialize)]
pub struct FiltresVisites {
    pays: Option<String>,
    region: Option<String>,
    difficulte: Option<i16>,
}

/// GET /api/jeu/visites
pub async fn lister(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    filtres: web::Query<FiltresVisites>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = crate::handlers::jeu::joueur_optionnel(&req);
    let mut conn = pool.acquire().await?;
    let liste = jeu_visite::lister(
        &mut conn,
        utilisateur_id,
        filtres.pays.as_deref(),
        filtres.region.as_deref(),
        filtres.difficulte,
    )
    .await?;
    Ok(ok(liste))
}

/// GET /api/jeu/visites/{slug}
pub async fn presentation(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = crate::handlers::jeu::joueur_optionnel(&req);
    let mut conn = pool.acquire().await?;
    Ok(ok(jeu_visite::presentation(&mut conn, &chemin.into_inner(), utilisateur_id).await?))
}

/// GET /api/jeu/sites/{site_id}/visite — slug de la visite d'un site, ou `null`.
pub async fn visite_du_site(pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let mut conn = pool.acquire().await?;
    Ok(ok(jeu_visite::visite_du_site(&mut conn, chemin.into_inner()).await?))
}
