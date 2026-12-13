//! Modèles du jeu (schéma `jeu`, feature 013).
//!
//! Règle de sérialisation qui porte la sécurité : [`EpreuveServie`] et
//! [`Correction`] sont deux types DISTINCTS. La bonne réponse n'existe dans
//! aucun type renvoyé avant la réponse du membre, ce n'est pas un champ qu'on
//! pense à omettre, c'est un champ qui n'existe pas (FR-027).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ─── Règles ──────────────────────────────────────────────────────────────────

/// Le singleton `jeu.regles`. Tout est en `SMALLINT` côté SQL, donc en `i16`.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ReglesJeu {
    pub taille_partie: i16,
    pub taille_defi_jour: i16,
    pub taille_defi_semaine: i16,
    pub taille_duel: i16,
    pub temps_epreuve_s: i16,
    pub score_facile: i16,
    pub score_moyen: i16,
    pub score_difficile: i16,
    pub prime_defi_jour: i16,
    pub prime_defi_semaine: i16,
    pub prime_duel_victoire: i16,
    pub prime_duel_nul: i16,
    pub delai_duel_h: i16,
    pub delai_direct_min: i16,
    pub grace_direct_s: i16,
    pub pause_revelation_s: i16,
    pub duels_comptes_par_paire_jour: i16,
    pub duels_comptes_par_membre_jour: i16,
    pub joueurs_par_pays: i16,
    /// Temps ajouté aux épreuves « ordre » et « paires » (feature 014).
    pub majoration_ordre_paires_s: i16,
    pub prime_concours_participation: i16,
    /// Trois montants décroissants : 1ʳᵉ, 2ᵉ et 3ᵉ place d'un concours.
    pub prime_concours_podium: Vec<i16>,
    /// Prime par étoile nouvelle d'une étape du Tour d'Afrique (feature 020).
    #[serde(default = "prime_etoile_par_defaut")]
    pub prime_etoile_tour: i16,
    /// Départ du Tour d'un membre sans pays africain (feature 020, R5).
    #[serde(default)]
    pub pays_depart_tour_id: Option<Uuid>,
    /// « Quatre regards, un mot » (feature 026) : coût d'un indice, en
    /// pourcentage du score de l'épreuve. Jamais des points d'engagement.
    #[serde(default = "cout_lettre_par_defaut")]
    pub cout_indice_lettre_pct: i16,
    #[serde(default = "cout_intrus_par_defaut")]
    pub cout_indice_intrus_pct: i16,
    /// Visites guidées (feature 023) : prime de la première visite terminée,
    /// puis prime par étoile nouvelle. Bornes : `ck_regles_prime_*visite` (0 à 1000).
    #[serde(default = "prime_visite_par_defaut")]
    pub prime_visite: i16,
    #[serde(default = "prime_etoile_visite_par_defaut")]
    pub prime_etoile_visite: i16,
    /// Contes du terroir (feature 027) : prime de la première lecture terminée,
    /// puis prime par étoile nouvelle. Bornes : `ck_regles_prime_*conte` (0 à 1000).
    #[serde(default = "prime_conte_par_defaut")]
    pub prime_conte: i16,
    #[serde(default = "prime_etoile_conte_par_defaut")]
    pub prime_etoile_conte: i16,
}

fn prime_visite_par_defaut() -> i16 {
    50
}

fn prime_etoile_visite_par_defaut() -> i16 {
    20
}

fn prime_conte_par_defaut() -> i16 {
    30
}

fn prime_etoile_conte_par_defaut() -> i16 {
    15
}

fn cout_lettre_par_defaut() -> i16 {
    25
}

fn cout_intrus_par_defaut() -> i16 {
    30
}

fn prime_etoile_par_defaut() -> i16 {
    5
}

pub const REGLES_COLONNES: &str = "taille_partie, taille_defi_jour, taille_defi_semaine, taille_duel, \
     temps_epreuve_s, score_facile, score_moyen, score_difficile, prime_defi_jour, \
     prime_defi_semaine, prime_duel_victoire, prime_duel_nul, delai_duel_h, delai_direct_min, \
     grace_direct_s, pause_revelation_s, duels_comptes_par_paire_jour, \
     duels_comptes_par_membre_jour, joueurs_par_pays, majoration_ordre_paires_s, \
     prime_concours_participation, prime_concours_podium, prime_etoile_tour, pays_depart_tour_id, \
     cout_indice_lettre_pct, cout_indice_intrus_pct, prime_visite, prime_etoile_visite, \
     prime_conte, prime_etoile_conte";

