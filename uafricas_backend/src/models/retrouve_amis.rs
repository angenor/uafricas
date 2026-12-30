use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ══════════════════════════════════════════════════════════════
// Colonnes SQL
// ══════════════════════════════════════════════════════════════

/// Colonnes SELECT pour retrouve_amis.notification_retrouve
/// Le mot-cle "type" est renomme en "type_notif" pour eviter le conflit Rust
pub const NOTIFICATION_COLONNES: &str =
    "id, utilisateur_id, correspondance_id,
     type::text AS type_notif, lu, created_at";

// ══════════════════════════════════════════════════════════════
// Structs FromRow (mapping base de donnees)
// ══════════════════════════════════════════════════════════════

/// Representation d'une notification retrouve en base de donnees
/// Le champ "type" PostgreSQL est renomme "type_notif" via sqlx(rename)
#[derive(Debug, FromRow)]
pub struct NotificationRetrouve {
    pub id: Uuid,
    pub utilisateur_id: Uuid,
    /// Nullable : `avis_suspendu` et `demande_retrait` ne se rattachent a
    /// aucune correspondance. Un `Uuid` non optionnel faisait echouer sqlx a
    /// la deserialisation, et c'est TOUTE la liste qui tombait des la premiere
    /// notification de ce genre.
    pub correspondance_id: Option<Uuid>,
    #[sqlx(rename = "type_notif")]
    pub type_notif: String,
    pub lu: bool,
    pub created_at: DateTime<Utc>,
}

/// Resultat de la fonction de matching/scoring
/// Retourne par la requete SQL de calcul des correspondances
#[derive(Debug, FromRow)]
pub struct CorrespondanceResultat {
    pub type_cible: String,
    pub cible_id: Uuid,
    pub score_total: f64,
    pub details: serde_json::Value,
}

// ══════════════════════════════════════════════════════════════
// DTOs de reponse (Serialize)
// ══════════════════════════════════════════════════════════════

/// DTO pour une notification dans la liste
#[derive(Debug, Serialize)]
pub struct NotificationResponse {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub type_notif: String,
    /// Nullable comme en base : `avis_suspendu` et `demande_retrait` ne se
    /// rattachent a aucune correspondance.
    pub correspondance_id: Option<Uuid>,
    pub lu: bool,
    pub created_at: DateTime<Utc>,
}

/// Reponse paginee pour le listing des notifications
#[derive(Debug, Serialize)]
pub struct NotificationListeResponse {
    pub notifications: Vec<NotificationResponse>,
    pub total: i64,
    pub non_lues: i64,
    pub page: i64,
    pub par_page: i64,
}

/// DTO pour un parcours trouvable
#[derive(Debug, Serialize)]
pub struct ParcoursTrouvableResponse {
    pub id: Uuid,
    pub type_entree: String,
    pub nom: String,
    pub ville: Option<String>,
    pub pays: Option<PaysInfo>,
    pub periode_debut: Option<i32>,
    pub periode_fin: Option<i32>,
}

/// DTO pour le tableau de bord de l'utilisateur
#[derive(Debug, Serialize)]
pub struct TableauDeBord {
    pub avis_actifs: i64,
    pub avis_clotures: i64,
    pub correspondances_en_attente: i64,
    pub correspondances_mutuelles: i64,
    pub notifications_non_lues: i64,
    pub est_trouvable: bool,
    pub nb_parcours: i64,
}

/// DTO reponse apres creation d'un avis de recherche
#[derive(Debug, Serialize)]
pub struct CreerAvisResponse {
    pub id: Uuid,
    pub etat: String,
    pub slug: String,
    pub correspondances_trouvees: i64,
}

/// DTO reponse apres modification d'un avis de recherche
#[derive(Debug, Serialize)]
pub struct ModifierAvisResponse {
    pub id: Uuid,
    pub correspondances_trouvees: i64,
}

/// DTO reponse apres bascule du statut trouvable
#[derive(Debug, Serialize)]
pub struct BasculerTrouvableResponse {
    pub est_trouvable: bool,
    pub correspondances_trouvees: i64,
}

// ══════════════════════════════════════════════════════════════
// DTOs de requete (Deserialize)
// ══════════════════════════════════════════════════════════════

