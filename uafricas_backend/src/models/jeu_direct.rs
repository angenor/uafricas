//! Le direct (feature 018) : Match en direct et Grand Quiz.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

pub const COLONNES_MATCH: &str = "id, titre, theme, pays_a_id, pays_b_id, format, createur_a_id, createur_b_id, \
     debut_at, duree_minutes, sprint_secondes, etat, points_a, points_b, soutiens_a, soutiens_b, \
     vainqueur, close_at, created_at";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct MatchDirectRow {
    pub id: Uuid,
    pub titre: String,
    pub theme: String,
    pub pays_a_id: Uuid,
    pub pays_b_id: Uuid,
    pub format: String,
    pub createur_a_id: Option<Uuid>,
    pub createur_b_id: Option<Uuid>,
    pub debut_at: DateTime<Utc>,
    pub duree_minutes: i16,
    pub sprint_secondes: i16,
    pub etat: String,
    pub points_a: i32,
    pub points_b: i32,
    pub soutiens_a: i32,
    pub soutiens_b: i32,
    pub vainqueur: Option<String>,
    pub close_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaysBref {
    pub id: Uuid,
    pub nom: String,
    pub code_iso2: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchPublic {
    pub id: Uuid,
    pub titre: String,
    pub theme: String,
    pub format: String,
    pub debut_at: DateTime<Utc>,
    pub fin_at: DateTime<Utc>,
    pub sprint_at: DateTime<Utc>,
    pub pays_a: PaysBref,
    pub pays_b: PaysBref,
    pub createur_a: Option<String>,
    pub createur_b: Option<String>,
}

/// L'état d'un match, servi toutes les 3 secondes : moins de 1 Ko (SC-004).
#[derive(Debug, Clone, Serialize)]
pub struct EtatMatch {
    pub phase: &'static str,
    pub serveur_maintenant: DateTime<Utc>,
    pub debut_at: DateTime<Utc>,
    pub fin_at: DateTime<Utc>,
    pub sprint_at: DateTime<Utc>,
    pub points_a: i32,
    pub points_b: i32,
    pub soutiens_a: i32,
    pub soutiens_b: i32,
    pub vainqueur: Option<String>,
    pub mon_camp: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MatchDetail {
    pub r#match: MatchPublic,
    pub etat: EtatMatch,
}

#[derive(Debug, Deserialize)]
pub struct VoteDirectRequest {
    pub camp: String,
}

#[derive(Debug, Serialize)]
pub struct JetonDirect {
    pub url: String,
    pub jeton: String,
    pub salle: String,
    pub peut_publier: bool,
}

// ─── Grand Quiz ──────────────────────────────────────────────────────────────

pub const COLONNES_QUIZ: &str = "id, titre, debut_at, nombre_questions, duree_question_s, pause_s, modules, \
     epreuve_ids, etat, derniere_traitee, close_at, created_at";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct GrandQuizRow {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: i16,
    pub duree_question_s: i16,
    pub pause_s: i16,
    pub modules: Vec<String>,
    #[serde(skip_serializing)]
    pub epreuve_ids: Option<Vec<Uuid>>,
    pub etat: String,
    pub derniere_traitee: i16,
    pub close_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestionQuiz {
    pub enonce: String,
    pub propositions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RevelationQuiz {
    pub bonne_reponse: i16,
    pub part_correcte: i32,
    pub survivants: i64,
    pub neutralisee: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SurvivantsPays {
    pub pays: String,
    pub survivants: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MoiQuiz {
    pub inscrit: bool,
    pub elimine_a: Option<i16>,
    pub repondu: bool,
    pub correcte: Option<bool>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct VainqueurQuiz {
    pub nom: String,
    pub pays: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaysQuiz {
    pub pays: String,
    pub survivants: i64,
    pub bonnes: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultatQuiz {
    pub vainqueurs: Vec<VainqueurQuiz>,
    pub pays: Vec<PaysQuiz>,
}

/// L'état d'un quiz : JAMAIS la bonne réponse pendant une question (FR-017).
#[derive(Debug, Clone, Serialize)]
pub struct EtatQuiz {
    pub phase: &'static str,
    pub serveur_maintenant: DateTime<Utc>,
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: i16,
    pub numero: i16,
    pub fin_phase_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<QuestionQuiz>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revelation: Option<RevelationQuiz>,
    pub survivants_par_pays: Vec<SurvivantsPays>,
    pub inscrits: i64,
    pub moi: Option<MoiQuiz>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resultat: Option<ResultatQuiz>,
}

#[derive(Debug, Deserialize)]
pub struct ReponseQuizRequest {
    pub numero: i16,
    pub proposition: i16,
}

#[derive(Debug, Serialize, FromRow)]
pub struct QuizListe {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: i16,
    pub duree_question_s: i16,
    pub pause_s: i16,
    pub close_at: Option<DateTime<Utc>>,
    pub inscrits: i64,
}

// ─── Administration ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct MatchRequest {
    pub titre: String,
    pub theme: String,
    pub pays_a_id: Uuid,
    pub pays_b_id: Uuid,
    pub format: Option<String>,
    pub createur_a_id: Option<Uuid>,
    pub createur_b_id: Option<Uuid>,
    pub debut_at: DateTime<Utc>,
    pub duree_minutes: Option<i16>,
    pub sprint_secondes: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct QuizRequest {
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: Option<i16>,
    pub duree_question_s: Option<i16>,
    pub pause_s: Option<i16>,
    pub modules: Vec<String>,
}

// ─── Cartes du fil ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct CarteDirect {
    pub r#match: MatchPublic,
    pub etat: EtatMatch,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuizBref {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: i16,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteGrandQuiz {
    pub quiz: QuizBref,
    pub phase: &'static str,
    pub inscrits: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resultat: Option<ResultatQuiz>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct MatchAdmin {
    pub id: Uuid,
    pub titre: String,
    pub theme: String,
    pub pays_a_id: Uuid,
    pub pays_b_id: Uuid,
    pub pays_a: String,
    pub pays_b: String,
    pub format: String,
    pub createur_a_id: Option<Uuid>,
    pub createur_b_id: Option<Uuid>,
    pub createur_a: Option<String>,
    pub createur_b: Option<String>,
    pub createurs_exclus: Vec<Uuid>,
    pub debut_at: DateTime<Utc>,
    pub duree_minutes: i16,
    pub sprint_secondes: i16,
    pub etat: String,
    pub points_a: i32,
    pub points_b: i32,
    pub soutiens_a: i32,
    pub soutiens_b: i32,
    pub vainqueur: Option<String>,
    pub close_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct QuizAdmin {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub nombre_questions: i16,
    pub duree_question_s: i16,
    pub pause_s: i16,
    pub modules: Vec<String>,
    pub tire: bool,
    pub etat: String,
    pub derniere_traitee: i16,
    pub close_at: Option<DateTime<Utc>>,
    pub inscrits: i64,
}
