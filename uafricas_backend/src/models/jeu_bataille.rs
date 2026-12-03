//! Batailles photo « Qui l'emporte ? » et cartes de jeu du fil (feature 016).
//!
//! Lignes SQL (`*Row`), DTO publics (cartes du fil, page de bataille) et DTO
//! d'administration. Le schéma de référence est `40_jeu_fil.sql`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ─── Lignes SQL ──────────────────────────────────────────────────────────────

pub const COLONNES_BATAILLE: &str = "id, titre, question, duree_manche_heures, projet_servi, etat, \
     champion_id, terminee_at, cree_par, created_at, updated_at";

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct BatailleRow {
    pub id: Uuid,
    pub titre: String,
    pub question: String,
    pub duree_manche_heures: i16,
    pub projet_servi: Option<i16>,
    pub etat: String,
    pub champion_id: Option<Uuid>,
    pub terminee_at: Option<DateTime<Utc>>,
    pub cree_par: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub const COLONNES_PHOTO: &str = "p.id, p.bataille_id, p.libelle, p.type_source, p.source_id, \
     p.image_url, p.vignette_url, p.rang, p.a_concouru, p.elo, p.manches_jouees, \
     p.manches_gagnees, p.serie, p.retiree_at, p.created_at";

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PhotoBatailleRow {
    pub id: Uuid,
    pub bataille_id: Uuid,
    pub libelle: String,
    pub type_source: Option<String>,
    pub source_id: Option<Uuid>,
    pub image_url: String,
    pub vignette_url: String,
    pub rang: i32,
    pub a_concouru: bool,
    pub elo: f64,
    pub manches_jouees: i32,
    pub manches_gagnees: i32,
    pub serie: i32,
    pub retiree_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

pub const COLONNES_MANCHE: &str = "id, bataille_id, numero, tenant_id, challenger_id, ouverte_at, \
     echeance_at, close_at, issue, gagnant_id, voix_tenant, voix_challenger";

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct MancheRow {
    pub id: Uuid,
    pub bataille_id: Uuid,
    pub numero: i32,
    pub tenant_id: Uuid,
    pub challenger_id: Uuid,
    pub ouverte_at: DateTime<Utc>,
    pub echeance_at: DateTime<Utc>,
    pub close_at: Option<DateTime<Utc>>,
    pub issue: Option<String>,
    pub gagnant_id: Option<Uuid>,
    pub voix_tenant: i32,
    pub voix_challenger: i32,
}

// ─── DTO publics : cartes du fil ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct BatailleBref {
    pub id: Uuid,
    pub titre: String,
    pub question: String,
    pub projet_servi: Option<i16>,
}

/// Une photo telle que la montre une carte : vignette seulement (FR-027),
/// le grand format n'étant servi que par la page de la bataille.
#[derive(Debug, Clone, Serialize)]
pub struct PhotoCarte {
    pub photo_id: Uuid,
    pub libelle: String,
    pub vignette_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    pub serie: i32,
    pub lien_source: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MancheCarte {
    pub id: Uuid,
    pub numero: i32,
    pub echeance_at: DateTime<Utc>,
    pub voix_total: i64,
    pub tenant: PhotoCarte,
    pub challenger: PhotoCarte,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultatPhoto {
    pub pourcentage: i32,
    pub pays: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResultatVote {
    pub tenant: ResultatPhoto,
    pub challenger: ResultatPhoto,
}

/// Carte « Qui l'emporte ? ». `resultat` reste `None` tant que le lecteur n'a
/// pas voté (FR-025).
#[derive(Debug, Clone, Serialize)]
pub struct CarteBataille {
    pub bataille: BatailleBref,
    pub manche: MancheCarte,
    pub mon_vote: Option<Uuid>,
    pub resultat: Option<ResultatVote>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PhotoResultat {
    pub libelle: String,
    pub vignette_url: String,
    pub serie: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteResultatManche {
    pub bataille: BatailleBref,
    pub numero: i32,
    pub issue: String,
    pub gagnant: Option<PhotoResultat>,
    pub perdant: Option<PhotoResultat>,
    pub pourcentage_gagnant: Option<i32>,
    pub voix_total: i64,
    pub close_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteFinBataille {
    pub bataille: BatailleBref,
    pub champion: Option<PhotoResultat>,
    pub manches_gagnees: i32,
    pub terminee_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaceConcours {
    pub rang: i32,
    pub auteur: String,
    pub vignette_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CartePodium {
    pub concours_id: Uuid,
    pub titre: String,
    pub podium: Vec<PlaceConcours>,
    pub resultats_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JoueurDuel {
    pub id: Uuid,
    pub nom: String,
    pub score: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteDuel {
    pub duel_id: Uuid,
    pub joueurs: Vec<JoueurDuel>,
    pub issue: String,
    pub vainqueur_id: Option<Uuid>,
    pub termine_at: DateTime<Utc>,
}

/// Une affirmation « Vrai ou fake ? » : jamais la bonne réponse (FR-017).
#[derive(Debug, Clone, Serialize)]
pub struct CarteVraiOuFake {
    pub epreuve_id: Uuid,
    pub enonce: String,
    pub propositions: Vec<String>,
}

/// Une carte de jeu du fil. Le discriminant `type` est celui du contrat.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CarteJeu {
    Bataille {
        id: String,
        #[serde(flatten)]
        carte: CarteBataille,
    },
    VraiOuFake {
        id: String,
        #[serde(flatten)]
        carte: CarteVraiOuFake,
    },
    ResultatManche {
        id: String,
        #[serde(flatten)]
        carte: CarteResultatManche,
    },
    FinBataille {
        id: String,
        #[serde(flatten)]
        carte: CarteFinBataille,
    },
    PodiumConcours {
        id: String,
        #[serde(flatten)]
        carte: CartePodium,
    },
    Duel {
        id: String,
        #[serde(flatten)]
        carte: CarteDuel,
    },
    /// Feature 017 : un match ouvert d'un tournoi de concours.
    MatchTournoi {
        id: String,
        #[serde(flatten)]
        carte: CarteMatchTournoi,
    },
    /// Feature 017 : la manche ouverte d'une Bataille des alliances.
    Joute {
        id: String,
        #[serde(flatten)]
        carte: CarteJoute,
    },
    /// Feature 017 : une joute close depuis moins de 48 h.
    ResultatJoute {
        id: String,
        #[serde(flatten)]
        carte: CarteResultatJoute,
    },
    /// Feature 018 : un match en direct à venir, en cours ou tout juste clos.
    Direct {
        id: String,
        #[serde(flatten)]
        carte: crate::models::jeu_direct::CarteDirect,
    },
    /// Feature 018 : un Grand Quiz à venir, en cours ou tout juste clos.
    GrandQuiz {
        id: String,
        #[serde(flatten)]
        carte: crate::models::jeu_direct::CarteGrandQuiz,
    },
    /// Feature 019 : la Journée d'un pays, la veille (annonce) et le jour J.
    JourneePays {
        id: String,
        #[serde(flatten)]
        carte: crate::models::jeu_evenement::CarteJournee,
    },
    /// Feature 019 : une Fresque d'Afrique ouverte.
    Fresque {
        id: String,
        #[serde(flatten)]
        carte: crate::models::jeu_evenement::CarteFresque,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct JouteBref {
    pub id: Uuid,
    pub titre: String,
    pub peuples: [String; 2],
}

#[derive(Debug, Clone, Serialize)]
pub struct MancheBref {
    pub numero: i16,
    pub defi: String,
    pub echeance_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteJoute {
    pub joute: JouteBref,
    pub manche: MancheBref,
    pub repliques: Vec<crate::models::jeu_alliance::RepliquePublique>,
    pub mon_camp: Option<String>,
    pub mon_vote: Option<Uuid>,
    pub score: crate::models::jeu_alliance::ScoreJoute,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteResultatJoute {
    pub joute: JouteBref,
    pub vainqueur: Option<String>,
    pub score: crate::models::jeu_alliance::ScoreJoute,
    pub griot: Option<crate::models::jeu_alliance::RepliquePublique>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConcoursBref {
    pub id: Uuid,
    pub titre: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarteMatchTournoi {
    pub concours: ConcoursBref,
    pub tour_libelle: String,
    #[serde(rename = "match")]
    pub match_: crate::services::jeu_tournoi::MatchPublic,
}

#[derive(Debug, Serialize)]
pub struct FilJeuResponse {
    pub cartes: Vec<CarteJeu>,
}

#[derive(Debug, Deserialize)]
pub struct VoterRequest {
    pub manche_id: Uuid,
    pub photo_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct RepondreVraiOuFakeRequest {
    pub proposition: i16,
}

#[derive(Debug, Serialize)]
pub struct CorrectionVraiOuFake {
    pub issue: String,
    pub bonne_reponse: i16,
    pub explication: Option<String>,
    pub part_communaute: i32,
    pub score_gagne: i32,
    pub lien_source: Option<String>,
}

// ─── Page publique d'une bataille ────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct LigneClassement {
    pub photo_id: Uuid,
    pub libelle: String,
    pub vignette_url: String,
    pub elo: i32,
    pub manches_jouees: i32,
    pub manches_gagnees: i32,
    pub serie: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct LigneHistorique {
    pub numero: i32,
    pub tenant: String,
    pub challenger: String,
    pub issue: Option<String>,
    pub voix_tenant: i32,
    pub voix_challenger: i32,
    pub close_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct BataillePublique {
    pub bataille: BatailleBref,
    pub etat: String,
    pub champion: Option<PhotoResultat>,
    pub carte: Option<CarteBataille>,
    pub classement: Vec<LigneClassement>,
    pub historique: Vec<LigneHistorique>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct BatailleListee {
    pub id: Uuid,
    pub titre: String,
    pub question: String,
    pub etat: String,
    pub projet_servi: Option<i16>,
    pub manche_numero: Option<i32>,
    pub photos: i64,
    pub vignettes: Vec<String>,
}

// ─── Administration ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct BatailleRequest {
    pub titre: String,
    pub question: String,
    pub duree_manche_heures: Option<i16>,
    pub projet_servi: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct BataillesQuery {
    pub etat: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AjoutPhotoSourceRequest {
    pub type_source: String,
    pub source_id: Uuid,
    pub libelle: String,
}

#[derive(Debug, Deserialize)]
pub struct OrdreRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct SourcesQuery {
    #[serde(rename = "type")]
    pub type_source: String,
    pub q: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SourcePhoto {
    pub type_source: String,
    pub source_id: Uuid,
    pub libelle: String,
    pub pays: Option<String>,
    pub image_url: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct BatailleAdminListee {
    pub id: Uuid,
    pub titre: String,
    pub etat: String,
    pub projet_servi: Option<i16>,
    pub photos: i64,
    pub manche_numero: Option<i32>,
    pub voix_manche: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct PhotoAdmin {
    #[serde(flatten)]
    pub photo: PhotoBatailleRow,
    pub presentable: bool,
}

#[derive(Debug, Serialize)]
pub struct BatailleAdmin {
    pub bataille: BatailleRow,
    pub photos: Vec<PhotoAdmin>,
    pub manche: Option<MancheRow>,
}

#[derive(Debug, Serialize)]
pub struct SuiviBataille {
    pub manche: Option<MancheRow>,
    pub voix_comptees: i64,
    pub voix_ecartees: i64,
    pub classement: Vec<LigneClassement>,
    pub historique: Vec<LigneHistorique>,
}
