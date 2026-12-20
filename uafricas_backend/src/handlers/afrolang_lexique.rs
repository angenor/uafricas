// ════════════════════════════════════════════════════════════════════════════
// Lexique collaboratif d'Afrolang (migration 70)
//
// Un membre propose une signification et le mot correspondant dans une ou
// plusieurs langues des salles publiques. Rien ne paraît avant validation
// (`handlers/admin/lexique_afrolang.rs`), mot par mot. Les mots validés de même
// signification se lisent ensemble.
//
//   GET    /api/afrolang/lexique            public, mots validés seulement
//   GET    /api/afrolang/lexique/langues    public, langues présentes au lexique
//   POST   /api/afrolang/lexique            membre au compte actif
//   GET    /api/afrolang/lexique/moi        membre, ses propositions
//   DELETE /api/afrolang/lexique/mots/{id}  membre, tant qu'elle est en attente
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::afrolang::langues_des_salles;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::audit;
use crate::ApiResponse;

const SIGNIFICATION_MAX: usize = 200;
const MOT_MAX: usize = 100;
const PRONONCIATION_MAX: usize = 100;
const EXEMPLE_MAX: usize = 300;
/// Mots (donc langues) dans un même envoi.
const MOTS_PAR_ENVOI: usize = 10;
/// Mots proposés par membre sur 24 heures glissantes, retraits compris.
const MOTS_PAR_JOUR: i64 = 30;

#[derive(Debug, Deserialize)]
pub struct LexiqueQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    /// Mot ou signification, sans tenir compte des accents
    pub recherche: Option<String>,
    pub langue: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct EntreeLexique {
    pub signification: String,
    /// `[{ id, langue, mot, prononciation, exemple }]`
    pub mots: serde_json::Value,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LangueLexique {
    pub langue: String,
    pub nombre: i64,
}

#[derive(Debug, Deserialize)]
pub struct MotPropose {
    pub langue: String,
    pub mot: String,
    pub prononciation: Option<String>,
    pub exemple: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProposerMotsRequest {
    pub signification: String,
    pub mots: Vec<MotPropose>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MaPropositionLexique {
    pub id: Uuid,
    pub signification: String,
    pub langue: String,
    pub mot: String,
    pub prononciation: Option<String>,
    pub exemple: Option<String>,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Espaces réduits, caractères de contrôle retirés.
fn nettoyer(texte: &str) -> String {
    texte
        .split_whitespace()
        .map(|m| m.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|m| !m.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn borner(champ: &str, texte: &str, max: usize) -> Result<(), ApiErreur> {
    if texte.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{champ} : {max} caractères au plus")));
    }
    Ok(())
}

fn facultatif(champ: &str, texte: &Option<String>, max: usize) -> Result<Option<String>, ApiErreur> {
    let propre = nettoyer(texte.as_deref().unwrap_or_default());
    borner(champ, &propre, max)?;
    Ok(Some(propre).filter(|t| !t.is_empty()))
}

fn exiger_membre(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".into()))
}

/// GET /api/afrolang/lexique
///
/// Une entrée par signification, avec ses mots validés dans toutes les langues.
/// Filtrer par langue garde les entrées qui ont un mot dans cette langue, et
/// place ce mot en tête.
pub async fn lister_lexique(
    pool: web::Data<PgPool>,
    query: web::Query<LexiqueQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let recherche = query.recherche.as_deref().map(nettoyer).filter(|r| !r.is_empty());
    let langue = query.langue.as_deref().map(nettoyer).filter(|l| !l.is_empty());
    let pagination = PaginationParams {
        page: query.page,
        par_page: query.par_page,
        tri_par: None,
        tri_dir: None,
    };

    // Rang 0 : terme exact, 1 : début de mot, 2 : ailleurs. « eau » ne doit pas
    // arriver après « bateau ».
    const TROUVEES: &str = "
        WITH terme AS (SELECT unaccent(afrolang.normaliser_terme($2::text)) AS t),
        trouvees AS (
            SELECT m.signification_norm,
                   MIN(CASE
                       WHEN terme.t IS NULL THEN 0
                       WHEN terme.t IN (unaccent(m.signification_norm), unaccent(m.mot_norm)) THEN 0
                       WHEN starts_with(unaccent(m.signification_norm), terme.t)
                         OR starts_with(unaccent(m.mot_norm), terme.t) THEN 1
                       ELSE 2 END) AS rang
              FROM afrolang.mot_lexique m CROSS JOIN terme
             WHERE m.etat = 'valide'
               AND ($1::text IS NULL OR m.langue_norm = afrolang.normaliser_terme($1))
               AND (terme.t IS NULL
                    OR POSITION(terme.t IN unaccent(m.signification_norm)) > 0
                    OR POSITION(terme.t IN unaccent(m.mot_norm)) > 0)
             GROUP BY m.signification_norm
        )";

    let total: i64 = sqlx::query_scalar(&format!("{TROUVEES} SELECT COUNT(*) FROM trouvees"))
        .bind(&langue)
        .bind(&recherche)
        .fetch_one(pool.get_ref())
        .await?;

    let entrees = sqlx::query_as::<_, EntreeLexique>(&format!(
        "{TROUVEES}, page AS (
            SELECT signification_norm, rang FROM trouvees
             ORDER BY rang, unaccent(signification_norm), signification_norm
             LIMIT $3 OFFSET $4
         )
         SELECT (ARRAY_AGG(m.signification ORDER BY m.created_at))[1] AS signification,
                JSON_AGG(JSON_BUILD_OBJECT(
                    'id', m.id, 'langue', m.langue, 'mot', m.mot,
                    'prononciation', m.prononciation, 'exemple', m.exemple
                ) ORDER BY (m.langue_norm = afrolang.normaliser_terme($1)) DESC NULLS LAST,
                           unaccent(m.langue_norm), unaccent(m.mot_norm)) AS mots
           FROM page
           JOIN afrolang.mot_lexique m
             ON m.signification_norm = page.signification_norm AND m.etat = 'valide'
          GROUP BY page.signification_norm, page.rang
          ORDER BY page.rang, unaccent(page.signification_norm), page.signification_norm"
    ))
    .bind(&langue)
    .bind(&recherche)
    .bind(pagination.par_page())
    .bind(pagination.offset())
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(PaginatedResponse::from_params(entrees, total, &pagination)),
        error: None,
    }))
}

/// GET /api/afrolang/lexique/langues : celles qui ont au moins un mot validé.
pub async fn lister_langues_lexique(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let langues = sqlx::query_as::<_, LangueLexique>(
        "SELECT MIN(langue) AS langue, COUNT(*) AS nombre
           FROM afrolang.mot_lexique WHERE etat = 'valide'
          GROUP BY langue_norm ORDER BY unaccent(langue_norm)",
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(langues), error: None }))
}

