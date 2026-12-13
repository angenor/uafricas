//! Back-office de la Bataille des alliances (feature 017, US7) : alliances,
//! joutes, modération des répliques et versement dans Codimoi. Permission
//! `jeu.gerer` ; toute mutation est auditée (principe VII).

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::Utc;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::jeu_alliance::*;
use crate::services::{audit, jeu_alliance as alliances};
use crate::{verifier_permission, ApiResponse};

#[allow(clippy::too_many_arguments)]
async fn auditer(pool: &PgPool, req: &HttpRequest, admin_id: Uuid, action: &str, table: &str,
                 record_id: Option<Uuid>, avant: Option<serde_json::Value>, apres: Option<serde_json::Value>) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin_id), action, "jeu", table, record_id, avant, apres, ip.as_deref(), ua.as_deref()).await;
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ─── Alliances ───────────────────────────────────────────────────────────────

fn valider_alliance(b: &AllianceRequest) -> Result<(String, String, String, Option<String>), ApiErreur> {
    let (a, bb, d) = (b.peuple_a.trim().to_string(), b.peuple_b.trim().to_string(), b.description.trim().to_string());
    if a.is_empty() || bb.is_empty() || a.chars().count() > 80 || bb.chars().count() > 80 {
        return Err(ApiErreur::Validation("Les deux peuples sont obligatoires (80 caractères au plus)".into()));
    }
    if a.to_lowercase() == bb.to_lowercase() {
        return Err(ApiErreur::Validation("Une alliance unit deux peuples différents".into()));
    }
    if d.is_empty() {
        return Err(ApiErreur::Validation("Décrivez l'alliance".into()));
    }
    let pays = b.pays.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(|p| p.chars().take(200).collect());
    Ok((a, bb, d, pays))
}

/// GET /api/admin/jeu/alliances
pub async fn lister_alliances(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, AllianceRow>(
        "SELECT id, peuple_a, peuple_b, description, pays, created_at FROM jeu.alliance
          WHERE deleted_at IS NULL ORDER BY peuple_a, peuple_b",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

/// POST /api/admin/jeu/alliances
pub async fn creer_alliance(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<AllianceRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (a, b, d, pays) = valider_alliance(&body)?;
    let alliance = sqlx::query_as::<_, AllianceRow>(
        "INSERT INTO jeu.alliance (peuple_a, peuple_b, description, pays, cree_par) VALUES ($1, $2, $3, $4, $5)
         RETURNING id, peuple_a, peuple_b, description, pays, created_at",
    )
    .bind(&a).bind(&b).bind(&d).bind(&pays).bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "ALLIANCE_CREEE", "alliance", Some(alliance.id), None, serde_json::to_value(&alliance).ok()).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(alliance), error: None }))
}

/// PUT /api/admin/jeu/alliances/{id}
pub async fn modifier_alliance(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, body: web::Json<AllianceRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let (a, b, d, pays) = valider_alliance(&body)?;
    let alliance = sqlx::query_as::<_, AllianceRow>(
        "UPDATE jeu.alliance SET peuple_a = $2, peuple_b = $3, description = $4, pays = $5, updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, peuple_a, peuple_b, description, pays, created_at",
    )
    .bind(id).bind(&a).bind(&b).bind(&d).bind(&pays)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Alliance introuvable".into()))?;
    auditer(pool.get_ref(), &req, admin.id, "ALLIANCE_MODIFIEE", "alliance", Some(id), None, serde_json::to_value(&alliance).ok()).await;
    Ok(ok(alliance))
}

/// DELETE /api/admin/jeu/alliances/{id} : refusé si une joute publiée existe.
pub async fn supprimer_alliance(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let publiee: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.joute WHERE alliance_id = $1 AND etat = 'publiee' AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool.get_ref())
    .await?;
    if publiee {
        return Err(ApiErreur::Conflit("Cette alliance porte une joute publiée".into()));
    }
    sqlx::query("UPDATE jeu.alliance SET deleted_at = NOW() WHERE id = $1").bind(id).execute(pool.get_ref()).await?;
    auditer(pool.get_ref(), &req, admin.id, "ALLIANCE_SUPPRIMEE", "alliance", Some(id), None, None).await;
    Ok(ok(serde_json::json!({ "id": id })))
}

// ─── Joutes ──────────────────────────────────────────────────────────────────

fn valider_joute(b: &JouteRequest) -> Result<(String, i16, Vec<String>), ApiErreur> {
    let titre = b.titre.trim().to_string();
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    let duree = b.duree_manche_heures.unwrap_or(24);
    if !(12..=72).contains(&duree) {
        return Err(ApiErreur::Validation("Une manche dure de 12 à 72 heures".into()));
    }
    let defis: Vec<String> = b.defis.iter().map(|d| d.trim().to_string()).collect();
    if defis.len() != alliances::NOMBRE_MANCHES as usize || defis.iter().any(String::is_empty) {
        return Err(ApiErreur::Validation("Rédigez un défi pour chacune des trois manches".into()));
    }
    Ok((titre, duree, defis))
}