impl ReglesJeu {
    /// Score d'une bonne réponse selon le niveau de difficulté (1 à 3).
    pub fn score_pour(&self, difficulte: i16) -> i32 {
        i32::from(match difficulte {
            3 => self.score_difficile,
            2 => self.score_moyen,
            _ => self.score_facile,
        })
    }
}

// ─── Modules ─────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct ModuleJeu {
    pub code: String,
    pub libelle: String,
    pub route: String,
    pub icone: Option<String>,
    pub epreuves_jouables: i64,
    /// Calculé contre `regles.taille_partie`, jamais stocké (FR-005).
    #[sqlx(default)]
    pub disponible: bool,
}

// ─── Épreuves ────────────────────────────────────────────────────────────────

/// Ligne complète d'une épreuve. Usage INTERNE : elle porte la bonne réponse et
/// ne doit jamais être sérialisée telle quelle vers un membre.
#[derive(Debug, Clone, FromRow)]
pub struct EpreuveRow {
    pub id: Uuid,
    pub module_code: String,
    pub enonce: String,
    pub media_type: Option<String>,
    pub media_url: Option<String>,
    pub propositions: Vec<String>,
    /// Renseignée pour le seul type `choix` (feature 014).
    pub bonne_reponse: Option<i16>,
    pub explication: Option<String>,
    pub difficulte: i16,
    pub type_source: Option<String>,
    pub source_id: Option<Uuid>,
    /// `choix`, `carte`, `ordre` ou `paires`.
    pub type_reponse: String,
    /// ordre : rangs des éléments dans l'ordre attendu ; paires : rang, dans
    /// `appariements`, du correspondant de chaque élément de gauche.
    pub solution: Option<Vec<i16>>,
    /// paires : la colonne de droite, stockée dans un ordre aléatoire.
    pub appariements: Option<Vec<String>>,
    /// ordre : justification de chaque élément, montrée à la correction.
    pub valeurs: Option<Vec<String>>,
    /// carte : le pays attendu.
    pub reponse_pays_id: Option<Uuid>,
    /// pays_multiples (migration 60) : les pays à cocher tous, et ceux qu'on
    /// peut cocher sans être compté faux.
    pub pays_requis_ids: Option<Vec<Uuid>>,
    pub pays_toleres_ids: Option<Vec<Uuid>>,
    /// Forme de dérivation (`None` pour une saisie) : la silhouette et le
    /// pays mystère ont des règles propres (feature 021).
    pub forme: Option<String>,
    /// Le pays dont parle l'épreuve.
    pub pays_id: Option<Uuid>,
    /// Auteur et licence du média (migration 46) : montrés à la correction
    /// seulement, ils trahiraient souvent la réponse avec la question.
    pub media_credit: Option<String>,
    pub media_source_url: Option<String>,
    /// mot (feature 026) : le mot attendu, dans sa graphie. JAMAIS servi avant
    /// la réponse ; la réserve est dans `propositions`, une lettre par élément.
    pub mot: Option<String>,
    pub mot_langue: Option<String>,
    pub mot_traduction: Option<String>,
    /// mot : les quatre photos, tableaux alignés (url, texte alternatif neutre,
    /// crédit « auteur · licence », page d'origine).
    pub photos_url: Option<Vec<String>>,
    pub photos_alt: Option<Vec<String>>,
    pub photos_credit: Option<Vec<String>>,
    pub photos_source: Option<Vec<String>>,
}

/// La SEULE liste de colonnes d'une épreuve : toute lecture d'[`EpreuveRow`]
/// passe par elle, une colonne ajoutée ne peut donc être oubliée nulle part.
pub const EPREUVE_COLONNES: &str = "e.id, e.module_code, e.enonce, e.media_type, e.media_url, \
     e.propositions, e.bonne_reponse, e.explication, e.difficulte, e.type_source, e.source_id, \
     e.type_reponse, e.solution, e.appariements, e.valeurs, e.reponse_pays_id, e.forme, e.pays_id, \
     e.media_credit, e.media_source_url, e.mot, e.mot_langue, e.mot_traduction, e.photos_url, \
     e.photos_alt, e.photos_credit, e.photos_source, e.pays_requis_ids, e.pays_toleres_ids";

