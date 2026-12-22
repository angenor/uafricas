//! Conversion des vidéos du fil (migration 83), après l'envoi.
//!
//! La publication attend, invisible des autres, que sa vidéo soit prête
//! (`traitement = 'conversion'`, voir `publication::VISIBLE`). Une conversion à
//! la fois sur tout le serveur, avec celles d'Africalive. Un arrêt ne perd
//! rien : `reprendre` relance les vidéos restées en attente.

use sqlx::PgPool;
use uuid::Uuid;

use crate::models::notification;
use crate::services::publication::dossier;
use crate::services::video;
use crate::services::videos_africalive::UNE_A_LA_FOIS;

const MOTIF_ILLISIBLE: &str =
    "Votre vidéo n'a pas pu être lue : la publication est retirée. Filmez en MP4 ou MOV, puis publiez-la de nouveau.";

/// `source` : nom du fichier reçu, sous le dossier des fichiers du fil.
pub fn lancer(pool: PgPool, publication: Uuid, source: String) {
    tokio::spawn(async move {
        let Ok(_tour) = UNE_A_LA_FOIS.acquire().await else { return };
        if let Err(e) = traiter(&pool, publication, &source).await {
            log::error!("Vidéo de la publication {publication} : {e}");
        }
    });
}

async fn traiter(pool: &PgPool, publication: Uuid, source: &str) -> Result<(), sqlx::Error> {
    let effacer = |nom: &str| {
        let _ = std::fs::remove_file(dossier().join(nom));
    };
    // Retirée par son auteur pendant l'attente : rien à convertir.
    let voulue: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.publication p JOIN social.publication_media m ON m.publication_id = p.id
                        WHERE p.id = $1 AND p.deleted_at IS NULL AND m.traitement = 'conversion' AND m.fichier = $2)",
    )
    .bind(publication)
    .bind(source)
    .fetch_one(pool)
    .await?;
    if !voulue {
        effacer(source);
        return Ok(());
    }

    match video::convertir(dossier().join(source)).await {
        Ok(nom) => {
            let (fichier, vignette) = (format!("{nom}.mp4"), format!("{nom}.jpg"));
            let n = sqlx::query(
                "UPDATE social.publication_media SET traitement = 'prete', fichier = $3, vignette = $4
                  WHERE publication_id = $1 AND fichier = $2 AND traitement = 'conversion'
                    AND EXISTS (SELECT 1 FROM social.publication WHERE id = $1 AND deleted_at IS NULL)",
            )
            .bind(publication)
            .bind(source)
            .bind(&fichier)
            .bind(&vignette)
            .execute(pool)
            .await?
            .rows_affected();
            if n == 0 {
                effacer(&fichier);
                effacer(&vignette);
            } else {
                // Les identifiés n'étaient pas prévenus tant que la vidéo n'était pas prête.
                let parue: bool = sqlx::query_scalar("SELECT etat = 'publiee' FROM social.publication WHERE id = $1")
                    .bind(publication)
                    .fetch_one(pool)
                    .await?;
                if parue {
                    crate::handlers::publications::notifier_mentions(pool, publication).await;
                }
            }
        }
        Err(e) => {
            log::warn!("Vidéo de la publication {publication} illisible : {e}");
            let auteur: Option<Uuid> = sqlx::query_scalar(
                "UPDATE social.publication SET deleted_at = NOW(), updated_at = NOW()
                  WHERE id = $1 AND deleted_at IS NULL RETURNING auteur_id",
            )
            .bind(publication)
            .fetch_optional(pool)
            .await?;
            if let Some(auteur) = auteur {
                notification::creer_notification(pool, auteur, notification::fil::VIDEO_ILLISIBLE, MOTIF_ILLISIBLE, Some("/"))
                    .await;
            }
        }
    }
    Ok(())
}

/// Au démarrage : relance les conversions interrompues par un arrêt.
pub async fn reprendre(pool: PgPool) {
    let lignes: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT m.publication_id, m.fichier FROM social.publication_media m
           JOIN social.publication p ON p.id = m.publication_id
          WHERE m.traitement = 'conversion' AND m.fichier IS NOT NULL AND p.deleted_at IS NULL
          ORDER BY p.created_at",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_else(|e| {
        log::error!("Vidéos du fil à reprendre illisibles : {e}");
        Vec::new()
    });
    for (id, source) in lignes {
        lancer(pool.clone(), id, source);
    }
}
