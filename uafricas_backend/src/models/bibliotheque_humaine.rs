use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ────────────────────────────────────────────────────────────────
// Colonnes SQL
// ────────────────────────────────────────────────────────────────

/// Colonnes pour SELECT sur iam.utilisateur u, la fiche validée d (jointure
/// `BIBLIO_HUMAINE_JOINTURES`) et son pays. Une fiche inscrite par un proche
/// (Humantech, migration 96) porte le nom et la photo de l'aîné, jamais ceux du
/// compte ; les sujets choisis sur la page passent avant les spécialités.
pub const BIBLIO_HUMAINE_COLONNES: &str =
    "u.id,
     CASE WHEN d.inscrit_pour = 'proche' THEN '' ELSE u.nom END AS nom,
     CASE WHEN d.inscrit_pour = 'proche' THEN d.nom_personne ELSE u.prenom END AS prenom,
     CASE WHEN d.inscrit_pour = 'proche' THEN d.photo_url ELSE COALESCE(d.photo_url, u.photo_url) END AS photo_url,
     CASE WHEN d.inscrit_pour = 'proche' THEN d.fonction ELSE COALESCE(u.fonction, d.fonction) END AS fonction,
     CASE WHEN d.inscrit_pour = 'proche' THEN d.biographie ELSE COALESCE(u.biographie, d.biographie) END AS biographie,
     CASE WHEN d.inscrit_pour = 'proche' THEN NULL ELSE u.ville END AS ville,
     u.created_at,
     COALESCE(d.pays_nom, pd.nom, p.nom) AS pays_nom,
     CASE WHEN cardinality(d.sujets) > 0 THEN array_to_string(d.sujets, chr(31)) ELSE COALESCE(
         (SELECT string_agg(sb.nom, chr(31) ORDER BY sb.nom)
          FROM iam.utilisateur_specialite us2
          JOIN iam.specialite_bibliotheque sb ON sb.id = us2.specialite_id
          WHERE us2.utilisateur_id = u.id),
         '') END AS specialites_noms,
     COALESCE(d.profil, '') AS profil,
     d.situation,
     d.langues,
     d.formats,
     d.durees,
     d.verifiee_le IS NOT NULL AS verifiee";

/// La fiche validée la plus récente (une seule active par compte, cf. 04b).
/// Absente : le compte n'est pas une bibliothèque vivante (`d.id IS NULL`).
pub const BIBLIO_HUMAINE_JOINTURES: &str =
    "LEFT JOIN LATERAL (
         SELECT * FROM iam.demande_biblio_humaine dv
          WHERE dv.utilisateur_id = u.id AND dv.statut = 'valide' AND dv.deleted_at IS NULL
          ORDER BY dv.traite_le DESC NULLS LAST LIMIT 1) d ON TRUE
     LEFT JOIN shared.pays pd ON pd.id = d.pays_origine_id
     LEFT JOIN shared.pays p ON p.id = u.pays_origine_id";

/// Séparateur des sujets agrégés (chr(31)) : un sujet peut contenir une virgule.
pub const SEPARATEUR_SUJETS: char = '\u{1F}';

// ────────────────────────────────────────────────────────────────
// Row brute depuis la BDD
// ────────────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
pub struct BiblioHumaineRow {
    pub id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub photo_url: Option<String>,
    pub fonction: Option<String>,
    pub biographie: Option<String>,
    pub ville: Option<String>,
    pub created_at: DateTime<Utc>,
    pub pays_nom: Option<String>,
    pub specialites_noms: String,
    pub profil: String,
    pub situation: Option<String>,
    pub langues: Vec<String>,
    pub formats: Vec<String>,
    pub durees: Vec<String>,
    pub verifiee: bool,
}

// ────────────────────────────────────────────────────────────────
// Response DTOs
// ────────────────────────────────────────────────────────────────