/// Une proposition telle qu'elle est servie : `cle` est son rang d'origine dans
/// l'épreuve. Il ne révèle rien, le client ne sait pas lequel est le bon.
#[derive(Debug, Serialize)]
pub struct PropositionServie {
    pub cle: i16,
    pub texte: String,
}

/// L'épreuve telle qu'un membre la reçoit AVANT de répondre.
///
/// Pour l'ordre et les paires, les clés sont les rangs des éléments dans des
/// tableaux stockés au HASARD : comme la clé d'une proposition, elles ne
/// disent rien de la solution (feature 014, research D1).
#[derive(Debug, Serialize)]
pub struct EpreuveServie {
    pub id: Uuid,
    pub type_reponse: String,
    pub enonce: String,
    pub media_type: Option<String>,
    pub media_url: Option<String>,
    pub difficulte: i16,
    pub propositions: Vec<PropositionServie>,
    /// paires : la colonne de droite, mélangée indépendamment de la gauche.
    pub appariements: Option<Vec<PropositionServie>>,
    /// mot (feature 026) : les quatre photos, sans crédit (il trahirait le mot).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photos: Option<Vec<PhotoServie>>,
    /// mot : le nombre de cases à remplir.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_lettres: Option<i16>,
    /// mot : les indices déjà achetés pour ce rang, joints par l'appelant qui
    /// connaît la partie (une épreuve seule ne les connaît pas).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indices: Option<EtatIndices>,
    /// pays_multiples : le nombre de pays requis ; choix_multiples : le nombre
    /// de bonnes propositions (migration 60). Ne révèle pas lesquels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nb_attendus: Option<i16>,
}

/// Une photo d'épreuve « mot », telle que servie avant la réponse.
#[derive(Debug, Clone, Serialize)]
pub struct PhotoServie {
    pub url: String,
    pub alternative: String,
}

/// Une lettre révélée par indice : la case (à partir de 1) et la clé de la
/// réserve qui la remplit, verrouillée.
#[derive(Debug, Clone, Serialize)]
pub struct LettreRevelee {
    pub position: i16,
    pub cle: i16,
}

/// État des indices d'une épreuve « mot » dans une partie (feature 026, R5).
#[derive(Debug, Clone, Default, Serialize)]
pub struct EtatIndices {
    pub lettres: Vec<LettreRevelee>,
    /// Clés des lettres intruses, retirées de la réserve.
    pub intrus: Vec<i16>,
    /// Coût cumulé, en pourcentage du score de l'épreuve.
    pub cout_pct: i16,
    /// Faux en duel : le duel se gagne au compte des bonnes réponses.
    pub disponibles: bool,
    /// Prix de chaque indice, en pourcentage, pour l'afficher avant l'achat.
    pub cout_lettre_pct: i16,
    pub cout_intrus_pct: i16,
}

/// La réponse d'un membre, quel que soit le type de l'épreuve : UNE seule des
/// formes est renseignée. Toutes vides : temps écoulé, `sans_reponse`.
///
/// Sert aussi, à la correction, à rendre ce qui a été joué.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReponseJoueur {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cle: Option<i16>,
    /// ordre : les clés dans l'ordre proposé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordre: Option<Vec<i16>>,
    /// paires : clé de droite associée à chaque clé de gauche, dans l'ordre
    /// croissant des clés de gauche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paires: Option<Vec<i16>>,
    /// carte : code ISO2 du pays désigné.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pays: Option<String>,
    /// mot (feature 026) : clés de la réserve, dans l'ordre des cases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lettres: Option<Vec<i16>>,
    /// choix_multiples (migration 60) : les clés cochées, sans ordre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cles: Option<Vec<i16>>,
    /// pays_multiples (migration 60) : codes ISO2 des pays cochés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pays_multiples: Option<Vec<String>>,
}

impl ReponseJoueur {
    pub fn est_vide(&self) -> bool {
        self.cle.is_none()
            && self.ordre.is_none()
            && self.paires.is_none()
            && self.pays.is_none()
            && self.lettres.is_none()
            && self.cles.is_none()
            && self.pays_multiples.is_none()
    }
}

/// Un pays tel que la correction d'une épreuve « carte » le montre.
#[derive(Debug, Clone, Serialize)]
pub struct PaysCorrection {
    pub iso: String,
    pub nom: String,
}

