// ════════════════════════════════════════════════════════════════════════════
// Handlers : Notifications et doublons
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::notification::*;
use crate::services::audit;
use crate::ApiResponse;

fn extraire_utilisateur_id(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let header = req.headers().get("Authorization").and_then(|h| h.to_str().ok())
        .ok_or_else(|| ApiErreur::NonAutorise("Token manquant".into()))?;
    let token = crate::jwt::extraire_token_du_header(header)?;
    let jwt_config = req.app_data::<web::Data<crate::config::JwtConfig>>()
        .ok_or_else(|| ApiErreur::BaseDeDonnees("Config JWT manquante".into()))?;
    let claims = crate::jwt::valider_token(token, &jwt_config.secret)?;
    claims.sub.parse::<Uuid>().map_err(|_| ApiErreur::NonAutorise("ID invalide".into()))
}

// GET /api/notifications/compteur
pub async fn compteur_notifications(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    // Même compte que la cloche : trois magasins, réglages et « Plus tard » compris.
    let nb = crate::handlers::cloche::compter(pool.get_ref(), uid).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"non_lues": nb})), error: None }))
}

/// Filtres de `GET /api/notifications`.
///
/// `type` et `page` étaient déjà ENVOYÉS par le client (`useNotifications`)
/// mais le handler les ignorait : la liste renvoyait toujours les 50 dernières.
/// Un filtre qui ne filtre pas et une pagination qui repagine la même page sont
/// pires qu'absents : l'interface promet ce que le serveur ne fait pas.
#[derive(Debug, serde::Deserialize)]
pub struct NotificationsQuery {
    pub page: Option<i64>,
    #[serde(rename = "type")]
    pub type_: Option<String>,
}

// GET /api/notifications
pub async fn lister_notifications(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    params: web::Query<NotificationsQuery>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;

    const PAR_PAGE: i64 = 50;
    let page = params.page.unwrap_or(1).max(1);
    let offset = (page - 1) * PAR_PAGE;

    // Le type est comparé tel quel : la colonne est un VARCHAR libre (cette
    // table est la table générique de fait de la plateforme), un type inconnu
    // renvoie donc une liste vide plutôt qu'une erreur.
    let type_filtre = params
        .type_
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty());

    let notifs = sqlx::query_as::<_, NotificationRow>(
        "SELECT id, destinataire_id, type AS type_, message, lien_action, lu, created_at
         FROM arbre_genealogique.notifications
         WHERE destinataire_id = $1
           AND ($2::text IS NULL OR type = $2)
         ORDER BY created_at DESC
         LIMIT $3 OFFSET $4")
    .bind(uid)
    .bind(type_filtre)
    .bind(PAR_PAGE)
    .bind(offset)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(notifs), error: None }))
}

// POST /api/notifications/{id}/lire
pub async fn marquer_lue(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    sqlx::query("UPDATE arbre_genealogique.notifications SET lu = TRUE WHERE id = $1 AND destinataire_id = $2")
        .bind(id).bind(uid).execute(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"message": "Notification marquée comme lue"})), error: None }))
}

// POST /api/notifications/tout-lire
pub async fn tout_marquer_lu(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let result = sqlx::query("UPDATE arbre_genealogique.notifications SET lu = TRUE WHERE destinataire_id = $1 AND lu = FALSE")
        .bind(uid).execute(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"nb_marquees": result.rows_affected()})), error: None }))
}

