// Modèles du domaine messagerie : conversations, messages, évènements SSE.
// Source de vérité : doc/bd/schemas/29_social.sql

use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::models::amitie::MembreLight;

// ────────────────────────────────────────────────────────────────
// Lignes brutes
// ────────────────────────────────────────────────────────────────

/// Ligne brute social.conversation
#[allow(dead_code)]
#[derive(Debug, FromRow)]
pub struct Conversation {
    pub id: Uuid,
    pub utilisateur_a_id: Uuid,
    pub utilisateur_b_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub dernier_message_at: Option<DateTime<Utc>>,
}

/// Ligne brute social.message
#[derive(Debug, FromRow)]
pub struct MessageRow {
    pub id: Uuid,
    pub expediteur_id: Uuid,
    pub contenu: String,
    pub created_at: DateTime<Utc>,
    pub lu_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
    /// Réponse à un statut d’Africanité (migration 84).
    pub africanite_id: Option<Uuid>,
    pub africanite_defi: Option<String>,
    /// Migration 93.
    pub genre: String,
    pub animal: Option<String>,
    pub fichier: Option<String>,
    pub duree_s: Option<i16>,
    /// Message cité (migration 94).
    pub reponse_a_id: Option<Uuid>,
    pub cite_expediteur_id: Option<Uuid>,
    pub cite_contenu: Option<String>,
    pub cite_genre: Option<String>,
    pub cite_supprime: Option<bool>,
}

impl MessageRow {
    /// `lecteur` : l'adresse du fichier est signée pour lui seul.
    pub fn to_response(&self, lecteur: Uuid) -> MessageResponse {
        let supprime = self.deleted_at.is_some();
        let media = !supprime && self.genre != "texte";
        let reponse_a = match (self.reponse_a_id, self.cite_expediteur_id) {
            (Some(id), Some(expediteur_id)) => Some(CitationMessage::de(
                id,
                expediteur_id,
                self.cite_contenu.as_deref(),
                self.cite_genre.as_deref(),
                self.cite_supprime.unwrap_or(false),
            )),
            _ => None,
        };
        MessageResponse {
            reponse_a,
            id: self.id,
            expediteur_id: self.expediteur_id,
            // FR-028 : un message supprimé n'expose plus son contenu
            contenu: if supprime { None } else { Some(self.contenu.clone()) },
            supprime,
            created_at: self.created_at,
            lu_at: self.lu_at,
            africanite: self.africanite_id.map(|_| RappelAfricanite { defi: self.africanite_defi.clone() }),
            reactions: Vec::new(),
            genre: media.then(|| self.genre.clone()),
            animal: if media { self.animal.clone() } else { None },
            media_url: if media {
                self.fichier.as_deref().map(|f| crate::services::messagerie_media::adresse(self.id, f, lecteur))
            } else {
                None
            },
            duree_s: if media { self.duree_s } else { None },
        }
    }
}

/// Ligne jointe pour la liste des conversations.
#[derive(Debug, FromRow)]
pub struct ConversationRow {
    pub conversation_id: Uuid,
    pub ami_id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub slug: Option<String>,
    pub photo_url: Option<String>,
    pub fonction: Option<String>,
    pub pays: Option<String>,
    pub dernier_contenu: Option<String>,
    pub dernier_at: Option<DateTime<Utc>>,
    /// Le dernier message vient-il de moi (« Vous : … ») ?
    pub dernier_de_moi: Option<bool>,
    /// Genre du dernier message (migration 93) : « Photo », « Message vocal »…
    pub dernier_genre: Option<String>,
    pub iso2: Option<String>,
    pub non_lus: i64,
    pub amis: bool,
    pub bloque: bool,
    // Contexte marketplace : conversation née d'un contact d'annonce (D2)
    pub annonce_id: Option<Uuid>,
    pub annonce_titre: Option<String>,
    pub annonce_slug: Option<String>,
}

const EXTRAIT_MAX: usize = 120;

impl ConversationRow {
    pub fn to_response(&self) -> ConversationResponse {
        let dernier_message = match (&self.dernier_contenu, self.dernier_at) {
            (Some(contenu), Some(at)) => Some(ExtraitMessage {
                extrait: tronquer(contenu, EXTRAIT_MAX),
                created_at: at,
                de_moi: self.dernier_de_moi.unwrap_or(false),
                genre: self.dernier_genre.clone().filter(|g| g != "texte"),
            }),
            _ => None,
        };
        ConversationResponse {
            conversation_id: self.conversation_id,
            ami: MembreLight {
                id: self.ami_id,
                nom: self.nom.clone(),
                prenom: self.prenom.clone(),
                slug: self.slug.clone(),
                photo_url: self.photo_url.clone(),
                fonction: self.fonction.clone(),
                pays: self.pays.clone(),
            },
            dernier_message,
            non_lus: self.non_lus,
            iso2: self.iso2.clone(),
            en_ligne: false,
            vu_at: None,
            // FR-025 : verrouillée si l'amitié n'existe plus ou si blocage.
            // Exception marketplace : une conversation née d'un contact d'annonce
            // reste ouverte sans amitié (D2).
            verrouillee: self.bloque || (!self.amis && self.annonce_id.is_none()),
            annonce: match (self.annonce_id, &self.annonce_titre) {
                (Some(id), Some(titre)) => Some(AnnonceContexte {
                    id,
                    titre: titre.clone(),
                    slug: self.annonce_slug.clone(),
                }),
                _ => None,
            },
        }
    }
}

