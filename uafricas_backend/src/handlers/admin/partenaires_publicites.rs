//! Back-office des partenaires (migration 57) : demandes de partenariat des
//! membres, relecture et programmation des publicités du fil.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::partenaire::*;
use crate::services::audit;
use crate::verifier_permission;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn motif_obligatoire(body: &MotifBody) -> Result<String, ApiErreur> {
    body.motif
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_string)
        .ok_or_else(|| ApiErreur::Validation("Indiquez le motif : le demandeur le lira.".into()))
}

async fn journaliser(
    pool: &PgPool,
    admin: &AdminUtilisateur,
    req: &HttpRequest,
    table: &str,
    id: Uuid,
    etat: serde_json::Value,
) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin.id), "UPDATE", "iam", table, Some(id), None, Some(etat), ip.as_deref(), ua.as_deref())
        .await;
}

// ─── GET /api/admin/partenaires/demandes?statut= ─────────────────────────────
pub async fn lister_demandes(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<FiltreStatut>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "voir");
    let statut = query
        .statut
        .as_deref()
        .filter(|s| ["en_attente", "actif", "refuse", "termine"].contains(s));
    let demandes = sqlx::query_as::<_, DemandePartenariatAdmin>(
        "SELECT p.id, p.statut, p.motif_refus, p.type_partenariat, p.description, p.created_at,
                o.id AS organisation_id, o.denomination, o.type_organisation,
                o.description AS description_organisation, o.numero_registre,
                sp.nom AS pays, o.ville, o.adresse, o.email::text AS email, o.telephone,
                o.site_web, o.logo_url, o.document_legal_url,
                (u.prenom || ' ' || u.nom) AS demandeur_nom, u.email::text AS demandeur_email
         FROM iam.partenariat p
         JOIN iam.organisation o ON o.id = p.organisation_id
         LEFT JOIN shared.pays sp ON sp.id = o.pays_id
         LEFT JOIN iam.utilisateur u ON u.id = p.demandeur_id
         WHERE p.demandeur_id IS NOT NULL AND ($1::text IS NULL OR p.statut = $1)
         ORDER BY (p.statut = 'en_attente') DESC, p.created_at DESC
         LIMIT 200",
    )
    .bind(statut)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(demandes))
}

// ─── POST /api/admin/partenaires/demandes/{id}/accepter ──────────────────────
pub async fn accepter_demande(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "modifier");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let organisation_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE iam.partenariat SET statut = 'actif', actif = TRUE, motif_refus = NULL,
                approuve_par = $2, decide_at = NOW(), date_debut = COALESCE(date_debut, CURRENT_DATE),
                updated_at = NOW()
         WHERE id = $1 AND statut IN ('en_attente', 'refuse')
         RETURNING organisation_id",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?;
    let organisation_id =
        organisation_id.ok_or_else(|| ApiErreur::NonTrouve("Demande introuvable ou déjà acceptée".into()))?;
    sqlx::query("UPDATE iam.organisation SET etat = 'actif', updated_at = NOW() WHERE id = $1")
        .bind(organisation_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    journaliser(pool.get_ref(), &admin, &req, "partenariat", id, serde_json::json!({ "statut": "actif" })).await;
    Ok(ok(serde_json::json!({ "id": id, "statut": "actif" })))
}

// ─── POST /api/admin/partenaires/demandes/{id}/refuser ───────────────────────
pub async fn refuser_demande(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "modifier");
    let motif = motif_obligatoire(&body)?;
    let id = chemin.into_inner();
    let res = sqlx::query(
        "UPDATE iam.partenariat SET statut = 'refuse', actif = FALSE, motif_refus = $2,
                approuve_par = $3, decide_at = NOW(), updated_at = NOW()
         WHERE id = $1 AND statut = 'en_attente'",
    )
    .bind(id)
    .bind(&motif)
    .bind(admin.id)
    .execute(pool.get_ref())
    .await?;
    if res.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Demande introuvable ou déjà traitée".into()));
    }
    journaliser(pool.get_ref(), &admin, &req, "partenariat", id, serde_json::json!({ "statut": "refuse", "motif": motif })).await;
    Ok(ok(serde_json::json!({ "id": id, "statut": "refuse" })))
}

// ─── GET /api/admin/publicites?etat= ─────────────────────────────────────────
pub async fn lister_publicites(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<FiltreEtat>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "voir");
    let etat = query
        .etat
        .as_deref()
        .filter(|e| ["en_attente", "approuvee", "refusee", "suspendue", "retiree"].contains(e));
    let publicites = sqlx::query_as::<_, PubliciteRow>(&format!(
        "SELECT {PUBLICITE_COLONNES}
         FROM iam.publicite pub
         JOIN iam.partenariat p ON p.id = pub.partenariat_id
         JOIN iam.organisation o ON o.id = p.organisation_id
         WHERE pub.deleted_at IS NULL AND ($1::text IS NULL OR pub.etat = $1)
         ORDER BY (pub.etat = 'en_attente') DESC, pub.date_debut, pub.created_at DESC
         LIMIT 200"
    ))
    .bind(etat)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(publicites))
}

async fn changer_etat_publicite(
    admin: &AdminUtilisateur,
    pool: &PgPool,
    req: &HttpRequest,
    id: Uuid,
    etat: &str,
    motif: Option<String>,
    depuis: &[&str],
) -> Result<HttpResponse, ApiErreur> {
    let depuis: Vec<String> = depuis.iter().map(|s| s.to_string()).collect();
    let res = sqlx::query(
        "UPDATE iam.publicite SET etat = $2, motif_refus = $3,
                valide_par = $4, valide_at = NOW(), updated_at = NOW()
         WHERE id = $1 AND deleted_at IS NULL AND etat = ANY($5)",
    )
    .bind(id)
    .bind(etat)
    .bind(&motif)
    .bind(admin.id)
    .bind(&depuis)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(ApiErreur::Validation("Cette publicité n'est pas dans un état qui le permet.".into()));
    }
    journaliser(pool, admin, req, "publicite", id, serde_json::json!({ "etat": etat, "motif": motif })).await;
    Ok(ok(serde_json::json!({ "id": id, "etat": etat })))
}

// ─── POST /api/admin/publicites/{id}/approuver ───────────────────────────────
pub async fn approuver_publicite(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "modifier");
    changer_etat_publicite(&admin, pool.get_ref(), &req, chemin.into_inner(), "approuvee", None, &["en_attente", "suspendue"]).await
}

// ─── POST /api/admin/publicites/{id}/refuser ─────────────────────────────────
pub async fn refuser_publicite(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "modifier");
    let motif = motif_obligatoire(&body)?;
    changer_etat_publicite(&admin, pool.get_ref(), &req, chemin.into_inner(), "refusee", Some(motif), &["en_attente"]).await
}

// ─── POST /api/admin/publicites/{id}/suspendre ───────────────────────────────
pub async fn suspendre_publicite(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "utilisateur", "modifier");
    let motif = body.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
    changer_etat_publicite(&admin, pool.get_ref(), &req, chemin.into_inner(), "suspendue", motif, &["approuvee"]).await
}