// GET /api/arbre/doublons
pub async fn detecter_doublons(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;

    let arbre_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM arbre_genealogique.arbres WHERE utilisateur_id = $1 AND deleted_at IS NULL")
        .bind(uid).fetch_optional(pool.get_ref()).await?;
    let Some(arbre_id) = arbre_id else {
        return Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"doublons": [], "total": 0})), error: None }));
    };

    // Comparer les personnes du même arbre entre elles via pg_trgm
    let doublons: Vec<(Uuid, String, Option<String>, Option<i16>, Option<String>, Uuid, String, Option<String>, Option<i16>, Option<String>, f64)> = sqlx::query_as(
        "SELECT p1.id, p1.nom, p1.prenoms, p1.naissance_annee, p1.naissance_lieu,
                p2.id, p2.nom, p2.prenoms, p2.naissance_annee, p2.naissance_lieu,
                (0.50 * similarity(p1.nom_normalise, p2.nom_normalise)
                 + 0.30 * COALESCE(similarity(p1.prenoms_normalise, p2.prenoms_normalise), 0.0)
                 + 0.20 * CASE
                    WHEN p1.naissance_annee IS NULL OR p2.naissance_annee IS NULL THEN 0.4
                    ELSE EXP(-POWER(p1.naissance_annee - p2.naissance_annee, 2) / 50.0)
                  END
                ) AS score
         FROM arbre_genealogique.personnes p1
         JOIN arbre_genealogique.rattachements r1 ON r1.personne_id = p1.id AND r1.arbre_id = $1 AND r1.deleted_at IS NULL
         JOIN arbre_genealogique.personnes p2 ON p2.id > p1.id
         JOIN arbre_genealogique.rattachements r2 ON r2.personne_id = p2.id AND r2.arbre_id = $1 AND r2.deleted_at IS NULL
         WHERE p1.deleted_at IS NULL AND p2.deleted_at IS NULL
           AND p1.nom_normalise IS NOT NULL AND p2.nom_normalise IS NOT NULL
           AND p1.nom_normalise % p2.nom_normalise
           AND NOT EXISTS (
               SELECT 1 FROM arbre_genealogique.doublons_ignores di
               WHERE di.arbre_id = $1
                 AND LEAST(di.personne_a_id, di.personne_b_id) = LEAST(p1.id, p2.id)
                 AND GREATEST(di.personne_a_id, di.personne_b_id) = GREATEST(p1.id, p2.id)
           )
         AND (0.50 * similarity(p1.nom_normalise, p2.nom_normalise)
                 + 0.30 * COALESCE(similarity(p1.prenoms_normalise, p2.prenoms_normalise), 0.0)
                 + 0.20 * CASE
                    WHEN p1.naissance_annee IS NULL OR p2.naissance_annee IS NULL THEN 0.4
                    ELSE EXP(-POWER(p1.naissance_annee - p2.naissance_annee, 2) / 50.0)
                  END) >= 0.70
         ORDER BY score DESC
         LIMIT 20",
    ).bind(arbre_id).fetch_all(pool.get_ref()).await?;

    let resultats: Vec<serde_json::Value> = doublons.into_iter().map(|(a_id, a_nom, a_pre, a_an, a_lieu, b_id, b_nom, b_pre, b_an, b_lieu, score)| {
        json!({
            "personne_a": {"id": a_id, "nom": a_nom, "prenoms": a_pre, "naissance_annee": a_an, "naissance_lieu": a_lieu},
            "personne_b": {"id": b_id, "nom": b_nom, "prenoms": b_pre, "naissance_annee": b_an, "naissance_lieu": b_lieu},
            "score": score
        })
    }).collect();

    let total = resultats.len();
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"doublons": resultats, "total": total})), error: None }))
}

