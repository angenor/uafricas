//! Administration des traductions de l'interface (feature 015, permission
//! `i18n.gerer`). Langues, catalogue des clés, saisie, export et import.
//! Toute mutation est auditée (`log_action`, schéma `shared`) ; les écritures
//! en lot passent par une transaction.

use std::collections::HashMap;

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::{FromRow, PgPool};

use crate::errors::ApiErreur;
use crate::handlers::i18n::dictionnaire;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::admin::i18n::{
    CleTraduction, CleTraductionAdmin, CreerLangueRequest, EnregistrerTraductionsRequest,
    EnregistrerTraductionsResponse, ExportParams, ImportRequest, ImportResponse, LangueAdmin,
    LangueCouverture, ListerClesParams, ModifierCleRequest, ModifierLangueRequest,
    ModuleTraduction, COLONNES_LANGUE,
};
use crate::models::pagination::PaginatedResponse;
use crate::services::audit;
use crate::services::i18n as regles;
use crate::verifier_permission;
use crate::ApiResponse;

/// Plafond d'une saisie en lot (`PUT /traductions/{langue}`).
const MAX_TRADUCTIONS_PAR_LOT: usize = 500;
/// Plafond d'un import (un fichier de langue complet tient largement dedans).
const MAX_CLES_PAR_IMPORT: usize = 20_000;

// ── Utilitaires ─────────────────────────────────────────────────────────────

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Langue non supprimée, ou 404.
async fn charger_langue(pool: &PgPool, code: &str) -> Result<LangueAdmin, ApiErreur> {
    sqlx::query_as::<_, LangueAdmin>(&format!(
        "SELECT {COLONNES_LANGUE} FROM shared.langue WHERE code = $1 AND deleted_at IS NULL"
    ))
    .bind(code)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve(format!("Langue « {} » introuvable", code)))
}

/// Code de la langue par défaut (repli : `fr`).
async fn code_defaut(pool: &PgPool) -> Result<String, ApiErreur> {
    let code: Option<String> =
        sqlx::query_scalar("SELECT code FROM shared.langue WHERE est_defaut AND deleted_at IS NULL")
            .fetch_optional(pool)
            .await?;
    Ok(code.unwrap_or_else(|| "fr".to_string()))
}

fn valider_direction(direction: Option<&str>) -> Result<String, ApiErreur> {
    match direction.map(str::trim).unwrap_or("ltr") {
        d @ ("ltr" | "rtl") => Ok(d.to_string()),
        autre => Err(ApiErreur::Validation(format!(
            "Direction « {} » invalide (attendu : ltr ou rtl)",
            autre
        ))),
    }
}

fn valider_libelle(valeur: &str, champ: &str) -> Result<String, ApiErreur> {
    let v = valeur.trim();
    if v.is_empty() {
        return Err(ApiErreur::Validation(format!("Le champ « {} » est obligatoire", champ)));
    }
    if v.chars().count() > 80 {
        return Err(ApiErreur::Validation(format!(
            "Le champ « {} » dépasse 80 caractères",
            champ
        )));
    }
    Ok(v.to_string())
}

/// Référence d'une clé : texte source et valeur fr servie.
#[derive(FromRow)]
struct ReferenceCle {
    cle: String,
    valeur_source: String,
    valeur_fr: String,
    /// Traduction existante dans la langue visée.
    valeur: Option<String>,
}

async fn charger_references(
    pool: &PgPool,
    cles: &[String],
    langue: &str,
    defaut: &str,
) -> Result<HashMap<String, ReferenceCle>, ApiErreur> {
    let lignes = sqlx::query_as::<_, ReferenceCle>(
        "SELECT c.cle, c.valeur_source,
                COALESCE(tf.valeur, c.valeur_source) AS valeur_fr,
                t.valeur
           FROM shared.cle_traduction c
           LEFT JOIN shared.traduction t  ON t.cle  = c.cle AND t.langue_code  = $2
           LEFT JOIN shared.traduction tf ON tf.cle = c.cle AND tf.langue_code = $3
          WHERE c.cle = ANY($1)",
    )
    .bind(cles)
    .bind(langue)
    .bind(defaut)
    .fetch_all(pool)
    .await?;
    Ok(lignes.into_iter().map(|r| (r.cle.clone(), r)).collect())
}