/// DTO pour une bibliotheque humaine (liste et detail)
#[derive(Debug, Serialize)]
pub struct BiblioHumaineResponse {
    pub id: Uuid,
    #[serde(rename = "userId")]
    pub user_id: Uuid,
    pub nom: String,
    pub prenom: String,
    #[serde(rename = "photoUrl")]
    pub photo_url: Option<String>,
    pub fonction: String,
    pub pays: String,
    pub specialite: String,
    pub specialites: Vec<String>,
    pub biographie: String,
    pub ville: Option<String>,
    // Humantech (migration 96)
    pub profil: String,
    pub situation: Option<String>,
    pub langues: Vec<String>,
    pub formats: Vec<String>,
    pub durees: Vec<String>,
    /// Identité contrôlée en appel vidéo : ouvre les rencontres en personne.
    pub verifiee: bool,
    #[serde(rename = "dateInscription")]
    pub date_inscription: DateTime<Utc>,
    // Interactions (renseignées sur le détail uniquement, cf. obtenir_biblio)
    #[serde(rename = "nombreLikes")]
    pub nombre_likes: i64,
    #[serde(rename = "nombreDislikes")]
    pub nombre_dislikes: i64,
    #[serde(rename = "nombreRecommandations")]
    pub nombre_recommandations: i64,
    #[serde(rename = "nombreCommentaires")]
    pub nombre_commentaires: i64,
    /// Réaction du membre connecté : "like" | "dislike" | null
    #[serde(rename = "maReaction")]
    pub ma_reaction: Option<String>,
    /// Le membre connecté a-t-il recommandé cette biblio ?
    #[serde(rename = "aRecommande")]
    pub a_recommande: bool,
}

/// Reponse paginee pour la liste
#[derive(Debug, Serialize)]
pub struct BiblioHumaineListeResponse {
    pub bibliotheques: Vec<BiblioHumaineResponse>,
    pub total: i64,
    pub page: i64,
    pub par_page: i64,
    pub total_pages: i64,
}

/// DTO pour une specialite
#[derive(Debug, Serialize)]
pub struct SpecialiteResponse {
    pub id: Uuid,
    pub nom: String,
    pub slug: String,
}

#[derive(Debug, FromRow)]
pub struct SpecialiteRow {
    pub id: Uuid,
    pub nom: String,
    pub slug: String,
}

/// Parametres de requete pour le listing
#[derive(Debug, Deserialize)]
pub struct BiblioHumaineQueryParams {
    pub recherche: Option<String>,
    pub specialite: Option<String>,
    pub pays: Option<String>,
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

/// Body pour l'inscription en tant que bibliotheque humaine
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct InscriptionBiblioBody {
    pub specialites: Vec<String>,
    pub biographie: Option<String>,
    pub fonction: Option<String>,
    pub pays: Option<String>,
    pub organisation: Option<String>,
    // Humantech (migration 96)
    pub profil: Option<String>,
    pub situation: Option<String>,
    pub langues: Vec<String>,
    pub durees: Vec<String>,
    pub formats: Vec<String>,
    /// `moi` ou `proche`
    pub inscrit_pour: Option<String>,
    pub nom_personne: Option<String>,
    /// Image JPEG en texte (`data:image/jpeg;base64,…`), vide sinon.
    pub photo: Option<String>,
    pub photo_du_compte: bool,
    pub consentement: bool,
}

/// Reponse apres soumission d'une demande (201)
#[derive(Debug, Serialize)]
pub struct DemandeCreeeResponse {
    pub id: Uuid,
    pub statut: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

/// Suivi de la demande par le candidat (US4)
#[derive(Debug, Serialize)]
pub struct MaDemandeResponse {
    pub id: Uuid,
    pub statut: String,
    pub fonction: String,
    pub biographie: String,
    pub pays: Option<String>,
    pub specialites: Vec<String>,
    /// Photo de la fiche (celle du compte si la personne l'a gardée).
    pub photo: Option<String>,
    pub verifiee: bool,
    #[serde(rename = "commentaireAdmin")]
    pub commentaire_admin: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "traiteLe")]
    pub traite_le: Option<DateTime<Utc>>,
}

// ────────────────────────────────────────────────────────────────
// Interactions : réactions, commentaires, recommandations
// ────────────────────────────────────────────────────────────────

