// ════════════════════════════════════════════════════════════════════════════
// Proposer un modérateur pour une salle publique d'AfroLang (migration 104)
//
// Un membre se propose, ou propose un autre membre, pour une ou plusieurs
// salles. Une personne proposée par un autre donne d'abord son accord ; l'équipe
// tranche ensuite, salle par salle (`handlers/admin/suggestions_moderateur.rs`).
//
//   GET    /api/afrolang/moderation/suggestions                  les miennes et celles qui me concernent
//   POST   /api/afrolang/moderation/suggestions                  membre au compte actif
//   POST   /api/afrolang/moderation/suggestions/{id}/repondre    la personne proposée
//   DELETE /api/afrolang/moderation/suggestions/{id}             avant la décision
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::afrolang_espace::membre_actif;
use crate::models::notification;
use crate::services::audit;
use crate::ApiResponse;

const MOTIVATION_MIN: usize = 20;
const MOTIVATION_MAX: usize = 600;
const DISPONIBILITE_MAX: usize = 200;
/// Salles dans un même envoi.
const SALLES_PAR_ENVOI: usize = 5;
/// Propositions par membre sur 24 heures glissantes, retraits compris.
const PAR_JOUR: i64 = 10;
/// L'accueil d'AfroLang, panneau « Mes propositions » ouvert.
pub const LIEN_MES_PROPOSITIONS: &str = "/afrolang?moderation=moi";