/// La solution complète d'une épreuve, selon son type. Commune à la
/// correction d'une partie et à celle d'une manche de duel direct.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Solution {
    pub type_reponse: String,
    /// choix : la clé de la bonne proposition.
    pub bonne_cle: Option<i16>,
    /// ordre : clés dans l'ordre attendu ; paires : clé de droite attendue pour
    /// chaque clé de gauche, dans l'ordre croissant des clés de gauche.
    pub solution: Option<Vec<i16>>,
    /// ordre : justification par clé.
    pub valeurs: Option<std::collections::BTreeMap<i16, String>>,
    /// carte : le bon pays.
    pub bon_pays: Option<PaysCorrection>,
    /// pays_multiples (migration 60) : les pays requis, puis ceux tolérés.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bons_pays: Option<Vec<PaysCorrection>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pays_toleres: Option<Vec<PaysCorrection>>,
    /// mot (feature 026) : le mot attendu, sa langue et sa traduction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mot_langue: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mot_traduction: Option<String>,
}

/// Ce qu'un membre reçoit APRÈS sa réponse, ou après l'expiration du temps.
#[derive(Debug, Clone, Serialize)]
pub struct Correction {
    pub rang: i16,
    pub epreuve_id: Uuid,
    /// `bonne`, `mauvaise`, `sans_reponse` ou `injouable`.
    pub issue: String,
    #[serde(flatten)]
    pub solution: Solution,
    pub cle_choisie: Option<i16>,
    /// Ce qui a été joué, quel que soit le type.
    pub jouee: ReponseJoueur,
    pub explication: Option<String>,
    /// Lien vers le contenu dont l'épreuve est tirée, s'il existe (FR-007).
    pub lien: Option<String>,
    pub score_gagne: i32,
    pub signalable: bool,
    /// Crédit du média de l'épreuve (auteur · licence), s'il en a un.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_media: Option<String>,
    /// Page d'origine du média, pour l'attribution CC BY.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_media: Option<String>,
    /// mot (feature 026) : le crédit de chacune des quatre photos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits_photos: Option<Vec<CreditPhoto>>,
}

/// Crédit d'une photo d'épreuve « mot », servi à la correction seulement.
#[derive(Debug, Clone, Serialize)]
pub struct CreditPhoto {
    pub credit: String,
    pub source: Option<String>,
}

impl CreditPhoto {
    /// Les crédits alignés d'une épreuve « mot » ; `None` pour les autres types.
    pub fn de(epreuve: &EpreuveRow) -> Option<Vec<CreditPhoto>> {
        let credits = epreuve.photos_credit.as_ref()?;
        let sources = epreuve.photos_source.clone().unwrap_or_default();
        Some(
            credits
                .iter()
                .enumerate()
                .map(|(i, c)| CreditPhoto {
                    credit: c.clone(),
                    source: sources.get(i).filter(|s| !s.trim().is_empty()).cloned(),
                })
                .collect(),
        )
    }
}

// ─── Parties ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct PartieRow {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    pub module_code: Option<String>,
    pub cadre: String,
    pub defi_id: Option<Uuid>,
    pub duel_id: Option<Uuid>,
    pub epreuve_ids: Vec<Uuid>,
    pub rang_courant: i16,
    pub presentee_at: Option<DateTime<Utc>>,
    pub etat: String,
    pub bonnes: i16,
    pub score_gagne: i32,
    pub temps_total_ms: i32,
    pub created_at: DateTime<Utc>,
    /// Le pays d'une partie filtrée, et celui d'une étape du Tour (feature 020).
    pub pays_id: Option<Uuid>,
    /// « Pose le pays » : zone et indice (feature 020).
    pub zone: Option<String>,
    pub indice: Option<String>,
}

pub const PARTIE_COLONNES: &str = "id, utilisateur_id, module_code, cadre, defi_id, duel_id, \
     epreuve_ids, rang_courant, presentee_at, etat, bonnes, score_gagne, temps_total_ms, created_at, \
     pays_id, zone, indice";

