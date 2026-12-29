// ════════════════════════════════════════════════════════════════════════════
// Propositions de modérateurs d'AfroLang (migration 104)
//
// Accepter désigne la personne pour la salle, comme l'écran « Modérateurs
// attitrés » : même fonction (`moderateurs_afrolang::activer_moderateur`), même
// permission. Une proposition qui attend encore l'accord de la personne n'est
// pas servie ici.
//
//   GET  /api/admin/afrolang/suggestions-moderateur
//   POST /api/admin/afrolang/suggestions-moderateur/{id}/accepter
//   POST /api/admin/afrolang/suggestions-moderateur/{id}/refuser
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::admin::moderateurs_afrolang::activer_moderateur;
use crate::handlers::afrolang_moderation::LIEN_MES_PROPOSITIONS;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::audit;
use crate::verifier_permission;
use crate::ApiResponse;

const MOTIF_MIN: usize = 5;
const MOTIF_MAX: usize = 1000;

#[derive(Debug, Deserialize)]
pub struct SuggestionsQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    /// Salle, personne proposée ou auteur de la proposition
    pub recherche: Option<String>,
    /// `en_attente` (défaut), `acceptee` ou `refusee`
    pub etat: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SuggestionAExaminer {
    pub id: Uuid,
    pub salle_id: Uuid,
    pub salle_titre: String,
    pub salle_pays: Option<String>,
    pub salle_moderateurs: i64,
    pub candidat_id: Uuid,
    pub candidat_nom: String,
    pub candidat_email: String,
    pub candidat_photo: Option<String>,
    /// Salles que la personne modère déjà
    pub candidat_salles: i64,
    /// Vide quand la personne se propose elle-même
    pub auteur_nom: Option<String>,
    pub motivation: String,
    pub disponibilite: Option<String>,
    pub etat: String,
    pub soumise_at: Option<DateTime<Utc>>,
    pub motif_refus: Option<String>,
    pub decide_at: Option<DateTime<Utc>>,
    pub decide_par_nom: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefuserRequest {
    pub motif: String,
}

pub async fn lister(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<SuggestionsQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "afrolang", "modifier");

    let etat = match query.etat.as_deref().filter(|e| !e.is_empty()) {
        None => "en_attente",
        Some(e @ ("en_attente" | "acceptee" | "refusee")) => e,
        Some(autre) => return Err(ApiErreur::Validation(format!("État inconnu : {autre}"))),
    };
    let recherche = query.recherche.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let pagination = PaginationParams {
        page: query.page,
        par_page: query.par_page,
        tri_par: None,
        tri_dir: None,
    };

    const FILTRE: &str = "
         FROM afrolang.suggestion_moderateur g
         JOIN afrolang.salle s ON s.id = g.salle_id
         JOIN iam.utilisateur c ON c.id = g.candidat_id
         LEFT JOIN iam.utilisateur a ON a.id = g.propose_par AND g.propose_par <> g.candidat_id
         LEFT JOIN iam.utilisateur d ON d.id = g.decide_par
        WHERE g.etat = $1
          AND ($2::text IS NULL
               OR POSITION(unaccent(LOWER($2)) IN unaccent(LOWER(
                    s.titre || ' ' || c.prenom || ' ' || c.nom || ' ' || c.email || ' '
                    || COALESCE(a.prenom || ' ' || a.nom, '')))) > 0)";

    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {FILTRE}"))
        .bind(etat)
        .bind(recherche)
        .fetch_one(pool.get_ref())
        .await?;

    // La file se lit du plus ancien au plus récent, l'historique à l'envers.
    let lignes = sqlx::query_as::<_, SuggestionAExaminer>(&format!(
        "SELECT g.id, g.salle_id, s.titre AS salle_titre,
                (SELECT STRING_AGG(p.nom, ', ' ORDER BY p.nom)
                   FROM afrolang.salle_pays_origine o JOIN shared.pays p ON p.id = o.pays_id
                  WHERE o.salle_id = s.id) AS salle_pays,
                (SELECT COUNT(*) FROM afrolang.salle_moderateur m
                  WHERE m.salle_id = s.id AND m.actif) AS salle_moderateurs,
                g.candidat_id, c.prenom || ' ' || c.nom AS candidat_nom, c.email AS candidat_email,
                c.photo_url AS candidat_photo,
                (SELECT COUNT(*) FROM afrolang.salle_moderateur m
                  WHERE m.utilisateur_id = c.id AND m.actif) AS candidat_salles,
                a.prenom || ' ' || a.nom AS auteur_nom,
                g.motivation, g.disponibilite, g.etat, g.soumise_at, g.motif_refus, g.decide_at,
                d.prenom || ' ' || d.nom AS decide_par_nom
         {FILTRE}
         ORDER BY CASE WHEN g.etat = 'en_attente' THEN g.soumise_at END, g.decide_at DESC, g.id
         LIMIT $3 OFFSET $4"
    ))
    .bind(etat)
    .bind(recherche)
    .bind(pagination.par_page())
    .bind(pagination.offset())
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(PaginatedResponse::from_params(lignes, total, &pagination)),
        error: None,
    }))
}

/// Une proposition qui vient d'être tranchée, avec de quoi prévenir.
#[derive(Debug, sqlx::FromRow)]
pub struct SuggestionDecidee {
    pub salle_id: Uuid,
    pub candidat_id: Uuid,
    pub propose_par: Option<Uuid>,
    pub disponibilite: Option<String>,
}