// POST /api/arbre/doublons/ignorer
pub async fn ignorer_doublon(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<IgnorerDoublonDto>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let arbre_id: Uuid = sqlx::query_scalar("SELECT id FROM arbre_genealogique.arbres WHERE utilisateur_id = $1 AND deleted_at IS NULL")
        .bind(uid).fetch_one(pool.get_ref()).await?;

    sqlx::query("INSERT INTO arbre_genealogique.doublons_ignores (arbre_id, personne_a_id, personne_b_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(arbre_id).bind(body.personne_a_id).bind(body.personne_b_id).execute(pool.get_ref()).await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"message": "Doublon ignoré"})), error: None }))
}

// POST /api/arbre/doublons/fusionner
pub async fn fusionner_doublons(req: HttpRequest, pool: web::Data<PgPool>, upload_dir: web::Data<String>, body: web::Json<FusionDoublonDto>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    if body.personne_a_garder_id == body.personne_a_supprimer_id {
        return Err(ApiErreur::Validation("Choisissez deux personnes différentes".into()));
    }
    if body.nom.trim().is_empty() {
        return Err(ApiErreur::Validation("Le nom est obligatoire".into()));
    }
    if matches!((body.naissance_annee, body.deces_annee), (Some(n), Some(d)) if d < n) {
        return Err(ApiErreur::Validation("La date de décès ne peut pas être antérieure à la date de naissance".into()));
    }

    let mut tx = pool.begin().await?;

    // 1. Les deux personnes doivent être dans l'arbre du membre, avant toute écriture
    let mut rattachements = Vec::with_capacity(2);
    for personne_id in [body.personne_a_garder_id, body.personne_a_supprimer_id] {
        let r: Option<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT r.id, r.arbre_id FROM arbre_genealogique.rattachements r
             JOIN arbre_genealogique.arbres a ON a.id = r.arbre_id
             WHERE r.personne_id = $1 AND a.utilisateur_id = $2 AND r.deleted_at IS NULL
             FOR UPDATE OF r",
        ).bind(personne_id).bind(uid).fetch_optional(&mut *tx).await?;
        rattachements.push(r.ok_or_else(|| ApiErreur::AccesInterdit("Cette personne ne fait pas partie de votre arbre".into()))?);
    }
    let ((ratt_garder, arbre_id), (ratt_supprimer, _)) = (rattachements[0], rattachements[1]);

    // 2. Mettre à jour la personne gardée avec les champs choisis. Sans photo, elle prend celle du doublon.
    sqlx::query(
        "UPDATE arbre_genealogique.personnes p SET
            nom = $1, prenoms = $2, genre = $3,
            naissance_annee = $4, naissance_mois = $5, naissance_jour = $6, naissance_lieu = $7,
            deces_annee = $8, deces_mois = $9, deces_jour = $10, deces_lieu = $11,
            visible_matching = p.visible_matching AND d.visible_matching,
            photo_url = COALESCE(p.photo_url, d.photo_url), updated_at = NOW()
         FROM arbre_genealogique.personnes d
         WHERE p.id = $12 AND d.id = $13",
    )
    .bind(body.nom.trim()).bind(&body.prenoms).bind(&body.genre)
    .bind(body.naissance_annee).bind(body.naissance_mois).bind(body.naissance_jour).bind(&body.naissance_lieu)
    .bind(body.deces_annee).bind(body.deces_mois).bind(body.deces_jour).bind(&body.deces_lieu)
    .bind(body.personne_a_garder_id).bind(body.personne_a_supprimer_id)
    .execute(&mut *tx).await?;
    crate::services::matching::actualiser_nom_compare(&mut tx, body.personne_a_garder_id).await?;

    // 3. Reprendre les liens du doublon, sans relier la personne gardée à elle-même ni
    //    doubler un lien qu'elle a déjà. Un couple reste rangé dans l'ordre des identifiants.
    let liens: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT rattachement_source_id, rattachement_cible_id, type_lien FROM arbre_genealogique.liens_familiaux
         WHERE deleted_at IS NULL AND $1 IN (rattachement_source_id, rattachement_cible_id)",
    ).bind(ratt_supprimer).fetch_all(&mut *tx).await?;
    for (source, cible, type_lien) in liens {
        let repris = |r: Uuid| if r == ratt_supprimer { ratt_garder } else { r };
        let (mut source, mut cible) = (repris(source), repris(cible));
        if source == cible {
            continue;
        }
        if type_lien == "conjoint" && source > cible {
            std::mem::swap(&mut source, &mut cible);
        }
        sqlx::query(
            "INSERT INTO arbre_genealogique.liens_familiaux (arbre_id, rattachement_source_id, rattachement_cible_id, type_lien)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT ON CONSTRAINT uq_lien_familial DO UPDATE SET deleted_at = NULL",
        ).bind(arbre_id).bind(source).bind(cible).bind(&type_lien).execute(&mut *tx).await?;
    }

    // 4. Les documents du coffre suivent la personne gardée, puis le doublon est effacé.
    sqlx::query("UPDATE coffre.document SET personne_id = $1 WHERE personne_id = $2")
        .bind(body.personne_a_garder_id).bind(body.personne_a_supprimer_id).execute(&mut *tx).await?;
    let photos = crate::services::effacement_arbre::effacer_rattachements(&mut tx, &[ratt_supprimer]).await?;

    // 5. Fusionner un grand-parent et son petit-enfant ferait une boucle : on refuse tout.
    let boucle: bool = sqlx::query_scalar(
        "WITH RECURSIVE ancetres AS (
             SELECT rattachement_source_id AS id FROM arbre_genealogique.liens_familiaux
             WHERE rattachement_cible_id = $1 AND type_lien IN ('pere', 'mere', 'parent') AND deleted_at IS NULL
             UNION
             SELECT lf.rattachement_source_id FROM arbre_genealogique.liens_familiaux lf
             JOIN ancetres a ON lf.rattachement_cible_id = a.id
             WHERE lf.type_lien IN ('pere', 'mere', 'parent') AND lf.deleted_at IS NULL
         ) SELECT EXISTS (SELECT 1 FROM ancetres WHERE id = $1)",
    ).bind(ratt_garder).fetch_one(&mut *tx).await?;
    if boucle {
        return Err(ApiErreur::Validation("Ces deux personnes sont de la même lignée : elles ne peuvent pas être fusionnées".into()));
    }

    let photo_gardee: Option<String> = sqlx::query_scalar("SELECT photo_url FROM arbre_genealogique.personnes WHERE id = $1")
        .bind(body.personne_a_garder_id).fetch_one(&mut *tx).await?;
    tx.commit().await?;

    let photos: Vec<String> = photos.into_iter().filter(|p| Some(p) != photo_gardee.as_ref()).collect();
    crate::services::effacement_arbre::retirer_photos(upload_dir.get_ref(), &photos);

    let pool_clone = pool.get_ref().clone();
    tokio::spawn(async move {
        if let Err(e) = crate::services::matching::relancer_autour(&pool_clone, ratt_garder, arbre_id).await {
            log::error!("Rapprochement après fusion échoué pour {}: {}", ratt_garder, e);
        }
    });

    audit::log_action(pool.get_ref(), Some(uid), "fusionner_doublons", "arbre_genealogique", "personnes",
        Some(body.personne_a_garder_id), Some(json!({"supprime": body.personne_a_supprimer_id})),
        Some(json!({"garde": body.personne_a_garder_id})),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref()).await;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"personne_id": body.personne_a_garder_id})), error: None }))
}