#[derive(Debug, Deserialize)]
pub struct CreerPartieRequest {
    pub module: String,
    pub pays_id: Option<Uuid>,
    pub theme: Option<String>,
    /// Doit être demandé explicitement : c'est ce qui garantit que
    /// l'entraînement est annoncé avant de commencer (FR-016).
    pub entrainement: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct RepondreRequest {
    pub rang: i16,
    /// Une seule forme renseignée. Aucune (`cle: null`) : le temps s'est écoulé
    /// côté client. L'épreuve est alors enregistrée sans réponse et sa
    /// correction renvoyée, SANS présenter la suivante : le membre lit la
    /// correction avant que l'horloge ne reparte.
    #[serde(flatten)]
    pub reponse: ReponseJoueur,
}

#[derive(Debug, Deserialize)]
pub struct RangRequest {
    pub rang: i16,
}

/// Une ligne du bilan.
#[derive(Debug, Serialize, FromRow)]
pub struct ReponseBilan {
    pub rang: i16,
    pub epreuve_id: Uuid,
    pub issue: String,
}

#[derive(Debug, Serialize)]
pub struct PartieResponse {
    pub id: Uuid,
    pub cadre: String,
    pub module: Option<String>,
    pub defi_id: Option<Uuid>,
    pub duel_id: Option<Uuid>,
    pub nombre_epreuves: usize,
    pub rang_courant: i16,
    pub etat: String,
    pub temps_epreuve_s: i16,
    pub bonnes: i16,
    pub score_gagne: i32,
    /// Temps de réponse cumulé, mesuré par le serveur : celui que compare le
    /// record de « Pose le pays » (feature 020). Les pauses entre deux
    /// questions n'y sont pas.
    pub temps_total_ms: i32,
    /// Renseignés seulement quand la partie est terminée ou close (le bilan).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_total: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reponses: Option<Vec<ReponseBilan>>,
    /// Rang du membre dans la saison en cours, s'il y en a une et qu'il y a du
    /// score. Bilan seulement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rang_saison: Option<i64>,
    /// Bilan d'une série « Pose le pays » terminée (feature 020).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pose: Option<crate::models::jeu_tour::BilanPose>,
    /// Bilan d'une étape du Tour d'Afrique terminée (feature 020).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etape: Option<crate::models::jeu_tour::BilanEtape>,
    /// Pays d'une étape du Tour, dès la première épreuve : l'en-tête de la
    /// partie le nomme sans attendre le bilan (feature 020).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pays_etape: Option<PaysEtape>,
}

/// Réponse de `POST /parties/{id}/suivante`.
#[derive(Debug, Serialize)]
pub struct Presentation {
    pub terminee: bool,
    pub rang: i16,
    pub sur: usize,
    /// Instant où le temps imparti s'achève, fixé par le serveur.
    pub expire_a: Option<DateTime<Utc>>,
    /// Heure du serveur : le client y cale son compte à rebours.
    pub maintenant: DateTime<Utc>,
    pub epreuve: Option<EpreuveServie>,
    /// Correction de l'épreuve laissée sans réponse, le cas échéant.
    pub precedente: Option<Correction>,
}

// ─── Signalement d'épreuve ───────────────────────────────────────────────────

pub const MOTIFS_SIGNALEMENT: &[&str] =
    &["reponse_erronee", "enonce_ambigu", "contenu_deplace", "autre"];

#[derive(Debug, Deserialize)]
pub struct SignalerEpreuveRequest {
    pub motif: String,
    pub commentaire: Option<String>,
}

// ─── Défis ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct DefiRow {
    pub id: Uuid,
    pub periodicite: String,
    /// Jour UTC, ou lundi UTC de la semaine.
    pub periode_debut: chrono::NaiveDate,
    pub module_code: Option<String>,
    pub titre: Option<String>,
    pub epreuve_ids: Vec<Uuid>,
}

pub const DEFI_COLONNES: &str = "id, periodicite, periode_debut, module_code, titre, epreuve_ids";

impl DefiRow {
    /// Instant où la période s'achève : minuit UTC du lendemain, ou du lundi
    /// suivant.
    pub fn fin_at(&self) -> DateTime<Utc> {
        let jours = if self.periodicite == "semaine" { 7 } else { 1 };
        (self.periode_debut + chrono::Duration::days(jours))
            .and_hms_opt(0, 0, 0)
            .expect("minuit existe")
            .and_utc()
    }
}

/// La partie du membre sur un défi : sa participation.
#[derive(Debug, Serialize, FromRow)]
pub struct MaPartieDefi {
    pub id: Uuid,
    pub etat: String,
    pub bonnes: i16,
    pub score_gagne: i32,
}

#[derive(Debug, Serialize)]
pub struct DefiResponse {
    pub id: Uuid,
    pub periodicite: String,
    pub periode_debut: chrono::NaiveDate,
    pub fin_at: DateTime<Utc>,
    pub nombre_epreuves: usize,
    pub titre: Option<String>,
    pub module: Option<String>,
    /// `None` pour un visiteur, ou pour un membre qui n'a pas encore joué.
    pub ma_partie: Option<MaPartieDefi>,
}

