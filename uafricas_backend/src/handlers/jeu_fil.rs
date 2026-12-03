//! Le jeu dans le fil d'actualité (feature 016) : cartes, vote dans une
//! bataille, « Vrai ou fake ? » et pages publiques des batailles.
//!
//! Lire est ouvert à tous, y compris aux visiteurs (FR-024) ; voter et répondre
//! exigent un compte actif (`garde_joueur`).

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::models::jeu_bataille::*;
use crate::services::jeu_bataille::{self as batailles, IssueVote};
use crate::services::jeu_fil;
use crate::ApiResponse;

/// GET /api/jeu/fil : les cartes de jeu du lecteur, à intercaler par le client.
pub async fn fil(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let lecteur = joueur_optionnel(&req);
    let cartes = jeu_fil::cartes_du_fil(pool.get_ref(), lecteur).await;
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(FilJeuResponse { cartes }),
        error: None,
    }))
}

/// POST /api/jeu/batailles/{id}/voter
pub async fn voter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<VoterRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    match batailles::voter(pool.get_ref(), uid, chemin.into_inner(), &body).await? {
        IssueVote::Carte(carte) => {
            crate::services::jeu::noter_activite(pool.get_ref(), uid).await;
            Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(carte), error: None }))
        }
        // La manche vient de se terminer : 409, avec son résultat pour
        // remplacer la carte côté client.
        IssueVote::Close(resultat) => Ok(HttpResponse::Conflict().json(ApiResponse {
            success: false,
            data: resultat,
            error: Some("Cette manche vient de se terminer".to_string()),
        })),
    }
}

/// GET /api/jeu/batailles : batailles publiées et terminées.
pub async fn lister_batailles(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.bataille WHERE etat = 'publiee' AND deleted_at IS NULL",
    )
    .fetch_all(pool.get_ref())
    .await?;
    for id in ids {
        batailles::resoudre_bataille(pool.get_ref(), id).await?;
    }

    let liste = sqlx::query_as::<_, BatailleListee>(
        "SELECT b.id, b.titre, b.question, b.etat, b.projet_servi,
                (SELECT m.numero FROM jeu.manche_bataille m
                  WHERE m.bataille_id = b.id AND m.close_at IS NULL) AS manche_numero,
                (SELECT COUNT(*) FROM jeu.photo_bataille p
                  WHERE p.bataille_id = b.id AND p.retiree_at IS NULL) AS photos,
                COALESCE((SELECT array_agg(v.vignette_url ORDER BY v.elo DESC)
                            FROM (SELECT p.vignette_url, p.elo FROM jeu.photo_bataille p
                                   WHERE p.bataille_id = b.id AND p.retiree_at IS NULL
                                   ORDER BY p.elo DESC LIMIT 3) v), '{}') AS vignettes
           FROM jeu.bataille b
          WHERE b.etat IN ('publiee', 'terminee') AND b.deleted_at IS NULL
          ORDER BY (b.etat = 'publiee') DESC, b.updated_at DESC",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(liste), error: None }))
}

/// GET /api/jeu/batailles/{id} : manche en cours, classement, historique.
pub async fn obtenir_bataille(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let page =
        batailles::bataille_publique(pool.get_ref(), chemin.into_inner(), joueur_optionnel(&req)).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(page), error: None }))
}

/// POST /api/jeu/fil/vrai-ou-fake/{epreuve_id}/repondre
pub async fn repondre_vrai_ou_fake(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<RepondreVraiOuFakeRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let (nouvelle, correction) =
        jeu_fil::repondre_vrai_ou_fake(pool.get_ref(), uid, chemin.into_inner(), body.proposition).await?;
    crate::services::jeu::noter_activite(pool.get_ref(), uid).await;
    let reponse = ApiResponse {
        success: nouvelle,
        data: Some(correction),
        error: (!nouvelle).then(|| "Vous avez déjà répondu à cette affirmation".to_string()),
    };
    Ok(if nouvelle { HttpResponse::Ok().json(reponse) } else { HttpResponse::Conflict().json(reponse) })
}