/// Corps de la requete de creation d'un parcours trouvable
#[derive(Debug, Deserialize)]
pub struct CreerParcours {
    pub type_entree: String,
    pub nom: String,
    pub ville: Option<String>,
    pub pays_id: Option<Uuid>,
    pub periode_debut: Option<i32>,
    pub periode_fin: Option<i32>,
}

/// Corps de la requete de modification d'un parcours trouvable
#[derive(Debug, Deserialize)]
pub struct ModifierParcours {
    pub type_entree: String,
    pub nom: String,
    pub ville: Option<String>,
    pub pays_id: Option<Uuid>,
    pub periode_debut: Option<i32>,
    pub periode_fin: Option<i32>,
}

/// Corps de la requete de bascule du statut trouvable
#[derive(Debug, Deserialize)]
pub struct BasculerTrouvable {
    pub est_trouvable: bool,
    /// Le surnom d'autrefois ; absent, il ne change pas.
    pub surnom: Option<String>,
}

// ══════════════════════════════════════════════════════════════
// Afroconnect : ce qu'on lit d'un avis en public (migration 121)
// ══════════════════════════════════════════════════════════════

/// Pays simplifié pour les réponses.
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaysInfo {
    pub id: Uuid,
    pub nom: String,
    /// Code ISO2 en minuscules.
    pub code: Option<String>,
}

/// D'où se lit une carte : l'avis (`a`), son auteur (`u`), le pays (`p`).
pub const AVIS_CARTE_SOURCES: &str = "retrouve_amis.avis_recherche a
    JOIN iam.utilisateur u ON u.id = a.auteur_id
    LEFT JOIN shared.pays p ON p.id = a.pays_id";

pub const AVIS_CARTE_COLONNES: &str = "a.id, a.auteur_id, a.slug, a.nature, a.titre, a.nom_recherche, a.prenom_recherche, a.surnom,
    a.lien, a.portrait, a.decor, a.photo_floue_url, a.photo_moi_url, a.description, a.etat::text AS etat, a.est_anonyme,
    COALESCE(a.localite_rencontre, a.ecole_rencontre, a.ecole) AS lieu, COALESCE(a.ville, a.ville_rencontre) AS ville,
    a.periode_debut, a.periode_fin, a.compteur_partages, a.created_at,
    u.prenom AS auteur_prenom, p.id AS pays_id, p.nom AS pays_nom, lower(p.code_iso2) AS pays_code";

#[derive(Debug, FromRow)]
pub struct AvisCarteRow {
    pub id: Uuid,
    pub auteur_id: Uuid,
    pub slug: Option<String>,
    pub nature: String,
    pub titre: Option<String>,
    pub nom_recherche: String,
    pub prenom_recherche: Option<String>,
    pub surnom: Option<String>,
    pub lien: String,
    pub portrait: Option<serde_json::Value>,
    pub decor: Option<String>,
    pub photo_floue_url: Option<String>,
    pub photo_moi_url: Option<String>,
    pub description: Option<String>,
    pub etat: String,
    pub est_anonyme: bool,
    pub lieu: Option<String>,
    pub ville: Option<String>,
    pub periode_debut: Option<i32>,
    pub periode_fin: Option<i32>,
    pub compteur_partages: i32,
    pub created_at: DateTime<Utc>,
    pub auteur_prenom: String,
    pub pays_id: Option<Uuid>,
    pub pays_nom: Option<String>,
    pub pays_code: Option<String>,
}

/// Un avis tel que tout le monde le voit. Ni nom de famille, ni auteur d'un
/// avis anonyme, ni photo nette de la personne cherchée.
#[derive(Debug, Clone, Serialize)]
pub struct AvisCarte {
    pub id: Uuid,
    pub slug: String,
    pub nature: String,
    pub nom: String,
    pub surnom: Option<String>,
    pub lien: String,
    pub portrait: Option<serde_json::Value>,
    pub decor: Option<String>,
    /// Photo de la personne cherchée, floutée sur le serveur.
    pub photo_floue_url: Option<String>,
    /// « Moi, à l'époque » : l'auteur, nette.
    pub photo_moi_url: Option<String>,
    pub mots: Option<String>,
    pub etat: String,
    pub lieu: Option<String>,
    pub ville: Option<String>,
    pub pays: Option<PaysInfo>,
    pub annee_debut: Option<i32>,
    pub annee_fin: Option<i32>,
    /// Prénom de l'auteur, absent si l'avis est anonyme.
    pub auteur: Option<String>,
    pub compteur_partages: i32,
    pub created_at: DateTime<Utc>,
}

