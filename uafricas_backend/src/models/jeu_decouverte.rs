//! Les Découvertes (feature 028) : l'atelier des inventeurs.
//!
//! La liste ne porte ni l'auteur ni le pays : ils sont la RÉVÉLATION de la
//! dernière étape (FR-005), servie avec le détail.

use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

/// Une découverte dans l'atelier.
#[derive(Debug, Serialize, FromRow)]
pub struct DecouverteResume {
    pub slug: String,
    pub titre: String,
    pub objet: String,
    pub domaine: String,
    pub epoque: String,
    pub annee_tri: i32,
    pub schema_url: String,
    pub schema_alt: String,
    pub nb_etapes: i64,
    pub epreuves_jouables: i64,
    /// `None` sans compte ; sinon vrai si toutes les épreuves jouables ont été
    /// réussies au moins une fois (calculé, jamais stocké : FR-013).
    pub comprise: Option<bool>,
}

#[derive(Debug, FromRow)]
pub struct DecouverteRow {
    pub id: Uuid,
    pub slug: String,
    pub titre: String,
    pub objet: String,
    pub accroche: String,
    pub domaine: String,
    pub epoque: String,
    pub schema_url: String,
    pub schema_alt: String,
    pub auteur: String,
    pub revelation: String,
    pub sources_titres: Vec<String>,
    pub sources_urls: Vec<String>,
    pub pays_iso: Option<String>,
    pub pays_nom: String,
    /// Inventeur afro-descendant : né hors d'Afrique, `pays_nom` est alors son pays de naissance.
    pub afro_descendant: bool,
    /// Fiche Afripulse du pays d'Afrique de la découverte (aucune pour un afro-descendant).
    pub fiche_origine_id: Option<Uuid>,
    pub personnalite_id: Option<Uuid>,
    pub fiche_pays_id: Option<Uuid>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct EtapeDecouverte {
    pub ordre: i16,
    pub titre: String,
    pub texte: String,
    pub description_schema: String,
}

#[derive(Debug, Serialize)]
pub struct PaysDecouverte {
    pub iso: String,
    pub nom: String,
}

#[derive(Debug, Serialize)]
pub struct Revelation {
    pub auteur: String,
    pub pays: PaysDecouverte,
    pub texte: String,
    /// Fiche de la personnalité sur la plateforme, si elle existe.
    pub lien_personnalite: Option<String>,
    /// Fiche Afripulse du pays (`/opportunite-afrique/{id}`), absente pour un afro-descendant.
    pub lien_pays: Option<String>,
    /// Né hors d'Afrique : la révélation montre son pays de naissance, sans drapeau africain.
    pub afro_descendant: bool,
}

#[derive(Debug, Serialize)]
pub struct SourceDecouverte {
    pub titre: String,
    pub url: String,
}

/// Le détail d'une découverte : ses étapes, puis la révélation et les sources.
#[derive(Debug, Serialize)]
pub struct DecouverteDetail {
    pub slug: String,
    pub titre: String,
    pub objet: String,
    pub accroche: String,
    pub domaine: String,
    pub epoque: String,
    pub schema_url: String,
    pub schema_alt: String,
    pub etapes: Vec<EtapeDecouverte>,
    pub revelation: Revelation,
    pub sources: Vec<SourceDecouverte>,
    pub epreuves_jouables: i64,
}
