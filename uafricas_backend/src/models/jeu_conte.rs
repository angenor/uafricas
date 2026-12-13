//! Contes du terroir (feature 027).
//!
//! Les lignes (`…Row`) portent deux secrets — la vraie suite d'un pari et la
//! position d'un détail caché — et ne sont JAMAIS sérialisées telles quelles
//! vers un membre. Ce qui part vers le navigateur passe par les DTO plus bas,
//! dont les champs sensibles sont des `Option` omises tant que le joueur n'a
//! pas fait son geste (FR-012, FR-014, research R4).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ─── Lignes ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct ConteRow {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub duree_minutes: i16,
    pub couverture_url: Option<String>,
    pub vignette_url: Option<String>,
    pub morale: Option<String>,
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
    pub licence_texte: Option<String>,
    pub contexte_recit: Option<String>,
    pub formule_ouverture: Option<String>,
    pub formule_ouverture_langue: Option<String>,
    pub formule_cloture: Option<String>,
    pub formule_cloture_langue: Option<String>,
    pub etat: String,
    pub motif_retrait: Option<String>,
}

pub const CONTE_COLONNES: &str = "c.id, c.slug, c.titre, c.accroche, c.duree_minutes, c.couverture_url, \
    c.vignette_url, c.morale, c.proverbe_id, c.peuple, c.langue, c.region, c.type_source, \
    c.references_sources, c.auteur_reecriture, c.conteur, c.collecteur, c.date_collecte, \
    c.licence_texte, c.contexte_recit, c.formule_ouverture, c.formule_ouverture_langue, \
    c.formule_cloture, c.formule_cloture_langue, c.etat, c.motif_retrait";

#[derive(Debug, Clone, FromRow)]
pub struct SceneRow {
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
    pub savez_vous: Option<String>,
    pub savez_vous_mot: Option<String>,
    pub savez_vous_traduction: Option<String>,
}

pub const SCENE_COLONNES: &str = "s.id, s.ordre, s.titre, s.texte_alternatif, s.fond_url, \
    s.milieu_url, s.avant_url, s.largeur, s.hauteur, s.credit_auteur, s.licence, s.credit_source_url, \
    s.savez_vous, s.savez_vous_mot, s.savez_vous_traduction";

#[derive(Debug, Clone, FromRow)]
pub struct FragmentRow {
    pub ordre: i16,
    pub moment: String,
    pub texte: String,
    pub texte_langue: Option<String>,
    pub audio_url: Option<String>,
    pub audio_langue_url: Option<String>,
    pub credit_voix: Option<String>,
    pub licence_voix: Option<String>,
    /// Cases illustrées du fragment (migration 66), en tableaux alignés.
    pub cases_url: Vec<String>,
    pub cases_largeur: Vec<i32>,
    pub cases_hauteur: Vec<i32>,
    pub cases_alt: Vec<String>,
    pub cases_credit: Vec<String>,
    pub cases_licence: Vec<String>,
}

/// Les cases sont jointes au fragment : elles ne partent qu'avec lui (un
/// fragment `apres_pari` et ses cases n'arrivent qu'après le choix).
pub const FRAGMENT_COLONNES: &str = "f.ordre, f.moment, f.texte, f.texte_langue, \
    f.audio_url, f.audio_langue_url, f.credit_voix, f.licence_voix, \
    COALESCE(cc.urls, '{}') AS cases_url, COALESCE(cc.largeurs, '{}') AS cases_largeur, \
    COALESCE(cc.hauteurs, '{}') AS cases_hauteur, COALESCE(cc.alts, '{}') AS cases_alt, \
    COALESCE(cc.credits, '{}') AS cases_credit, COALESCE(cc.licences, '{}') AS cases_licence";

/// À joindre après `jeu.fragment_conte f` partout où `FRAGMENT_COLONNES` sert.
pub const FRAGMENT_CASES_JOINTURE: &str = "LEFT JOIN LATERAL (
        SELECT array_agg(c.image_url ORDER BY c.ordre) AS urls,
               array_agg(c.largeur ORDER BY c.ordre) AS largeurs,
               array_agg(c.hauteur ORDER BY c.ordre) AS hauteurs,
               array_agg(c.texte_alternatif ORDER BY c.ordre) AS alts,
               array_agg(COALESCE(c.credit_auteur, '') ORDER BY c.ordre) AS credits,
               array_agg(COALESCE(c.licence, '') ORDER BY c.ordre) AS licences
          FROM jeu.case_conte c
         WHERE c.scene_id = f.scene_id AND c.fragment_ordre = f.ordre) cc ON TRUE";

/// Une case illustrée, servie avec son fragment.
#[derive(Debug, Clone, Serialize)]
pub struct CaseConte {
    pub url: String,
    pub largeur: i32,
    pub hauteur: i32,
    pub alt: String,
}