/// Valeur dont les paramètres font foi : le texte source pour la langue par
/// défaut elle-même, la valeur fr servie pour toute autre langue.
fn reference_parametres<'a>(r: &'a ReferenceCle, langue_est_defaut: bool) -> &'a str {
    if langue_est_defaut { &r.valeur_source } else { &r.valeur_fr }
}

fn liste_parametres(valeur: &str) -> String {
    let p = regles::parametres(valeur);
    if p.is_empty() {
        "aucun".to_string()
    } else {
        p.iter().map(|x| format!("{{{}}}", x)).collect::<Vec<_>>().join(", ")
    }
}

// ── Langues ─────────────────────────────────────────────────────────────────

/// GET /api/admin/i18n/langues — langues non supprimées avec leur couverture.
pub async fn lister_langues(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    // La langue par défaut est couverte à 100 % par construction : toute clé
    // y a au moins son texte source.
    let langues = sqlx::query_as::<_, LangueCouverture>(
        "WITH total AS (SELECT COUNT(*)::BIGINT AS n FROM shared.cle_traduction),
              compte AS (
                SELECT l.code, l.libelle, l.libelle_natif, l.direction, l.actif,
                       l.est_defaut, l.ordre, total.n AS total_cles,
                       CASE WHEN l.est_defaut THEN total.n
                            ELSE (SELECT COUNT(*) FROM shared.traduction t
                                   WHERE t.langue_code = l.code)
                       END::BIGINT AS traduites
                  FROM shared.langue l CROSS JOIN total
                 WHERE l.deleted_at IS NULL
              )
         SELECT code, libelle, libelle_natif, direction, actif, est_defaut, ordre,
                total_cles, traduites,
                CASE WHEN total_cles = 0 THEN 0
                     ELSE ROUND(traduites * 100.0 / total_cles, 1)
                END::FLOAT8 AS couverture
           FROM compte
          ORDER BY ordre, code",
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(langues))
}

/// POST /api/admin/i18n/langues — 409 si le code existe déjà.
///
/// Une langue SUPPRIMÉE (soft delete) portant ce code est restaurée avec les
/// nouvelles valeurs : sa clé primaire est le code, une nouvelle ligne est
/// impossible, et ses traductions d'avant sont conservées.
pub async fn creer_langue(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<CreerLangueRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let code = body.code.trim().to_string();
    if !regles::code_langue_valide(&code) {
        return Err(ApiErreur::Validation(format!(
            "Code de langue « {} » invalide (format attendu : « pt », « fr-CA »)",
            code
        )));
    }
    let libelle = valider_libelle(&body.libelle, "libelle")?;
    let libelle_natif = valider_libelle(&body.libelle_natif, "libelle_natif")?;
    let direction = valider_direction(body.direction.as_deref())?;
    let actif = body.actif.unwrap_or(false);
    let ordre = body.ordre.unwrap_or(0);

    let existante: Option<Option<chrono::DateTime<chrono::Utc>>> =
        sqlx::query_scalar("SELECT deleted_at FROM shared.langue WHERE code = $1")
            .bind(&code)
            .fetch_optional(pool.get_ref())
            .await?;

    let langue = match existante {
        Some(None) => {
            return Err(ApiErreur::Conflit(format!("La langue « {} » existe déjà", code)));
        }
        Some(Some(_)) => {
            sqlx::query_as::<_, LangueAdmin>(&format!(
                "UPDATE shared.langue
                    SET libelle = $2, libelle_natif = $3, direction = $4, actif = $5,
                        ordre = $6, est_defaut = FALSE, deleted_at = NULL
                  WHERE code = $1
              RETURNING {COLONNES_LANGUE}"
            ))
            .bind(&code)
            .bind(&libelle)
            .bind(&libelle_natif)
            .bind(&direction)
            .bind(actif)
            .bind(ordre)
            .fetch_one(pool.get_ref())
            .await?
        }
        None => {
            sqlx::query_as::<_, LangueAdmin>(&format!(
                "INSERT INTO shared.langue (code, libelle, libelle_natif, direction, actif, ordre)
                 VALUES ($1, $2, $3, $4, $5, $6)
              RETURNING {COLONNES_LANGUE}"
            ))
            .bind(&code)
            .bind(&libelle)
            .bind(&libelle_natif)
            .bind(&direction)
            .bind(actif)
            .bind(ordre)
            .fetch_one(pool.get_ref())
            .await?
        }
    };

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "CREATE", "shared", "langue", None, None,
        serde_json::to_value(&langue).ok(), ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(langue), error: None }))
}

