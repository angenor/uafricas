//! Africanité : publications éphémères du fil d'actualité.
//!
//! Spec : `specs/012-africanite-ephemere/spec.md`, puis fil v2, étape 4
//! (migration 84 : défis, vidéo de 30 s, réactions, réponse privée, duels).
//!
//! Trois règles gouvernent tout ce fichier :
//!
//! 1. **L'échéance se constate à la lecture** (`expire_at > NOW()`). Seuls les
//!    fichiers sont effacés par une tournée (`services::africanite::purger`).
//! 2. **Le public est le cercle d'ami(e)s, sans blocage**, recalculé à chaque
//!    lecture (`services::africanite::VISIBLE`).
//! 3. **Une vue est unique par lecteur**, garantie par la clé primaire
//!    composite de `social.africanite_vue`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::services::reaction::Resume;

/// Colonnes de `social.africanite`, dans l'ordre du `FromRow`.
pub const AFRICANITE_COLONNES: &str =
    "a.id, a.auteur_id, a.forme, a.media_url, a.texte, a.couleur_fond, \
     a.legende, a.expire_at, a.created_at, a.defi, a.fichier, a.vignette, a.duree_s, a.traitement, a.duel_id";

/// Ligne brute de `social.africanite`, enrichie de l'auteur et de l'état de vue.
#[derive(Debug, FromRow)]
pub struct AfricaniteRow {
    pub id: Uuid,
    pub auteur_id: Uuid,
    pub forme: String,
    pub media_url: Option<String>,
    pub texte: Option<String>,
    pub couleur_fond: Option<String>,
    pub legende: Option<String>,
    pub expire_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub defi: Option<String>,
    pub fichier: Option<String>,
    pub vignette: Option<String>,
    pub duree_s: Option<i16>,
    pub traitement: String,
    pub duel_id: Option<Uuid>,
    // Jointures
    pub auteur_nom: String,
    pub auteur_prenom: String,
    pub auteur_photo_url: Option<String>,
    /// Le lecteur courant l'a-t-il déjà regardée ?
    pub vue: bool,
    /// Nombre de lecteurs distincts. Servi seulement à l'auteur (FR-020).
    pub nombre_vues: i64,
}

/// Une africanité telle qu'elle est servie au client.
#[derive(Debug, Serialize)]
pub struct AfricaniteResponse {
    pub id: Uuid,
    pub forme: String,
    /// Adresse du fichier : signée pour CE lecteur (coffre) ou ancienne adresse.
    pub media_url: Option<String>,
    /// Image de la vidéo, pour la rangée.
    pub vignette_url: Option<String>,
    pub texte: Option<String>,
    pub couleur_fond: Option<String>,
    pub legende: Option<String>,
    pub defi: Option<String>,
    pub duree_s: Option<i16>,
    /// `true` tant que la vidéo est en conversion (visible de l'auteur seul).
    pub en_preparation: bool,
    pub duel_id: Option<Uuid>,
    pub expire_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub vue: bool,
    /// Absent quand le lecteur n'est pas l'auteur : nul ne voit qui a regardé
    /// une africanité qui n'est pas la sienne (FR-020).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nombre_vues: Option<i64>,
    /// Les douze animaux (« J'aime pas » jamais compté pour un autre).
    pub reactions: Resume,
}

/// Les africanités d'un auteur, regroupées : c'est l'unité de la rangée.
#[derive(Debug, Serialize)]
pub struct AuteurAfricanitesResponse {
    pub auteur_id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub photo_url: Option<String>,
    /// `true` quand le lecteur est l'auteur : sa pastille ouvre la marche.
    pub est_moi: bool,
    /// `true` tant qu'il reste une africanité non vue : c'est l'état de l'anneau.
    pub a_du_nouveau: bool,
    /// A relevé le défi du jour (l'étoile de la rangée).
    pub defi_du_jour: bool,
    pub africanites: Vec<AfricaniteResponse>,
}

/// Corps de `POST /api/africanites/texte` (forme ancienne, gardée).
#[derive(Debug, Deserialize)]
pub struct CreerAfricaniteTexteBody {
    pub texte: String,
    pub couleur_fond: Option<String>,
    pub legende: Option<String>,
}

/// Durée de vie d'une africanité, en heures.
pub const DUREE_VIE_HEURES: i64 = 24;

/// Longueur maximale du texte, alignée sur le CHECK SQL.
pub const TEXTE_MAX: usize = 280;
pub const LEGENDE_MAX: usize = 200;
