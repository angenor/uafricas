//! API publique de l'internationalisation du front-office (feature 015).
//!
//! Sans authentification : le front lit la liste des langues actives et le
//! dictionnaire PLAT d'une langue, qui surcharge celui embarqué dans le bundle.

use std::collections::BTreeMap;

use actix_web::{http::header, web, HttpRequest, HttpResponse};
use sqlx::PgPool;

use crate::errors::ApiErreur;
use crate::models::i18n::{LanguePublique, LigneMessage, MessagesLangue};
use crate::services::i18n as regles;
use crate::ApiResponse;

/// GET /api/i18n/langues — langues actives, non supprimées, triées par `ordre`.
pub async fn lister_langues(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let langues = sqlx::query_as::<_, LanguePublique>(
        "SELECT code, libelle_natif, direction, est_defaut
           FROM shared.langue
          WHERE actif AND deleted_at IS NULL
          ORDER BY ordre, code",
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(langues), error: None }))
}

/// Construit le dictionnaire plat servi pour une langue.
///
/// Langue par défaut : COALESCE(traduction, valeur_source) sur TOUT le
/// catalogue. Autre langue : seules ses traductions — une clé absente se
/// replie côté front sur la langue par défaut.
pub async fn dictionnaire(
    pool: &PgPool,
    code: &str,
    est_defaut: bool,
) -> Result<BTreeMap<String, String>, ApiErreur> {
    let lignes = if est_defaut {
        sqlx::query_as::<_, LigneMessage>(
            "SELECT c.cle, COALESCE(t.valeur, c.valeur_source) AS valeur
               FROM shared.cle_traduction c
               LEFT JOIN shared.traduction t ON t.cle = c.cle AND t.langue_code = $1",
        )
        .bind(code)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, LigneMessage>(
            "SELECT cle, valeur FROM shared.traduction WHERE langue_code = $1",
        )
        .bind(code)
        .fetch_all(pool)
        .await?
    };
    Ok(lignes.into_iter().map(|l| (l.cle, l.valeur)).collect())
}

/// Vrai si l'en-tête `If-None-Match` désigne l'ETag courant (liste, `W/`, `*`).
fn etag_correspond(req: &HttpRequest, etag: &str) -> bool {
    let Some(valeur) = req.headers().get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    valeur.split(',').map(str::trim).any(|candidat| {
        candidat == "*" || candidat.trim_start_matches("W/") == etag
    })
}

/// GET /api/i18n/messages/{code} — `{ code, version, messages }`.
///
/// 404 si la langue est inconnue, inactive ou supprimée. `ETag` = empreinte
/// du dictionnaire ; 304 sans corps si `If-None-Match` correspond.
pub async fn obtenir_messages(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let code = path.into_inner();

    let est_defaut: Option<bool> = sqlx::query_scalar(
        "SELECT est_defaut FROM shared.langue
          WHERE code = $1 AND actif AND deleted_at IS NULL",
    )
    .bind(&code)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some(est_defaut) = est_defaut else {
        return Err(ApiErreur::NonTrouve(format!("Langue « {} » inconnue ou inactive", code)));
    };

    let messages = dictionnaire(pool.get_ref(), &code, est_defaut).await?;
    let version = regles::empreinte(&code, &messages);
    let etag = format!("\"{}\"", version);
    let cache = "public, max-age=60";

    if etag_correspond(&req, &etag) {
        return Ok(HttpResponse::NotModified()
            .insert_header((header::ETAG, etag))
            .insert_header((header::CACHE_CONTROL, cache))
            .finish());
    }

    Ok(HttpResponse::Ok()
        .insert_header((header::ETAG, etag))
        .insert_header((header::CACHE_CONTROL, cache))
        .json(ApiResponse {
            success: true,
            data: Some(MessagesLangue { code, version, messages }),
            error: None,
        }))
}