/// PUT /api/admin/i18n/langues/{code} — la langue par défaut ne peut pas être
/// désactivée (400).
pub async fn modifier_langue(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<ModifierLangueRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let code = path.into_inner();
    let avant = charger_langue(pool.get_ref(), &code).await?;
    if avant.est_defaut && !body.actif {
        return Err(ApiErreur::Validation(
            "La langue par défaut ne peut pas être désactivée".to_string(),
        ));
    }
    let libelle = valider_libelle(&body.libelle, "libelle")?;
    let libelle_natif = valider_libelle(&body.libelle_natif, "libelle_natif")?;
    let direction = valider_direction(body.direction.as_deref())?;
    let ordre = body.ordre.unwrap_or(avant.ordre);

    let apres = sqlx::query_as::<_, LangueAdmin>(&format!(
        "UPDATE shared.langue
            SET libelle = $2, libelle_natif = $3, direction = $4, actif = $5, ordre = $6
          WHERE code = $1 AND deleted_at IS NULL
      RETURNING {COLONNES_LANGUE}"
    ))
    .bind(&code)
    .bind(&libelle)
    .bind(&libelle_natif)
    .bind(&direction)
    .bind(body.actif)
    .bind(ordre)
    .fetch_one(pool.get_ref())
    .await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "UPDATE", "shared", "langue", None,
        serde_json::to_value(&avant).ok(), serde_json::to_value(&apres).ok(),
        ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(ok(apres))
}

/// DELETE /api/admin/i18n/langues/{code} — soft delete (la langue est aussi
/// désactivée) ; refusé pour la langue par défaut (400). Les traductions sont
/// conservées : recréer le code restaure la langue avec elles.
pub async fn supprimer_langue(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let code = path.into_inner();
    let avant = charger_langue(pool.get_ref(), &code).await?;
    if avant.est_defaut {
        return Err(ApiErreur::Validation(
            "La langue par défaut ne peut pas être supprimée".to_string(),
        ));
    }

    sqlx::query(
        "UPDATE shared.langue SET deleted_at = NOW(), actif = FALSE
          WHERE code = $1 AND deleted_at IS NULL",
    )
    .bind(&code)
    .execute(pool.get_ref())
    .await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "DELETE", "shared", "langue", None,
        serde_json::to_value(&avant).ok(), None, ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(HttpResponse::Ok().json(ApiResponse::<()> { success: true, data: None, error: None }))
}

// ── Catalogue ───────────────────────────────────────────────────────────────

/// GET /api/admin/i18n/modules — nombre de clés par module.
pub async fn lister_modules(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let modules = sqlx::query_as::<_, ModuleTraduction>(
        "SELECT module, COUNT(*)::BIGINT AS total
           FROM shared.cle_traduction
          GROUP BY module
          ORDER BY module",
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(modules))
}