/// GET /api/admin/jeu/joutes
pub async fn lister_joutes(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, JouteAdmin>(
        "SELECT j.id, j.titre, a.peuple_a, a.peuple_b, j.ouverture_at, j.duree_manche_heures, j.etat,
                j.vainqueur::text, j.close_at,
                (SELECT COUNT(*) FROM jeu.replique r JOIN jeu.manche_joute m ON m.id = r.manche_id
                  WHERE m.joute_id = j.id AND r.etat = 'en_attente') AS en_attente,
                (SELECT COUNT(*) FROM jeu.replique r JOIN jeu.manche_joute m ON m.id = r.manche_id
                  WHERE m.joute_id = j.id AND r.etat = 'publiee') AS publiees
           FROM jeu.joute j JOIN jeu.alliance a ON a.id = j.alliance_id
          WHERE j.deleted_at IS NULL ORDER BY j.ouverture_at DESC",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

async fn detail_admin(pool: &PgPool, id: Uuid) -> Result<JouteAdminDetail, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let joute = alliances::charger_joute(&mut conn, id).await?.ok_or_else(|| ApiErreur::NonTrouve("Joute introuvable".into()))?;
    let alliance = alliances::charger_alliance(&mut conn, joute.alliance_id).await?;
    let defis: Vec<String> = sqlx::query_scalar("SELECT defi FROM jeu.manche_joute WHERE joute_id = $1 ORDER BY numero")
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(JouteAdminDetail { joute, alliance, defis })
}

/// GET /api/admin/jeu/joutes/{id}
pub async fn obtenir_joute(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    alliances::resoudre_joute(pool.get_ref(), id).await?;
    Ok(ok(detail_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/joutes : un brouillon et ses trois manches.
pub async fn creer_joute(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<JouteRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (titre, duree, defis) = valider_joute(&body)?;
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.joute (alliance_id, titre, ouverture_at, duree_manche_heures, cree_par)
         SELECT $1, $2, $3, $4, $5 FROM jeu.alliance WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(body.alliance_id).bind(&titre).bind(body.ouverture_at).bind(duree).bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Alliance introuvable".into()))?;
    for (i, defi) in defis.iter().enumerate() {
        sqlx::query("INSERT INTO jeu.manche_joute (joute_id, numero, defi) VALUES ($1, $2, $3)")
            .bind(id).bind((i + 1) as i16).bind(defi)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "JOUTE_CREEE", "joute", Some(id), None,
        Some(serde_json::json!({ "titre": titre, "ouverture_at": body.ouverture_at, "duree": duree, "defis": defis }))).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(detail_admin(pool.get_ref(), id).await?), error: None }))
}

/// PUT /api/admin/jeu/joutes/{id} : seulement tant que la joute n'est pas ouverte.
pub async fn modifier_joute(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, body: web::Json<JouteRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let avant = detail_admin(pool.get_ref(), id).await?;
    if avant.joute.etat == "publiee" && avant.joute.ouverture_at <= Utc::now() {
        return Err(ApiErreur::Conflit("Une joute ouverte ne se modifie plus".into()));
    }
    let (titre, duree, defis) = valider_joute(&body)?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE jeu.joute SET alliance_id = $2, titre = $3, ouverture_at = $4, duree_manche_heures = $5, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id).bind(body.alliance_id).bind(&titre).bind(body.ouverture_at).bind(duree)
    .execute(&mut *tx)
    .await?;
    for (i, defi) in defis.iter().enumerate() {
        sqlx::query("UPDATE jeu.manche_joute SET defi = $3 WHERE joute_id = $1 AND numero = $2")
            .bind(id).bind((i + 1) as i16).bind(defi)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "JOUTE_MODIFIEE", "joute", Some(id),
        serde_json::to_value(&avant).ok(), Some(serde_json::json!({ "titre": titre, "defis": defis }))).await;
    Ok(ok(detail_admin(pool.get_ref(), id).await?))
}

async fn changer_etat_joute(admin: &AdminUtilisateur, req: &HttpRequest, pool: &PgPool, id: Uuid, depuis: &str, vers: &str, action: &str) -> Result<HttpResponse, ApiErreur> {
    let fait = sqlx::query("UPDATE jeu.joute SET etat = $3, updated_at = NOW() WHERE id = $1 AND etat = $2 AND deleted_at IS NULL")
        .bind(id).bind(depuis).bind(vers)
        .execute(pool)
        .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::Conflit(format!("La joute n'est pas à l'état « {depuis} »")));
    }
    auditer(pool, req, admin.id, action, "joute", Some(id), Some(serde_json::json!({ "etat": depuis })), Some(serde_json::json!({ "etat": vers }))).await;
    Ok(ok(detail_admin(pool, id).await?))
}

