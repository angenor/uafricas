//! Ligues hebdomadaires, série d'activité et titres de module (feature 017).

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Division {
    pub code: String,
    pub libelle: String,
    pub rang: i16,
}

/// Une ligne du classement d'une ligue, calculée à la lecture (research R3).
#[derive(Debug, Clone, Serialize)]
pub struct LigneLigue {
    pub rang: i32,
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub pays: Option<String>,
    pub score: i64,
    pub zone: &'static str,
    pub moi: bool,
}

#[derive(Debug, Serialize)]
pub struct LigueEnCours {
    pub id: Uuid,
    pub division: Division,
    pub rang: i32,
    pub effectif: i32,
    pub score_semaine: i64,
    pub zone: &'static str,
    pub fin_semaine: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct SemainePrecedente {
    pub division: String,
    pub rang: i32,
    pub resultat: String,
}

#[derive(Debug, Serialize)]
pub struct SerieJoueur {
    pub jours: i32,
    pub meilleure: i32,
    pub gels: i16,
    pub joue_aujourdhui: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GriotSemaine {
    pub utilisateur_id: Uuid,
    pub auteur: String,
    pub replique: String,
    pub joute: String,
}

#[derive(Debug, Serialize)]
pub struct TableauJoueur {
    pub ligue: Option<LigueEnCours>,
    pub semaine_precedente: Option<SemainePrecedente>,
    pub serie: SerieJoueur,
    pub griot: Option<GriotSemaine>,
}

#[derive(Debug, Serialize)]
pub struct LigueDetail {
    pub id: Uuid,
    pub semaine: NaiveDate,
    pub division: Division,
    pub fin_semaine: DateTime<Utc>,
    pub membres: Vec<LigneLigue>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Champion {
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Legende {
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub jours: i64,
}

#[derive(Debug, Serialize)]
pub struct TitresModule {
    pub champion: Option<Champion>,
    pub legende: Option<Legende>,
}

#[derive(Debug, Serialize)]
pub struct TitreMembre {
    pub titre: &'static str,
    pub module: Option<String>,
    pub libelle: String,
}
