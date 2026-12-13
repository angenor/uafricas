//! « Pose le pays » et « Le Tour d'Afrique » (feature 020) : DTO des deux
//! modes. Les parties elles-mêmes restent des `jeu.partie` (cadres `pose` et
//! `etape`) et se jouent par les routes de partie existantes.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ─── Pose le pays ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ZonePose {
    pub code: &'static str,
    pub libelle: &'static str,
    /// Codes ISO2 en minuscules : le client en tire la liste des pays cliquables.
    pub pays: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct RecordPose {
    pub bonnes: i16,
    pub total: i16,
    pub temps_ms: i32,
    pub atteint_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CombinaisonPose {
    pub zone: &'static str,
    pub indice: &'static str,
    /// Épreuves servables de la combinaison ; sous 3, elle n'est pas jouable.
    pub disponibles: i64,
    /// Nombre de questions d'une série : `min(10, disponibles)`.
    pub taille: i64,
    pub record: Option<RecordPose>,
}

#[derive(Debug, Serialize)]
pub struct CombinaisonsPose {
    pub zones: Vec<ZonePose>,
    pub combinaisons: Vec<CombinaisonPose>,
}

#[derive(Debug, Deserialize)]
pub struct CreerPoseRequest {
    pub zone: String,
    pub indice: String,
}

#[derive(Debug, Serialize)]
pub struct BilanPose {
    pub zone: String,
    pub indice: String,
    /// Cette partie EST le record de la combinaison.
    pub nouveau_record: bool,
    pub record: Option<RecordPose>,
}

// ─── Le Tour d'Afrique ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct PaysPlateau {
    pub iso: String,
    pub pays_id: Uuid,
    pub nom: String,
    /// `voile`, `ouvert`, `bientot` ou `reussi` : calculé, jamais stocké.
    pub etat: &'static str,
    pub etoiles: i16,
    pub epreuves_disponibles: i64,
    /// Date du tampon (première réussite) ; `None` tant que le pays n'est pas réussi (feature 025).
    pub tampon_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Le pays a un décor publié (feature 025).
    pub a_decor: bool,
}

#[derive(Debug, Serialize)]
pub struct CompteursTour {
    pub reussis: i64,
    pub etoiles: i64,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct Plateau {
    pub depart: String,
    /// Pays où poser le pion : dernière étape réussie, sinon départ (feature 025, R3).
    pub pion: String,
    pub pays: Vec<PaysPlateau>,
    pub compteurs: CompteursTour,
}

#[derive(Debug, Deserialize)]
pub struct LancerEtapeRequest {
    pub pays_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct BilanEtape {
    pub pays_id: Uuid,
    pub iso: String,
    pub nom: String,
    /// Étoiles de CETTE partie.
    pub etoiles: i16,
    /// Étoiles gardées sur l'étape (la meilleure note).
    pub meilleures_etoiles: i16,
    /// Score versé par cette partie pour des étoiles nouvelles.
    pub prime: i32,
    /// Pays ouverts par cette réussite, pour l'animation du plateau.
    pub pays_ouverts: Vec<String>,
    /// Date du tampon du pays (première réussite) ; `None` sans étoile (feature 025).
    pub tampon_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Cette partie a posé le tampon : première réussite du pays.
    pub premier_tampon: bool,
    /// Souvenirs déballés par cette partie : rangs des étoiles nouvelles (R1, R2).
    pub souvenirs_gagnes: Vec<crate::models::jeu_tour_decor::Souvenir>,
    /// Langue du salut du décor, révélée seulement ici (FR-013b).
    pub salut_langue: Option<String>,
}

// ─── Administration ──────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ParType {
    pub choix: i64,
    pub carte: i64,
    pub ordre: i64,
    pub paires: i64,
}

#[derive(Debug, Serialize)]
pub struct CouverturePays {
    pub iso: String,
    pub nom: String,
    pub total: i64,
    pub par_type: ParType,
    /// `pret` (au moins le seuil) ou `bientot`.
    pub statut: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ResumeCouverture {
    pub prets: i64,
    pub bientot: i64,
}

#[derive(Debug, Serialize)]
pub struct Couverture {
    pub seuil: i64,
    pub pays: Vec<CouverturePays>,
    pub resume: ResumeCouverture,
}
