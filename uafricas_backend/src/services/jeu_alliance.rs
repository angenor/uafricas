//! Bataille des alliances (feature 017) : joutes entre peuples liés par une
//! alliance à plaisanterie. Manches à horaires dérivés de l'ouverture,
//! résolues à la lecture (research R10).

use chrono::{Duration, Utc};
use sqlx::PgPool;

use crate::models::jeu_ligue::GriotSemaine;
use crate::services::{engagement, jeu_ligue};

/// Le Griot de la semaine : parmi les répliques gagnantes des manches closes
/// la semaine PRÉCÉDENTE, celle qui a reçu le plus de voix comptées. Attribue
/// au passage (idempotent) la distinction « Griot ».
pub async fn griot_semaine(pool: &PgPool) -> Result<Option<GriotSemaine>, sqlx::Error> {
    let semaine = jeu_ligue::semaine_de(Utc::now()) - Duration::days(7);
    let ligne: Option<(uuid::Uuid, uuid::Uuid, String, String, String)> = sqlx::query_as(
        "SELECT r.id, r.auteur_id, TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')),
                r.texte, j.titre
           FROM jeu.manche_joute m
           JOIN jeu.replique r ON r.id = m.replique_gagnante_id AND r.etat = 'publiee'
           JOIN jeu.joute j ON j.id = m.joute_id AND j.deleted_at IS NULL
           JOIN iam.utilisateur u ON u.id = r.auteur_id AND u.deleted_at IS NULL
          WHERE m.close_at >= ($1::date::timestamp AT TIME ZONE 'UTC')
            AND m.close_at <  (($1::date + 7)::timestamp AT TIME ZONE 'UTC')
          ORDER BY r.voix DESC, r.created_at ASC LIMIT 1",
    )
    .bind(semaine)
    .fetch_optional(pool)
    .await?;

    let Some((replique_id, auteur_id, auteur, texte, joute)) = ligne else { return Ok(None) };
    engagement::attribuer(
        pool, auteur_id, "jeu_griot_semaine", Some("replique"), Some(replique_id),
        &format!("jeu:griot:{semaine}"),
    )
    .await;
    Ok(Some(GriotSemaine { utilisateur_id: auteur_id, auteur, replique: texte, joute }))
}
