// ════════════════════════════════════════════════════════════════════════════
// Handlers : la cloche (fil v2, étape 10, note partie 14)
// ════════════════════════════════════════════════════════════════════════════
//
// Une seule liste pour les trois magasins existants, sans en créer un
// quatrième : `arbre_genealogique.notifications` (générique), `social.notification`
// (demandes d'amitié) et `retrouve_amis.notification_retrouve` (Africonnect).
// Le rangement en Jeu, Amis, Applications est la fonction SQL
// `arbre_genealogique.famille_notification` ; une famille coupée dans les
// réglages n'est ni montrée ni comptée ; « Plus tard » la fait revenir 24 h
// après, non lue.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::ApiResponse;

fn membre(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| ApiErreur::NonAutorise("Token manquant".into()))?;
    let token = crate::jwt::extraire_token_du_header(header)?;
    let jwt = req
        .app_data::<web::Data<crate::config::JwtConfig>>()
        .ok_or_else(|| ApiErreur::BaseDeDonnees("Config JWT manquante".into()))?;
    let claims = crate::jwt::valider_token(token, &jwt.secret)?;
    claims.sub.parse::<Uuid>().map_err(|_| ApiErreur::NonAutorise("ID invalide".into()))
}

/// Les trois magasins réunis, sans ce qui est remis à plus tard ni ce que le
/// membre a coupé. `$1` = le membre.
const VISIBLES: &str = "
    WITH toutes AS (
        SELECT n.id, 'arbre'::text AS source, n.type AS type_, n.message, n.lien_action, n.lu,
               GREATEST(n.created_at, COALESCE(n.reporte_a, n.created_at)) AS quand,
               n.acteur_id, NULL::uuid AS demande_id, n.reporte_a
          FROM arbre_genealogique.notifications n WHERE n.destinataire_id = $1
        UNION ALL
        SELECT s.id, 'amitie', s.type::text, NULL, NULL, s.lu,
               GREATEST(s.created_at, COALESCE(s.reporte_a, s.created_at)),
               s.acteur_id, s.demande_id, s.reporte_a
          FROM social.notification s WHERE s.destinataire_id = $1
        UNION ALL
        SELECT a.id, 'africonnect', a.type::text, NULL,
               CASE WHEN a.correspondance_id IS NULL THEN '/retrouve-amis/correspondances'
                    ELSE '/retrouve-amis/correspondances/' || a.correspondance_id END,
               a.lu, a.created_at, NULL, NULL, NULL
          FROM retrouve_amis.notification_retrouve a WHERE a.utilisateur_id = $1
    ), visibles AS (
        SELECT t.*, arbre_genealogique.famille_notification(t.type_) AS famille
          FROM toutes t
         WHERE t.reporte_a IS NULL OR t.reporte_a <= NOW()
    )
    SELECT v.* FROM visibles v WHERE social.notification_recue($1, v.famille)";

#[derive(sqlx::FromRow)]
struct Ligne {
    id: Uuid,
    source: String,
    type_: String,
    message: Option<String>,
    lien_action: Option<String>,
    lu: bool,
    quand: DateTime<Utc>,
    famille: String,
    demande_id: Option<Uuid>,
    demande_en_attente: Option<bool>,
    acteur_id: Option<Uuid>,
    acteur_prenom: Option<String>,
    acteur_nom: Option<String>,
    acteur_photo: Option<String>,
}

#[derive(Serialize)]
struct Acteur {
    id: Uuid,
    prenom: String,
    nom: String,
    photo_url: Option<String>,
}

#[derive(Serialize)]
struct Notification {
    id: Uuid,
    source: String,
    #[serde(rename = "type")]
    type_: String,
    famille: String,
    message: Option<String>,
    lien_action: Option<String>,
    lu: bool,
    quand: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    acteur: Option<Acteur>,
    #[serde(skip_serializing_if = "Option::is_none")]
    demande_id: Option<Uuid>,
    /// Une demande d'amitié encore à trancher : « Accepter » a un sens.
    demande_en_attente: bool,
}

#[derive(Deserialize)]
pub struct Filtres {
    pub filtre: Option<String>,
    pub page: Option<i64>,
}

const PAR_PAGE: i64 = 30;

/// GET /api/notifications/cloche?filtre=tout|non_lues|jeu|amis|applications&page=
pub async fn lister(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<Filtres>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let filtre = q.filtre.as_deref().unwrap_or("tout");
    if !["tout", "non_lues", "jeu", "amis", "applications"].contains(&filtre) {
        return Err(ApiErreur::Validation("Filtre inconnu".into()));
    }
    let page = q.page.unwrap_or(1).clamp(1, 1000);
    let sql = format!(
        "SELECT x.id, x.source, x.type_, x.message, x.lien_action, x.lu, x.quand, x.famille, x.demande_id,
                (d.statut::text = 'en_attente') AS demande_en_attente,
                u.id AS acteur_id, u.prenom AS acteur_prenom, u.nom AS acteur_nom, u.photo_url AS acteur_photo
           FROM ({VISIBLES}) x
           LEFT JOIN iam.utilisateur u ON u.id = x.acteur_id AND u.deleted_at IS NULL
           LEFT JOIN social.demande_amitie d ON d.id = x.demande_id
          WHERE $2 = 'tout' OR ($2 = 'non_lues' AND NOT x.lu) OR x.famille = $2
          ORDER BY x.quand DESC, x.id
          LIMIT $3 OFFSET $4"
    );
    let lignes: Vec<Ligne> = sqlx::query_as(&sql)
        .bind(moi)
        .bind(filtre)
        .bind(PAR_PAGE + 1)
        .bind((page - 1) * PAR_PAGE)
        .fetch_all(pool.get_ref())
        .await?;
    let suite = lignes.len() as i64 > PAR_PAGE;
    let notifications: Vec<Notification> = lignes
        .into_iter()
        .take(PAR_PAGE as usize)
        .map(|l| Notification {
            id: l.id,
            source: l.source,
            type_: l.type_,
            famille: l.famille,
            message: l.message,
            lien_action: l.lien_action,
            lu: l.lu,
            quand: l.quand,
            acteur: l.acteur_id.map(|id| Acteur {
                id,
                prenom: l.acteur_prenom.unwrap_or_default(),
                nom: l.acteur_nom.unwrap_or_default(),
                photo_url: l.acteur_photo,
            }),
            demande_id: l.demande_id,
            demande_en_attente: l.demande_en_attente.unwrap_or(false),
        })
        .collect();
    let non_lues = compter(pool.get_ref(), moi).await?;
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(json!({ "notifications": notifications, "non_lues": non_lues, "suite": suite })),
        error: None,
    }))
}