#[derive(Debug, Deserialize)]
pub struct ProposerRequest {
    /// Absent : le membre se propose lui-même
    pub candidat_id: Option<Uuid>,
    pub salles: Vec<Uuid>,
    pub motivation: String,
    pub disponibilite: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RepondreRequest {
    pub accepte: bool,
    pub disponibilite: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MaSuggestion {
    pub id: Uuid,
    pub salle_id: Uuid,
    pub salle_titre: String,
    pub candidat_id: Uuid,
    pub candidat_nom: String,
    pub auteur_nom: Option<String>,
    /// Je suis la personne proposée
    pub pour_moi: bool,
    /// Je suis l'auteur de la proposition
    pub par_moi: bool,
    pub motivation: String,
    pub disponibilite: Option<String>,
    pub etat: String,
    /// Servi à la personne concernée seulement
    pub motif_refus: Option<String>,
    pub created_at: DateTime<Utc>,
}

fn nettoyer(texte: &str) -> String {
    texte
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|m| m.chars().filter(|c| !c.is_control()).collect::<String>())
                .filter(|m| !m.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn lire_disponibilite(texte: &Option<String>) -> Result<Option<String>, ApiErreur> {
    let propre = nettoyer(texte.as_deref().unwrap_or_default());
    if propre.chars().count() > DISPONIBILITE_MAX {
        return Err(ApiErreur::Validation(format!(
            "Disponibilité : {DISPONIBILITE_MAX} caractères au plus"
        )));
    }
    Ok(Some(propre).filter(|t| !t.is_empty()))
}

/// GET /api/afrolang/moderation/suggestions
pub async fn lister_les_miennes(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;

    // Une proposition reprise par son auteur disparaît pour tous. Les réponses
    // attendues de moi viennent en tête.
    let lignes = sqlx::query_as::<_, MaSuggestion>(
        "SELECT g.id, g.salle_id, s.titre AS salle_titre, g.candidat_id,
                c.prenom || ' ' || c.nom AS candidat_nom,
                a.prenom || ' ' || a.nom AS auteur_nom,
                g.candidat_id = $1 AS pour_moi,
                COALESCE(g.propose_par = $1, FALSE) AS par_moi,
                g.motivation, g.disponibilite, g.etat,
                CASE WHEN g.candidat_id = $1 THEN g.motif_refus END AS motif_refus,
                g.created_at
           FROM afrolang.suggestion_moderateur g
           JOIN afrolang.salle s ON s.id = g.salle_id
           JOIN iam.utilisateur c ON c.id = g.candidat_id
           LEFT JOIN iam.utilisateur a ON a.id = g.propose_par
          WHERE (g.candidat_id = $1 OR g.propose_par = $1) AND g.etat <> 'retiree'
          ORDER BY (g.etat = 'accord' AND g.candidat_id = $1) DESC, g.created_at DESC, g.id
          LIMIT 100",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(lignes), error: None }))
}

/// POST /api/afrolang/moderation/suggestions
///
/// Tout ou rien : si une salle pose problème, rien n'est enregistré et le
/// message la nomme.
pub async fn proposer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<ProposerRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let candidat = body.candidat_id.unwrap_or(moi);
    let pour_un_autre = candidat != moi;

    let motivation = nettoyer(&body.motivation);
    if !(MOTIVATION_MIN..=MOTIVATION_MAX).contains(&motivation.chars().count()) {
        return Err(ApiErreur::Validation(format!(
            "Expliquez la proposition en {MOTIVATION_MIN} à {MOTIVATION_MAX} caractères"
        )));
    }
    // La disponibilité d'un autre se demande à lui, quand il donne son accord.
    let disponibilite = if pour_un_autre { None } else { lire_disponibilite(&body.disponibilite)? };

    let mut salles = body.salles.clone();
    salles.sort_unstable();
    salles.dedup();
    if salles.is_empty() {
        return Err(ApiErreur::Validation("Choisissez au moins une salle".into()));
    }
    if salles.len() > SALLES_PAR_ENVOI {
        return Err(ApiErreur::Validation(format!("{SALLES_PAR_ENVOI} salles au plus par envoi")));
    }

    if pour_un_autre {
        let joignable: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM iam.utilisateur
                            WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)
                AND NOT EXISTS(SELECT 1 FROM social.blocage
                                WHERE (bloqueur_id = $1 AND bloque_id = $2)
                                   OR (bloqueur_id = $2 AND bloque_id = $1))",
        )
        .bind(candidat)
        .bind(moi)
        .fetch_one(pool.get_ref())
        .await?;
        if !joignable {
            return Err(ApiErreur::Validation("Ce membre ne peut pas être proposé".into()));
        }
    }

    let mut tx = pool.begin().await?;

    // Un envoi à la fois par membre : sans quoi deux envois simultanés
    // passeraient tous deux sous la limite.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('suggestion_moderateur:' || $1::text))")
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM afrolang.suggestion_moderateur
          WHERE propose_par = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    if deja + salles.len() as i64 > PAR_JOUR {
        let reste = (PAR_JOUR - deja).max(0);
        return Err(ApiErreur::LimiteAtteinte(format!(
            "{PAR_JOUR} propositions au plus par 24 heures ; il vous en reste {reste}"
        )));
    }

    let mut titres = Vec::with_capacity(salles.len());
    let mut ids: Vec<Uuid> = Vec::with_capacity(salles.len());
    for salle_id in &salles {
        let (titre, deja_moderateur, a_decline): (String, bool, bool) = sqlx::query_as(
            "SELECT s.titre,
                    EXISTS(SELECT 1 FROM afrolang.salle_moderateur m
                            WHERE m.salle_id = s.id AND m.utilisateur_id = $2 AND m.actif),
                    EXISTS(SELECT 1 FROM afrolang.suggestion_moderateur g
                            WHERE g.salle_id = s.id AND g.candidat_id = $2 AND g.etat = 'declinee')
               FROM afrolang.salle s
              WHERE s.id = $1 AND s.actif AND NOT s.suspendu AND s.deleted_at IS NULL",
        )
        .bind(salle_id)
        .bind(candidat)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Une des salles choisies n'est plus ouverte".into()))?;
        if deja_moderateur {
            return Err(ApiErreur::Conflit(if pour_un_autre {
                format!("Ce membre modère déjà la salle « {titre} »")
            } else {
                format!("Vous modérez déjà la salle « {titre} »")
            }));
        }
        // Qui a dit non n'est pas relancé ; il peut toujours se proposer lui-même.
        if pour_un_autre && a_decline {
            return Err(ApiErreur::Conflit(format!(
                "Ce membre ne souhaite pas modérer la salle « {titre} »"
            )));
        }

        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO afrolang.suggestion_moderateur
                (salle_id, candidat_id, propose_par, motivation, disponibilite, etat, soumise_at)
             VALUES ($1, $2, $3, $4, $5,
                     CASE WHEN $6 THEN 'accord' ELSE 'en_attente' END,
                     CASE WHEN $6 THEN NULL ELSE NOW() END)
             ON CONFLICT (salle_id, candidat_id) WHERE etat IN ('accord', 'en_attente') DO NOTHING
             RETURNING id",
        )
        .bind(salle_id)
        .bind(candidat)
        .bind(moi)
        .bind(&motivation)
        .bind(&disponibilite)
        .bind(pour_un_autre)
        .fetch_optional(&mut *tx)
        .await?;
        match id {
            Some(id) => ids.push(id),
            None => {
                return Err(ApiErreur::Conflit(format!(
                    "Une proposition est déjà en cours pour la salle « {titre} »"
                )))
            }
        }
        titres.push(format!("« {titre} »"));
    }
    tx.commit().await?;

