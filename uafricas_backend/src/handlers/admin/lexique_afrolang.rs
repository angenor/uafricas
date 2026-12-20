// ════════════════════════════════════════════════════════════════════════════
// Validation du lexique d'Afrolang (migration 70)
//
// Chaque mot est jugé seul, dans sa langue. Un mot déjà publié se retire par la
// même route que le refus : motif exigé, transmis à l'auteur.
//
//   GET  /api/admin/afrolang/lexique
//   POST /api/admin/afrolang/lexique/{id}/valider
//   POST /api/admin/afrolang/lexique/{id}/refuser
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
const LIEN_MES_MOTS: &str = "/afrolang/lexique?onglet=moi";

#[derive(Debug, Deserialize)]
pub struct MotsQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    /// Mot, signification ou auteur
    pub recherche: Option<String>,
    /// Nom ou début de nom : un modérateur ne relit que les langues qu'il connaît
    pub langue: Option<String>,
    /// `en_attente` (défaut), `valide` ou `refuse`
    pub etat: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MotAModerer {
    pub id: Uuid,
    pub signification: String,
    pub langue: String,
    pub mot: String,
    pub prononciation: Option<String>,
    pub exemple: Option<String>,
    pub etat: String,
    pub auteur_id: Option<Uuid>,
    pub auteur_nom: Option<String>,
    pub created_at: DateTime<Utc>,
    pub motif_refus: Option<String>,
    pub decide_at: Option<DateTime<Utc>>,
    pub decide_par_nom: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefuserMotRequest {
    pub motif: String,
}

pub async fn lister_mots(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<MotsQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_une_permission!(admin, [("afrolang_publication", "moderer"), ("afrolang", "modifier")]);

    let etat = match query.etat.as_deref().filter(|e| !e.is_empty()) {
        None => "en_attente",
        Some(e @ ("en_attente" | "valide" | "refuse")) => e,
        Some(autre) => return Err(ApiErreur::Validation(format!("État inconnu : {autre}"))),
    };
    let recherche = query.recherche.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let langue = query.langue.as_deref().map(str::trim).filter(|l| !l.is_empty());
    let pagination = PaginationParams {
        page: query.page,
        par_page: query.par_page,
        tri_par: None,
        tri_dir: None,
    };

    const FILTRE: &str = "
         FROM afrolang.mot_lexique m
         LEFT JOIN iam.utilisateur u ON u.id = m.auteur_id
         LEFT JOIN iam.utilisateur d ON d.id = m.decide_par
        WHERE m.etat = $1
          AND ($2::text IS NULL
               OR starts_with(unaccent(m.langue_norm), unaccent(afrolang.normaliser_terme($2))))
          AND ($3::text IS NULL
               OR POSITION(unaccent(afrolang.normaliser_terme($3)) IN unaccent(
                    m.signification_norm || ' ' || m.mot_norm || ' '
                    || LOWER(COALESCE(u.prenom || ' ' || u.nom, '')))) > 0)";

    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {FILTRE}"))
        .bind(etat)
        .bind(langue)
        .bind(recherche)
        .fetch_one(pool.get_ref())
        .await?;

    // La file se lit du plus ancien au plus récent, l'historique à l'envers.
    let lignes = sqlx::query_as::<_, MotAModerer>(&format!(
        "SELECT m.id, m.signification, m.langue, m.mot, m.prononciation, m.exemple, m.etat,
                m.auteur_id, u.prenom || ' ' || u.nom AS auteur_nom, m.created_at,
                m.motif_refus, m.decide_at, d.prenom || ' ' || d.nom AS decide_par_nom
         {FILTRE}
         ORDER BY CASE WHEN m.etat = 'en_attente' THEN m.created_at END,
                  m.decide_at DESC, m.signification_norm, m.id
         LIMIT $4 OFFSET $5"
    ))
    .bind(etat)
    .bind(langue)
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

pub async fn valider_mot(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_une_permission!(admin, [("afrolang_publication", "moderer"), ("afrolang", "modifier")]);
    let id = path.into_inner();

    let (auteur_id, mot, langue): (Option<Uuid>, String, String) = sqlx::query_as(
        "UPDATE afrolang.mot_lexique
            SET etat = 'valide', decide_par = $2, decide_at = NOW()
          WHERE id = $1 AND etat = 'en_attente'
          RETURNING auteur_id, mot, langue",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Mot introuvable ou déjà examiné".into()))?;

    journaliser(&pool, &req, admin.id, id, "afrolang.lexique.valide", None).await;
    if let Some(auteur_id) = auteur_id {
        notification::creer_notification(
            pool.get_ref(),
            auteur_id,
            notification::afrolang::MOT_VALIDE,
            &format!("Votre mot « {mot} » ({langue}) est publié dans le lexique Afrolang"),
            Some(LIEN_MES_MOTS),
        )
        .await;
    }

    Ok(reponse(id))
}

/// Refuse un mot en attente ou retire un mot publié.
pub async fn refuser_mot(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<RefuserMotRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_une_permission!(admin, [("afrolang_publication", "moderer"), ("afrolang", "modifier")]);
    let id = path.into_inner();

    let motif = body.motif.trim();
    if !(MOTIF_MIN..=MOTIF_MAX).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation(format!(
            "Le motif doit contenir entre {MOTIF_MIN} et {MOTIF_MAX} caractères"
        )));
    }

    let (auteur_id, mot, langue, etait_publie): (Option<Uuid>, String, String, bool) = sqlx::query_as(
        "WITH avant AS (
            SELECT id, etat FROM afrolang.mot_lexique
             WHERE id = $1 AND etat IN ('en_attente', 'valide') FOR UPDATE
         )
         UPDATE afrolang.mot_lexique m
            SET etat = 'refuse', motif_refus = $3, decide_par = $2, decide_at = NOW()
           FROM avant WHERE m.id = avant.id
         RETURNING m.auteur_id, m.mot, m.langue, avant.etat = 'valide'",
    )
    .bind(id)
    .bind(admin.id)
    .bind(motif)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Mot introuvable ou déjà refusé".into()))?;

    let action = if etait_publie { "afrolang.lexique.retire" } else { "afrolang.lexique.refuse" };
    journaliser(&pool, &req, admin.id, id, action, Some(motif)).await;
    if let Some(auteur_id) = auteur_id {
        let issue = if etait_publie { "a été retiré du lexique Afrolang" } else { "n'a pas été retenu" };
        notification::creer_notification(
            pool.get_ref(),
            auteur_id,
            notification::afrolang::MOT_REFUSE,
            &format!("Votre mot « {mot} » ({langue}) {issue}. Motif : {motif}"),
            Some(LIEN_MES_MOTS),
        )
        .await;
    }

    Ok(reponse(id))
}

async fn journaliser(
    pool: &PgPool,
    req: &HttpRequest,
    admin_id: Uuid,
    mot_id: Uuid,
    action: &str,
    motif: Option<&str>,
) {
    audit::log_action(
        pool,
        Some(admin_id),
        action,
        "afrolang",
        "mot_lexique",
        Some(mot_id),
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
