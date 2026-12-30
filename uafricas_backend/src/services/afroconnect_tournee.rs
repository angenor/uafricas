//! La tournée d'Afroconnect, toutes les heures : flouter les photos déposées
//! avant la migration 121, relancer un auteur avant la pause de six mois,
//! envoyer les signaux de la semaine. Chaque ligne est marquée AVANT l'envoi.

use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::notification;
use crate::services::afroconnect::nom_public;
use crate::services::image_validation::photo_floutee;

pub fn demarrer(pool: PgPool, upload_dir: String) {
    tokio::spawn(async move {
        let mut tic = tokio::time::interval(Duration::from_secs(3600));
        tic.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tic.tick().await;
            if let Err(e) = tournee(&pool, &upload_dir).await {
                log::warn!("Tournée d'Afroconnect : {e:?}");
            }
        }
    });
}

async fn tournee(pool: &PgPool, upload_dir: &str) -> Result<(), ApiErreur> {
    flouter(pool, upload_dir).await?;
    relancer(pool).await?;
    semaine(pool).await
}

/// `/uploads/…` vers le fichier, sans jamais sortir du dossier des dépôts.
fn fichier(upload_dir: &str, url: &str) -> Option<PathBuf> {
    let reste = url.split_once("/uploads/")?.1;
    (!reste.split('/').any(|p| p.is_empty() || p == "..")).then(|| Path::new(upload_dir).join(reste))
}

/// L'original reste où il est, mais plus aucune route ne donne son adresse.
async fn flouter(pool: &PgPool, upload_dir: &str) -> Result<(), ApiErreur> {
    let a_faire: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, photo_url FROM retrouve_amis.avis_recherche
          WHERE photo_url IS NOT NULL AND photo_floue_url IS NULL AND nature <> 'rencontre' AND deleted_at IS NULL LIMIT 50",
    )
    .fetch_all(pool)
    .await?;
    for (id, url) in a_faire {
        let Some(source) = fichier(upload_dir, &url) else { continue };
        let Ok(octets) = tokio::fs::read(&source).await else { continue };
        let Ok(Ok(jpeg)) = tokio::task::spawn_blocking(move || photo_floutee(&octets)).await else { continue };
        let nom = format!("{}.jpg", Uuid::new_v4());
        let dossier = Path::new(upload_dir).join("retrouve-amis");
        if tokio::fs::create_dir_all(&dossier).await.is_err() || tokio::fs::write(dossier.join(&nom), jpeg).await.is_err() {
            continue;
        }
        sqlx::query("UPDATE retrouve_amis.avis_recherche SET photo_floue_url = $2 WHERE id = $1").bind(id).bind(format!("/uploads/retrouve-amis/{nom}")).execute(pool).await?;
    }
    Ok(())
}

/// Quinze jours avant la pause, une seule fois.
async fn relancer(pool: &PgPool) -> Result<(), ApiErreur> {
    let l: Vec<(Uuid, Uuid, Option<String>, Option<String>, Option<String>, String)> = sqlx::query_as(
        "UPDATE retrouve_amis.avis_recherche SET relance_at = NOW()
          WHERE etat = 'actif' AND est_public AND deleted_at IS NULL AND pause_at IS NULL AND relance_at IS NULL
            AND nouvelles_at < NOW() - INTERVAL '6 months' + INTERVAL '15 days'
          RETURNING id, auteur_id, titre, prenom_recherche, surnom, nom_recherche",
    )
    .fetch_all(pool)
    .await?;
    for (id, auteur, titre, prenom, surnom, nom) in l {
        let nom = nom_public(titre.as_deref(), prenom.as_deref(), surnom.as_deref(), &nom);
        notification::creer_notification(
            pool, auteur, "afroconnect.relance",
            &format!("« {nom} » : votre avis passera bientôt en pause. Dites-nous s’il tient toujours."),
            Some(&format!("/retrouve-amis/mes-recherches?avis={id}")),
        )
        .await;
    }
    Ok(())
}

/// Les signaux non annoncés, en un seul message par membre et par semaine.
async fn semaine(pool: &PgPool) -> Result<(), ApiErreur> {
    let membres: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT s.membre_id FROM retrouve_amis.signal s LEFT JOIN retrouve_amis.reglage r ON r.membre_id = s.membre_id
          WHERE s.notifie_at IS NULL AND s.lu_at IS NULL AND retrouve_amis.accord_donne(s.membre_id, 'messages')
            AND (r.envoye_at IS NULL OR r.envoye_at < NOW() - INTERVAL '7 days') LIMIT 500",
    )
    .fetch_all(pool)
    .await?;
    for m in membres {
        sqlx::query("INSERT INTO retrouve_amis.reglage (membre_id, envoye_at) VALUES ($1, NOW()) ON CONFLICT (membre_id) DO UPDATE SET envoye_at = NOW()").bind(m).execute(pool).await?;
        let n = sqlx::query("UPDATE retrouve_amis.signal SET notifie_at = NOW() WHERE membre_id = $1 AND notifie_at IS NULL").bind(m).execute(pool).await?.rows_affected();
        let texte = if n > 1 { format!("{n} nouveautés autour de vos lieux et de vos recherches") } else { "Une nouveauté autour de vos lieux ou de vos recherches".to_string() };
        notification::creer_notification(pool, m, "afroconnect.signal", &texte, Some("/retrouve-amis/liens?onglet=signaux")).await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_chemin_ne_sort_pas_du_dossier() {
        assert!(fichier("/d", "/uploads/retrouve-amis/a.jpg").is_some());
        assert!(fichier("/d", "/uploads/../secret").is_none());
        assert!(fichier("/d", "https://ailleurs/x.jpg").is_none());
    }
}
