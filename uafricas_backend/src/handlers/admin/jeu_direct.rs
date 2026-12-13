//! Back-office du direct (feature 018, US5) : programmation, publication et
//! annulation des matchs et des Grand Quiz, modération des créateurs en vidéo.
//! Permission `jeu.gerer` ; toute mutation est auditée (principe VII).

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::LivekitConfig;
use crate::errors::ApiErreur;
use crate::handlers::jeu_direct::salle_direct;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::jeu_direct::*;
use crate::services::{audit, jeu_direct as direct, livekit_moderation};
use crate::{verifier_permission, ApiResponse};

#[allow(clippy::too_many_arguments)]
async fn auditer(pool: &PgPool, req: &HttpRequest, admin_id: Uuid, action: &str, table: &str,
                 record_id: Option<Uuid>, apres: Option<serde_json::Value>) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin_id), action, "jeu", table, record_id, None, apres, ip.as_deref(), ua.as_deref()).await;
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ─── Matchs ──────────────────────────────────────────────────────────────────

const SELECT_MATCH_ADMIN: &str = "SELECT m.id, m.titre, m.theme, m.pays_a_id, m.pays_b_id, pa.nom AS pays_a, pb.nom AS pays_b,
        m.format, m.createur_a_id, m.createur_b_id,
        NULLIF(TRIM(COALESCE(ua.prenom, '') || ' ' || COALESCE(ua.nom, '')), '') AS createur_a,
        NULLIF(TRIM(COALESCE(ub.prenom, '') || ' ' || COALESCE(ub.nom, '')), '') AS createur_b,
        m.createurs_exclus, m.debut_at, m.duree_minutes, m.sprint_secondes, m.etat,
        m.points_a, m.points_b, m.soutiens_a, m.soutiens_b, m.vainqueur::text AS vainqueur, m.close_at
   FROM jeu.match_direct m
   JOIN shared.pays pa ON pa.id = m.pays_a_id
   JOIN shared.pays pb ON pb.id = m.pays_b_id
   LEFT JOIN iam.utilisateur ua ON ua.id = m.createur_a_id
   LEFT JOIN iam.utilisateur ub ON ub.id = m.createur_b_id
  WHERE m.deleted_at IS NULL";

async fn match_admin(pool: &PgPool, id: Uuid) -> Result<MatchAdmin, ApiErreur> {
    sqlx::query_as::<_, MatchAdmin>(&format!("{SELECT_MATCH_ADMIN} AND m.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Match introuvable".into()))
}

struct MatchValide {
    titre: String,
    theme: String,
    format: String,
    createurs: (Option<Uuid>, Option<Uuid>),
    duree: i16,
    sprint: i16,
}

fn valider_match(b: &MatchRequest) -> Result<MatchValide, ApiErreur> {
    let (titre, theme) = (b.titre.trim().to_string(), b.theme.trim().to_string());
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    if theme.is_empty() || theme.chars().count() > 200 {
        return Err(ApiErreur::Validation("Le thème est obligatoire (200 caractères au plus)".into()));
    }
    if b.pays_a_id == b.pays_b_id {
        return Err(ApiErreur::Validation("Un match oppose deux pays différents".into()));
    }
    let format = b.format.as_deref().unwrap_or("pays").to_string();
    let createurs = match format.as_str() {
        "pays" => (None, None),
        "createurs" => match (b.createur_a_id, b.createur_b_id) {
            (Some(a), Some(bb)) if a != bb => (Some(a), Some(bb)),
            _ => return Err(ApiErreur::Validation("Désignez deux créateurs différents, un par camp".into())),
        },
        _ => return Err(ApiErreur::Validation("Format inconnu".into())),
    };
    let duree = b.duree_minutes.unwrap_or(5);
    let sprint = b.sprint_secondes.unwrap_or(60);
    if !(3..=30).contains(&duree) {
        return Err(ApiErreur::Validation("La durée va de 3 à 30 minutes".into()));
    }
    if !(30..=120).contains(&sprint) {
        return Err(ApiErreur::Validation("Le sprint final va de 30 à 120 secondes".into()));
    }
    if b.debut_at <= Utc::now() {
        return Err(ApiErreur::Validation("Le début doit être dans le futur".into()));
    }
    Ok(MatchValide { titre, theme, format, createurs, duree, sprint })
}