/// Body pour aimer / ne pas aimer une biblio humaine
#[derive(Debug, Deserialize)]
pub struct ReactionBiblioRequest {
    pub type_reaction: String, // "like" | "dislike"
}

/// État des réactions après bascule
#[derive(Debug, Serialize)]
pub struct ReactionBiblioResponse {
    #[serde(rename = "nombreLikes")]
    pub nombre_likes: i64,
    #[serde(rename = "nombreDislikes")]
    pub nombre_dislikes: i64,
    #[serde(rename = "maReaction")]
    pub ma_reaction: Option<String>,
}

/// Body pour commenter
#[derive(Debug, Deserialize)]
pub struct CommentaireBiblioRequest {
    pub contenu: String,
}

/// Commentaire avec son auteur
#[derive(Debug, Serialize, FromRow)]
pub struct CommentaireBiblioResponse {
    pub id: Uuid,
    #[serde(rename = "auteurId")]
    pub auteur_id: Uuid,
    #[serde(rename = "auteurNom")]
    pub auteur_nom: String,
    #[serde(rename = "auteurPrenom")]
    pub auteur_prenom: String,
    #[serde(rename = "auteurPhotoUrl")]
    pub auteur_photo_url: Option<String>,
    pub contenu: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

/// Body pour recommander (témoignage facultatif)
#[derive(Debug, Deserialize)]
pub struct RecommandationBiblioRequest {
    pub message: Option<String>,
}

/// État des recommandations après bascule
#[derive(Debug, Serialize)]
pub struct RecommandationEtatResponse {
    #[serde(rename = "nombreRecommandations")]
    pub nombre_recommandations: i64,
    #[serde(rename = "aRecommande")]
    pub a_recommande: bool,
}

/// Recommandation (endossement) avec son auteur
#[derive(Debug, Serialize, FromRow)]
pub struct RecommandationBiblioResponse {
    pub id: Uuid,
    #[serde(rename = "auteurId")]
    pub auteur_id: Uuid,
    #[serde(rename = "auteurNom")]
    pub auteur_nom: String,
    #[serde(rename = "auteurPrenom")]
    pub auteur_prenom: String,
    #[serde(rename = "auteurPhotoUrl")]
    pub auteur_photo_url: Option<String>,
    #[serde(rename = "auteurFonction")]
    pub auteur_fonction: Option<String>,
    pub message: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

// ────────────────────────────────────────────────────────────────
// Conversions Row → Response
// ────────────────────────────────────────────────────────────────

impl BiblioHumaineRow {
    pub fn to_response(&self) -> BiblioHumaineResponse {
        let specialites: Vec<String> = if self.specialites_noms.is_empty() {
            vec![]
        } else {
            self.specialites_noms
                .split(SEPARATEUR_SUJETS)
                .map(|s| s.to_string())
                .collect()
        };

        BiblioHumaineResponse {
            id: self.id,
            user_id: self.id,
            nom: self.nom.clone(),
            prenom: self.prenom.clone(),
            photo_url: self.photo_url.clone(),
            fonction: self.fonction.clone().unwrap_or_else(|| "Expert".to_string()),
            pays: self.pays_nom.clone().unwrap_or_else(|| "International".to_string()),
            specialite: specialites.first().cloned().unwrap_or_else(|| "Bibliothèque Humaine".to_string()),
            specialites,
            biographie: self.biographie.clone().unwrap_or_default(),
            ville: self.ville.clone(),
            profil: self.profil.clone(),
            situation: self.situation.clone(),
            langues: self.langues.clone(),
            formats: self.formats.clone(),
            durees: self.durees.clone(),
            verifiee: self.verifiee,
            date_inscription: self.created_at,
            nombre_likes: 0,
            nombre_dislikes: 0,
            nombre_recommandations: 0,
            nombre_commentaires: 0,
            ma_reaction: None,
            a_recommande: false,
        }
    }
}

impl SpecialiteRow {
    pub fn to_response(&self) -> SpecialiteResponse {
        SpecialiteResponse {
            id: self.id,
            nom: self.nom.clone(),
            slug: self.slug.clone(),
        }
    }
}
