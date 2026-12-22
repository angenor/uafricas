//! Relecture des publications du fil (fil v2, étape 3, migration 83).
//!
//! `GET /api/admin/fil/publications?etat=relecture|suspendue`
//! `PUT /api/admin/fil/publications/{id}/decision`  `{ decision: publier|refuser, motif }`
//!
//! Les trois premières publications d'un membre attendent ici (décision n° 6),
//! comme celles que plus de 10 signalements ont suspendues. Permission
//! `publication.moderer`.

use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::publications::notifier_mentions;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::publication;
use crate::{verifier_permission, ApiResponse};

#[derive(Deserialize)]
pub struct FileParams {
    pub etat: Option<String>,
}

pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>, p: web::Query<FileParams>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "publication", "moderer");
    let etat = match p.etat.as_deref().unwrap_or("relecture") {
        e @ ("relecture" | "suspendue") => e,
        _ => return Err(ApiErreur::Validation("État inconnu".into())),
    };
    let mut cartes: Vec<Value> = Vec::new();
    for (ligne, mut d) in publication::cartes_a_relire(pool.get_ref(), admin.id, etat, 100).await? {
        let (n, motifs): (i32, Vec<String>) = (
            sqlx::query_scalar("SELECT nombre_signalements FROM social.publication WHERE id = $1")
                .bind(ligne.id)
                .fetch_one(pool.get_ref())
                .await?,
            sqlx::query_scalar(
                "SELECT motif FROM social.signalement_publication WHERE publication_id = $1 AND motif IS NOT NULL ORDER BY created_at DESC LIMIT 10",
            )
            .bind(ligne.id)
            .fetch_all(pool.get_ref())
            .await?,
        );
        if let Some(o) = d.as_object_mut() {
            o.insert("nombre_signalements".into(), json!(n));
            o.insert("motifs".into(), json!(motifs));
        }
        cartes.push(d);
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(cartes), error: None }))
}

#[derive(Deserialize)]
pub struct DecisionRequete {
    pub decision: String,
    #[serde(default)]
    pub motif: Option<String>,
}

pub async fn decider(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<DecisionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "publication", "moderer");
    let id = id.into_inner();
    let motif = corps.motif.as_deref().map(str::trim).filter(|m| !m.is_empty());
    let (etat, message) = match (corps.decision.as_str(), motif) {
        ("publier", _) => ("publiee", None),
        ("refuser", Some(m)) => ("refusee", Some(m.chars().take(500).collect::<String>())),
        ("refuser", None) => return Err(ApiErreur::Validation("Dites pourquoi, l'auteur le lira".into())),
        _ => return Err(ApiErreur::Validation("Décision inconnue".into())),
    };
    let auteur: Option<(Uuid, String)> = sqlx::query_as(
        "UPDATE social.publication p
            SET etat = $2, motif_refus = $3, nombre_signalements = 0, decide_par = $4, decide_at = NOW(), updated_at = NOW()
           FROM social.publication avant
          WHERE p.id = $1 AND avant.id = p.id AND p.deleted_at IS NULL AND p.etat IN ('relecture', 'suspendue')
          RETURNING p.auteur_id, avant.etat",
    )
    .bind(id)
    .bind(etat)
    .bind(&message)
    .bind(admin.id)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some((auteur, avant)) = auteur else {
        return Err(ApiErreur::NonTrouve("Publication introuvable ou déjà décidée".into()));
    };

    match (etat, message) {
        ("refusee", Some(m)) => {
            notification::creer_notification(
                pool.get_ref(),
                auteur,
                notification::fil::PUBLICATION_REFUSEE,
                &format!("Votre publication n'a pas été retenue : {m}"),
                Some("/"),
            )
            .await;
        }
        _ if avant == "relecture" => {
            notification::creer_notification(
                pool.get_ref(),
                auteur,
                notification::fil::PUBLICATION_PARUE,
                "Votre publication est parue dans le fil.",
                Some("/"),
            )
            .await;
            notifier_mentions(pool.get_ref(), id).await;
        }
        _ => {}
    }
    crate::services::audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        &format!("publication_fil_{etat}"),
        "social",
        "publication",
        Some(id),
        Some(json!({ "etat": avant })),
        Some(json!({ "etat": etat })),
        None,
        None,
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "etat": etat })), error: None }))
}