/// Un personnage placé dans une scène, avec sa fiche du répertoire.
#[derive(Debug, Clone, FromRow)]
pub struct PlacementRow {
    pub id: Uuid,
    pub nom: String,
    pub nom_langue: Option<String>,
    pub langue: Option<String>,
    pub trait_: String,
    pub symbolique: String,
    pub tradition: Option<String>,
    pub silhouette_url: Option<String>,
    pub largeur: Option<i32>,
    pub hauteur: Option<i32>,
    pub credit_auteur: Option<String>,
    pub licence: Option<String>,
    pub credit_source_url: Option<String>,
    pub u: f32,
    pub v: f32,
    pub echelle: f32,
    pub miroir: bool,
}

pub const PLACEMENT_COLONNES: &str = "pe.id, pe.nom, pe.nom_langue, pe.langue, \
    pe.trait AS trait_, pe.symbolique, pe.tradition, pe.silhouette_url, pe.largeur, pe.hauteur, \
    pe.credit_auteur, pe.licence, pe.credit_source_url, sp.u, sp.v, sp.echelle, sp.miroir";

#[derive(Debug, Clone, FromRow)]
pub struct PariRow {
    pub id: Uuid,
    pub question: String,
    pub suites: Vec<String>,
    pub bonne_suite: i16,
}

#[derive(Debug, Clone, FromRow)]
pub struct DetailRow {
    pub id: Uuid,
    pub scene_id: Uuid,
    pub libelle: String,
    pub indice: String,
    pub indice_renforce: Option<String>,
    pub explication: String,
    pub u: f32,
    pub v: f32,
    pub tolerance: f32,
}

pub const DETAIL_COLONNES: &str = "d.id, d.scene_id, d.libelle, d.indice, d.indice_renforce, \
    d.explication, d.u, d.v, d.tolerance";

#[derive(Debug, Clone, FromRow)]
pub struct LectureRow {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    pub conte_id: Uuid,
    pub partie_id: Option<Uuid>,
    pub etat: String,
    pub etoiles: Option<i16>,
    pub bonnes: Option<i16>,
    pub comptees: Option<i16>,
    pub paris_justes: Option<i16>,
    pub paris_faits: Option<i16>,
    pub terminee_at: Option<DateTime<Utc>>,
}

pub const LECTURE_COLONNES: &str = "l.id, l.utilisateur_id, l.conte_id, l.partie_id, l.etat, l.etoiles, \
    l.bonnes, l.comptees, l.paris_justes, l.paris_faits, l.terminee_at";

