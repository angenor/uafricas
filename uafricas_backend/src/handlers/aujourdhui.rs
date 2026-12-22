//! « Aujourd'hui pour vous » (fil v2, étape 7). Voir `services/aujourdhui.rs`.
//!
//! GET  /api/fil/aujourdhui?envie=      les encarts du jour (visiteur compris)
//! PUT  /api/moi/encarts/{encart}       `{ mode?, masquer? }` : épingler, retirer, masquer
//! PUT|DELETE /api/moi/gardes/{type}/{id}   « Garder » un proverbe

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::services::aujourdhui;
use crate::ApiResponse;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Deserialize)]
pub struct AujourdhuiQuery {
    pub envie: Option<String>,
}

#[derive(Serialize)]
struct Encart {
    id: String,
    epingle: bool,
    donnee: Value,
}

#[derive(Serialize)]
struct Reglage {
    id: &'static str,
    mode: String,
}

#[derive(Serialize)]
struct Pays {
    id: Uuid,
    nom: String,
}

#[derive(Serialize)]
struct Reponse {
    jour: String,
    encarts: Vec<Encart>,
    /// Le réglage de chaque encart : le membre seul.
    reglages: Vec<Reglage>,
    pays_residence: Option<Pays>,
}

/// GET /api/fil/aujourdhui
pub async fn lire(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<AujourdhuiQuery>) -> Result<HttpResponse, ApiErreur> {
    let membre = joueur_optionnel(&req);
    let colonne = aujourdhui::composer(pool.get_ref(), membre, q.envie.as_deref()).await?;
    let mut reglages = Vec::new();
    let mut pays_residence = None;
    if let Some(m) = membre {
        for e in aujourdhui::ENCARTS {
            let mode = colonne.choix.get(e).map(|c| c.mode.clone()).unwrap_or_else(|| "selon_jour".into());
            reglages.push(Reglage { id: e, mode });
        }
        let p: Option<(Uuid, String)> = sqlx::query_as(
            r#"SELECT p.id, p.nom FROM iam.utilisateur u JOIN shared.pays p ON p.id = u.pays_residence_id
                WHERE u.id = $1"#,
        )
        .bind(m)
        .fetch_optional(pool.get_ref())
        .await?;
        pays_residence = p.map(|(id, nom)| Pays { id, nom });
    }
    Ok(ok(Reponse {
        jour: aujourdhui::jour_utc().to_string(),
        encarts: colonne.encarts.into_iter().map(|(id, epingle, donnee)| Encart { id, epingle, donnee }).collect(),
        reglages,
        pays_residence,
    }))
}

#[derive(Deserialize)]
pub struct ChoixEncart {
    pub mode: Option<String>,
    pub masquer: Option<bool>,
}

/// PUT /api/moi/encarts/{encart}
pub async fn regler(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
    body: web::Json<ChoixEncart>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let encart = chemin.into_inner();
    if !aujourdhui::encart_connu(&encart) {
        return Err(ApiErreur::NonTrouve("Encart inconnu".into()));
    }
    if let Some(m) = body.mode.as_deref()
        && !aujourdhui::MODES.contains(&m)
    {
        return Err(ApiErreur::Validation("Réglage inconnu".into()));
    }
    if body.mode.is_none() && body.masquer.is_none() {
        return Err(ApiErreur::Validation("Rien à changer".into()));
    }
    // Le jour du masquage est celui du serveur, jamais celui du navigateur.
    let masque_le = body.masquer.map(|m| m.then(aujourdhui::jour_utc));
    sqlx::query(
        r#"INSERT INTO social.encart_choix (membre_id, encart, mode, masque_le)
           VALUES ($1, $2, COALESCE($3, 'selon_jour'), $4)
           ON CONFLICT (membre_id, encart) DO UPDATE SET
             mode = COALESCE($3, social.encart_choix.mode),
             masque_le = CASE WHEN $5 THEN $4 ELSE social.encart_choix.masque_le END,
             updated_at = NOW()"#,
    )
    .bind(membre)
    .bind(&encart)
    .bind(body.mode.as_deref())
    .bind(masque_le.flatten())
    .bind(masque_le.is_some())
    .execute(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "encart": encart })))
}

const GARDABLES: [&str; 1] = ["proverbe"];

async fn verifier_gardable(pool: &PgPool, type_contenu: &str, id: Uuid) -> Result<(), ApiErreur> {
    if !GARDABLES.contains(&type_contenu) {
        return Err(ApiErreur::NonTrouve("Contenu introuvable".into()));
    }
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM culture.codimoi WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if !existe {
        return Err(ApiErreur::NonTrouve("Contenu introuvable".into()));
    }
    Ok(())
}

/// PUT /api/moi/gardes/{type}/{id}
pub async fn garder(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let (type_contenu, id) = chemin.into_inner();
    verifier_gardable(pool.get_ref(), &type_contenu, id).await?;
    sqlx::query(
        "INSERT INTO social.garde (membre_id, type_contenu, contenu_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(membre)
    .bind(&type_contenu)
    .bind(id)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "garde": true })))
}

/// DELETE /api/moi/gardes/{type}/{id}
pub async fn ne_plus_garder(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let (type_contenu, id) = chemin.into_inner();
    sqlx::query("DELETE FROM social.garde WHERE membre_id = $1 AND type_contenu = $2 AND contenu_id = $3")
        .bind(membre)
        .bind(&type_contenu)
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "garde": false })))
}