pub async fn accepter(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "afrolang", "modifier");
    let id = path.into_inner();

    let mut tx = pool.begin().await?;
    let s: SuggestionDecidee = sqlx::query_as(
        "UPDATE afrolang.suggestion_moderateur
            SET etat = 'acceptee', decide_par = $2, decide_at = NOW()
          WHERE id = $1 AND etat = 'en_attente'
          RETURNING salle_id, candidat_id, propose_par, disponibilite",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Proposition introuvable ou déjà examinée".into()))?;

    // Entre le dépôt et la décision, la salle a pu fermer ou le compte être suspendu.
    let (salle_ouverte, compte_actif): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM afrolang.salle
                        WHERE id = $1 AND actif AND deleted_at IS NULL),
                EXISTS(SELECT 1 FROM iam.utilisateur
                        WHERE id = $2 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(s.salle_id)
    .bind(s.candidat_id)
    .fetch_one(&mut *tx)
    .await?;
    if !salle_ouverte {
        return Err(ApiErreur::Validation("Cette salle est fermée : refusez la proposition".into()));
    }
    if !compte_actif {
        return Err(ApiErreur::Validation(
            "Le compte de cette personne n'est plus actif : refusez la proposition".into(),
        ));
    }

    // Déjà désignée par l'autre écran : la proposition est simplement close.
    activer_moderateur(&mut tx, s.salle_id, s.candidat_id, admin.id, s.disponibilite.as_deref()).await?;
    tx.commit().await?;

    journaliser(&pool, &req, admin.id, id, "afrolang.suggestion_moderateur.acceptee", None).await;
    prevenir_acceptation(pool.get_ref(), &s).await?;
    Ok(reponse(id))
}

pub async fn refuser(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<RefuserRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "afrolang", "modifier");
    let id = path.into_inner();

    let motif = body.motif.trim();
    if !(MOTIF_MIN..=MOTIF_MAX).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation(format!(
            "Le motif doit contenir entre {MOTIF_MIN} et {MOTIF_MAX} caractères"
        )));
    }

    let s: SuggestionDecidee = sqlx::query_as(
        "UPDATE afrolang.suggestion_moderateur
            SET etat = 'refusee', motif_refus = $3, decide_par = $2, decide_at = NOW()
          WHERE id = $1 AND etat = 'en_attente'
          RETURNING salle_id, candidat_id, propose_par, disponibilite",
    )
    .bind(id)
    .bind(admin.id)
    .bind(motif)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Proposition introuvable ou déjà examinée".into()))?;

    journaliser(&pool, &req, admin.id, id, "afrolang.suggestion_moderateur.refusee", Some(motif)).await;

    let (salle, candidat) = noms(pool.get_ref(), &s).await?;
    prevenir(
        pool.get_ref(),
        s.candidat_id,
        notification::afrolang::MODERATEUR_REFUSE,
        &format!("La proposition de vous confier la modération de la salle AfroLang « {salle} » n'a pas été retenue. Motif : {motif}"),
        LIEN_MES_PROPOSITIONS,
    )
    .await;
    // Le motif parle de la personne proposée : il ne va qu'à elle.
    if let Some(auteur) = s.propose_par.filter(|a| *a != s.candidat_id) {
        prevenir(
            pool.get_ref(),
            auteur,
            notification::afrolang::MODERATEUR_REFUSE,
            &format!("Votre proposition de {candidat} pour la salle AfroLang « {salle} » n'a pas été retenue"),
            LIEN_MES_PROPOSITIONS,
        )
        .await;
    }

    Ok(reponse(id))
}

/// Prévient la personne désignée, et qui l'a proposée.
pub async fn prevenir_acceptation(pool: &PgPool, s: &SuggestionDecidee) -> Result<(), ApiErreur> {
    let (salle, candidat) = noms(pool, s).await?;
    prevenir(
        pool,
        s.candidat_id,
        notification::afrolang::MODERATEUR_DESIGNE,
        &format!("Vous modérez désormais la salle AfroLang « {salle} »"),
        &format!("/afrolang#/salle/{}", s.salle_id),
    )
    .await;
    if let Some(auteur) = s.propose_par.filter(|a| *a != s.candidat_id) {
        prevenir(
            pool,
            auteur,
            notification::afrolang::MODERATEUR_DESIGNE,
            &format!("Votre proposition est retenue : {candidat} modère désormais la salle AfroLang « {salle} »"),
            LIEN_MES_PROPOSITIONS,
        )
        .await;
    }
    Ok(())
}

async fn prevenir(pool: &PgPool, destinataire: Uuid, type_: &str, message: &str, lien: &str) {
    notification::creer_notification(pool, destinataire, type_, message, Some(lien)).await;
}

/// Titre de la salle et nom de la personne proposée.
async fn noms(pool: &PgPool, s: &SuggestionDecidee) -> Result<(String, String), ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT s.titre, u.prenom || ' ' || u.nom
           FROM afrolang.salle s, iam.utilisateur u WHERE s.id = $1 AND u.id = $2",
    )
    .bind(s.salle_id)
    .bind(s.candidat_id)
    .fetch_one(pool)
    .await?)
}

async fn journaliser(
    pool: &PgPool,
    req: &HttpRequest,
    admin_id: Uuid,
    suggestion_id: Uuid,
    action: &str,
    motif: Option<&str>,
) {
    audit::log_action(
        pool,
        Some(admin_id),
        action,
        "afrolang",
        "suggestion_moderateur",
        Some(suggestion_id),
        None,
        motif.map(|m| serde_json::json!({ "motif": m })),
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
