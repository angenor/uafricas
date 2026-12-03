//! Bataille des alliances (feature 017) : alliances, joutes, manches,
//! répliques et voix.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AllianceRow {
    pub id: Uuid,
    pub peuple_a: String,
    pub peuple_b: String,
    pub description: String,
    pub pays: Option<String>,
    pub created_at: DateTime<Utc>,
}

pub const COLONNES_JOUTE: &str = "j.id, j.alliance_id, j.titre, j.ouverture_at, j.duree_manche_heures, \
     j.etat, j.vainqueur, j.close_at, j.created_at";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct JouteRow {
    pub id: Uuid,
    pub alliance_id: Uuid,
    pub titre: String,
    pub ouverture_at: DateTime<Utc>,
    pub duree_manche_heures: i16,
    pub etat: String,
    pub vainqueur: Option<String>,
    pub close_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct MancheJouteRow {
    pub id: Uuid,
    pub joute_id: Uuid,
    pub numero: i16,
    pub defi: String,
    pub close_at: Option<DateTime<Utc>>,
    pub issue: Option<String>,
    pub replique_gagnante_id: Option<Uuid>,
}

/// Une réplique telle que tout le monde la voit (publiée seulement).
#[derive(Debug, Clone, Serialize)]
pub struct RepliquePublique {
    pub id: Uuid,
    pub camp: String,
    pub auteur_id: Uuid,
    pub auteur: String,
    pub texte: String,
    pub audio_url: Option<String>,
    /// Voix comptées : après son propre vote, ou à la clôture de la manche.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voix: Option<i32>,
    pub gagnante: bool,
}

/// La réplique du lecteur, quel que soit son état (motif d'un rejet compris).
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct MaReplique {
    pub id: Uuid,
    pub texte: String,
    pub audio_url: Option<String>,
    pub etat: String,
    pub motif_rejet: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MancheVue {
    pub numero: i16,
    pub defi: String,
    pub ouverte_at: DateTime<Utc>,
    pub echeance_at: DateTime<Utc>,
    /// `a_venir`, `ouverte` ou `close`.
    pub etat: &'static str,
    pub issue: Option<String>,
    pub repliques: Vec<RepliquePublique>,
    pub ma_replique: Option<MaReplique>,
    pub mon_vote: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScoreJoute {
    pub a: i32,
    pub b: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct JouteDetail {
    pub joute: JouteRow,
    pub alliance: AllianceRow,
    pub mon_camp: Option<String>,
    pub manches: Vec<MancheVue>,
    pub score: ScoreJoute,
    pub vainqueur: Option<String>,
    pub close: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct JouteListee {
    pub id: Uuid,
    pub titre: String,
    pub peuple_a: String,
    pub peuple_b: String,
    pub ouverture_at: DateTime<Utc>,
    pub duree_manche_heures: i16,
    pub vainqueur: Option<String>,
    pub close_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct VoteRepliqueRequest {
    pub replique_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct SignalementRepliqueRequest {
    pub motif: String,
}

// ─── Administration ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct AllianceRequest {
    pub peuple_a: String,
    pub peuple_b: String,
    pub description: String,
    pub pays: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct JouteRequest {
    pub alliance_id: Uuid,
    pub titre: String,
    pub ouverture_at: DateTime<Utc>,
    pub duree_manche_heures: Option<i16>,
    pub defis: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct RejetRequest {
    pub motif: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct JouteAdmin {
    pub id: Uuid,
    pub titre: String,
    pub peuple_a: String,
    pub peuple_b: String,
    pub ouverture_at: DateTime<Utc>,
    pub duree_manche_heures: i16,
    pub etat: String,
    pub vainqueur: Option<String>,
    pub close_at: Option<DateTime<Utc>>,
    pub en_attente: i64,
    pub publiees: i64,
}

#[derive(Debug, Serialize)]
pub struct JouteAdminDetail {
    pub joute: JouteRow,
    pub alliance: AllianceRow,
    pub defis: Vec<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RepliqueModeration {
    pub id: Uuid,
    pub joute_id: Uuid,
    pub joute: String,
    pub numero: i16,
    pub camp: String,
    pub peuple: String,
    pub auteur: String,
    pub texte: String,
    pub audio_url: Option<String>,
    pub etat: String,
    pub motif_rejet: Option<String>,
    pub nombre_signalements: i32,
    pub voix: i32,
    pub gagnante: bool,
    pub codimoi_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}