// ─── DTO communs ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct PaysConte {
    pub iso: String,
    pub nom: String,
    pub principal: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Credit {
    /// `decor`, `silhouette`, `voix`.
    pub objet: String,
    pub libelle: String,
    pub auteur: String,
    pub licence: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Personnage {
    pub id: Uuid,
    pub nom: String,
    pub nom_langue: Option<String>,
    pub langue: Option<String>,
    #[serde(rename = "trait")]
    pub trait_: String,
    pub symbolique: String,
    pub tradition: Option<String>,
    pub silhouette_url: Option<String>,
    pub largeur: Option<i32>,
    pub hauteur: Option<i32>,
    pub u: f32,
    pub v: f32,
    pub echelle: f32,
    pub miroir: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Fragment {
    pub ordre: i16,
    pub moment: String,
    pub texte: String,
    pub texte_langue: Option<String>,
    pub audio_url: Option<String>,
    pub audio_langue_url: Option<String>,
    /// Vide quand le conte n'est pas encore illustré en cases.
    pub cases: Vec<CaseConte>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Couches {
    pub fond: Option<String>,
    pub milieu: Option<String>,
    pub avant: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavezVous {
    pub texte: String,
    pub mot: Option<String>,
    pub traduction: Option<String>,
}

// ─── Public : liste et présentation ──────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ConteListe {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub vignette_url: Option<String>,
    pub peuple: Option<String>,
    pub langue: Option<String>,
    pub region: Option<String>,
    pub pays: Vec<PaysConte>,
    pub duree_minutes: i16,
    pub nombre_scenes: i64,
    pub mes_etoiles: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct ListeContes {
    pub par_pays: std::collections::BTreeMap<String, i64>,
    pub langues: Vec<String>,
    pub contes: Vec<ConteListe>,
}

#[derive(Debug, Serialize)]
pub struct Provenance {
    pub peuple: Option<String>,
    pub langue: Option<String>,
    pub region: Option<String>,
    pub pays: Vec<PaysConte>,
    pub type_source: Option<String>,
    pub references_sources: Option<String>,
    pub auteur_reecriture: Option<String>,
    pub conteur: Option<String>,
    pub collecteur: Option<String>,
    pub date_collecte: Option<NaiveDate>,
    pub licence_texte: Option<String>,
    pub contexte_recit: Option<String>,
    pub formule_ouverture: Option<String>,
    pub formule_ouverture_langue: Option<String>,
    pub formule_cloture: Option<String>,
    pub formule_cloture_langue: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RelecturePublique {
    pub relecteur: String,
    pub qualite: String,
    pub date: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LectureResumee {
    pub id: Uuid,
    pub etat: String,
    pub scenes_franchies: i64,
}

#[derive(Debug, Serialize)]
pub struct ContePresentation {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub accroche: Option<String>,
    pub couverture_url: Option<String>,
    pub vignette_url: Option<String>,
    pub duree_minutes: i16,
    pub nombre_scenes: i64,
    pub nombre_quiz: i64,
    pub provenance: Provenance,
    pub relecture: Option<RelecturePublique>,
    pub ma_lecture: Option<LectureResumee>,
    pub terminee: bool,
}

// ─── Membre : lecture ────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct QuizEtat {
    pub total: i64,
    pub termine: bool,
}

#[derive(Debug, Serialize)]
pub struct EtatLecture {
    pub lecture_id: Uuid,
    pub conte_id: Uuid,
    pub slug: String,
    pub etat: String,
    /// Rang (1…n) de la première scène non franchie ; `total + 1` quand toutes
    /// le sont.
    pub scene_courante: i64,
    pub total: i64,
    pub partie_id: Option<Uuid>,
    pub quiz: QuizEtat,
}

#[derive(Debug, Serialize)]
pub struct PariServi {
    pub question: String,
    pub suites: Vec<String>,
    /// Rang de la vraie suite : servi seulement après le choix, ou en veillée.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vraie: Option<i16>,
    pub mon_choix: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct Position {
    pub u: f32,
    pub v: f32,
}

#[derive(Debug, Serialize)]
pub struct DetailServi {
    pub id: Uuid,
    pub indice: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indice_renforce: Option<String>,
    pub trouve: bool,
    pub passe: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub libelle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explication: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SceneServie {
    pub id: Uuid,
    pub rang: i16,
    pub total: i64,
    pub titre: String,
    pub texte_alternatif: String,
    pub couches: Couches,
    pub largeur: i32,
    pub hauteur: i32,
    pub personnages: Vec<Personnage>,
    pub fragments: Vec<Fragment>,
    pub savez_vous: Option<SavezVous>,
    pub pari: Option<PariServi>,
    /// Absent en veillée : les détails cachés ne s'y cherchent pas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<DetailServi>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub essais_manques: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peut_passer: Option<bool>,
    pub franchie: bool,
    pub credits: Vec<Credit>,
}

#[derive(Debug, Deserialize)]
pub struct PariPayload {
    pub choix: i16,
}

#[derive(Debug, Serialize)]
pub struct RevelationPari {
    pub juste: bool,
    pub vraie: i16,
    pub suite: String,
    /// Le pari avait déjà été fait : ce choix-ci n'a rien changé.
    pub deja_fait: bool,
    pub mon_choix: i16,
    pub fragments_apres: Vec<Fragment>,
}

#[derive(Debug, Deserialize)]
pub struct VisePayload {
    pub u: f32,
    pub v: f32,
}

#[derive(Debug, Serialize)]
pub struct DetailRevele {
    pub id: Uuid,
    pub libelle: String,
    pub explication: String,
    pub position: Position,
}

#[derive(Debug, Serialize)]
pub struct ResultatVisee {
    pub trouve: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<DetailRevele>,
    pub essais_manques: i16,
    pub peut_passer: bool,
}

// ─── Fin de conte, veillée, carnet ───────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct GainConte {
    pub prime_completion: i32,
    pub prime_etoiles: i32,
    pub total: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProverbeLie {
    pub id: Uuid,
    pub contenu: String,
    pub peuple: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Variante {
    pub peuple: String,
    pub pays: Vec<PaysConte>,
    pub resume: String,
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct FinConte {
    pub morale: Option<String>,
    pub proverbe: Option<ProverbeLie>,
    pub formule_cloture: Option<String>,
    pub formule_cloture_langue: Option<String>,
    pub pays: Vec<PaysConte>,
    pub variantes: Vec<Variante>,
    pub credits: Vec<Credit>,
}

#[derive(Debug, Serialize)]
pub struct BilanConte {
    pub conte_id: Uuid,
    pub slug: String,
    pub titre: String,
    pub etoiles: i16,
    pub bonnes: i16,
    pub comptees: i16,
    pub paris_justes: i16,
    pub paris_faits: i16,
    pub gain: GainConte,
    pub premiere_completion: bool,
    pub meilleures_etoiles: i16,
    #[serde(flatten)]
    pub fin: FinConte,
}

/// Une page de la veillée : une scène, ou la fin du conte.
#[derive(Debug, Serialize)]
pub struct PageVeillee {
    pub rang: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<SceneServie>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fin: Option<FinConte>,
}

/// Une entrée du carnet de contes : un conte terminé au moins une fois
/// (FR-030). Elle se déduit des lectures ; un conte retiré y reste, avec sa
/// mention (FR-040).
#[derive(Debug, Serialize, FromRow)]
pub struct EntreeCarnet {
    pub conte_id: Uuid,
    pub slug: String,
    pub titre: String,
    pub vignette_url: Option<String>,
    pub peuple: Option<String>,
    pub morale: Option<String>,
    pub premiere_completion: DateTime<Utc>,
    pub meilleures_etoiles: i16,
    pub retire: bool,
    pub retire_source: bool,
}

#[derive(Debug, Serialize)]
pub struct CarnetContes {
    pub entrees: Vec<EntreeCarnet>,
    /// Contes servables aujourd'hui, pour situer le carnet (« 2 sur 5 »).
    pub contes_disponibles: i64,
}