fn tronquer(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let tronque: String = s.chars().take(max).collect();
        format!("{tronque}…")
    }
}

// ────────────────────────────────────────────────────────────────
// DTO Response
// ────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ExtraitMessage {
    pub extrait: String,
    pub created_at: DateTime<Utc>,
    pub de_moi: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AnnonceContexte {
    pub id: Uuid,
    pub titre: String,
    pub slug: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConversationResponse {
    pub conversation_id: Uuid,
    pub ami: MembreLight,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dernier_message: Option<ExtraitMessage>,
    pub non_lus: i64,
    /// Pays de résidence de l'ami (heure locale affichée par le navigateur).
    pub iso2: Option<String>,
    /// Présence tenue par le registre SSE (fil v2, messagerie).
    pub en_ligne: bool,
    pub vu_at: Option<DateTime<Utc>>,
    pub verrouillee: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annonce: Option<AnnonceContexte>,
}

#[derive(Debug, Default, Serialize)]
pub struct MessageResponse {
    /// Le message auquel celui-ci répond (migration 94).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reponse_a: Option<CitationMessage>,
    pub id: Uuid,
    pub expediteur_id: Uuid,
    pub contenu: Option<String>,
    pub supprime: bool,
    pub created_at: DateTime<Utc>,
    pub lu_at: Option<DateTime<Utc>>,
    /// Rappel du statut d’Africanité auquel ce message répond.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub africanite: Option<RappelAfricanite>,
    /// Réactions des deux membres (migration 87) ; « J'aime pas » de l'autre jamais servi.
    pub reactions: Vec<ReactionMessage>,
    /// Photo, voix ou animal (migration 93) ; absent = texte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animal: Option<String>,
    /// Adresse signée pour CE lecteur (12 h) : le fichier n'est jamais public.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duree_s: Option<i16>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ReactionMessage {
    #[serde(skip)]
    pub message_id: Uuid,
    pub membre_id: Uuid,
    pub animal: String,
}

/// Ce que le message rappelle du statut (le statut lui-même disparaît en 24 h).
#[derive(Debug, Clone, Serialize)]
pub struct RappelAfricanite {
    pub defi: Option<String>,
}

// ────────────────────────────────────────────────────────────────
// Constructeurs d'évènements SSE (format du contrat api.md)
// ────────────────────────────────────────────────────────────────

/// `{ type: "message", conversation_id, message: {...} }`
pub fn evt_message(conversation_id: Uuid, message: &MessageResponse) -> serde_json::Value {
    serde_json::json!({
        "type": "message",
        "conversation_id": conversation_id,
        "message": message,
    })
}

/// `{ type: "reaction", conversation_id, message_id, membre_id, animal }` : `animal` nul = retirée.
pub fn evt_reaction(conversation_id: Uuid, message_id: Uuid, membre_id: Uuid, animal: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "type": "reaction",
        "conversation_id": conversation_id,
        "message_id": message_id,
        "membre_id": membre_id,
        "animal": animal,
    })
}

/// `{ type: "message_supprime", conversation_id, message_id }`
pub fn evt_message_supprime(conversation_id: Uuid, message_id: Uuid) -> serde_json::Value {
    serde_json::json!({
        "type": "message_supprime",
        "conversation_id": conversation_id,
        "message_id": message_id,
    })
}

/// `{ type: "non_lus", conversation_id, non_lus }`
pub fn evt_non_lus(conversation_id: Uuid, non_lus: i64) -> serde_json::Value {
    serde_json::json!({
        "type": "non_lus",
        "conversation_id": conversation_id,
        "non_lus": non_lus,
    })
}

/// Rappel du message cité : un extrait, jamais un fichier.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CitationMessage {
    pub id: Uuid,
    pub expediteur_id: Uuid,
    /// Extrait du texte ; vide pour une photo, une voix, un animal, ou un message supprimé.
    pub extrait: String,
    /// `texte`, `photo`, `voix`, `animal` ; `supprime` si le message a été retiré.
    pub genre: String,
}

impl CitationMessage {
    pub fn de(id: Uuid, expediteur_id: Uuid, contenu: Option<&str>, genre: Option<&str>, supprime: bool) -> Self {
        let genre = if supprime { "supprime".to_string() } else { genre.unwrap_or("texte").to_string() };
        let extrait = if genre == "texte" { tronquer(contenu.unwrap_or(""), 120) } else { String::new() };
        CitationMessage { id, expediteur_id, extrait, genre }
    }
}

/// `{ type: "messages_lus", conversation_id, lecteur_id, lu_at }` : à l'expéditeur.
pub fn evt_messages_lus(conversation_id: Uuid, lecteur_id: Uuid, lu_at: DateTime<Utc>) -> serde_json::Value {
    serde_json::json!({
        "type": "messages_lus",
        "conversation_id": conversation_id,
        "lecteur_id": lecteur_id,
        "lu_at": lu_at,
    })
}

/// `{ type: "ecrit", conversation_id, auteur_id }` : l'ami est en train d'écrire.
pub fn evt_ecrit(conversation_id: Uuid, auteur_id: Uuid) -> serde_json::Value {
    serde_json::json!({
        "type": "ecrit",
        "conversation_id": conversation_id,
        "auteur_id": auteur_id,
    })
}