/// Non lues des trois magasins, réglages et « Plus tard » compris.
pub async fn compter(pool: &PgPool, moi: Uuid) -> Result<i64, ApiErreur> {
    let sql = format!("SELECT COUNT(*) FROM ({VISIBLES}) x WHERE NOT x.lu");
    Ok(sqlx::query_scalar(&sql).bind(moi).fetch_one(pool).await?)
}

/// GET /api/notifications/cloche/compteur
pub async fn compteur(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let n = compter(pool.get_ref(), moi).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "non_lues": n })), error: None }))
}

/// POST /api/notifications/cloche/{source}/{id}/lire
pub async fn lire(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let (source, id) = chemin.into_inner();
    let sql = match source.as_str() {
        "arbre" => "UPDATE arbre_genealogique.notifications SET lu = TRUE WHERE id = $1 AND destinataire_id = $2",
        "amitie" => "UPDATE social.notification SET lu = TRUE WHERE id = $1 AND destinataire_id = $2",
        "africonnect" => "UPDATE retrouve_amis.notification_retrouve SET lu = TRUE WHERE id = $1 AND utilisateur_id = $2",
        _ => return Err(ApiErreur::NonTrouve("Notification introuvable".into())),
    };
    sqlx::query(sql).bind(id).bind(moi).execute(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "lu": true })), error: None }))
}

/// POST /api/notifications/cloche/{source}/{id}/plus-tard : revient dans 24 h, non lue.
pub async fn plus_tard(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let (source, id) = chemin.into_inner();
    let sql = match source.as_str() {
        "arbre" => "UPDATE arbre_genealogique.notifications SET reporte_a = NOW() + INTERVAL '24 hours', lu = FALSE
                     WHERE id = $1 AND destinataire_id = $2",
        "amitie" => "UPDATE social.notification SET reporte_a = NOW() + INTERVAL '24 hours', lu = FALSE
                      WHERE id = $1 AND destinataire_id = $2",
        _ => return Err(ApiErreur::NonTrouve("Notification introuvable".into())),
    };
    let r = sqlx::query(sql).bind(id).bind(moi).execute(pool.get_ref()).await?;
    if r.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Notification introuvable".into()));
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "reporte": true })), error: None }))
}

/// POST /api/notifications/cloche/tout-lire
pub async fn tout_lire(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let mut tx = pool.begin().await?;
    for sql in [
        "UPDATE arbre_genealogique.notifications SET lu = TRUE
          WHERE destinataire_id = $1 AND NOT lu AND (reporte_a IS NULL OR reporte_a <= NOW())",
        "UPDATE social.notification SET lu = TRUE
          WHERE destinataire_id = $1 AND NOT lu AND (reporte_a IS NULL OR reporte_a <= NOW())",
        "UPDATE retrouve_amis.notification_retrouve SET lu = TRUE WHERE utilisateur_id = $1 AND NOT lu",
    ] {
        sqlx::query(sql).bind(moi).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "non_lues": 0 })), error: None }))
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Reglages {
    pub jeu: bool,
    pub amis: bool,
    pub applications: bool,
    pub courriel: bool,
}

/// GET /api/notifications/reglages : sans ligne, tout est reçu et aucun e-mail.
pub async fn reglages(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let r: Option<Reglages> = sqlx::query_as(
        "SELECT jeu, amis, applications, courriel FROM social.reglage_notification WHERE membre_id = $1",
    )
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?;
    let r = r.unwrap_or(Reglages { jeu: true, amis: true, applications: true, courriel: false });
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(r), error: None }))
}

/// PUT /api/notifications/reglages
pub async fn modifier_reglages(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<Reglages>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre(&req)?;
    let r = corps.into_inner();
    sqlx::query(
        "INSERT INTO social.reglage_notification (membre_id, jeu, amis, applications, courriel)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (membre_id) DO UPDATE
            SET jeu = EXCLUDED.jeu, amis = EXCLUDED.amis, applications = EXCLUDED.applications,
                courriel = EXCLUDED.courriel, modifie_le = NOW()",
    )
    .bind(moi)
    .bind(r.jeu)
    .bind(r.amis)
    .bind(r.applications)
    .bind(r.courriel)
    .execute(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(r), error: None }))
}