#[derive(Debug, Serialize)]
pub struct DefisCourants {
    /// `None` quand le vivier ne permet pas de composer le défi.
    pub jour: Option<DefiResponse>,
    pub semaine: Option<DefiResponse>,
    /// Série AFFICHÉE : ramenée à 0 dès qu'un jour a été manqué.
    pub serie_jours: i16,
    pub maintenant: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LigneResultatDefi {
    pub rang: i64,
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub slug: Option<String>,
    pub photo_url: Option<String>,
    pub bonnes: i16,
    pub temps_total_ms: i32,
}

#[derive(Debug, Serialize)]
pub struct ResultatsDefi {
    pub defi: DefiResponse,
    pub en_cours: bool,
    pub participants: i64,
    pub podium: Vec<LigneResultatDefi>,
    pub moi: Option<LigneResultatDefi>,
}

// ─── Championship : saisons et classements ───────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct SaisonRow {
    pub id: Uuid,
    pub nom: String,
    pub debut_at: DateTime<Utc>,
    pub fin_at: DateTime<Utc>,
}

pub const SAISON_COLONNES: &str = "id, nom, debut_at, fin_at";

#[derive(Debug, Clone, Serialize)]
pub struct SaisonResponse {
    pub id: Uuid,
    pub nom: String,
    pub debut_at: DateTime<Utc>,
    pub fin_at: DateTime<Utc>,
    /// `a_venir`, `en_cours` ou `close` : DÉDUIT des dates, jamais stocké.
    pub etat: &'static str,
}

impl From<SaisonRow> for SaisonResponse {
    fn from(s: SaisonRow) -> Self {
        let maintenant = Utc::now();
        let etat = if maintenant < s.debut_at {
            "a_venir"
        } else if maintenant < s.fin_at {
            "en_cours"
        } else {
            "close"
        };
        Self { id: s.id, nom: s.nom, debut_at: s.debut_at, fin_at: s.fin_at, etat }
    }
}

#[derive(Debug, Serialize)]
pub struct SaisonsResponse {
    pub courante: Option<SaisonResponse>,
    pub a_venir: Vec<SaisonResponse>,
    pub archives: Vec<SaisonResponse>,
}

/// Une ligne de classement de membres. Rien d'autre du membre n'est exposé
/// (FR-060) : ni e-mail, ni réputation, ni solde de points.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct LigneClassement {
    pub rang: i64,
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub slug: Option<String>,
    pub photo_url: Option<String>,
    pub pays: Option<String>,
    pub pays_iso2: Option<String>,
    pub niveau_code: Option<String>,
    pub niveau_libelle: Option<String>,
    pub score: i32,
}

#[derive(Debug, Serialize)]
pub struct MaPosition {
    pub rang: i64,
    pub score: i32,
    /// Le membre et ses voisins immédiats, pour se situer hors du haut de tableau.
    pub voisins: Vec<LigneClassement>,
}

#[derive(Debug, Serialize)]
pub struct ClassementMembres {
    pub elements: Vec<LigneClassement>,
    pub total: i64,
    pub page: i64,
    pub taille: i64,
    pub moi: Option<MaPosition>,
}