impl AvisCarteRow {
    pub fn en_carte(self) -> AvisCarte {
        let nom = crate::services::afroconnect::nom_public(
            self.titre.as_deref(),
            self.prenom_recherche.as_deref(),
            self.surnom.as_deref(),
            &self.nom_recherche,
        );
        AvisCarte {
            id: self.id,
            slug: self.slug.unwrap_or_default(),
            nature: self.nature,
            surnom: self.surnom.filter(|s| *s != nom),
            nom,
            lien: self.lien,
            portrait: self.portrait,
            decor: self.decor,
            photo_floue_url: self.photo_floue_url,
            photo_moi_url: self.photo_moi_url,
            mots: self.description,
            etat: self.etat,
            lieu: self.lieu,
            ville: self.ville,
            pays: match (self.pays_id, self.pays_nom) {
                (Some(id), Some(nom)) => Some(PaysInfo { id, nom, code: self.pays_code }),
                _ => None,
            },
            annee_debut: self.periode_debut,
            annee_fin: self.periode_fin,
            auteur: (!self.est_anonyme).then_some(self.auteur_prenom),
            compteur_partages: self.compteur_partages,
            created_at: self.created_at,
        }
    }
}

/// Ce que le lecteur connecté a déjà fait sur cet avis.
#[derive(Debug, Default, Serialize)]
pub struct MesGestes {
    pub suivi: bool,
    pub reponse: Option<String>,
    pub tags: i64,
}

#[derive(Debug, Serialize)]
pub struct AvisFiche {
    #[serde(flatten)]
    pub carte: AvisCarte,
    pub comment: Option<String>,
    pub detail: Option<String>,
    /// Servie aux membres seulement ; la réponse, jamais, à personne.
    pub question: Option<String>,
    pub a_question: bool,
    pub est_a_moi: bool,
    /// Combien de membres l'ont fait passer à un ami : un nombre, jamais un nom.
    pub tags: i64,
    pub suivis: i64,
    pub mes: MesGestes,
}

/// Avis refermé ou suspendu : ce qu'on peut encore en dire.
#[derive(Debug, Serialize)]
pub struct AvisPublicEtatResponse {
    pub slug: String,
    pub etat: String,
    pub message: String,
    /// Seulement pour un avis refermé (« Ils se sont retrouvés »).
    pub carte: Option<AvisCarte>,
}

#[derive(Debug, Serialize)]
pub struct ListeAvisPublicsResponse {
    pub avis: Vec<AvisCarte>,
    pub pagination: PaginationInfo,
}

/// Info de pagination standard
#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub page: i64,
    pub par_page: i64,
    pub total: i64,
    pub pages: i64,
}

#[derive(Debug, Serialize)]
pub struct DemandeRetraitResponse {
    pub id: Uuid,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct PartageResponse {
    pub compteur_partages: i32,
}

/// Réponse à un avis : « C'est moi », « Je reconnais », « J'ai un indice ».
#[derive(Debug, Deserialize)]
pub struct ReponsePubliqueRequest {
    pub type_reponse: String,
    #[serde(default)]
    pub message: String,
    /// contact, sait_ou, famille, croit.
    pub precision: Option<String>,
    /// Réponse à la question secrète, pour « C'est moi ».
    pub reponse: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SignalerPublicRequest {
    pub motif: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DemandeRetraitRequest {
    pub motif: String,
}

#[derive(Debug, Deserialize)]
pub struct RecherchePubliqueParams {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    pub recherche: Option<String>,
    pub lien: Option<String>,
    pub nature: Option<String>,
    /// Code ISO2, ou `diaspora` : hors d'Afrique.
    pub pays: Option<String>,
    pub pays_id: Option<Uuid>,
}
