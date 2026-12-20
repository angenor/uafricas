// ════════════════════════════════════════════════════════════════════════════
// Relecture des vidéos d'Africalive (migration 76)
//
// Une vidéo publiée se retire par la même route que le refus : motif exigé,
// transmis à l'auteur, fichiers effacés.
//
//   GET  /api/admin/africalive/videos
//   POST /api/admin/africalive/videos/{id}/publier
//   POST /api/admin/africalive/videos/{id}/refuser
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::africalive_videos::{VideoAfricalive, COLONNES, JOINTURES};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::{audit, videos_africalive as videos};
use crate::verifier_permission;
use crate::ApiResponse;

const MOTIF_MIN: usize = 5;
const MOTIF_MAX: usize = 1000;

#[derive(Debug, Deserialize)]
pub struct VideosAdminQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    /// Titre, description ou auteur
    pub recherche: Option<String>,
    pub theme: Option<String>,
    /// `en_attente` (défaut), `publie` ou `refuse`
    pub etat: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefuserVideoRequest {
    pub motif: String,
}

pub async fn lister_videos(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<VideosAdminQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "evenement", "modifier");
    let etat = match query.etat.as_deref().filter(|e| !e.is_empty()) {
        None => "en_attente",
        Some(e @ ("en_attente" | "publie" | "refuse")) => e,
        Some(autre) => return Err(ApiErreur::Validation(format!("État inconnu : {autre}"))),
    };
    let recherche = query.recherche.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let theme = query.theme.as_deref().filter(|t| !t.is_empty());
    let pagination = PaginationParams { page: query.page, par_page: query.par_page, tri_par: None, tri_dir: None };

    // Une vidéo en cours de conversion ne peut pas encore être vue : elle attend.
    let filtre = format!(
        "{JOINTURES}
         WHERE v.deleted_at IS NULL AND v.etat = $1 AND (v.etat = 'refuse' OR v.traitement = 'pret')
           AND ($2::text IS NULL OR v.theme = $2)
           AND ($3::text IS NULL
                OR POSITION(unaccent(LOWER($3)) IN unaccent(LOWER(
                     v.titre || ' ' || v.description || ' ' || COALESCE(u.prenom || ' ' || u.nom, '')))) > 0)"
    );
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filtre}"))
        .bind(etat)
        .bind(theme)
        .bind(recherche)
        .fetch_one(pool.get_ref())
        .await?;
    let lignes = sqlx::query_as::<_, VideoAfricalive>(&format!(
        "SELECT {COLONNES} {filtre}
         ORDER BY CASE WHEN v.etat = 'en_attente' THEN v.created_at END, v.decide_at DESC, v.id
         LIMIT $4 OFFSET $5"
    ))
    .bind(etat)
    .bind(theme)
    .bind(recherche)
    .bind(pagination.par_page())
    .bind(pagination.offset())
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(PaginatedResponse::from_params(lignes, total, &pagination)),
        error: None,
    }))
}

pub async fn publier_video(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "evenement", "modifier");
    let id = path.into_inner();
    let (auteur_id, titre): (Option<Uuid>, String) = sqlx::query_as(
        "UPDATE media_content.video_africalive
            SET etat = 'publie', decide_par = $2, decide_at = NOW()
          WHERE id = $1 AND etat = 'en_attente' AND traitement = 'pret' AND deleted_at IS NULL
          RETURNING auteur_id, titre",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Vidéo introuvable ou déjà examinée".into()))?;

    journaliser(&pool, &req, admin.id, id, "africalive.video.publie", None).await;
    if let Some(auteur_id) = auteur_id {
        notification::creer_notification(
            pool.get_ref(),
            auteur_id,
            notification::africalive::VIDEO_PUBLIEE,
            &format!("Votre vidéo « {titre} » est publiée sur Africalive"),
            Some(&format!("/evenements/videos/{id}")),
        )
        .await;
    }
    Ok(reponse(id))
}

/// Refuse une vidéo en attente ou retire une vidéo publiée.
pub async fn refuser_video(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    path: web::Path<Uuid>,
    body: web::Json<RefuserVideoRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "evenement", "modifier");
    let id = path.into_inner();
    let motif = body.motif.trim();
    if !(MOTIF_MIN..=MOTIF_MAX).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation(format!(
            "Le motif doit contenir entre {MOTIF_MIN} et {MOTIF_MAX} caractères"
        )));
    }

    let (auteur_id, titre, etait_publiee, fichier, vignette): (Option<Uuid>, String, bool, Option<String>, Option<String>) =
        sqlx::query_as(
            "WITH avant AS (
                SELECT id, etat, fichier_url, vignette_url FROM media_content.video_africalive
                 WHERE id = $1 AND etat IN ('en_attente', 'publie') AND traitement = 'pret'
                   AND deleted_at IS NULL FOR UPDATE
             )
             UPDATE media_content.video_africalive v
                SET etat = 'refuse', motif_refus = $3, decide_par = $2, decide_at = NOW(),
                    fichier_url = NULL, vignette_url = NULL
               FROM avant WHERE v.id = avant.id
             RETURNING v.auteur_id, v.titre, avant.etat = 'publie', avant.fichier_url, avant.vignette_url",
        )
        .bind(id)
        .bind(admin.id)
        .bind(motif)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Vidéo introuvable ou déjà refusée".into()))?;
    videos::effacer(upload_dir.get_ref(), fichier.as_deref());
    videos::effacer(upload_dir.get_ref(), vignette.as_deref());

    let action = if etait_publiee { "africalive.video.retire" } else { "africalive.video.refuse" };
    journaliser(&pool, &req, admin.id, id, action, Some(motif)).await;
    if let Some(auteur_id) = auteur_id {
        let issue = if etait_publiee { "a été retirée d'Africalive" } else { "n'a pas été retenue" };
        notification::creer_notification(
            pool.get_ref(),
            auteur_id,
            notification::africalive::VIDEO_REFUSEE,
            &format!("Votre vidéo « {titre} » {issue}. Motif : {motif}"),
            Some(videos::LIEN_MES_VIDEOS),
        )
        .await;
    }
    Ok(reponse(id))
}

async fn journaliser(pool: &PgPool, req: &HttpRequest, admin_id: Uuid, id: Uuid, action: &str, motif: Option<&str>) {
    audit::log_action(
        pool,
        Some(admin_id),
        action,
        "media_content",
        "video_africalive",
        Some(id),
        None,
        motif.map(|m| serde_json::json!({ "motif": m })),
        audit::extraire_ip(req).as_deref(),
        audit::extraire_user_agent(req).as_deref(),
    )
    .await;
}

fn reponse(id: Uuid) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    })
}