/// POST /api/afrolang/lexique
///
/// Tout ou rien : si un mot existe déjà, rien n'est enregistré et le message le
/// nomme, pour que l'auteur corrige sa saisie au lieu de deviner ce qui a pris.
pub async fn proposer_mots(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<ProposerMotsRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;

    let signification = nettoyer(&body.signification);
    if signification.is_empty() {
        return Err(ApiErreur::Validation("La signification est obligatoire".into()));
    }
    borner("Signification", &signification, SIGNIFICATION_MAX)?;
    if body.mots.is_empty() {
        return Err(ApiErreur::Validation("Ajoutez le mot dans au moins une langue".into()));
    }
    if body.mots.len() > MOTS_PAR_ENVOI {
        return Err(ApiErreur::Validation(format!("{MOTS_PAR_ENVOI} mots au plus par envoi")));
    }

    let compte_actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur
                        WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(auteur_id)
    .fetch_one(pool.get_ref())
    .await?;
    if !compte_actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail".into()));
    }

    // Les langues de la page Afrolang, et elles seules, sous leur écriture.
    let connues: HashMap<String, String> = langues_des_salles(pool.get_ref())
        .await?
        .into_iter()
        .map(|l| (l.trim().to_lowercase(), l))
        .collect();

    let mut mots = Vec::with_capacity(body.mots.len());
    for m in &body.mots {
        let langue_saisie = nettoyer(&m.langue);
        let langue = connues.get(&langue_saisie.to_lowercase()).cloned().ok_or_else(|| {
            ApiErreur::Validation(if langue_saisie.is_empty() {
                "Choisissez une langue pour chaque mot".into()
            } else {
                "Cette langue n'a pas de salle Afrolang : choisissez-la dans la liste".into()
            })
        })?;
        let mot = nettoyer(&m.mot);
        if mot.is_empty() {
            return Err(ApiErreur::Validation(format!("Le mot en {langue} est obligatoire")));
        }
        borner(&format!("Mot en {langue}"), &mot, MOT_MAX)?;
        let prononciation = facultatif("Prononciation", &m.prononciation, PRONONCIATION_MAX)?;
        let exemple = facultatif("Exemple", &m.exemple, EXEMPLE_MAX)?;
        mots.push((langue, mot, prononciation, exemple));
    }

    let mut tx = pool.begin().await?;

    // Un envoi à la fois par membre : sans quoi deux envois simultanés
    // passeraient tous deux sous la limite.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('mot_lexique:' || $1::text))")
        .bind(auteur_id)
        .execute(&mut *tx)
        .await?;
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM afrolang.mot_lexique
          WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(auteur_id)
    .fetch_one(&mut *tx)
    .await?;
    if deja + mots.len() as i64 > MOTS_PAR_JOUR {
        let reste = (MOTS_PAR_JOUR - deja).max(0);
        return Err(ApiErreur::LimiteAtteinte(format!(
            "Vous pouvez proposer {MOTS_PAR_JOUR} mots par 24 heures ; il vous en reste {reste}"
        )));
    }

    let mut ids: Vec<Uuid> = Vec::with_capacity(mots.len());
    let mut doublons: Vec<String> = Vec::new();
    for (langue, mot, prononciation, exemple) in &mots {
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO afrolang.mot_lexique
                (auteur_id, signification, langue, mot, prononciation, exemple)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (langue_norm, mot_norm, signification_norm)
                WHERE etat IN ('en_attente', 'valide') DO NOTHING
             RETURNING id",
        )
        .bind(auteur_id)
        .bind(&signification)
        .bind(langue)
        .bind(mot)
        .bind(prononciation)
        .bind(exemple)
        .fetch_optional(&mut *tx)
        .await?;
        match id {
            Some(id) => ids.push(id),
            None => doublons.push(format!("« {mot} » ({langue})")),
        }
    }
    if !doublons.is_empty() {
        // La transaction abandonnée est annulée : rien n'est enregistré.
        return Err(ApiErreur::Conflit(format!(
            "Déjà au lexique ou en cours de validation avec cette signification : {}. Corrigez ou retirez, puis renvoyez.",
            doublons.join(", ")
        )));
    }
    tx.commit().await?;

    audit::log_action(
        pool.get_ref(),
        Some(auteur_id),
        "CREATE",
        "afrolang",
        "mot_lexique",
        ids.first().copied(),
        None,
        Some(serde_json::json!({ "signification": signification, "mots": ids })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "ids": ids })),
        error: None,
    }))
}

