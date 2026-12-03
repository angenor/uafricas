//! Back-office des Contes du terroir (feature 027, US3).
//!
//! L'éditeur voit TOUT, y compris les deux secrets que le membre ne voit qu'après
//! son geste (vraie suite d'un pari, position d'un détail) : ces DTO ne sont
//! servis que derrière `jeu.gerer` ou `conte.relire`.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Licences acceptées (comme les visites guidées, migration 47).
pub const LICENCES: &[&str] = &["domaine_public", "cc0", "cc_by", "cc_by_sa", "cession"];

// ─── Liste ───────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct ConteAdminListe {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub peuple: Option<String>,
    pub etat: String,
    pub motif_retrait: Option<String>,
    pub nombre_scenes: i64,
    pub servable: bool,
    /// Publié ou approuvé, mais la dernière approbation ne porte plus sur ce texte.
    pub a_relire: bool,
    pub signalements_ouverts: i64,
    pub updated_at: DateTime<Utc>,
}

// ─── Conte complet ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct ConteAdminRow {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub duree_minutes: i16,
    pub couverture_url: Option<String>,
    pub vignette_url: Option<String>,
    pub morale: Option<String>,
    pub morales_leurres: Vec<String>,
    pub proverbe_id: Option<Uuid>,
    pub peuple: Option<String>,
    pub langue: Option<String>,
    pub region: Option<String>,
    pub type_source: Option<String>,
    pub references_sources: Option<String>,
    pub auteur_reecriture: Option<String>,
    pub conteur: Option<String>,
    pub collecteur: Option<String>,
    pub date_collecte: Option<NaiveDate>,
    pub consentement_atteste: bool,
    pub licence_texte: Option<String>,
    pub contexte_recit: Option<String>,
    pub formule_ouverture: Option<String>,
    pub formule_ouverture_langue: Option<String>,
    pub formule_cloture: Option<String>,
    pub formule_cloture_langue: Option<String>,
    pub etat: String,
    pub publie_at: Option<DateTime<Utc>>,
    pub motif_retrait: Option<String>,
    pub cree_par: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

pub const CONTE_ADMIN_COLONNES: &str = "c.id, c.slug, c.titre, c.accroche, c.duree_minutes, \
    c.couverture_url, c.vignette_url, c.morale, c.morales_leurres, c.proverbe_id, c.peuple, c.langue, \
    c.region, c.type_source, c.references_sources, c.auteur_reecriture, c.conteur, c.collecteur, \
    c.date_collecte, c.consentement_atteste, c.licence_texte, c.contexte_recit, c.formule_ouverture, \
    c.formule_ouverture_langue, c.formule_cloture, c.formule_cloture_langue, c.etat, c.publie_at, \
    c.motif_retrait, c.cree_par, c.updated_at";

