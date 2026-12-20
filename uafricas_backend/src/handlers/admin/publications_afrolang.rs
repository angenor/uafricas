// ════════════════════════════════════════════════════════════════════════════
// Modération des publications des salles Afrolang (migration 68)
//
// Documents, vidéos et liens paraissent dès leur dépôt, pour ne pas ralentir
// une séance ; la modération les relit après coup et retire ce qui n'a pas sa
// place, avec un motif transmis à l'auteur. Les recommandations
// d'accompagnateur n'en sont pas : elles ont leur propre accord à deux.
//
//   GET  /api/admin/afrolang/publications
//   POST /api/admin/afrolang/publications/{id}/retirer
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::audit;
use crate::verifier_une_permission;
use crate::ApiResponse;

const MOTIF_MIN: usize = 5;
const MOTIF_MAX: usize = 1000;

#[derive(Debug, Deserialize)]
pub struct PublicationsQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    pub recherche: Option<String>,
    /// `document`, `video_youtube` ou `lien_web`
    pub r#type: Option<String>,
    /// `publiee` (défaut) ou `retiree` (par la modération, pas par l'auteur)
    pub etat: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PublicationAfrolang {
    pub id: Uuid,
    pub r#type: String,
    pub titre: String,
    pub description: Option<String>,
    /// Fichier, vidéo ou lien : l'adresse à ouvrir pour juger
    pub url: Option<String>,
    pub salle_id: Uuid,
    pub salle_titre: String,
    pub auteur_id: Uuid,
    pub auteur_nom: String,
    pub created_at: DateTime<Utc>,
    pub retiree_at: Option<DateTime<Utc>>,
    pub retiree_par: Option<String>,
    pub motif_retrait: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RetirerPublicationRequest {
    pub motif: String,
}

pub async fn lister_publications(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<PublicationsQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_une_permission!(admin, [("afrolang_publication", "moderer"), ("afrolang", "modifier")]);

    let retirees = match query.etat.as_deref().filter(|e| !e.is_empty()) {
        None | Some("publiee") => false,
        Some("retiree") => true,
        Some(autre) => return Err(ApiErreur::Validation(format!("État inconnu : {autre}"))),
    };
    let type_filtre = match query.r#type.as_deref().filter(|t| !t.is_empty()) {
        None => None,
        Some(t @ ("document" | "video_youtube" | "lien_web")) => Some(t),
        Some(autre) => return Err(ApiErreur::Validation(format!("Type inconnu : {autre}"))),
    };
    let recherche = query.recherche.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let pagination = PaginationParams {
        page: query.page,
        par_page: query.par_page,
        tri_par: None,
        tri_dir: None,
    };

    const FILTRE: &str = "
         FROM afrolang.ressource_contribuee rc
         JOIN afrolang.salle s ON s.id = rc.salle_id
         JOIN iam.utilisateur u ON u.id = rc.auteur_id
         LEFT JOIN iam.utilisateur m ON m.id = rc.supprime_par
        WHERE rc.type <> 'accompagnateur'
          AND CASE WHEN $1 THEN rc.deleted_at IS NOT NULL AND rc.motif_retrait IS NOT NULL
                   ELSE rc.deleted_at IS NULL END
          AND ($2::text IS NULL OR rc.type::text = $2)
          AND ($3::text IS NULL OR POSITION(LOWER($3) IN LOWER(
                rc.titre || ' ' || COALESCE(rc.description, '') || ' ' || s.titre
                || ' ' || u.prenom || ' ' || u.nom)) > 0)";

    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {FILTRE}"))
        .bind(retirees)
        .bind(type_filtre)
        .bind(recherche)
        .fetch_one(pool.get_ref())
        .await?;

    let lignes = sqlx::query_as::<_, PublicationAfrolang>(&format!(
        "SELECT rc.id, rc.type::text AS type, rc.titre, rc.description,
                COALESCE(rc.fichier_url, rc.video_url, rc.lien_url) AS url,
                rc.salle_id, s.titre AS salle_titre,
                rc.auteur_id, u.prenom || ' ' || u.nom AS auteur_nom,
                rc.created_at, rc.deleted_at AS retiree_at,
                m.prenom || ' ' || m.nom AS retiree_par, rc.motif_retrait
         {FILTRE}
         ORDER BY COALESCE(rc.deleted_at, rc.created_at) DESC
         LIMIT $4 OFFSET $5"
    ))
    .bind(retirees)
    .bind(type_filtre)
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

pub async fn retirer_publication(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<RetirerPublicationRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_une_permission!(admin, [("afrolang_publication", "moderer"), ("afrolang", "modifier")]);
    let id = path.into_inner();

    let motif = body.motif.trim();
    if !(MOTIF_MIN..=MOTIF_MAX).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation(format!(
            "Le motif doit contenir entre {MOTIF_MIN} et {MOTIF_MAX} caractères"
        )));
    }

    // Une seule requête : deux modérateurs simultanés ne notifient qu'une fois.
    let (auteur_id, salle_id, titre): (Uuid, Uuid, String) = sqlx::query_as(
        "UPDATE afrolang.ressource_contribuee
            SET deleted_at = NOW(), supprime_par = $2, motif_retrait = $3, updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL AND type <> 'accompagnateur'
          RETURNING auteur_id, salle_id, titre",
    )
    .bind(id)
    .bind(admin.id)
    .bind(motif)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Publication introuvable ou déjà retirée".into()))?;

    audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        "afrolang.publication.retiree",
        "afrolang",
        "ressource_contribuee",
        Some(id),
        None,
        Some(serde_json::json!({ "motif": motif })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    notification::creer_notification(
        pool.get_ref(),
        auteur_id,
        notification::afrolang::PUBLICATION_RETIREE,
        &format!("Votre publication « {titre} » a été retirée par la modération. Motif : {motif}"),
        Some(&format!("/afrolang/{salle_id}")),
    )
    .await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}
