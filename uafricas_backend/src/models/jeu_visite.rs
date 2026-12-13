//! Visites guidées de sites africains (feature 023).
//!
//! Les lignes (`…Row`) portent des secrets — la position et la tolérance des
//! points d'intérêt — et ne sont JAMAIS sérialisées telles quelles vers un
//! membre. Ce qui part vers le navigateur passe par les DTO plus bas, dont les
//! champs sensibles sont des `Option` omises tant que le point n'est pas
//! trouvé (FR-007, research R8).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::models::jeu::Presentation;

// ─── Lignes ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct VisiteRow {
    pub id: Uuid,
    pub site_touristique_id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub introduction: String,
    pub duree_minutes: i16,
    pub difficulte: i16,
    pub vignette_url: Option<String>,
    pub etat: String,
    pub publie_at: Option<DateTime<Utc>>,
}

pub const VISITE_COLONNES: &str = "v.id, v.site_touristique_id, v.slug, v.titre, v.accroche, \
     v.introduction, v.duree_minutes, v.difficulte, v.vignette_url, v.etat, v.publie_at";

#[derive(Debug, Clone, FromRow)]
pub struct ArretRow {
    pub id: Uuid,
    pub visite_id: Uuid,
    pub ordre: i16,
    pub titre: String,
    pub narration: String,
    pub nature: String,
    pub media_url: String,
    pub vignette_url: Option<String>,
    pub largeur: i32,
    pub hauteur: i32,
    pub texte_alternatif: String,
    pub vue_u: Option<f32>,
    pub vue_v: Option<f32>,
    pub credit_auteur: Option<String>,
    pub licence: Option<String>,
    pub licence_libelle: Option<String>,
    pub credit_source_url: Option<String>,
    pub epreuve_id: Option<Uuid>,
}

pub const ARRET_COLONNES: &str = "a.id, a.visite_id, a.ordre, a.titre, a.narration, a.nature, \
     a.media_url, a.vignette_url, a.largeur, a.hauteur, a.texte_alternatif, a.vue_u, a.vue_v, \
     a.credit_auteur, a.licence, a.licence_libelle, a.credit_source_url, a.epreuve_id";

/// Un point d'intérêt, SECRETS compris (`u`, `v`, `tolerance`).
#[derive(Debug, Clone, FromRow)]
pub struct PointRow {
    pub id: Uuid,
    pub arret_id: Uuid,
    pub ordre: i16,
    pub libelle: String,
    pub indice: String,
    pub indice_renforce: Option<String>,
    pub explication: String,
    pub u: f32,
    pub v: f32,
    pub tolerance: f32,
    pub obligatoire: bool,
}

pub const POINT_COLONNES: &str = "p.id, p.arret_id, p.ordre, p.libelle, p.indice, \
     p.indice_renforce, p.explication, p.u, p.v, p.tolerance, p.obligatoire";

#[derive(Debug, Clone, FromRow)]
pub struct TentativeRow {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    pub visite_id: Uuid,
    pub partie_id: Option<Uuid>,
    pub etat: String,
    pub etoiles: Option<i16>,
    pub bonnes: Option<i16>,
    pub comptees: Option<i16>,
    pub commencee_at: DateTime<Utc>,
    pub terminee_at: Option<DateTime<Utc>>,
}

pub const TENTATIVE_COLONNES: &str = "t.id, t.utilisateur_id, t.visite_id, t.partie_id, t.etat, \
     t.etoiles, t.bonnes, t.comptees, t.commencee_at, t.terminee_at";

// ─── DTO publics ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaysCourt {
    pub iso: String,
    pub nom: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiteCourt {
    pub id: Uuid,
    pub nom: String,
    pub fiche_pays_id: Uuid,
}

