//! Partenaires et bailleurs, publicités du fil (migration 57).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Types de partenariat proposés au formulaire « Devenir partenaire ».
pub const TYPES_PARTENARIAT: [&str; 4] = ["Bailleur", "Sponsor", "Contributeur", "Associé"];

/// Durée maximale d'une diffusion (CHECK `ck_publicite_dates`).
pub const DUREE_MAX_PUBLICITE_JOURS: i64 = 90;

/// Publicités d'un partenaire qui peuvent attendre la relecture en même temps.
pub const MAX_PUBLICITES_EN_ATTENTE: i64 = 3;

/// Publicités servies au plus par chargement du fil.
pub const PUBLICITES_PAR_FIL: i64 = 3;

// ── Page publique des partenaires ───────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct PartenairePublic {
    pub id: Uuid,
    pub denomination: String,
    pub type_organisation: Option<String>,
    pub type_partenariat: Option<String>,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    pub site_web: Option<String>,
    pub ville: Option<String>,
    pub pays: Option<String>,
    pub depuis: Option<NaiveDate>,
}

// ── Espace du partenaire ────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
pub struct MonPartenariatRow {
    pub id: Uuid,
    pub statut: String,
    pub motif_refus: Option<String>,
    pub type_partenariat: Option<String>,
    pub denomination: String,
    pub logo_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PubliciteRow {
    pub id: Uuid,
    pub partenariat_id: Uuid,
    pub titre: String,
    pub texte: String,
    pub image_url: Option<String>,
    pub lien_url: String,
    pub libelle_bouton: String,
    pub date_debut: NaiveDate,
    pub date_fin: NaiveDate,
    pub toute_afrique: bool,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub nb_affichages: i64,
    pub nb_clics: i64,
    /// Noms des pays visés, triés (vide si toute l'Afrique)
    pub pays: Vec<String>,
    pub organisation: String,
    pub created_at: DateTime<Utc>,
}

/// Colonnes d'une publicité ; `pub` = iam.publicite, `o` = iam.organisation.
pub const PUBLICITE_COLONNES: &str = "
    pub.id, pub.partenariat_id, pub.titre, pub.texte, pub.image_url, pub.lien_url,
    pub.libelle_bouton, pub.date_debut, pub.date_fin, pub.toute_afrique, pub.etat,
    pub.motif_refus, pub.nb_affichages, pub.nb_clics,
    COALESCE(ARRAY(
        SELECT sp.nom FROM iam.publicite_pays pp JOIN shared.pays sp ON sp.id = pp.pays_id
        WHERE pp.publicite_id = pub.id ORDER BY sp.nom
    ), '{}') AS pays,
    o.denomination AS organisation, pub.created_at";

#[derive(Debug, Serialize)]
pub struct MonPartenariat {
    pub id: Uuid,
    pub statut: String,
    pub motif_refus: Option<String>,
    pub type_partenariat: Option<String>,
    pub denomination: String,
    pub logo_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub publicites: Vec<PubliciteRow>,
}

// ── Fil d'actualité ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct PubliciteFil {
    pub id: Uuid,
    pub titre: String,
    pub texte: String,
    pub image_url: Option<String>,
    pub lien_url: String,
    pub libelle_bouton: String,
    pub organisation: String,
    pub logo_url: Option<String>,
}

// ── Back-office ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct DemandePartenariatAdmin {
    pub id: Uuid,
    pub statut: String,
    pub motif_refus: Option<String>,
    pub type_partenariat: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub organisation_id: Uuid,
    pub denomination: String,
    pub type_organisation: Option<String>,
    pub description_organisation: Option<String>,
    pub numero_registre: Option<String>,
    pub pays: Option<String>,
    pub ville: Option<String>,
    pub adresse: Option<String>,
    pub email: Option<String>,
    pub telephone: Option<String>,
    pub site_web: Option<String>,
    pub logo_url: Option<String>,
    pub document_legal_url: Option<String>,
    pub demandeur_nom: Option<String>,
    pub demandeur_email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FiltreStatut {
    pub statut: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FiltreEtat {
    pub etat: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MotifBody {
    pub motif: Option<String>,
}
