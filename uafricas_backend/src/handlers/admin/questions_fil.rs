//! Les questions d'engagement du fil, côté équipe (migration 104).
//!
//! `GET /api/admin/fil/questions` : chaque question, ses chiffres, et ce que les
//! membres ont cherché sans le trouver.
//! `PUT /api/admin/fil/questions/{cle}` : l'arrêter, la remettre, corriger son
//! texte. Un texte corrigé n'est plus réécrit par le seed 034.
//! Permission `publication.moderer`.

use actix_web::{web, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::{verifier_permission, ApiResponse};

#[derive(Serialize, sqlx::FromRow)]
pub struct Ligne {
    cle: String,
    application: String,
    format: String,
    pour_tous: Option<String>,
    continent: Option<String>,
    diaspora: Option<String>,
    afrodescendant: Option<String>,
    reponses: Value,
    bouton: String,
    lien: String,
    actif: bool,
    vues: i64,
    reponses_recues: i64,
    ouvertures: i64,
    moins: i64,
    /// Écartée d'elle-même : même règle que `services/fil_questions.rs`.
    au_repos: bool,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Manque {
    recherche: String,
    terme: String,
    nombre: i32,
    dernier_le: DateTime<Utc>,
}

pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "publication", "moderer");
    let questions: Vec<Ligne> = sqlx::query_as(
        "SELECT q.cle, q.application, q.format, q.pour_tous, q.continent, q.diaspora, q.afrodescendant, q.reponses, q.bouton, q.lien, q.actif,
                COUNT(v.cle) AS vues, COUNT(v.repondue_le) AS reponses_recues, COUNT(v.ouverte_le) AS ouvertures,
                COUNT(*) FILTER (WHERE v.moins) AS moins,
                COALESCE(COUNT(v.cle) >= 100 AND MIN(v.vue_le) < NOW() - INTERVAL '30 days'
                    AND COUNT(*) FILTER (WHERE v.repondue_le IS NOT NULL OR v.ouverte_le IS NOT NULL) * 50 < COUNT(v.cle), FALSE) AS au_repos
           FROM social.question_fil q LEFT JOIN social.question_fil_vue v USING (cle)
          GROUP BY q.cle ORDER BY q.application, q.cle",
    )
    .fetch_all(pool.get_ref())
    .await?;
    let manques: Vec<Manque> = sqlx::query_as(
        "SELECT recherche, terme, nombre, dernier_le FROM social.question_fil_manque ORDER BY nombre DESC, dernier_le DESC LIMIT 100",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "questions": questions, "manques": manques })), error: None }))
}

#[derive(Deserialize)]
pub struct Modification {
    #[serde(default)]
    pub actif: Option<bool>,
    /// Version (`pour_tous`, `continent`…) → texte. Seules les versions qui
    /// existent se corrigent.
    #[serde(default)]
    pub textes: std::collections::HashMap<String, String>,
}

/// Les `{compte}` d'un texte : une correction ne peut pas en inventer un.
fn comptes(t: &str) -> Vec<&str> {
    t.split('{').skip(1).filter_map(|m| m.split_once('}').map(|(n, _)| n)).collect()
}

pub async fn modifier(admin: AdminUtilisateur, pool: web::Data<PgPool>, cle: web::Path<String>, corps: web::Json<Modification>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "publication", "moderer");
    let cle = cle.into_inner();
    let mut tx = pool.begin().await?;
    let avant: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object('actif', actif, 'pour_tous', pour_tous, 'continent', continent, 'diaspora', diaspora, 'afrodescendant', afrodescendant)
           FROM social.question_fil WHERE cle = $1 FOR UPDATE",
    )
    .bind(&cle)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Question introuvable".into()))?;
    for (version, texte) in &corps.textes {
        // Le nom de colonne vient de cette liste, jamais de la requête.
        let colonne = match version.as_str() {
            "pour_tous" => "pour_tous",
            "continent" => "continent",
            "diaspora" => "diaspora",
            "afrodescendant" => "afrodescendant",
            _ => return Err(ApiErreur::Validation("Version inconnue".into())),
        };
        let Some(ancien) = avant[colonne].as_str() else {
            return Err(ApiErreur::Validation("Cette question n'a pas cette version".into()));
        };
        let texte = texte.trim();
        if texte.chars().count() < 5 || texte.chars().count() > 300 {
            return Err(ApiErreur::Validation("Un texte compte de 5 à 300 caractères".into()));
        }
        if texte.matches('{').count() != texte.matches('}').count() || comptes(texte).iter().any(|c| !comptes(ancien).contains(c)) {
            return Err(ApiErreur::Validation("Un chiffre entre accolades n'est pas reconnu".into()));
        }
        sqlx::query(&format!("UPDATE social.question_fil SET {colonne} = $2, modifie_par = $3, updated_at = NOW() WHERE cle = $1"))
            .bind(&cle)
            .bind(texte)
            .bind(admin.id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(actif) = corps.actif {
        sqlx::query("UPDATE social.question_fil SET actif = $2, updated_at = NOW() WHERE cle = $1").bind(&cle).bind(actif).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    crate::services::audit::log_action(
        pool.get_ref(), Some(admin.id), "question_fil_modifiee", "social", "question_fil", None, Some(avant),
        Some(json!({ "cle": cle, "actif": corps.actif, "textes": corps.textes })), None, None,
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "cle": cle })), error: None }))
}
