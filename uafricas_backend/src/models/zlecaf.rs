//! AfroZMarket : filières par pays et annuaire des acteurs de la ZLECAf
//! (migration 56).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Types d'acteurs de l'annuaire (CHECK `ck_acteur_type`).
pub const TYPES_ACTEUR: [&str; 7] = [
    "autorite_commerce",
    "chambre_commerce",
    "organisme_filiere",
    "normes_controle",
    "vendeur",
    "transporteur",
    "transitaire",
];

/// Seuls ces types peuvent opérer à l'échelle du continent (CHECK `ck_acteur_portee_type`).
pub const TYPES_CONTINENTAUX: [&str; 3] = ["vendeur", "transporteur", "transitaire"];

/// Nombre maximal de filières d'un pays (CHECK `ck_filiere_pays_rang`).
pub const MAX_FILIERES_PAYS: usize = 10;

// ── Filières ────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, FromRow)]
pub struct FiliereResponse {
    pub id: Uuid,
    pub slug: String,
    pub nom: String,
    pub famille: String,
    /// Nombre de pays où la filière est posée
    pub nb_pays: i64,
    /// Nombre de pays qui l'achètent au reste de l'Afrique (migration 64)
    pub nb_importateurs: i64,
    pub icone: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct FilierePaysResponse {
    pub id: Uuid,
    pub slug: String,
    pub nom: String,
    pub famille: String,
    pub rang: i16,
    pub precision: Option<String>,
}

/// Une case de la carte : un pays d'Afrique et ce qu'AfroZMarket en sait.
#[derive(Debug, Serialize, FromRow)]
pub struct PaysCarteResponse {
    pub id: Uuid,
    pub nom: String,
    pub code_iso2: String,
    pub nb_filieres: i64,
    pub nb_acteurs: i64,
    /// Vrai si la filière demandée (`?filiere=`) est posée pour ce pays
    pub a_filiere: bool,
    /// Rang (1 à 10) de la filière demandée dans ce pays
    pub rang_filiere: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct PaysRef {
    pub id: Uuid,
    pub nom: String,
    pub code_iso2: String,
}

// ── Acteurs ─────────────────────────────────────────────────────────────────

/// Colonnes lues pour un acteur ; `a` = marketplace.acteur_zlecaf, `p` = shared.pays.
pub const ACTEUR_COLONNES: &str = "
    a.id, a.type_acteur, a.nom, a.description, a.portee,
    a.pays_id, p.nom AS pays_nom, upper(p.code_iso2) AS pays_iso2,
    a.ville, a.adresse, a.telephone, a.email, a.site_web, a.logo_url,
    a.etat, a.motif_refus, a.cree_par, a.created_at,
    a.origine, a.source_url, a.valide_at,
    COALESCE((
        SELECT json_agg(json_build_object('id', f.id, 'slug', f.slug, 'nom', f.nom) ORDER BY f.nom)
        FROM marketplace.acteur_filiere af
        JOIN marketplace.filiere f ON f.id = af.filiere_id
        WHERE af.acteur_id = a.id
    ), '[]'::json)::text AS filieres_json";

#[derive(Debug, FromRow)]
pub struct ActeurRow {
    pub id: Uuid,
    pub type_acteur: String,
    pub nom: String,
    pub description: String,
    pub portee: String,
    pub pays_id: Option<Uuid>,
    pub pays_nom: Option<String>,
    pub pays_iso2: Option<String>,
    pub ville: Option<String>,
    pub adresse: Option<String>,
    pub telephone: Option<String>,
    pub email: Option<String>,
    pub site_web: Option<String>,
    pub logo_url: Option<String>,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub cree_par: Uuid,
    pub created_at: DateTime<Utc>,
    pub origine: String,
    pub source_url: Option<String>,
    pub valide_at: Option<DateTime<Utc>>,
    pub filieres_json: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FiliereRef {
    pub id: Uuid,
    pub slug: String,
    pub nom: String,
}

#[derive(Debug, Serialize)]
pub struct ActeurResponse {
    pub id: Uuid,
    pub type_acteur: String,
    pub nom: String,
    pub description: String,
    pub portee: String,
    pub pays: Option<PaysRef>,
    pub ville: Option<String>,
    pub adresse: Option<String>,
    pub telephone: Option<String>,
    pub email: Option<String>,
    pub site_web: Option<String>,
    pub logo_url: Option<String>,
    pub filieres: Vec<FiliereRef>,
    /// `inscription` (tenue par l'organisation) ou `publique` (rédigée par
    /// l'équipe d'après `source_url`, pas encore reprise par l'organisation).
    pub origine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// Date de la vérification par l'équipe, affichée sur la fiche.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valide_at: Option<DateTime<Utc>>,
    /// Servis à l'auteur et au back-office seulement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motif_refus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
}

impl ActeurRow {
    /// `prive` : l'auteur ou l'admin voient l'état et le motif de refus.
    pub fn vers_reponse(self, prive: bool) -> ActeurResponse {
        let pays = match (self.pays_id, self.pays_nom, self.pays_iso2) {
            (Some(id), Some(nom), Some(code_iso2)) => Some(PaysRef { id, nom, code_iso2 }),
            _ => None,
        };
        ActeurResponse {
            id: self.id,
            type_acteur: self.type_acteur,
            nom: self.nom,
            description: self.description,
            portee: self.portee,
            pays,
            ville: self.ville,
            adresse: self.adresse,
            telephone: self.telephone,
            email: self.email,
            site_web: self.site_web,
            logo_url: self.logo_url,
            filieres: serde_json::from_str(&self.filieres_json).unwrap_or_default(),
            origine: self.origine,
            source_url: self.source_url,
            valide_at: self.valide_at,
            etat: prive.then_some(self.etat),
            motif_refus: if prive { self.motif_refus } else { None },
            created_at: prive.then_some(self.created_at),
        }
    }
}

/// Corps de POST /api/zlecaf/acteurs et PUT /api/zlecaf/acteurs/{id}
#[derive(Debug, Deserialize)]
pub struct ActeurSaisie {
    pub type_acteur: String,
    pub nom: String,
    pub description: String,
    pub portee: String,
    pub pays_id: Option<Uuid>,
    pub ville: Option<String>,
    pub adresse: Option<String>,
    pub telephone: Option<String>,
    pub email: Option<String>,
    pub site_web: Option<String>,
    #[serde(default)]
    pub filieres: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ActeurQuery {
    pub type_acteur: Option<String>,
    /// Code ISO2 du pays ; remonte aussi les acteurs continentaux
    pub pays: Option<String>,
    /// Slug de filière
    pub filiere: Option<String>,
    pub recherche: Option<String>,
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ActeurListeResponse {
    pub acteurs: Vec<ActeurResponse>,
    pub total: i64,
    pub page: i64,
    pub par_page: i64,
}

#[derive(Debug, Serialize)]
pub struct PaysZlecafResponse {
    /// Annonces publiées qui ciblent ce pays
    pub nb_annonces: i64,
    pub pays: PaysRef,
    pub filieres: Vec<FilierePaysResponse>,
    /// Acteurs publiés rattachés au pays
    pub acteurs: Vec<ActeurResponse>,
    /// Transporteurs, transitaires et vendeurs qui opèrent dans toute l'Afrique
    pub acteurs_continentaux: Vec<ActeurResponse>,
    /// Ce que le pays achète au reste de l'Afrique (migration 64)
    pub importations: Vec<ImportationResponse>,
}

// ── Importations africaines (migration 64) ───────────────────────────────────

/// Lit une importation ; `ip` = marketplace.importation_pays, `f` = filiere,
/// `p` = le pays importateur. Les fournisseurs sont résolus de l'ISO3 au nom.
pub const IMPORTATION_COLONNES: &str = "
    f.id AS filiere_id, f.slug, f.nom, f.famille, ip.rang,
    ip.valeur_musd::float8 AS valeur_musd, ip.periode,
    p.id AS pays_id, p.nom AS pays_nom, upper(p.code_iso2) AS pays_iso2,
    COALESCE((
        SELECT json_agg(json_build_object('code_iso2', upper(fp.code_iso2), 'nom', fp.nom,
                                          'part', (e->>'part')::int) ORDER BY o)
        FROM jsonb_array_elements(ip.fournisseurs) WITH ORDINALITY AS x(e, o)
        JOIN shared.pays fp ON fp.code_iso3 = e->>'iso3'
    ), '[]'::json)::text AS fournisseurs_json";

#[derive(Debug, FromRow)]
pub struct ImportationRow {
    pub filiere_id: Uuid,
    pub slug: String,
    pub nom: String,
    pub famille: String,
    pub rang: i16,
    pub valeur_musd: f64,
    pub periode: String,
    pub pays_id: Uuid,
    pub pays_nom: String,
    pub pays_iso2: String,
    pub fournisseurs_json: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Fournisseur {
    pub code_iso2: String,
    pub nom: String,
    /// Part de la valeur importée, en %
    pub part: i32,
}

#[derive(Debug, Serialize)]
pub struct ImportationResponse {
    pub filiere: FiliereRef,
    pub famille: String,
    pub rang: i16,
    /// Millions de dollars par an, moyenne de la période
    pub valeur_musd: f64,
    pub periode: String,
    /// Le pays importateur
    pub pays: PaysRef,
    pub fournisseurs: Vec<Fournisseur>,
}

impl ImportationRow {
    pub fn vers_reponse(self) -> ImportationResponse {
        ImportationResponse {
            filiere: FiliereRef { id: self.filiere_id, slug: self.slug, nom: self.nom },
            famille: self.famille,
            rang: self.rang,
            valeur_musd: self.valeur_musd,
            periode: self.periode,
            pays: PaysRef { id: self.pays_id, nom: self.pays_nom, code_iso2: self.pays_iso2 },
            fournisseurs: serde_json::from_str(&self.fournisseurs_json).unwrap_or_default(),
        }
    }
}

/// Un pays qui produit ou exporte une filière.
#[derive(Debug, Serialize, FromRow)]
pub struct ProducteurRow {
    pub id: Uuid,
    pub nom: String,
    pub code_iso2: String,
    pub rang: i16,
    pub precision: Option<String>,
}

/// Page d'une filière : qui la produit, qui l'achète, qui la travaille.
#[derive(Debug, Serialize)]
pub struct FiliereDetailResponse {
    pub id: Uuid,
    pub slug: String,
    pub nom: String,
    pub famille: String,
    pub icone: Option<String>,
    pub description: Option<String>,
    pub producteurs: Vec<ProducteurRow>,
    pub importateurs: Vec<ImportationResponse>,
    pub acteurs: Vec<ActeurResponse>,
    /// Annonces publiées rattachées à la filière : offres, puis demandes
    pub nb_offres: i64,
    pub nb_demandes: i64,
}

#[derive(Debug, Deserialize)]
pub struct CarteQuery {
    pub filiere: Option<String>,
}

// ── Back-office ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct AdminActeurQuery {
    pub etat: Option<String>,
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct MotifBody {
    pub motif: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FilierePaysSaisie {
    pub filiere_id: Uuid,
    pub precision: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FilieresPaysBody {
    /// Dans l'ordre voulu : la position donne le rang
    pub filieres: Vec<FilierePaysSaisie>,
}

#[derive(Debug, Deserialize)]
pub struct NouvelleFiliere {
    pub nom: String,
    pub famille: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminPaysFilieresResponse {
    pub id: Uuid,
    pub nom: String,
    pub code_iso2: String,
    pub nb_filieres: i64,
}