/// GET /api/admin/i18n/cles — catalogue paginé, avec la valeur dans `langue`.
///
/// `statut=manquantes` : aucune ligne de traduction dans la langue (pour la
/// langue par défaut : texte source non surchargé).
pub async fn lister_cles(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<ListerClesParams>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let defaut = code_defaut(pool.get_ref()).await?;
    let langue = query
        .langue
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&defaut)
        .to_string();
    charger_langue(pool.get_ref(), &langue).await?;

    // Le statut est une valeur fermée : il choisit un fragment SQL figé, aucune
    // donnée du client n'est concaténée.
    let filtre_statut = match query.statut.as_deref().unwrap_or("toutes") {
        "toutes" | "" => "",
        "manquantes" => " AND t.valeur IS NULL",
        "traduites" => " AND t.valeur IS NOT NULL",
        autre => {
            return Err(ApiErreur::Validation(format!(
                "Statut « {} » invalide (toutes, manquantes, traduites)",
                autre
            )));
        }
    };

    let module = query.module.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let motif = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|q| {
            let echappe = q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
            format!("%{}%", echappe)
        });

    let conditions = format!(
        "FROM shared.cle_traduction c
         LEFT JOIN shared.traduction t  ON t.cle  = c.cle AND t.langue_code  = $1
         LEFT JOIN shared.traduction tf ON tf.cle = c.cle AND tf.langue_code = $2
        WHERE ($3::TEXT IS NULL OR c.module = $3)
          AND ($4::TEXT IS NULL
               OR c.cle ILIKE $4 ESCAPE '\\'
               OR c.valeur_source ILIKE $4 ESCAPE '\\'
               OR t.valeur ILIKE $4 ESCAPE '\\'){filtre_statut}"
    );

    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {conditions}"))
        .bind(&langue)
        .bind(&defaut)
        .bind(module)
        .bind(motif.as_deref())
        .fetch_one(pool.get_ref())
        .await?;

    let cles = sqlx::query_as::<_, CleTraductionAdmin>(&format!(
        "SELECT c.cle, c.module, c.description, c.valeur_source,
                COALESCE(tf.valeur, c.valeur_source) AS valeur_fr,
                t.valeur,
                COALESCE(t.updated_at, c.updated_at) AS updated_at
         {conditions}
         ORDER BY c.cle
         LIMIT $5 OFFSET $6"
    ))
    .bind(&langue)
    .bind(&defaut)
    .bind(module)
    .bind(motif.as_deref())
    .bind(query.par_page())
    .bind(query.offset())
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(PaginatedResponse::new(cles, total, query.page(), query.par_page())))
}

/// PUT /api/admin/i18n/cles/{cle} — modifie la description (contexte du traducteur).
pub async fn modifier_cle(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<ModifierCleRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let cle = path.into_inner();
    let description = body
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let avant: Option<Option<String>> =
        sqlx::query_scalar("SELECT description FROM shared.cle_traduction WHERE cle = $1")
            .bind(&cle)
            .fetch_optional(pool.get_ref())
            .await?;
    let Some(avant) = avant else {
        return Err(ApiErreur::NonTrouve(format!("Clé « {} » introuvable", cle)));
    };

    let resultat = sqlx::query_as::<_, CleTraduction>(
        "UPDATE shared.cle_traduction SET description = $2 WHERE cle = $1
      RETURNING cle, module, description, valeur_source, created_at, updated_at",
    )
    .bind(&cle)
    .bind(&description)
    .fetch_one(pool.get_ref())
    .await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "UPDATE", "shared", "cle_traduction", None,
        Some(serde_json::json!({ "cle": cle, "description": avant })),
        Some(serde_json::json!({ "cle": cle, "description": description })),
        ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(ok(resultat))
}

// ── Traductions ─────────────────────────────────────────────────────────────