#[derive(Debug, Serialize, FromRow)]
pub struct PaysAdmin {
    pub pays_id: Uuid,
    pub iso: String,
    pub nom: String,
    pub principal: bool,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct FragmentAdmin {
    pub moment: String,
    pub texte: String,
    pub texte_langue: Option<String>,
    pub audio_url: Option<String>,
    pub audio_langue_url: Option<String>,
    pub credit_voix: Option<String>,
    pub licence_voix: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PlacementAdmin {
    pub personnage_id: Uuid,
    pub nom: String,
    pub silhouette_url: Option<String>,
    pub largeur: Option<i32>,
    pub hauteur: Option<i32>,
    pub u: f32,
    pub v: f32,
    pub echelle: f32,
    pub miroir: bool,
}

/// Pari tel que l'éditeur le voit : suites dans l'ordre stocké (mélangé), et
/// le rang de la vraie.
#[derive(Debug, Serialize)]
pub struct PariAdmin {
    pub question: String,
    pub suites: Vec<String>,
    pub vraie: i16,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct DetailAdmin {
    pub libelle: String,
    pub indice: String,
    pub indice_renforce: Option<String>,
    pub explication: String,
    pub u: f32,
    pub v: f32,
    pub tolerance: f32,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SceneAdminRow {
    pub id: Uuid,
    pub ordre: i16,
    pub titre: String,
    pub texte_alternatif: String,
    pub fond_url: Option<String>,
    pub milieu_url: Option<String>,
    pub avant_url: Option<String>,
    pub largeur: i32,
    pub hauteur: i32,
    pub credit_auteur: Option<String>,
    pub licence: Option<String>,
    pub credit_source_url: Option<String>,
    pub poids_octets: Option<i32>,
    pub savez_vous: Option<String>,
    pub savez_vous_mot: Option<String>,
    pub savez_vous_traduction: Option<String>,
}

pub const SCENE_ADMIN_COLONNES: &str = "s.id, s.ordre, s.titre, s.texte_alternatif, s.fond_url, \
    s.milieu_url, s.avant_url, s.largeur, s.hauteur, s.credit_auteur, s.licence, s.credit_source_url, \
    s.poids_octets, s.savez_vous, s.savez_vous_mot, s.savez_vous_traduction";

#[derive(Debug, Serialize)]
pub struct SceneAdmin {
    #[serde(flatten)]
    pub scene: SceneAdminRow,
    pub fragments: Vec<FragmentAdmin>,
    pub personnages: Vec<PlacementAdmin>,
    pub pari: Option<PariAdmin>,
    pub details: Vec<DetailAdmin>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VarianteAdmin {
    pub peuple: String,
    pub resume: String,
    pub source: String,
    #[serde(default)]
    pub pays_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct EpreuveConte {
    pub id: Uuid,
    pub origine: String,
    pub forme: Option<String>,
    pub etat: String,
    pub enonce: String,
    pub servable: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RelectureAdmin {
    pub id: Uuid,
    pub relecteur_nom: String,
    pub qualite: String,
    pub decision: String,
    pub motif: Option<String>,
    pub empreinte: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ConteAdmin {
    #[serde(flatten)]
    pub conte: ConteAdminRow,
    pub pays: Vec<PaysAdmin>,
    pub scenes: Vec<SceneAdmin>,
    pub variantes: Vec<VarianteAdmin>,
    pub epreuves: Vec<EpreuveConte>,
    pub relectures: Vec<RelectureAdmin>,
    pub servable: bool,
    pub a_relire: bool,
}

// ─── Corps des requêtes ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreerConte {
    pub titre: String,
    pub slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ModifierConte {
    pub titre: String,
    pub slug: String,
    pub accroche: Option<String>,
    pub duree_minutes: i16,
    pub couverture_url: Option<String>,
    pub vignette_url: Option<String>,
    pub morale: Option<String>,
    #[serde(default)]
    pub morales_leurres: Vec<String>,
    pub proverbe_id: Option<Uuid>,
    pub peuple: Option<String>,
    pub langue: Option<String>,
    pub region: Option<String>,
    pub type_source: Option<String>,
    pub references_sources: Option<String>,
    pub auteur_reecriture: Option<String>,
    pub conteur: Option<String>,
    pub collecteur: Option<String>,
    pub date_collecte: Option<NaiveDate>,
    #[serde(default)]
    pub consentement_atteste: bool,
    pub licence_texte: Option<String>,
    pub contexte_recit: Option<String>,
    pub formule_ouverture: Option<String>,
    pub formule_ouverture_langue: Option<String>,
    pub formule_cloture: Option<String>,
    pub formule_cloture_langue: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PaysCorps {
    pub pays_id: Uuid,
    #[serde(default)]
    pub principal: bool,
}

#[derive(Debug, Deserialize)]
pub struct SceneCorps {
    pub titre: String,
    pub texte_alternatif: String,
    pub fond_url: Option<String>,
    pub milieu_url: Option<String>,
    pub avant_url: Option<String>,
    pub largeur: Option<i32>,
    pub hauteur: Option<i32>,
    pub credit_auteur: Option<String>,
    pub licence: Option<String>,
    pub credit_source_url: Option<String>,
    pub savez_vous: Option<String>,
    pub savez_vous_mot: Option<String>,
    pub savez_vous_traduction: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlacementCorps {
    pub personnage_id: Uuid,
    pub u: f32,
    pub v: f32,
    #[serde(default = "un")]
    pub echelle: f32,
    #[serde(default)]
    pub miroir: bool,
}

fn un() -> f32 {
    1.0
}

#[derive(Debug, Deserialize)]
pub struct PariCorps {
    pub question: String,
    pub suites: Vec<String>,
    /// Rang (1…n) de la vraie suite dans `suites` tel qu'envoyé ; le serveur mélange.
    pub vraie: i16,
}

#[derive(Debug, Deserialize)]
pub struct RetraitCorps {
    pub motif: String,
    pub texte: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DecisionRelecture {
    pub qualite: String,
    pub motif: Option<String>,
    #[serde(default)]
    pub atteste_non_sacre: bool,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PersonnageAdmin {
    #[serde(default)]
    pub id: Option<Uuid>,
    #[serde(default)]
    pub slug: Option<String>,
    pub nom: String,
    pub nom_langue: Option<String>,
    pub langue: Option<String>,
    #[serde(rename = "trait")]
    #[sqlx(rename = "trait")]
    pub trait_: String,
    pub symbolique: String,
    pub tradition: Option<String>,
    pub silhouette_url: Option<String>,
    pub largeur: Option<i32>,
    pub hauteur: Option<i32>,
    pub credit_auteur: Option<String>,
    pub licence: Option<String>,
    pub credit_source_url: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SignalementConteAdmin {
    pub id: Uuid,
    pub conte_id: Uuid,
    pub conte_titre: String,
    pub conte_slug: String,
    pub motif: String,
    pub texte: Option<String>,
    pub membre: String,
    pub created_at: DateTime<Utc>,
    pub traite_at: Option<DateTime<Utc>>,
}

/// Un champ manquant ou invalide, nommé pour l'écran (FR-002, US3-1).
#[derive(Debug, Serialize)]
pub struct ManqueSoumission {
    /// `conte`, `scene 3`…
    pub objet: String,
    pub champ: String,
}
