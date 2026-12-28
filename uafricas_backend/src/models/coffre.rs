//! Coffre-fort familial (migration 59).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct CoffreResume {
    pub id: Uuid,
    pub nom: String,
    pub description: Option<String>,
    pub role: String,
    pub proprietaire_nom: String,
    pub nombre_documents: i64,
    pub octets_utilises: i64,
    pub nombre_membres: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct MembreCoffre {
    pub utilisateur_id: Uuid,
    pub prenom: Option<String>,
    pub nom: Option<String>,
    pub photo_url: Option<String>,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentCoffre {
    pub id: Uuid,
    pub coffre_id: Uuid,
    pub titre: String,
    pub description: Option<String>,
    pub annee: Option<i16>,
    pub nom_original: Option<String>,
    pub type_mime: String,
    pub taille: i64,
    pub personne_id: Option<Uuid>,
    pub personne_nom: Option<String>,
    pub depose_par: Uuid,
    pub depose_par_nom: Option<String>,
    pub created_at: DateTime<Utc>,
    pub acces: String,
    pub rayon: Option<String>,
    pub en_attente: bool,
}

#[derive(Debug, Serialize)]
pub struct CoffreDetail {
    #[serde(flatten)]
    pub coffre: CoffreResume,
    pub quota_octets: i64,
    pub membres: Vec<MembreCoffre>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct EntreeJournal {
    pub id: i64,
    pub action: String,
    pub detail: Option<String>,
    pub utilisateur_id: Uuid,
    pub utilisateur_nom: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PersonneRattachable {
    pub id: Uuid,
    pub nom: String,
    pub prenoms: Option<String>,
    pub naissance_annee: Option<i16>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AmiInvitable {
    pub utilisateur_id: Uuid,
    pub prenom: Option<String>,
    pub nom: Option<String>,
    pub photo_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreerCoffre {
    pub nom: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ModifierDocument {
    pub titre: Option<String>,
    pub description: Option<String>,
    pub annee: Option<i16>,
    pub personne_id: Option<Uuid>,
    /// Vrai : détache le document de sa personne.
    #[serde(default)]
    pub detacher_personne: bool,
    pub acces: Option<String>,
    pub rayon: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InviterMembre {
    pub utilisateur_id: Uuid,
    pub role: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangerRole {
    pub role: String,
}