/// Une visite dans la liste publique.
#[derive(Debug, Serialize)]
pub struct VisiteListe {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub vignette_url: Option<String>,
    pub pays: PaysCourt,
    pub region: Option<String>,
    pub site: SiteCourt,
    pub duree_minutes: i16,
    pub difficulte: i16,
    pub nombre_arrets: i64,
    /// Meilleure note du membre connecté ; `None` s'il n'a jamais terminé la
    /// visite, ou s'il est visiteur.
    pub mes_etoiles: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct ListeVisites {
    /// Nombre de visites publiées par pays (ISO2), pour colorer la carte.
    pub par_pays: std::collections::BTreeMap<String, i64>,
    pub visites: Vec<VisiteListe>,
}

#[derive(Debug, Serialize)]
pub struct TentativeResumee {
    pub id: Uuid,
    pub etat: String,
    pub arrets_franchis: i64,
}

/// Présentation avant de commencer : AUCUN média d'arrêt, aucun point, aucun
/// crédit (ils pourraient donner les réponses).
#[derive(Debug, Serialize)]
pub struct VisitePresentation {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub introduction: String,
    pub vignette_url: Option<String>,
    pub pays: PaysCourt,
    pub site: SiteCourt,
    pub duree_minutes: i16,
    pub difficulte: i16,
    pub nombre_arrets: i64,
    pub nombre_quiz: i64,
    pub ma_tentative: Option<TentativeResumee>,
    pub terminee: bool,
}

// ─── DTO de jeu (membre) ─────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ArretSommaire {
    pub id: Uuid,
    pub ordre: i16,
    pub titre: String,
    /// `franchi`, `courant` ou `a_venir`.
    pub statut: &'static str,
}

/// Un point tel que le membre le voit. `libelle`, `explication`, `u` et `v`
/// ne sont présents QUE si le point est trouvé ou passé.
#[derive(Debug, Serialize)]
pub struct PointServi {
    pub id: Uuid,
    pub indice: String,
    pub obligatoire: bool,
    /// `a_trouver`, `trouve` ou `passe`.
    pub statut: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub libelle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explication: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreditArret {
    pub arret: String,
    pub auteur: Option<String>,
    pub licence_libelle: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EtatQuiz {
    pub present: bool,
    pub servi: bool,
    pub repondu: bool,
    /// Rang de l'épreuve dans la partie de la tentative.
    pub rang: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct ArretCourant {
    pub id: Uuid,
    pub ordre: i16,
    pub titre: String,
    pub narration: String,
    pub nature: String,
    pub media_url: String,
    pub largeur: i32,
    pub hauteur: i32,
    pub texte_alternatif: String,
    pub vue_u: Option<f32>,
    pub vue_v: Option<f32>,
    pub points: Vec<PointServi>,
    pub essais_manques: i16,
    /// Indice renforcé d'un point encore à trouver, servi après 5 visées manquées.
    pub indices_renforces: Vec<IndiceRenforce>,
    pub passer_dispo: bool,
    pub quiz: EtatQuiz,
    pub resolu: bool,
    /// Présent seulement une fois l'arrêt résolu (research R7).
    pub credit: Option<CreditArret>,
}

#[derive(Debug, Serialize)]
pub struct IndiceRenforce {
    pub point_id: Uuid,
    pub texte: String,
}

#[derive(Debug, Serialize)]
pub struct EtatTentative {
    pub tentative_id: Uuid,
    pub visite_id: Uuid,
    pub slug: String,
    pub etat: String,
    pub partie_id: Option<Uuid>,
    pub arrets: Vec<ArretSommaire>,
    /// `None` quand tous les arrêts sont franchis : il reste à terminer.
    pub arret_courant: Option<ArretCourant>,
}

#[derive(Debug, Deserialize)]
pub struct VisePayload {
    pub u: f32,
    pub v: f32,
}

#[derive(Debug, Serialize)]
pub struct PointRevele {
    pub id: Uuid,
    pub libelle: String,
    pub explication: String,
    pub u: f32,
    pub v: f32,
}

#[derive(Debug, Serialize)]
pub struct ResultatVisee {
    pub trouve: bool,
    pub point: Option<PointRevele>,
    pub etat: EtatTentative,
}

#[derive(Debug, Serialize)]
pub struct QuizServi {
    pub presentation: Presentation,
    pub etat: EtatTentative,
}

#[derive(Debug, Serialize)]
pub struct GainVisite {
    pub prime_completion: i32,
    pub prime_etoiles: i32,
    pub total: i32,
}

#[derive(Debug, Serialize)]
pub struct BilanVisite {
    pub visite_id: Uuid,
    pub slug: String,
    pub titre: String,
    pub etoiles: i16,
    pub bonnes: i16,
    pub comptees: i16,
    pub gain: GainVisite,
    pub premiere_completion: bool,
    pub meilleures_etoiles: i16,
    pub credits: Vec<CreditArret>,
    pub site: SiteCourt,
}

#[derive(Debug, Serialize)]
pub struct Tampon {
    pub visite_id: Uuid,
    pub slug: String,
    pub titre: String,
    pub site: String,
    pub pays: PaysCourt,
    pub premiere_completion_at: DateTime<Utc>,
    pub meilleures_etoiles: i16,
}
