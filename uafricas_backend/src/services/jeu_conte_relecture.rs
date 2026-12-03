//! Relecture culturelle des contes (feature 027, research R8).
//!
//! Une approbation porte sur un TEXTE : elle mémorise l'empreinte calculée par
//! `jeu.empreinte_conte`. Un conte n'est servi que si la dernière approbation
//! porte toujours l'empreinte courante (`jeu.conte_servable`). Une écriture
//! qui oublierait de renvoyer le conte en relecture ne peut donc jamais
//! publier un texte non relu.
//!
//! Ce fichier ne porte pour l'instant que les lectures dont le parcours membre
//! a besoin ; les transitions (soumettre, approuver, renvoyer, publier,
//! retirer) arrivent avec le back-office (US3).

use sqlx::PgConnection;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_conte::{ConteRow, RelecturePublique, CONTE_COLONNES};

/// `true` en local seulement : un auteur peut alors relire ses propres contes.
pub fn auto_relecture_permise() -> bool {
    std::env::var("CONTE_AUTO_RELECTURE").map(|v| v == "true").unwrap_or(false)
}

pub async fn conte_servable(conn: &mut PgConnection, conte_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT jeu.conte_servable($1)").bind(conte_id).fetch_one(conn).await
}

/// Le conte, s'il est servable ; 404 sinon (un conte en relecture ou retiré
/// n'existe pas pour un membre).
pub async fn exiger_servable(conn: &mut PgConnection, conte_id: Uuid) -> Result<ConteRow, ApiErreur> {
    sqlx::query_as::<_, ConteRow>(&format!(
        "SELECT {CONTE_COLONNES} FROM jeu.conte c WHERE c.id = $1 AND jeu.conte_servable(c.id)"
    ))
    .bind(conte_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))
}

/// La dernière approbation du conte : relecteur, qualité, date.
pub async fn derniere_approbation(
    conn: &mut PgConnection,
    conte_id: Uuid,
) -> Result<Option<RelecturePublique>, sqlx::Error> {
    let ligne: Option<(String, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT relecteur_nom, qualite, created_at FROM jeu.relecture_conte
          WHERE conte_id = $1 AND decision = 'approuve'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(conte_id)
    .fetch_optional(conn)
    .await?;
    Ok(ligne.map(|(relecteur, qualite, date)| RelecturePublique { relecteur, qualite, date }))
}
