//! Contrôle des pièces d'identité (migration 69), permission `identite.verifier`.
//! Chaque ouverture de pièce est journalisée. La décision efface la pièce.

use actix_web::http::header;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::identite::{effacer_lignes, DOSSIER};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::{audit, coffre as chiffrement};
use crate::verifier_permission;
use crate::ApiResponse;

#[derive(Deserialize)]
pub struct IdentitesQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    pub recherche: Option<String>,
    /// `en_attente` par défaut
    pub etat: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct PieceAdmin {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub email: String,
    pub photo_url: Option<String>,
    pub date_naissance: Option<NaiveDate>,
    pub type_piece: String,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub decide_par: Option<String>,
    pub decide_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    /// `recto`, `verso` ; vide dès que la décision est prise
    pub faces: Vec<String>,
}

/// GET /api/admin/identites
pub async fn lister(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<IdentitesQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "identite", "verifier");
    let etat = query.etat.as_deref().filter(|e| !e.is_empty()).unwrap_or("en_attente");
    if !["en_attente", "validee", "refusee", "caduque"].contains(&etat) {
        return Err(ApiErreur::Validation(format!("État inconnu : {etat}")));
    }
    let recherche = query.recherche.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let pagination = PaginationParams { page: query.page, par_page: query.par_page, tri_par: None, tri_dir: None };

    const FILTRE: &str = "
         FROM iam.piece_identite p
         JOIN iam.utilisateur u ON u.id = p.utilisateur_id AND u.deleted_at IS NULL
         LEFT JOIN iam.utilisateur d ON d.id = p.decide_par
        WHERE p.etat = $1
          AND ($2::text IS NULL OR POSITION(LOWER($2) IN LOWER(u.prenom || ' ' || u.nom || ' ' || u.email::text)) > 0)";
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {FILTRE}"))
        .bind(etat)
        .bind(recherche)
        .fetch_one(pool.get_ref())
        .await?;
    // La plus ancienne d'abord tant qu'elles attendent, la plus récente ensuite.
    let lignes: Vec<PieceAdmin> = sqlx::query_as(&format!(
        "SELECT p.id, p.utilisateur_id, u.nom, u.prenom, u.email::text AS email, u.photo_url, u.date_naissance,
                p.type_piece, p.etat, p.motif_refus, d.prenom || ' ' || d.nom AS decide_par, p.decide_at, p.created_at,
                ARRAY(SELECT f.face::text FROM iam.piece_identite_fichier f WHERE f.piece_id = p.id ORDER BY f.face) AS faces
         {FILTRE}
         ORDER BY CASE WHEN p.etat = 'en_attente' THEN p.created_at END ASC, p.decide_at DESC
         LIMIT $3 OFFSET $4"
    ))
    .bind(etat)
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

/// GET /api/admin/identites/{id}/fichiers/{face} : la pièce déchiffrée, jamais
/// mise en cache. L'écran l'affiche depuis un objet local.
pub async fn fichier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, String)>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "identite", "verifier");
    let (piece_id, face) = chemin.into_inner();
    let (id, type_mime, cle, empreinte): (Uuid, String, Vec<u8>, String) = sqlx::query_as(
        "SELECT f.id, f.type_mime, f.cle_chiffree, f.empreinte
           FROM iam.piece_identite_fichier f
           JOIN iam.piece_identite p ON p.id = f.piece_id
          WHERE f.piece_id = $1 AND f.face = $2 AND p.etat = 'en_attente'",
    )
    .bind(piece_id)
    .bind(&face)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Pièce introuvable ou déjà effacée.".into()))?;
    let clair = chiffrement::lire(DOSSIER, id, &cle, &empreinte)?;

    audit::log_action(
        pool.get_ref(), Some(admin.id), "identite.consultation", "iam", "piece_identite", Some(piece_id), None,
        Some(serde_json::json!({ "face": face })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Ok()
        .content_type(type_mime)
        .insert_header((header::CACHE_CONTROL, "private, no-store"))
        .insert_header(("X-Content-Type-Options", "nosniff"))
        .insert_header(("Content-Security-Policy", "default-src 'none'; sandbox"))
        .insert_header((header::CONTENT_DISPOSITION, "attachment; filename=\"piece\""))
        .body(clair))
}

#[derive(Deserialize)]
pub struct DecisionRequest {
    pub valider: bool,
    /// Exigé au refus, transmis au membre
    pub motif: Option<String>,
}

/// POST /api/admin/identites/{id}/decision
/// Valide ou refuse une pièce en attente ; un refus sur une pièce déjà validée
/// retire la validation.
pub async fn decider(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "identite", "verifier");
    let id = chemin.into_inner();
    let motif = corps.motif.as_deref().map(str::trim).filter(|m| !m.is_empty());
    if !corps.valider && !motif.is_some_and(|m| (5..=1000).contains(&m.chars().count())) {
        return Err(ApiErreur::Validation("Donnez le motif du refus, en 5 caractères au moins.".into()));
    }

    let mut tx = pool.begin().await?;
    let (membre, etat): (Uuid, String) =
        sqlx::query_as("SELECT utilisateur_id, etat FROM iam.piece_identite WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Pièce introuvable.".into()))?;
    if membre == admin.id {
        return Err(ApiErreur::AccesInterdit("Un autre administrateur doit contrôler votre pièce.".into()));
    }
    if !(etat == "en_attente" || (etat == "validee" && !corps.valider)) {
        return Err(ApiErreur::Conflit("Cette pièce a déjà été traitée.".into()));
    }
    sqlx::query(
        "UPDATE iam.piece_identite SET etat = $2, motif_refus = $3, decide_par = $4, decide_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(if corps.valider { "validee" } else { "refusee" })
    .bind(if corps.valider { None } else { motif })
    .bind(admin.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE iam.utilisateur SET documents_verifie = $2, updated_at = NOW() WHERE id = $1")
        .bind(membre)
        .bind(corps.valider)
        .execute(&mut *tx)
        .await?;
    let fichiers = effacer_lignes(&mut tx, id).await?;
    tx.commit().await?;
    fichiers.iter().for_each(|f| chiffrement::effacer(DOSSIER, *f));

    audit::log_action(
        pool.get_ref(), Some(admin.id),
        if corps.valider { "identite.validee" } else { "identite.refusee" },
        "iam", "piece_identite", Some(id),
        Some(serde_json::json!({ "etat": etat })),
        Some(serde_json::json!({ "motif": motif })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    let (type_notif, message) = match (corps.valider, motif) {
        (true, _) => (
            notification::identite::VALIDEE,
            "Votre identité est validée : un point vert accompagne désormais votre nom. Votre pièce a été effacée.".to_string(),
        ),
        (false, m) => (
            notification::identite::REFUSEE,
            format!("Votre identité n'a pas été validée. Motif : {}", m.unwrap_or_default()),
        ),
    };
    notification::creer_notification(pool.get_ref(), membre, type_notif, &message, Some("/mon-compte/profil?onglet=securite")).await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}