/// PUT /api/admin/i18n/traductions/{langue} — saisie en lot (≤ 500).
///
/// Valeur vide ou `null` ⇒ suppression (repli fr). Pour la langue par défaut,
/// une valeur égale au texte source supprime aussi la surcharge. Tout ou
/// rien : une clé inconnue ou des paramètres `{xxx}` différents de la valeur
/// fr refusent le lot entier en 400, avec le détail des clés fautives.
pub async fn enregistrer_traductions(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<EnregistrerTraductionsRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let langue = charger_langue(pool.get_ref(), &path.into_inner()).await?;
    let lot = &body.traductions;
    if lot.is_empty() {
        return Ok(ok(EnregistrerTraductionsResponse { mis_a_jour: 0, supprimees: 0 }));
    }
    if lot.len() > MAX_TRADUCTIONS_PAR_LOT {
        return Err(ApiErreur::Validation(format!(
            "{} traductions envoyées : {} au plus par lot",
            lot.len(),
            MAX_TRADUCTIONS_PAR_LOT
        )));
    }

    let defaut = code_defaut(pool.get_ref()).await?;
    let cles: Vec<String> = lot.iter().map(|t| t.cle.clone()).collect();
    let references = charger_references(pool.get_ref(), &cles, &langue.code, &defaut).await?;

    let inconnues: Vec<&str> = lot
        .iter()
        .filter(|t| !references.contains_key(&t.cle))
        .map(|t| t.cle.as_str())
        .collect();
    if !inconnues.is_empty() {
        return Err(ApiErreur::Validation(format!(
            "Clés inconnues : {}",
            inconnues.join(", ")
        )));
    }

    let mut fautives = Vec::new();
    for t in lot {
        let Some(valeur) = t.valeur.as_deref().filter(|v| !v.trim().is_empty()) else {
            continue;
        };
        let reference = reference_parametres(&references[&t.cle], langue.est_defaut);
        if !regles::parametres_coherents(valeur, reference) {
            fautives.push(format!(
                "{} (attendu : {} ; reçu : {})",
                t.cle,
                liste_parametres(reference),
                liste_parametres(valeur)
            ));
        }
    }
    if !fautives.is_empty() {
        return Err(ApiErreur::Validation(format!(
            "Paramètres incohérents avec le français : {}",
            fautives.join(" · ")
        )));
    }

    let mut mis_a_jour = 0i64;
    let mut supprimees = 0i64;
    let mut tx = pool.begin().await?;
    for t in lot {
        let valeur = t.valeur.as_deref().filter(|v| !v.trim().is_empty());
        let retour_source = langue.est_defaut
            && valeur.is_some_and(|v| v == references[&t.cle].valeur_source);
        match valeur {
            Some(v) if !retour_source => {
                let r = sqlx::query(
                    "INSERT INTO shared.traduction (cle, langue_code, valeur, modifie_par)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (cle, langue_code) DO UPDATE
                        SET valeur = EXCLUDED.valeur, modifie_par = EXCLUDED.modifie_par
                      WHERE shared.traduction.valeur IS DISTINCT FROM EXCLUDED.valeur",
                )
                .bind(&t.cle)
                .bind(&langue.code)
                .bind(v)
                .bind(admin.id)
                .execute(&mut *tx)
                .await?;
                mis_a_jour += r.rows_affected() as i64;
            }
            _ => {
                let r = sqlx::query(
                    "DELETE FROM shared.traduction WHERE cle = $1 AND langue_code = $2",
                )
                .bind(&t.cle)
                .bind(&langue.code)
                .execute(&mut *tx)
                .await?;
                supprimees += r.rows_affected() as i64;
            }
        }
    }
    tx.commit().await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "UPDATE", "shared", "traduction", None, None,
        Some(serde_json::json!({
            "langue": langue.code, "cles": cles,
            "mis_a_jour": mis_a_jour, "supprimees": supprimees,
        })),
        ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(ok(EnregistrerTraductionsResponse { mis_a_jour, supprimees }))
}

/// GET /api/admin/i18n/export/{langue} — dictionnaire plat de la langue.
///
/// `inclure_manquantes=true` : les clés sans traduction figurent avec `""`
/// (sans effet pour la langue par défaut, complète par construction).
pub async fn exporter(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
    query: web::Query<ExportParams>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let langue = charger_langue(pool.get_ref(), &path.into_inner()).await?;
    let mut messages = dictionnaire(pool.get_ref(), &langue.code, langue.est_defaut).await?;

    if query.inclure_manquantes.unwrap_or(false) && !langue.est_defaut {
        let toutes: Vec<String> = sqlx::query_scalar("SELECT cle FROM shared.cle_traduction")
            .fetch_all(pool.get_ref())
            .await?;
        for cle in toutes {
            messages.entry(cle).or_default();
        }
    }

    Ok(ok(messages))
}