    journaliser(&pool, &req, moi, ids[0], "CREATE", Some(serde_json::json!({
        "candidat_id": candidat, "suggestions": ids,
    })))
    .await;

    if pour_un_autre {
        let auteur = nom_de(pool.get_ref(), moi).await?;
        let (mot, liste) = (if titres.len() > 1 { "les salles" } else { "la salle" }, titres.join(", "));
        notification::creer_notification(
            pool.get_ref(),
            candidat,
            notification::afrolang::MODERATEUR_PROPOSE,
            &format!("{auteur} vous propose pour modérer {mot} AfroLang {liste}. Acceptez-vous ?"),
            Some(LIEN_MES_PROPOSITIONS),
        )
        .await;
    }

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "ids": ids })),
        error: None,
    }))
}

/// POST /api/afrolang/moderation/suggestions/{id}/repondre
///
/// La personne proposée accepte (la proposition part à l'équipe) ou décline.
pub async fn repondre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
    body: web::Json<RepondreRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let id = path.into_inner();
    let disponibilite = lire_disponibilite(&body.disponibilite)?;

    let etat: String = sqlx::query_scalar(
        "UPDATE afrolang.suggestion_moderateur
            SET etat = CASE WHEN $3 THEN 'en_attente' ELSE 'declinee' END,
                soumise_at = CASE WHEN $3 THEN NOW() END,
                disponibilite = CASE WHEN $3 THEN $4 END
          WHERE id = $1 AND candidat_id = $2 AND etat = 'accord'
          RETURNING etat",
    )
    .bind(id)
    .bind(moi)
    .bind(body.accepte)
    .bind(&disponibilite)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| {
        ApiErreur::NonTrouve("Cette proposition est introuvable ou n'attend plus de réponse".into())
    })?;

    journaliser(&pool, &req, moi, id, "UPDATE", Some(serde_json::json!({ "etat": etat }))).await;
    Ok(reponse(id))
}

/// DELETE /api/afrolang/moderation/suggestions/{id}
///
/// Reprise avant la décision, par l'auteur ou par la personne proposée.
pub async fn retirer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let id = path.into_inner();

    let retirees = sqlx::query(
        "UPDATE afrolang.suggestion_moderateur SET etat = 'retiree'
          WHERE id = $1 AND (propose_par = $2 OR candidat_id = $2)
            AND etat IN ('accord', 'en_attente')",
    )
    .bind(id)
    .bind(moi)
    .execute(pool.get_ref())
    .await?;
    if retirees.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve(
            "Cette proposition est introuvable ou déjà examinée".into(),
        ));
    }

    journaliser(&pool, &req, moi, id, "UPDATE", Some(serde_json::json!({ "etat": "retiree" }))).await;
    Ok(reponse(id))
}

async fn nom_de(pool: &PgPool, utilisateur_id: Uuid) -> Result<String, ApiErreur> {
    Ok(sqlx::query_scalar("SELECT prenom || ' ' || nom FROM iam.utilisateur WHERE id = $1")
        .bind(utilisateur_id)
        .fetch_one(pool)
        .await?)
}

async fn journaliser(
    pool: &PgPool,
    req: &HttpRequest,
    auteur_id: Uuid,
    suggestion_id: Uuid,
    action: &str,
    detail: Option<serde_json::Value>,
) {
    audit::log_action(
        pool,
        Some(auteur_id),
        action,
        "afrolang",
        "suggestion_moderateur",
        Some(suggestion_id),
        None,
        detail,
        audit::extraire_ip(req).as_deref(),
        audit::extraire_user_agent(req).as_deref(),
    )
    .await;
}

fn reponse(id: Uuid) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    })
}
