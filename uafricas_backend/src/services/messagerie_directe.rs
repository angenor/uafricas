//! Écrire à un membre dans la messagerie depuis une application (Afrodiapertise,
//! Humantech) : la conversation est créée au besoin, le message part par le
//! flux SSE aux deux membres. On peut ensuite se répondre dans la messagerie.
//! Le blocage se vérifie AVANT, chez l'appelant.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::amitie::paire_canonique;
use crate::models::messagerie::{evt_message, MessageResponse};
use crate::services::messagerie_sse::RegistreSse;

/// Rend l'identifiant de la conversation.
pub async fn ecrire(pool: &PgPool, sse: &RegistreSse, moi: Uuid, destinataire: Uuid, texte: &str) -> Result<Uuid, ApiErreur> {
    let (a, b) = paire_canonique(moi, destinataire);
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO social.conversation (utilisateur_a_id, utilisateur_b_id) VALUES ($1, $2)
         ON CONFLICT (utilisateur_a_id, utilisateur_b_id) DO UPDATE SET dernier_message_at = NOW()
         RETURNING id",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await?;
    let (message_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO social.message (conversation_id, expediteur_id, contenu) VALUES ($1, $2, $3) RETURNING id, created_at",
    )
    .bind(conversation)
    .bind(moi)
    .bind(texte)
    .fetch_one(pool)
    .await?;
    sqlx::query("UPDATE social.conversation SET dernier_message_at = NOW() WHERE id = $1")
        .bind(conversation)
        .execute(pool)
        .await?;
    let message = MessageResponse {
        id: message_id,
        expediteur_id: moi,
        contenu: Some(texte.to_string()),
        created_at,
        ..Default::default()
    };
    let evt = evt_message(conversation, &message);
    sse.publier(destinataire, &evt);
    sse.publier(moi, &evt);
    Ok(conversation)
}

/// Un blocage dans un sens ou dans l'autre.
pub async fn bloques(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.blocage
          WHERE (bloqueur_id = $1 AND bloque_id = $2) OR (bloqueur_id = $2 AND bloque_id = $1))",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await?)
}
