//! Modèles d'administration des traductions de l'interface (feature 015).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Colonnes d'une langue, dans l'ordre de `LangueAdmin` (hors compteurs).
pub const COLONNES_LANGUE: &str =
    "code, libelle, libelle_natif, direction, actif, est_defaut, ordre";

/// Une langue vue du back-office.
#[derive(Debug, Serialize, FromRow)]
pub struct LangueAdmin {
    pub code: String,
    pub libelle: String,
    pub libelle_natif: String,
    pub direction: String,
    pub actif: bool,
    pub est_defaut: bool,
    pub ordre: i32,
}

/// Une langue avec sa couverture de traduction.
#[derive(Debug, Serialize, FromRow)]
pub struct LangueCouverture {
    pub code: String,
    pub libelle: String,
    pub libelle_natif: String,
    pub direction: String,
    pub actif: bool,
    pub est_defaut: bool,
    pub ordre: i32,
    pub total_cles: i64,
    pub traduites: i64,
    /// Pourcentage 0–100, une décimale.
    pub couverture: f64,
}

#[derive(Debug, Deserialize)]
pub struct CreerLangueRequest {
    pub code: String,
    pub libelle: String,
    pub libelle_natif: String,
    pub direction: Option<String>,
    pub actif: Option<bool>,
    pub ordre: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ModifierLangueRequest {
    pub libelle: String,
    pub libelle_natif: String,
    pub direction: Option<String>,
    pub actif: bool,
    pub ordre: Option<i32>,
}

/// Nombre de clés par module.
#[derive(Debug, Serialize, FromRow)]
pub struct ModuleTraduction {
    pub module: String,
    pub total: i64,
}

/// Filtres de la liste des clés.
#[derive(Debug, Deserialize)]
pub struct ListerClesParams {
    /// Langue éditée (défaut : la langue par défaut).
    pub langue: Option<String>,
    pub module: Option<String>,
    /// `toutes` (défaut), `manquantes`, `traduites`.
    pub statut: Option<String>,
    /// Recherche dans la clé, le texte source et la valeur traduite.
    pub q: Option<String>,
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

impl ListerClesParams {
    pub fn page(&self) -> i64 {
        self.page.unwrap_or(1).max(1)
    }

    /// Entre 1 et 100 (défaut 50).
    pub fn par_page(&self) -> i64 {
        self.par_page.unwrap_or(50).clamp(1, 100)
    }

    pub fn offset(&self) -> i64 {
        (self.page() - 1) * self.par_page()
    }
}

/// Une clé du catalogue, avec sa valeur dans la langue éditée.
#[derive(Debug, Serialize, FromRow)]
pub struct CleTraductionAdmin {
    pub cle: String,
    pub module: String,
    pub description: Option<String>,
    pub valeur_source: String,
    /// Valeur `fr` servie : COALESCE(traduction fr, valeur_source).
    pub valeur_fr: String,
    /// Traduction dans la langue éditée, `null` si manquante.
    pub valeur: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// Une clé du catalogue, sans langue (retour de la modification de description).
#[derive(Debug, Serialize, FromRow)]
pub struct CleTraduction {
    pub cle: String,
    pub module: String,
    pub description: Option<String>,
    pub valeur_source: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct TraductionSaisie {
    pub cle: String,
    /// Vide ou `null` ⇒ suppression (repli fr).
    pub valeur: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct EnregistrerTraductionsRequest {
    pub traductions: Vec<TraductionSaisie>,
}

#[derive(Debug, Serialize)]
pub struct EnregistrerTraductionsResponse {
    pub mis_a_jour: i64,
    pub supprimees: i64,
}

#[derive(Debug, Deserialize)]
pub struct ModifierCleRequest {
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExportParams {
    pub inclure_manquantes: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ImportRequest {
    pub messages: BTreeMap<String, String>,
    #[serde(default)]
    pub ecraser: bool,
}

#[derive(Debug, Serialize)]
pub struct ImportResponse {
    pub crees: i64,
    pub mis_a_jour: i64,
    pub ignores: i64,
    /// Clés absentes du catalogue, ignorées (langue ≠ fr) ou au format invalide.
    pub inconnues: Vec<String>,
    /// Clés écartées parce que leurs paramètres `{xxx}` diffèrent de la valeur fr.
    pub parametres_incoherents: Vec<String>,
}