/// POST /api/admin/i18n/import/{langue} — `{ messages, ecraser }`.
///
/// Langue par défaut : une clé inconnue (au format valide) CRÉE l'entrée du
/// catalogue avec sa valeur comme texte source ; une clé connue dont la valeur
/// diffère n'est surchargée que si `ecraser`. Autre langue : une clé inconnue
/// est ignorée et listée ; une traduction existante n'est remplacée que si
/// `ecraser`. Une valeur vide est ignorée, une valeur dont les paramètres
/// `{xxx}` diffèrent de la référence est écartée et listée
/// (`parametres_incoherents`). Une seule transaction.
pub async fn importer(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<ImportRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "i18n", "gerer");

    let langue = charger_langue(pool.get_ref(), &path.into_inner()).await?;
    let ImportRequest { messages, ecraser } = body.into_inner();
    if messages.len() > MAX_CLES_PAR_IMPORT {
        return Err(ApiErreur::Validation(format!(
            "{} clés envoyées : {} au plus par import",
            messages.len(),
            MAX_CLES_PAR_IMPORT
        )));
    }

    let defaut = code_defaut(pool.get_ref()).await?;
    let cles: Vec<String> = messages.keys().cloned().collect();
    let references = charger_references(pool.get_ref(), &cles, &langue.code, &defaut).await?;

    let mut resultat = ImportResponse {
        crees: 0,
        mis_a_jour: 0,
        ignores: 0,
        inconnues: Vec::new(),
        parametres_incoherents: Vec::new(),
    };

    let mut tx = pool.begin().await?;
    for (cle, valeur) in &messages {
        if valeur.trim().is_empty() {
            resultat.ignores += 1;
            continue;
        }

        let Some(reference) = references.get(cle) else {
            // Clé inconnue : seule la langue par défaut enrichit le catalogue.
            if langue.est_defaut && regles::cle_valide(cle) {
                let r = sqlx::query(
                    "INSERT INTO shared.cle_traduction (cle, module, valeur_source)
                     VALUES ($1, $2, $3)
                     ON CONFLICT (cle) DO NOTHING",
                )
                .bind(cle)
                .bind(regles::module_de(cle))
                .bind(valeur)
                .execute(&mut *tx)
                .await?;
                resultat.crees += r.rows_affected() as i64;
            } else {
                resultat.ignores += 1;
                resultat.inconnues.push(cle.clone());
            }
            continue;
        };

        if !regles::parametres_coherents(valeur, reference_parametres(reference, langue.est_defaut)) {
            resultat.ignores += 1;
            resultat.parametres_incoherents.push(cle.clone());
            continue;
        }

        if langue.est_defaut {
            // Valeur servie actuelle : surcharge fr, sinon texte source.
            let actuelle = reference.valeur.as_deref().unwrap_or(&reference.valeur_source);
            if valeur == actuelle || !ecraser {
                resultat.ignores += 1;
                continue;
            }
            if *valeur == reference.valeur_source {
                // Retour au texte source : la surcharge disparaît.
                sqlx::query("DELETE FROM shared.traduction WHERE cle = $1 AND langue_code = $2")
                    .bind(cle)
                    .bind(&langue.code)
                    .execute(&mut *tx)
                    .await?;
            } else {
                sqlx::query(
                    "INSERT INTO shared.traduction (cle, langue_code, valeur, modifie_par)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (cle, langue_code) DO UPDATE
                        SET valeur = EXCLUDED.valeur, modifie_par = EXCLUDED.modifie_par",
                )
                .bind(cle)
                .bind(&langue.code)
                .bind(valeur)
                .bind(admin.id)
                .execute(&mut *tx)
                .await?;
            }
            resultat.mis_a_jour += 1;
            continue;
        }

        match reference.valeur.as_deref() {
            None => {
                sqlx::query(
                    "INSERT INTO shared.traduction (cle, langue_code, valeur, modifie_par)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (cle, langue_code) DO NOTHING",
                )
                .bind(cle)
                .bind(&langue.code)
                .bind(valeur)
                .bind(admin.id)
                .execute(&mut *tx)
                .await?;
                resultat.crees += 1;
            }
            Some(existante) if ecraser && existante != valeur => {
                sqlx::query(
                    "UPDATE shared.traduction SET valeur = $3, modifie_par = $4
                      WHERE cle = $1 AND langue_code = $2",
                )
                .bind(cle)
                .bind(&langue.code)
                .bind(valeur)
                .bind(admin.id)
                .execute(&mut *tx)
                .await?;
                resultat.mis_a_jour += 1;
            }
            Some(_) => resultat.ignores += 1,
        }
    }
    tx.commit().await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(), Some(admin.id), "IMPORT", "shared", "traduction", None, None,
        Some(serde_json::json!({
            "langue": langue.code, "ecraser": ecraser, "recues": messages.len(),
            "crees": resultat.crees, "mis_a_jour": resultat.mis_a_jour,
            "ignores": resultat.ignores, "inconnues": resultat.inconnues,
            "parametres_incoherents": resultat.parametres_incoherents,
        })),
        ip.as_deref(), ua.as_deref(),
    )
    .await;

    Ok(ok(resultat))
}

