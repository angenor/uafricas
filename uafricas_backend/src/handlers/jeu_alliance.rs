//! Bataille des alliances, côté public et membre (feature 017, US7).

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::models::jeu_alliance::*;
use crate::services::jeu_alliance as alliances;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// GET /api/jeu/joutes
pub async fn lister(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(alliances::lister(pool.get_ref()).await?))
}

/// GET /api/jeu/joutes/{id}
pub async fn obtenir(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(alliances::detail(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?))
}

/// POST /api/jeu/joutes/{id}/repliques — multipart : `numero`, `camp`
/// (première réplique), `texte`, `audio` (facultatif).
pub async fn soumettre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<Uuid>,
    mut payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    use futures_util::StreamExt;
    let uid = garde_joueur(pool.get_ref(), &req).await?;

    let (mut numero, mut camp, mut texte, mut audio) = (None::<i16>, None::<String>, String::new(), None::<Vec<u8>>);
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        let mut contenu = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
            if contenu.len() + morceau.len() > 2 * 1024 * 1024 {
                return Err(ApiErreur::Validation("Envoi trop lourd".into()));
            }
            contenu.extend_from_slice(&morceau);
        }
        let valeur = || String::from_utf8_lossy(&contenu).trim().to_string();
        match nom.as_str() {
            "numero" => numero = valeur().parse().ok(),
            "camp" => camp = Some(valeur()),
            "texte" => texte = valeur(),
            "audio" => audio = Some(contenu),
            _ => {}
        }
    }
    let numero = numero.filter(|n| (1..=alliances::NOMBRE_MANCHES).contains(n))
        .ok_or_else(|| ApiErreur::Validation("Manche inconnue".into()))?;

    let replique = alliances::soumettre(
        pool.get_ref(), upload_dir.get_ref(), uid, chemin.into_inner(), numero, camp, texte, audio,
    )
    .await?;
    crate::services::jeu::noter_activite(pool.get_ref(), uid).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(replique), error: None }))
}

/// POST /api/jeu/joutes/{id}/manches/{numero}/voter
pub async fn voter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, i16)>,
    body: web::Json<VoteRepliqueRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let (id, numero) = chemin.into_inner();
    alliances::voter(pool.get_ref(), uid, id, numero, body.replique_id).await?;
    crate::services::jeu::noter_activite(pool.get_ref(), uid).await;
    Ok(ok(alliances::detail(pool.get_ref(), id, Some(uid)).await?))
}

/// POST /api/jeu/repliques/{id}/signaler
pub async fn signaler(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<SignalementRepliqueRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    alliances::signaler(pool.get_ref(), uid, chemin.into_inner(), &body.motif).await?;
    Ok(ok(serde_json::json!({ "signale": true })))
}