/// POST /api/admin/jeu/joutes/{id}/publier
pub async fn publier_joute(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    changer_etat_joute(&admin, &req, pool.get_ref(), chemin.into_inner(), "brouillon", "publiee", "JOUTE_PUBLIEE").await
}

/// POST /api/admin/jeu/joutes/{id}/annuler
pub async fn annuler_joute(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    changer_etat_joute(&admin, &req, pool.get_ref(), chemin.into_inner(), "publiee", "annulee", "JOUTE_ANNULEE").await
}

// ─── Modération des répliques ────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct RepliquesQuery {
    pub etat: Option<String>,
    pub joute_id: Option<Uuid>,
}

/// GET /api/admin/jeu/repliques?etat=en_attente&joute_id=
pub async fn lister_repliques(admin: AdminUtilisateur, pool: web::Data<PgPool>, query: web::Query<RepliquesQuery>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, RepliqueModeration>(
        "SELECT r.id, j.id AS joute_id, j.titre AS joute, m.numero, r.camp::text AS camp,
                CASE r.camp WHEN 'a' THEN a.peuple_a ELSE a.peuple_b END AS peuple,
                TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')) AS auteur,
                r.texte, r.audio_url, r.etat, r.motif_rejet, r.nombre_signalements, r.voix,
                (m.replique_gagnante_id = r.id) IS TRUE AS gagnante, r.codimoi_id, r.created_at
           FROM jeu.replique r
           JOIN jeu.manche_joute m ON m.id = r.manche_id
           JOIN jeu.joute j ON j.id = m.joute_id
           JOIN jeu.alliance a ON a.id = j.alliance_id
           JOIN iam.utilisateur u ON u.id = r.auteur_id
          WHERE ($1::text IS NULL OR r.etat = $1) AND ($2::uuid IS NULL OR j.id = $2)
          ORDER BY r.created_at LIMIT 200",
    )
    .bind(query.etat.as_deref().filter(|e| !e.is_empty()))
    .bind(query.joute_id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

async fn moderer(admin: &AdminUtilisateur, req: &HttpRequest, pool: &PgPool, id: Uuid, depuis: &[&str], vers: &str, motif: Option<&str>, action: &str) -> Result<HttpResponse, ApiErreur> {
    let fait = sqlx::query(
        "UPDATE jeu.replique SET etat = $2, motif_rejet = $3, modere_par = $4, modere_at = NOW(),
                nombre_signalements = CASE WHEN $2 = 'publiee' THEN 0 ELSE nombre_signalements END
          WHERE id = $1 AND etat = ANY($5)",
    )
    .bind(id).bind(vers).bind(motif).bind(admin.id).bind(depuis.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    .execute(pool)
    .await;
    match fait {
        Ok(r) if r.rows_affected() == 1 => {}
        Ok(_) => return Err(ApiErreur::Conflit("Cette réplique n'est pas dans un état modérable".into())),
        // Rétablir une réplique alors que l'auteur en a publié une autre entre-temps.
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(ApiErreur::Conflit("L'auteur a déjà une autre réplique active dans cette manche".into()));
        }
        Err(e) => return Err(e.into()),
    }
    auditer(pool, req, admin.id, action, "replique", Some(id), None, Some(serde_json::json!({ "etat": vers, "motif": motif }))).await;
    Ok(ok(serde_json::json!({ "id": id, "etat": vers })))
}

/// POST /api/admin/jeu/repliques/{id}/accepter
pub async fn accepter(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    moderer(&admin, &req, pool.get_ref(), chemin.into_inner(), &["en_attente"], "publiee", None, "REPLIQUE_ACCEPTEE").await
}

/// POST /api/admin/jeu/repliques/{id}/rejeter
pub async fn rejeter(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, body: web::Json<RejetRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let motif = body.motif.trim();
    if motif.is_empty() {
        return Err(ApiErreur::Validation("Le motif du rejet est obligatoire".into()));
    }
    moderer(&admin, &req, pool.get_ref(), chemin.into_inner(), &["en_attente", "publiee", "suspendue"], "rejetee", Some(motif), "REPLIQUE_REJETEE").await
}

/// POST /api/admin/jeu/repliques/{id}/retablir
pub async fn retablir(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    moderer(&admin, &req, pool.get_ref(), chemin.into_inner(), &["suspendue"], "publiee", None, "REPLIQUE_RETABLIE").await
}

/// POST /api/admin/jeu/repliques/{id}/verser-codimoi
pub async fn verser_codimoi(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let codimoi_id = alliances::verser_codimoi(pool.get_ref(), id).await?;
    auditer(pool.get_ref(), &req, admin.id, "REPLIQUE_VERSEE_CODIMOI", "replique", Some(id), None, Some(serde_json::json!({ "codimoi_id": codimoi_id }))).await;
    Ok(ok(serde_json::json!({ "codimoi_id": codimoi_id })))
}
