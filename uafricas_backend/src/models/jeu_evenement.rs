//! Les événements (feature 019) : Journée d'un pays et Fresque d'Afrique.
//! Mémoire des familles et défis vidéo enrichissent les modèles de concours.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ─── Journée d'un pays ───────────────────────────────────────────────────────

pub const COLONNES_JOURNEE: &str = "j.id, j.pays_id, p.nom AS pays, LOWER(p.code_iso2) AS code_iso2, j.jour, j.titre, \
     j.accroche, j.multiplicateur, j.concours_id, j.etat";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct JourneeRow {
    pub id: Uuid,
    pub pays_id: Uuid,
    pub pays: String,
    pub code_iso2: Option<String>,
    pub jour: NaiveDate,
    pub titre: String,
    pub accroche: String,
    pub multiplicateur: i16,
    pub concours_id: Option<Uuid>,
    pub etat: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ModuleJournee {
    pub code: String,
    pub libelle: String,
    pub icone: Option<String>,
    pub epreuves: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConcoursBref {
    pub id: Uuid,
    pub titre: String,
}

/// `phase` : `a_venir`, `aujourdhui` ou `passee`.
#[derive(Debug, Clone, Serialize)]
pub struct JourneeDetail {
    pub journee: JourneeRow,
    pub phase: &'static str,
    pub modules: Vec<ModuleJournee>,
    pub concours: Option<ConcoursBref>,
    /// Le lecteur a-t-il déjà joué pendant cette journée ?
    pub j_ai_joue: bool,
    pub joueurs: i64,
}

#[derive(Debug, Deserialize)]
pub struct JourneeRequest {
    pub pays_id: Uuid,
    pub jour: NaiveDate,
    pub titre: String,
    pub accroche: String,
    pub multiplicateur: Option<i16>,
    pub concours_id: Option<Uuid>,
}

// ─── Fresque d'Afrique ───────────────────────────────────────────────────────

pub const COLONNES_FRESQUE: &str = "id, titre, debut_at, duree_heures, delai_pose_s, largeur, hauteur, etat, close_at, created_at";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct FresqueRow {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub duree_heures: i16,
    pub delai_pose_s: i16,
    pub largeur: i16,
    pub hauteur: i16,
    pub etat: String,
    pub close_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Une fresque à son ouverture : l'image complète et la silhouette, UNE lettre
/// par case, ligne après ligne (image : `0`–`f` pour la couleur, `.` pour une
/// case vide ; silhouette : `1` dedans, `0` dehors), et le curseur du journal à
/// partir duquel relire les poses suivantes. Une lettre par case se lit sans
/// décodage et se compresse très bien (gzip de Nginx).
#[derive(Debug, Serialize)]
pub struct FresqueComplete {
    pub fresque: FresqueRow,
    pub phase: &'static str,
    pub fin_at: DateTime<Utc>,
    pub serveur_maintenant: DateTime<Utc>,
    pub image: String,
    pub masque: String,
    pub curseur: i64,
    pub participants: i64,
    pub moi: Option<MoiFresque>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MoiFresque {
    pub peut_poser: bool,
    /// Le compte a été créé après l'ouverture : il regarde seulement.
    pub spectateur: bool,
    pub prochaine_pose_at: Option<DateTime<Utc>>,
    pub poses: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PoseFresque {
    pub id: i64,
    pub x: i16,
    pub y: i16,
    pub couleur: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct RattrapageFresque {
    pub phase: &'static str,
    pub serveur_maintenant: DateTime<Utc>,
    pub poses: Vec<PoseFresque>,
    pub curseur: i64,
    /// Trop de retard : le client recharge l'image entière.
    pub recharger: bool,
    pub participants: i64,
}

#[derive(Debug, Deserialize)]
pub struct PoseRequest {
    pub x: i16,
    pub y: i16,
    pub couleur: i16,
}

#[derive(Debug, Serialize)]
pub struct PoseAcceptee {
    pub prochaine_pose_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct FresqueRequest {
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub duree_heures: Option<i16>,
    pub delai_pose_s: Option<i16>,
    pub largeur: i16,
    pub hauteur: i16,
    /// `largeur × hauteur` lettres `0` ou `1`, ligne après ligne.
    pub masque: String,
}

#[derive(Debug, Deserialize)]
pub struct EffacementRequest {
    pub x: i16,
    pub y: i16,
    pub largeur: i16,
    pub hauteur: i16,
}

#[derive(Debug, Serialize, FromRow)]
pub struct FresqueAdmin {
    pub id: Uuid,
    pub titre: String,
    pub debut_at: DateTime<Utc>,
    pub duree_heures: i16,
    pub delai_pose_s: i16,
    pub largeur: i16,
    pub hauteur: i16,
    pub etat: String,
    pub close_at: Option<DateTime<Utc>>,
    pub poses: i64,
    pub participants: i64,
}

// ─── Cartes du fil ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct CarteJournee {
    pub journee: JourneeRow,
    pub phase: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteFresque {
    pub fresque: FresqueRow,
    pub phase: &'static str,
    pub fin_at: DateTime<Utc>,
    pub participants: i64,
}
