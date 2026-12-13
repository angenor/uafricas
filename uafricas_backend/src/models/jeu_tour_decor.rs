//! Décors des pays du Tour d'Afrique en voyage (feature 025, migration 50).
//!
//! Le décor est un habillage : il ne porte aucune règle de jeu. Deux familles
//! de types :
//!
//! - les lignes lues en base (`*Row`) ;
//! - les DTO servis au membre. `DecorArrivee` ne porte **ni souvenirs ni
//!   langue du salut** (research R1) : ils ne partent qu'avec le bilan d'étape
//!   ou le carnet, une fois l'étape jouée.

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct DecorRow {
    pub id: Uuid,
    pub pays_id: Uuid,
    pub photo_url: Option<String>,
    pub photo_alternative: Option<String>,
    pub photo_credit: Option<String>,
    pub photo_source_url: Option<String>,
    pub site_touristique_id: Option<Uuid>,
    pub son_url: Option<String>,
    pub son_credit: Option<String>,
    pub son_source_url: Option<String>,
    pub salut: Option<String>,
    pub salut_traduction: Option<String>,
    pub salut_langue: Option<String>,
    pub etat: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Habitant {
    #[serde(skip)]
    pub id: Uuid,
    pub nom: String,
    pub illustration_url: String,
    pub alternative: String,
    pub credit: String,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Souvenir {
    pub rang: i16,
    pub nom: String,
    pub image_url: String,
    pub alternative: String,
    pub credit: String,
    pub source_url: Option<String>,
}

// ── Arrivée (servie avant l'étape) ──────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct MediaCredite {
    pub url: String,
    pub credit: String,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PhotoDecor {
    pub url: String,
    pub alternative: String,
    pub credit: String,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SalutDecor {
    pub texte: String,
    /// `None` pour le salut de repli (« Bienvenue ! »).
    pub traduction: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HabitantRang {
    pub rang: i16,
    #[serde(flatten)]
    pub habitant: Habitant,
}

/// Ce que voit le membre en arrivant dans un pays. Replis appliqués.
#[derive(Debug, Serialize)]
pub struct DecorArrivee {
    pub iso: String,
    pub nom: String,
    /// `None` : repli sur le drapeau.
    pub photo: Option<PhotoDecor>,
    pub drapeau_url: String,
    pub son: Option<MediaCredite>,
    pub salut: SalutDecor,
    pub habitants: Vec<HabitantRang>,
    /// Le nombre seulement, pour dessiner les paquets à gagner.
    pub souvenirs_a_gagner: i64,
}

// ── Carnet (passeport et sac, dérivés de `jeu.etape_tour`) ──────────────────

#[derive(Debug, Serialize)]
pub struct TamponPasseport {
    pub iso: String,
    pub nom: String,
    pub tampon_at: DateTime<Utc>,
    pub etoiles: i16,
}

#[derive(Debug, Serialize)]
pub struct PochesSac {
    pub iso: String,
    pub nom: String,
    pub souvenirs: Vec<Souvenir>,
    pub a_gagner: i64,
}

#[derive(Debug, Serialize)]
pub struct Carnet {
    pub passeport: Vec<TamponPasseport>,
    pub sac: Vec<PochesSac>,
}
