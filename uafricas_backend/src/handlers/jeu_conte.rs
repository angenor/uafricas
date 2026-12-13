//! Routes des Contes du terroir (feature 027).
//!
//! Les handlers ne font qu'authentifier, ouvrir la transaction et la valider :
//! toutes les règles vivent dans `services::jeu_conte`. Les effets
//! d'engagement (0 point, badges de la veillée) partent APRÈS le COMMIT, comme
//! pour les visites guidées : ils prennent le pool et ne doivent jamais faire
//! échouer une lecture.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::models::jeu_conte::{PariPayload, VisePayload};
use crate::services::{engagement, jeu_conte};
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ─── Membre ──────────────────────────────────────────────────────────────────

/// POST /api/jeu/contes/{id}/lectures — reprend ou ouvre une lecture.
pub async fn commencer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut tx = pool.begin().await?;
    let l = jeu_conte::ouvrir_ou_reprendre(&mut tx, chemin.into_inner(), utilisateur_id).await?;
    let etat = jeu_conte::etat_lecture(&mut tx, &l).await?;
    tx.commit().await?;
    Ok(ok(etat))
}

/// GET /api/jeu/contes/lectures/{lid}/scenes/{rang}
pub async fn scene(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, i64)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (lecture_id, rang) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let s = jeu_conte::scene_membre(&mut tx, lecture_id, rang, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(s))
}

/// POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/pari
pub async fn parier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<PariPayload>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (lecture_id, scene_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let r = jeu_conte::parier(&mut tx, lecture_id, scene_id, corps.choix, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(r))
}

/// POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/viser
pub async fn viser(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<VisePayload>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (lecture_id, scene_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let r = jeu_conte::viser(&mut tx, lecture_id, scene_id, corps.u, corps.v, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(r))
}

/// POST /api/jeu/contes/lectures/{lid}/details/{did}/passer
pub async fn passer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (lecture_id, detail_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let r = jeu_conte::passer_detail(&mut tx, lecture_id, detail_id, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(r))
}

/// POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/franchir
pub async fn franchir(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let (lecture_id, scene_id) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let etat = jeu_conte::franchir(&mut tx, lecture_id, scene_id, utilisateur_id).await?;
    tx.commit().await?;
    Ok(ok(etat))
}

/// POST /api/jeu/contes/lectures/{lid}/terminer
pub async fn terminer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut tx = pool.begin().await?;
    let (bilan, premiere) = jeu_conte::terminer(&mut tx, chemin.into_inner(), utilisateur_id).await?;
    tx.commit().await?;

    if premiere {
        engagement::attribuer(
            pool.get_ref(),
            utilisateur_id,
            "jeu_conte_termine",
            Some("conte"),
            Some(bilan.conte_id),
            &format!("conte:termine:{utilisateur_id}:{}", bilan.conte_id),
        )
        .await;
    }
    Ok(ok(bilan))
}

// ─── Public (visiteur compris) ───────────────────────────────────────────────

#[derive(serde::Deserialize)]
pub struct FiltresContes {
    pays: Option<String>,
    region: Option<String>,
    langue: Option<String>,
}

/// GET /api/jeu/contes
pub async fn lister(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    filtres: web::Query<FiltresContes>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = joueur_optionnel(&req);
    let mut conn = pool.acquire().await?;
    let liste = jeu_conte::lister(
        &mut conn,
        utilisateur_id,
        filtres.pays.as_deref(),
        filtres.region.as_deref(),
        filtres.langue.as_deref(),
    )
    .await?;
    Ok(ok(liste))
}

/// GET /api/jeu/contes/{slug}
pub async fn presentation(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = joueur_optionnel(&req);
    let mut conn = pool.acquire().await?;
    Ok(ok(jeu_conte::presentation(&mut conn, &chemin.into_inner(), utilisateur_id).await?))
}

#[derive(serde::Deserialize)]
pub struct PageDemandee {
    scene: Option<i64>,
}

/// GET /api/jeu/contes/{slug}/veillee?scene=k
pub async fn veillee(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
    page: web::Query<PageDemandee>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = joueur_optionnel(&req);
    let mut conn = pool.acquire().await?;
    let p = jeu_conte::veillee(&mut conn, &chemin.into_inner(), page.scene.unwrap_or(1), utilisateur_id).await?;
    Ok(ok(p))
}

#[derive(serde::Deserialize)]
pub struct SignalementPayload {
    motif: String,
    texte: Option<String>,
}

/// POST /api/jeu/contes/{id}/signaler
pub async fn signaler(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<SignalementPayload>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut conn = pool.acquire().await?;
    jeu_conte::signaler(&mut conn, chemin.into_inner(), utilisateur_id, corps.motif.trim(), corps.texte.as_deref()).await?;
    Ok(ok(serde_json::json!({ "signale": true })))
}

/// GET /api/jeu/contes/carnet
pub async fn carnet(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut conn = pool.acquire().await?;
    Ok(ok(jeu_conte::carnet(&mut conn, utilisateur_id).await?))
}
