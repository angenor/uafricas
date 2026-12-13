//! En cuisine (feature 029) : un plat met en jeu une recette publiée des
//! fiches pays. Étapes, histoire et photo viennent de la recette.

use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct PaysPlat {
    pub iso: String,
    pub nom: String,
}

#[derive(Debug, FromRow)]
pub struct PlatRow {
    pub id: Uuid,
    pub slug: String,
    pub recette_id: Uuid,
    pub fiche_pays_id: Uuid,
    pub titre: String,
    pub accroche: String,
    pub histoire: Option<String>,
    pub etapes: Vec<String>,
    pub photo: Option<String>,
    pub credit_photo: Option<String>,
    pub source_photo: Option<String>,
    pub pays_iso: Option<String>,
    pub pays_nom: String,
}

/// Un plat sur la page « En cuisine ».
#[derive(Debug, Serialize)]
pub struct PlatResume {
    pub slug: String,
    pub titre: String,
    pub pays: PaysPlat,
    pub photo: Option<String>,
    pub accroche: String,
    pub epreuves_jouables: i64,
    /// `None` sans compte ; vrai si toutes les épreuves jouables sont réussies.
    pub maitrise: Option<bool>,
}

/// Un ingrédient de l'étal. Le marché ne rapporte rien (FR-004) : l'appartenance
/// au plat est servie avec, la vérification se fait côté client.
#[derive(Debug, Serialize, FromRow)]
pub struct IngredientEtal {
    pub slug: String,
    pub nom: String,
    pub region: String,
    pub origine: String,
    pub dans_le_plat: bool,
}

#[derive(Debug, Serialize)]
pub struct PlatDetail {
    pub slug: String,
    pub titre: String,
    pub pays: PaysPlat,
    pub accroche: String,
    pub photo: Option<String>,
    pub credit_photo: Option<String>,
    pub source_photo: Option<String>,
    pub histoire: Option<String>,
    pub etapes: Vec<String>,
    /// La recette dans sa fiche pays.
    pub lien_recette: String,
    pub etal: Vec<IngredientEtal>,
    pub epreuves_jouables: i64,
}
