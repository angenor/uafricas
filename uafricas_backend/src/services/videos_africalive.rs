//! Conversion des vidéos d'Africalive (migration 76), après l'envoi.
//!
//! Le membre n'attend pas : sa vidéo est `en_cours`, puis `pret`, et n'entre dans
//! la file de l'équipe qu'à ce moment. Une conversion à la fois, pour laisser le
//! processeur au reste du site. Un arrêt du serveur ne perd rien : `reprendre`
//! relance les fichiers restés en attente.

use std::path::PathBuf;
use std::sync::LazyLock;

use sqlx::PgPool;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::models::notification;
use crate::services::video;

pub const DOSSIER: &str = "africalive";
pub const LIEN_MES_VIDEOS: &str = "/evenements/videos?onglet=moi";
const MOTIF_ILLISIBLE: &str =
    "La vidéo n'a pas pu être lue. Filmez en MP4 ou MOV, puis envoyez-la de nouveau.";

/// Partagé avec les vidéos du fil : une conversion à la fois sur tout le serveur.
pub static UNE_A_LA_FOIS: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(1));

/// Efface un fichier de la vidéothèque à partir de son URL ou de son nom.
pub fn effacer(upload_dir: &str, url: Option<&str>) {
    let Some(nom) = url.and_then(|u| u.rsplit('/').next()).filter(|n| !n.is_empty()) else { return };
    let _ = std::fs::remove_file(format!("{upload_dir}/{DOSSIER}/{nom}"));
}

pub fn lancer(pool: PgPool, upload_dir: String, id: Uuid, source: String) {
    tokio::spawn(async move {
        let Ok(_tour) = UNE_A_LA_FOIS.acquire().await else { return };
        if let Err(e) = traiter(&pool, &upload_dir, id, &source).await {
            log::error!("Vidéo Africalive {id} : {e}");
        }
    });
}

async fn traiter(pool: &PgPool, upload_dir: &str, id: Uuid, source: &str) -> Result<(), sqlx::Error> {
    // Retirée par son auteur pendant l'attente : rien à convertir.
    let voulue: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM media_content.video_africalive
                        WHERE id = $1 AND traitement = 'en_cours' AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if !voulue {
        effacer(upload_dir, Some(source));
        return Ok(());
    }

    let chemin = PathBuf::from(format!("{upload_dir}/{DOSSIER}/{source}"));
    match video::convertir(chemin).await {
        Ok(nom) => {
            let fichier = format!("/uploads/{DOSSIER}/{nom}.mp4");
            let vignette = format!("/uploads/{DOSSIER}/{nom}.jpg");
            let lignes = sqlx::query(
                "UPDATE media_content.video_africalive
                    SET traitement = 'pret', source = NULL, fichier_url = $2, vignette_url = $3
                  WHERE id = $1 AND deleted_at IS NULL",
            )
            .bind(id)
            .bind(&fichier)
            .bind(&vignette)
            .execute(pool)
            .await?
            .rows_affected();
            if lignes == 0 {
                effacer(upload_dir, Some(&fichier));
                effacer(upload_dir, Some(&vignette));
            }
        }
        Err(e) => {
            log::warn!("Vidéo Africalive {id} illisible : {e}");
            let auteur: Option<(Option<Uuid>, String)> = sqlx::query_as(
                "UPDATE media_content.video_africalive
                    SET etat = 'refuse', motif_refus = $2, source = NULL, decide_at = NOW()
                  WHERE id = $1 AND deleted_at IS NULL
                  RETURNING auteur_id, titre",
            )
            .bind(id)
            .bind(MOTIF_ILLISIBLE)
            .fetch_optional(pool)
            .await?;
            if let Some((Some(auteur_id), titre)) = auteur {
                notification::creer_notification(
                    pool,
                    auteur_id,
                    notification::africalive::VIDEO_REFUSEE,
                    &format!("Votre vidéo « {titre} » : {MOTIF_ILLISIBLE}"),
                    Some(LIEN_MES_VIDEOS),
                )
                .await;
            }
        }
    }
    Ok(())
}

/// Au démarrage : relance les conversions interrompues par un arrêt.
pub async fn reprendre(pool: PgPool, upload_dir: String) {
    let lignes: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, source FROM media_content.video_africalive
          WHERE traitement = 'en_cours' AND source IS NOT NULL
            AND etat = 'en_attente' AND deleted_at IS NULL
          ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_else(|e| {
        log::error!("Vidéos Africalive à reprendre illisibles : {e}");
        Vec::new()
    });
    for (id, source) in lignes {
        lancer(pool.clone(), upload_dir.clone(), id, source);
    }
}