#[derive(Debug, Deserialize)]
pub struct ClassementQueryParams {
    pub saison: Option<Uuid>,
    pub pays: Option<Uuid>,
    pub page: Option<i64>,
    pub taille: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LignePays {
    /// `None` pour un pays sans aucun score : il reste listé (FR-067).
    pub rang: Option<i64>,
    pub pays_id: Uuid,
    pub nom: String,
    pub iso2: Option<String>,
    pub score: i32,
    pub joueurs: i64,
}

// ─── Mon jeu ─────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct MaSaison {
    pub id: Uuid,
    pub nom: String,
    pub score: i32,
    pub rang: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PaysRattachement {
    pub id: Uuid,
    pub nom: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ScoreParModule {
    pub code: String,
    pub libelle: String,
    pub score: i32,
}

#[derive(Debug, Serialize)]
pub struct MonJeu {
    pub score_total: i32,
    pub saison: Option<MaSaison>,
    /// `None` : le profil n'a aucun pays. Le membre figure alors au classement de
    /// tous les membres et dans aucun classement de pays (FR-055).
    pub pays_rattachement: Option<PaysRattachement>,
    pub serie_jours: i16,
    pub par_module: Vec<ScoreParModule>,
    pub score_parties: i32,
    pub score_defis: i32,
    pub score_duels: i32,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PartieHistorique {
    pub id: Uuid,
    pub cadre: String,
    pub module_code: Option<String>,
    pub etat: String,
    pub bonnes: i16,
    pub nombre_epreuves: i32,
    pub score_gagne: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct HistoriqueParties {
    pub elements: Vec<PartieHistorique>,
    pub total: i64,
    pub page: i64,
    pub taille: i64,
}

#[derive(Debug, Deserialize)]
pub struct PageQueryParams {
    pub page: Option<i64>,
    pub taille: Option<i64>,
}

// ─── Duels ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, FromRow)]
pub struct DuelRow {
    pub id: Uuid,
    pub proposant_id: Uuid,
    pub adversaire_id: Uuid,
    pub module_code: String,
    pub mode: String,
    pub etat: String,
    pub compte: bool,
    pub epreuve_ids: Option<Vec<Uuid>>,
    pub propose_at: DateTime<Utc>,
    pub accepte_at: Option<DateTime<Utc>>,
    pub echeance_at: DateTime<Utc>,
    pub issue: Option<String>,
    pub vainqueur_id: Option<Uuid>,
    pub termine_at: Option<DateTime<Utc>>,
    /// Mode direct : manche en cours, son instant de début (fixé par le
    /// serveur, le même pour les deux), et le dernier signe de vie de chacun.
    pub rang_courant: i16,
    pub manche_debut_at: Option<DateTime<Utc>>,
    pub presence_proposant_at: Option<DateTime<Utc>>,
    pub presence_adversaire_at: Option<DateTime<Utc>>,
}

pub const DUEL_COLONNES: &str = "id, proposant_id, adversaire_id, module_code, mode, etat, compte, \
     epreuve_ids, propose_at, accepte_at, echeance_at, issue, vainqueur_id, termine_at, \
     rang_courant, manche_debut_at, presence_proposant_at, presence_adversaire_at";

impl DuelRow {
    pub fn est_termine(&self) -> bool {
        matches!(self.etat.as_str(), "termine" | "refuse" | "annule" | "expire")
    }

    /// L'autre joueur, vu de `moi`.
    pub fn autre(&self, moi: Uuid) -> Uuid {
        if self.proposant_id == moi { self.adversaire_id } else { self.proposant_id }
    }

    pub fn joue(&self, utilisateur_id: Uuid) -> bool {
        self.proposant_id == utilisateur_id || self.adversaire_id == utilisateur_id
    }
}

#[derive(Debug, Deserialize)]
pub struct ProposerDuelRequest {
    pub adversaire_id: Uuid,
    pub module: String,
    /// `differe` ou `direct`.
    pub mode: String,
}

/// La partie d'un joueur dans un duel.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PartieDuel {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    pub etat: String,
    pub bonnes: i16,
    pub temps_total_ms: i32,
}

/// Un duel vu d'UN des deux joueurs.
#[derive(Debug, Serialize)]
pub struct DuelResponse {
    pub id: Uuid,
    pub mode: String,
    pub module: String,
    pub module_libelle: String,
    pub etat: String,
    /// `false` : duel amical, sans gain (un plafond du jour était atteint).
    pub compte: bool,
    pub je_propose: bool,
    pub adversaire: Option<crate::models::amitie::MembreLight>,
    pub nombre_epreuves: usize,
    pub propose_at: DateTime<Utc>,
    pub accepte_at: Option<DateTime<Utc>>,
    pub echeance_at: DateTime<Utc>,
    pub issue: Option<String>,
    pub vainqueur_id: Option<Uuid>,
    pub termine_at: Option<DateTime<Utc>>,
    pub ma_partie: Option<PartieDuel>,
    /// Le résultat de l'autre n'est servi qu'une fois le duel terminé (FR-042) :
    /// avant, on ne joue pas en connaissant le score à battre.
    pub sa_partie: Option<PartieDuel>,
    /// Ce que ce duel a rapporté au membre (prime de victoire ou de nul).
    pub mon_gain: i32,
}

#[derive(Debug, Serialize)]
pub struct QuotasDuel {
    pub comptes_aujourdhui: i64,
    pub plafond: i16,
}

#[derive(Debug, Serialize)]
pub struct MesDuels {
    pub a_repondre: Vec<DuelResponse>,
    pub a_jouer: Vec<DuelResponse>,
    pub en_attente: Vec<DuelResponse>,
    pub termines: Vec<DuelResponse>,
    pub quotas: QuotasDuel,
}

/// Signaux SSE des duels. Un signal dit qu'il faut RELIRE, il ne transporte
/// jamais l'état : le flux n'a pas de tampon et un membre déconnecté le perd.
/// Aucun signal ne porte une épreuve, une réponse ou un score.
pub fn evt_duel(type_evt: &str, duel_id: Uuid) -> serde_json::Value {
    serde_json::json!({ "type": type_evt, "duel_id": duel_id })
}

pub fn evt_duel_propose(
    duel_id: Uuid,
    mode: &str,
    module: &str,
    proposant: &crate::models::amitie::MembreLight,
    expire_a: DateTime<Utc>,
) -> serde_json::Value {
    serde_json::json!({
        "type": "duel_propose", "duel_id": duel_id, "mode": mode, "module": module,
        "proposant": proposant, "expire_a": expire_a,
    })
}

// ─── Fiche d'un pays (carte) ─────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct ModulePays {
    pub code: String,
    pub libelle: String,
    pub epreuves_jouables: i64,
    /// Assez d'épreuves sur CE pays pour une partie qui ne porte que sur lui.
    #[sqlx(default)]
    pub disponible: bool,
}

#[derive(Debug, Serialize)]
pub struct FichePaysJeu {
    pub pays_id: Uuid,
    pub nom: String,
    pub iso2: Option<String>,
    /// `None` : aucun score encore (FR-067), le pays n'est pas masqué pour autant.
    pub rang: Option<i64>,
    pub score: i32,
    pub joueurs: i64,
    pub meilleurs: Vec<LigneClassement>,
    pub modules: Vec<ModulePays>,
}

// ─── Duel direct : l'état d'une manche ───────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct CorrectionManche {
    #[serde(flatten)]
    pub solution: Solution,
    pub explication: Option<String>,
    pub lien: Option<String>,
    pub ma_cle: Option<i16>,
    pub sa_cle: Option<i16>,
    pub ma_reponse: ReponseJoueur,
    pub sa_reponse: ReponseJoueur,
}

/// L'état autoritaire d'un duel direct, tel que le voit l'un des joueurs. Le
/// client le relit à chaque signal et toutes les trois secondes : c'est lui, et
/// non le signal, qui fait foi.
#[derive(Debug, Serialize)]
pub struct EtatDuelDirect {
    pub etat: String,
    /// `attente` (avant le départ), `question`, `revelation`, `termine`.
    pub phase: &'static str,
    /// Heure du serveur : les deux écrans y calent leurs comptes à rebours.
    pub maintenant: DateTime<Utc>,
    pub rang: i16,
    pub sur: usize,
    pub manche_debut_at: Option<DateTime<Utc>>,
    pub manche_fin_at: Option<DateTime<Utc>>,
    /// Début de la manche suivante (fin de la révélation).
    pub prochaine_at: Option<DateTime<Utc>>,
    /// Servie seulement en phase `question` et `revelation`. Jamais la bonne
    /// réponse : elle n'arrive qu'avec `correction`, aux deux à la fois.
    pub epreuve: Option<EpreuveServie>,
    pub ma_cle: Option<i16>,
    /// Ma réponse, quel que soit le type (l'ordre et les paires n'ont pas de clé
    /// unique : `ma_cle` ne suffit plus à savoir qu'on a répondu).
    pub ma_reponse: Option<ReponseJoueur>,
    /// Booléen seulement : ce que l'autre a répondu n'est jamais servi pendant
    /// la question, sinon l'un pourrait le souffler à l'autre.
    pub adversaire_a_repondu: bool,
    pub correction: Option<CorrectionManche>,
    pub mes_bonnes: i16,
    pub ses_bonnes: i16,
    pub adversaire_present: bool,
    pub issue: Option<String>,
    pub vainqueur_id: Option<Uuid>,
    pub mon_gain: i32,
}

#[derive(Debug, Deserialize)]
pub struct RepondreDirectRequest {
    pub rang: i16,
    #[serde(flatten)]
    pub reponse: ReponseJoueur,
}

/// Pays d'une étape du Tour d'Afrique (feature 020).
#[derive(Debug, Serialize)]
pub struct PaysEtape {
    pub iso: String,
    pub nom: String,
}