/// GET /api/afrolang/lexique/moi
pub async fn lister_mes_mots(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    pagination: web::Query<PaginationParams>,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM afrolang.mot_lexique WHERE auteur_id = $1 AND etat <> 'retire'",
    )
    .bind(auteur_id)
    .fetch_one(pool.get_ref())
    .await?;
    let mots = sqlx::query_as::<_, MaPropositionLexique>(
        "SELECT id, signification, langue, mot, prononciation, exemple, etat, motif_refus, created_at
           FROM afrolang.mot_lexique
          WHERE auteur_id = $1 AND etat <> 'retire'
          ORDER BY created_at DESC, unaccent(langue_norm), id
          LIMIT $2 OFFSET $3",
    )
    .bind(auteur_id)
    .bind(pagination.par_page())
    .bind(pagination.offset())
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(PaginatedResponse::from_params(mots, total, &pagination)),
        error: None,
    }))
}

/// DELETE /api/afrolang/lexique/mots/{id} : l'auteur reprend un mot en attente.
pub async fn retirer_mon_mot(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;
    let id = path.into_inner();

    let retire = sqlx::query(
        "UPDATE afrolang.mot_lexique SET etat = 'retire'
          WHERE id = $1 AND auteur_id = $2 AND etat = 'en_attente'",
    )
    .bind(id)
    .bind(auteur_id)
    .execute(pool.get_ref())
    .await?;
    if retire.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve(
            "Cette proposition est introuvable ou déjà examinée".into(),
        ));
    }

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}
