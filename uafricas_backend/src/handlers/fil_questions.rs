//! Répondre à une question du fil (migration 104, `services/fil_questions.rs`).
//!
//! `POST /api/fil/questions/{cle}/gestes`   `{ geste: vue|reponse|ouvrir|moins, choix? }`
//! `GET  /api/fil/questions/{cle}/chercher?q=`  (visiteur compris)
//! `GET|PUT /api/moi/questions/profils`     `{ profils: [continent|diaspora|afrodescendant] }`
//!
//! Le choix n'est retenu que pour un VOTE. Pour une invitation, on note qu'il y
//! a eu réponse, pas laquelle : elle parle souvent de la famille.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::services::fil_questions;
use crate::ApiResponse;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Deserialize)]
pub struct Geste {
    pub geste: String,
    #[serde(default)]
    pub choix: Option<i16>,
}

pub async fn geste(req: HttpRequest, pool: web::Data<PgPool>, cle: web::Path<String>, corps: web::Json<Geste>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let (pool, cle) = (pool.get_ref(), cle.into_inner());
    // La demande de profil n'est pas une question : on retient quand elle a paru.
    if cle == "profil" {
        sqlx::query(
            "INSERT INTO social.question_fil_profil (utilisateur_id) VALUES ($1)
             ON CONFLICT (utilisateur_id) DO UPDATE SET demande_le = NOW()",
        )
        .bind(uid)
        .execute(pool)
        .await?;
        return Ok(ok(json!({})));
    }
    let (format, nb): (String, i32) =
        sqlx::query_as("SELECT format, jsonb_array_length(reponses) FROM social.question_fil WHERE cle = $1 AND actif")
            .bind(&cle)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Cette question n'est plus posée".into()))?;
    let (repondue, ouverte, moins) = match corps.geste.as_str() {
        "vue" => (false, false, false),
        "reponse" => (true, false, false),
        "ouvrir" => (false, true, false),
        "moins" => (false, false, true),
        _ => return Err(ApiErreur::Validation("Geste inconnu".into())),
    };
    let voix = if repondue && format == "voter" {
        let c = corps.choix.filter(|c| *c >= 0 && i32::from(*c) < nb);
        Some(c.ok_or_else(|| ApiErreur::Validation("Choisissez une des réponses proposées".into()))?)
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO social.question_fil_vue AS v (utilisateur_id, cle, repondue_le, ouverte_le, moins, voix)
         VALUES ($1, $2, CASE WHEN $3 THEN NOW() END, CASE WHEN $4 THEN NOW() END, $5, $6)
         ON CONFLICT (utilisateur_id, cle) DO UPDATE SET
            repondue_le = COALESCE(v.repondue_le, EXCLUDED.repondue_le),
            ouverte_le  = COALESCE(v.ouverte_le, EXCLUDED.ouverte_le),
            moins       = v.moins OR EXCLUDED.moins,
            voix        = COALESCE(EXCLUDED.voix, v.voix)",
    )
    .bind(uid)
    .bind(&cle)
    .bind(repondue)
    .bind(ouverte)
    .bind(moins)
    .bind(voix)
    .execute(pool)
    .await?;
    // Après le vote seulement : montrer les voix avant orienterait le choix.
    if voix.is_none() {
        return Ok(ok(json!({})));
    }
    let voix: Vec<i64> = sqlx::query_scalar(
        "SELECT COUNT(v.cle) FROM generate_series(0, $2 - 1) i
           LEFT JOIN social.question_fil_vue v ON v.cle = $1 AND v.voix = i GROUP BY i ORDER BY i",
    )
    .bind(&cle)
    .bind(nb)
    .fetch_all(pool)
    .await?;
    Ok(ok(json!({ "voix": voix })))
}

#[derive(Deserialize)]
pub struct Recherche {
    #[serde(default)]
    pub q: String,
}

pub async fn chercher(req: HttpRequest, pool: web::Data<PgPool>, cle: web::Path<String>, p: web::Query<Recherche>) -> Result<HttpResponse, ApiErreur> {
    let source: Option<String> = sqlx::query_scalar("SELECT recherche FROM social.question_fil WHERE cle = $1 AND actif")
        .bind(cle.into_inner())
        .fetch_optional(pool.get_ref())
        .await?
        .flatten();
    let source = source.ok_or_else(|| ApiErreur::NonTrouve("Rien à chercher pour cette question".into()))?;
    let v = fil_questions::verifier(pool.get_ref(), &source, &p.q, joueur_optionnel(&req).is_some()).await?;
    // Des avis de recherche, on ne sert que le nombre.
    let trouvailles = if source == "ecole" { Vec::new() } else { v.trouvailles };
    Ok(ok(json!({ "total": v.total, "trouvailles": trouvailles })))
}

pub async fn lire_profils(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    Ok(ok(json!({ "profils": fil_questions::profils(pool.get_ref(), uid).await? })))
}

#[derive(Deserialize)]
pub struct Profils {
    pub profils: Vec<String>,
}

pub async fn choisir_profils(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<Profils>) -> Result<HttpResponse, ApiErreur> {
    let uid = garde_joueur(pool.get_ref(), &req).await?;
    let mut profils = corps.into_inner().profils;
    profils.sort();
    profils.dedup();
    if profils.iter().any(|p| !matches!(p.as_str(), "continent" | "diaspora" | "afrodescendant")) {
        return Err(ApiErreur::Validation("Profil inconnu".into()));
    }
    sqlx::query(
        "INSERT INTO social.question_fil_profil (utilisateur_id, profils) VALUES ($1, $2)
         ON CONFLICT (utilisateur_id) DO UPDATE SET profils = EXCLUDED.profils, modifie_le = NOW()",
    )
    .bind(uid)
    .bind(&profils)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({ "profils": profils })))
}