/// GET /api/admin/jeu/directs
pub async fn lister_matchs(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, MatchAdmin>(&format!("{SELECT_MATCH_ADMIN} ORDER BY m.debut_at DESC LIMIT 200"))
        .fetch_all(pool.get_ref())
        .await?;
    Ok(ok(liste))
}

/// GET /api/admin/jeu/directs/{id}
pub async fn obtenir_match(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    // Clôt le match s'il est échu : l'écran d'administration montre le vrai résultat.
    let _ = direct::match_a_jour(pool.get_ref(), id).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/directs
pub async fn creer_match(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<MatchRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let v = valider_match(&corps)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.match_direct (titre, theme, pays_a_id, pays_b_id, format, createur_a_id, createur_b_id,
                                       debut_at, duree_minutes, sprint_secondes, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING id",
    )
    .bind(&v.titre)
    .bind(&v.theme)
    .bind(corps.pays_a_id)
    .bind(corps.pays_b_id)
    .bind(&v.format)
    .bind(v.createurs.0)
    .bind(v.createurs.1)
    .bind(corps.debut_at)
    .bind(v.duree)
    .bind(v.sprint)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_CREE", "match_direct", Some(id),
            Some(serde_json::json!({ "titre": v.titre, "debut_at": corps.debut_at }))).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

/// Le match, s'il n'a pas commencé : sinon 409.
async fn avant_le_debut(pool: &PgPool, id: Uuid) -> Result<MatchAdmin, ApiErreur> {
    let m = match_admin(pool, id).await?;
    if m.debut_at <= Utc::now() || m.etat == "annule" {
        return Err(ApiErreur::Conflit("Ce match a commencé ou a été annulé : il n'est plus modifiable".into()));
    }
    Ok(m)
}

/// PUT /api/admin/jeu/directs/{id}
pub async fn modifier_match(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<MatchRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    avant_le_debut(pool.get_ref(), id).await?;
    let v = valider_match(&corps)?;
    sqlx::query(
        "UPDATE jeu.match_direct SET titre = $2, theme = $3, pays_a_id = $4, pays_b_id = $5, format = $6,
                createur_a_id = $7, createur_b_id = $8, debut_at = $9, duree_minutes = $10,
                sprint_secondes = $11, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(&v.titre)
    .bind(&v.theme)
    .bind(corps.pays_a_id)
    .bind(corps.pays_b_id)
    .bind(&v.format)
    .bind(v.createurs.0)
    .bind(v.createurs.1)
    .bind(corps.debut_at)
    .bind(v.duree)
    .bind(v.sprint)
    .execute(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_MODIFIE", "match_direct", Some(id), None).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/directs/{id}/publier
pub async fn publier_match(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let m = avant_le_debut(pool.get_ref(), id).await?;
    if m.etat != "brouillon" {
        return Err(ApiErreur::Conflit("Ce match est déjà publié".into()));
    }
    sqlx::query("UPDATE jeu.match_direct SET etat = 'publie', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_PUBLIE", "match_direct", Some(id), None).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/directs/{id}/annuler
pub async fn annuler_match(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    avant_le_debut(pool.get_ref(), id).await?;
    sqlx::query("UPDATE jeu.match_direct SET etat = 'annule', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_ANNULE", "match_direct", Some(id), None).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

async fn createur_du_match(pool: &PgPool, id: Uuid, uid: Uuid) -> Result<(), ApiErreur> {
    let m = match_admin(pool, id).await?;
    if m.createur_a_id != Some(uid) && m.createur_b_id != Some(uid) {
        return Err(ApiErreur::NonTrouve("Ce membre n'est pas créateur de ce match".into()));
    }
    Ok(())
}

/// POST /api/admin/jeu/directs/{id}/createurs/{uid}/couper-micro
pub async fn couper_micro(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, cfg: web::Data<LivekitConfig>, chemin: web::Path<(Uuid, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, uid) = chemin.into_inner();
    createur_du_match(pool.get_ref(), id, uid).await?;
    let coupe = livekit_moderation::couper_micro_participant(cfg.get_ref(), &salle_direct(id), &uid.to_string()).await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_MICRO_COUPE", "match_direct", Some(id),
            Some(serde_json::json!({ "createur": uid }))).await;
    Ok(ok(serde_json::json!({ "coupe": coupe })))
}

/// POST /api/admin/jeu/directs/{id}/createurs/{uid}/exclure — définitif pour
/// ce match : le jeton redemandé ne permet plus de publier.
pub async fn exclure(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, cfg: web::Data<LivekitConfig>, chemin: web::Path<(Uuid, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, uid) = chemin.into_inner();
    createur_du_match(pool.get_ref(), id, uid).await?;
    sqlx::query(
        "UPDATE jeu.match_direct SET createurs_exclus = array_append(createurs_exclus, $2), updated_at = NOW()
          WHERE id = $1 AND NOT ($2 = ANY(createurs_exclus))",
    )
    .bind(id)
    .bind(uid)
    .execute(pool.get_ref())
    .await?;
    livekit_moderation::retirer_participant(cfg.get_ref(), &salle_direct(id), &uid.to_string()).await?;
    auditer(pool.get_ref(), &req, admin.id, "DIRECT_CREATEUR_EXCLU", "match_direct", Some(id),
            Some(serde_json::json!({ "createur": uid }))).await;
    Ok(ok(match_admin(pool.get_ref(), id).await?))
}

// ─── Grand Quiz ──────────────────────────────────────────────────────────────

const SELECT_QUIZ_ADMIN: &str = "SELECT q.id, q.titre, q.debut_at, q.nombre_questions, q.duree_question_s, q.pause_s,
        q.modules::text[] AS modules, (q.epreuve_ids IS NOT NULL) AS tire, q.etat, q.derniere_traitee, q.close_at,
        (SELECT COUNT(*) FROM jeu.participant_quiz p WHERE p.quiz_id = q.id) AS inscrits
   FROM jeu.grand_quiz q WHERE q.deleted_at IS NULL";

async fn quiz_admin(pool: &PgPool, id: Uuid) -> Result<QuizAdmin, ApiErreur> {
    sqlx::query_as::<_, QuizAdmin>(&format!("{SELECT_QUIZ_ADMIN} AND q.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Quiz introuvable".into()))
}

struct QuizValide {
    titre: String,
    questions: i16,
    duree: i16,
    pause: i16,
    modules: Vec<String>,
}

async fn valider_quiz(pool: &PgPool, b: &QuizRequest) -> Result<QuizValide, ApiErreur> {
    let titre = b.titre.trim().to_string();
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    let (questions, duree, pause) = (b.nombre_questions.unwrap_or(15), b.duree_question_s.unwrap_or(10), b.pause_s.unwrap_or(5));
    if !(5..=30).contains(&questions) {
        return Err(ApiErreur::Validation("De 5 à 30 questions".into()));
    }
    if !(8..=20).contains(&duree) {
        return Err(ApiErreur::Validation("De 8 à 20 secondes par question".into()));
    }
    if !(3..=10).contains(&pause) {
        return Err(ApiErreur::Validation("De 3 à 10 secondes de pause".into()));
    }
    let mut modules: Vec<String> = b.modules.iter().map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect();
    modules.sort();
    modules.dedup();
    if modules.is_empty() {
        return Err(ApiErreur::Validation("Choisissez au moins un module".into()));
    }
    let connus: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.module WHERE code = ANY($1)")
        .bind(&modules)
        .fetch_one(pool)
        .await?;
    if connus != modules.len() as i64 {
        return Err(ApiErreur::Validation("Module inconnu".into()));
    }
    if b.debut_at <= Utc::now() {
        return Err(ApiErreur::Validation("Le début doit être dans le futur".into()));
    }
    Ok(QuizValide { titre, questions, duree, pause, modules })
}

/// GET /api/admin/jeu/quiz
pub async fn lister_quiz(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, QuizAdmin>(&format!("{SELECT_QUIZ_ADMIN} ORDER BY q.debut_at DESC LIMIT 200"))
        .fetch_all(pool.get_ref())
        .await?;
    Ok(ok(liste))
}

/// GET /api/admin/jeu/quiz/{id}
pub async fn obtenir_quiz(admin: AdminUtilisateur, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let _ = direct::resoudre_quiz(pool.get_ref(), id).await;
    Ok(ok(quiz_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/quiz
pub async fn creer_quiz(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<QuizRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let v = valider_quiz(pool.get_ref(), &corps).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.grand_quiz (titre, debut_at, nombre_questions, duree_question_s, pause_s, modules, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(&v.titre)
    .bind(corps.debut_at)
    .bind(v.questions)
    .bind(v.duree)
    .bind(v.pause)
    .bind(&v.modules)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "QUIZ_CREE", "grand_quiz", Some(id),
            Some(serde_json::json!({ "titre": v.titre, "debut_at": corps.debut_at }))).await;
    Ok(ok(quiz_admin(pool.get_ref(), id).await?))
}

async fn quiz_avant_le_debut(pool: &PgPool, id: Uuid) -> Result<QuizAdmin, ApiErreur> {
    let q = quiz_admin(pool, id).await?;
    if q.debut_at <= Utc::now() || q.etat == "annule" {
        return Err(ApiErreur::Conflit("Ce quiz a commencé ou a été annulé : il n'est plus modifiable".into()));
    }
    Ok(q)
}

/// PUT /api/admin/jeu/quiz/{id} — un quiz publié est retiré : son tirage est
/// refait à la publication suivante.
pub async fn modifier_quiz(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<QuizRequest>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let q = quiz_avant_le_debut(pool.get_ref(), id).await?;
    if q.etat != "brouillon" {
        return Err(ApiErreur::Conflit("Un quiz publié ne se modifie plus : annulez-le et programmez-en un autre".into()));
    }
    let v = valider_quiz(pool.get_ref(), &corps).await?;
    sqlx::query(
        "UPDATE jeu.grand_quiz SET titre = $2, debut_at = $3, nombre_questions = $4, duree_question_s = $5,
                pause_s = $6, modules = $7, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(&v.titre)
    .bind(corps.debut_at)
    .bind(v.questions)
    .bind(v.duree)
    .bind(v.pause)
    .bind(&v.modules)
    .execute(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "QUIZ_MODIFIE", "grand_quiz", Some(id), None).await;
    Ok(ok(quiz_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/quiz/{id}/publier — tire les questions ; 409 s'il n'y
/// a pas assez d'épreuves.
pub async fn publier_quiz(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let q = quiz_avant_le_debut(pool.get_ref(), id).await?;
    if q.etat != "brouillon" {
        return Err(ApiErreur::Conflit("Ce quiz est déjà publié".into()));
    }
    let mut tx = pool.begin().await?;
    let ids = direct::tirer_questions(&mut tx, &q.modules, q.nombre_questions).await?;
    sqlx::query("UPDATE jeu.grand_quiz SET epreuve_ids = $2, etat = 'publie', updated_at = NOW() WHERE id = $1 AND etat = 'brouillon'")
        .bind(id)
        .bind(&ids)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "QUIZ_PUBLIE", "grand_quiz", Some(id), None).await;
    Ok(ok(quiz_admin(pool.get_ref(), id).await?))
}

/// POST /api/admin/jeu/quiz/{id}/annuler
pub async fn annuler_quiz(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    quiz_avant_le_debut(pool.get_ref(), id).await?;
    sqlx::query("UPDATE jeu.grand_quiz SET etat = 'annule', updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "QUIZ_ANNULE", "grand_quiz", Some(id), None).await;
    Ok(ok(quiz_admin(pool.get_ref(), id).await?))
}
