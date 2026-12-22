//! Africanité v2 : les statuts de 24 heures (fil v2, étape 4, migration 84).
//!
//! Ce fichier porte les règles : qui voit un statut (`VISIBLE`), le défi du
//! jour, l'adresse signée des fichiers, la conversion des vidéos (30 s) et la
//! purge des fichiers échus. Les routes vivent dans `handlers/africanite.rs`.

use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::notification;
use crate::services::{publication, video};
use crate::services::videos_africalive::UNE_A_LA_FOIS;

/// Les quatre défis, dans l'ordre de leur rotation (maquette, `DEFIS`).
pub const DEFIS: [&str; 4] = ["mode", "nappy", "village", "ancetre"];
/// Ce que les amis voient d'une vidéo (décision n° 5).
pub const VIDEO_SECONDES: u32 = 30;
/// Poids d'une vidéo à l'envoi (note, partie 9).
pub const VIDEO_POIDS_MAX: u64 = 100 * 1024 * 1024;
/// La vidéo n'est lue que pour ses 30 premières secondes ; une heure borne
/// seulement ce qu'on accepte de sonder.
pub const VIDEO_DUREE_SONDEE_MS: i64 = 3_600_000;
/// Légende (note, partie 9).
pub const LEGENDE_MAX: usize = 90;
/// Statuts par membre et par jour (note, partie 17).
pub const PAR_JOUR: i64 = 10;
/// Mot d'un duel.
pub const MOT_DUEL_MAX: usize = 120;
/// Duels lancés par membre et par jour.
pub const DUELS_PAR_JOUR: i64 = 10;
/// Un duel se propose au plus 30 jours à l'avance.
pub const DUEL_JOURS_MAX: i64 = 30;
/// Un duel fixé dure 24 h : chacun poste sa photo, les amis votent.
pub const DUEL_HEURES: i64 = 24;
/// Tour de la purge des fichiers échus.
const PURGE_TOUR: Duration = Duration::from_secs(10 * 60);

pub fn defi_connu(defi: &str) -> bool {
    DEFIS.contains(&defi)
}

/// Le défi du jour : le même pour tous, il change à minuit UTC.
pub fn defi_du_jour(maintenant: DateTime<Utc>) -> &'static str {
    let jours = maintenant.timestamp().div_euclid(86_400);
    DEFIS[jours.rem_euclid(DEFIS.len() as i64) as usize]
}

/// Fin du jour UTC en cours : quand le défi change.
pub fn fin_du_jour(maintenant: DateTime<Utc>) -> DateTime<Utc> {
    let jours = maintenant.timestamp().div_euclid(86_400) + 1;
    DateTime::from_timestamp(jours * 86_400, 0).unwrap_or(maintenant)
}

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("africanite")
}

/// Condition de lecture, pour l'alias `a` de `social.africanite` et le lecteur
/// en `$1`. L'auteur voit les siens (même en conversion) ; un ami voit ceux qui
/// sont prêts et non échus, sans blocage dans un sens ou dans l'autre. L'amitié
/// est relue à chaque fois : une rupture coupe l'accès tout de suite.
pub const VISIBLE: &str = "a.deleted_at IS NULL
  AND a.expire_at > NOW()
  AND EXISTS (SELECT 1 FROM iam.utilisateur ua WHERE ua.id = a.auteur_id AND ua.deleted_at IS NULL AND ua.etat = 'actif')
  AND (
    a.auteur_id = $1::uuid
    OR (
      a.traitement = 'prete'
      AND EXISTS (SELECT 1 FROM social.amitie am
                   WHERE am.utilisateur_a_id = LEAST(a.auteur_id, $1::uuid)
                     AND am.utilisateur_b_id = GREATEST(a.auteur_id, $1::uuid))
      AND NOT EXISTS (SELECT 1 FROM social.blocage b
                       WHERE (b.bloqueur_id = a.auteur_id AND b.bloque_id = $1::uuid)
                          OR (b.bloqueur_id = $1::uuid AND b.bloque_id = a.auteur_id))
    )
  )";

/// Le lecteur peut-il voir ce statut ? Faux aussi s'il n'existe pas.
pub async fn visible(pool: &PgPool, id: Uuid, lecteur: Uuid) -> Result<bool, sqlx::Error> {
    let sql = format!("SELECT EXISTS(SELECT 1 FROM social.africanite a WHERE a.id = $2 AND {VISIBLE})");
    sqlx::query_scalar(&sql).bind(lecteur).bind(id).fetch_one(pool).await
}

/// Adresse signée d'un fichier du coffre, pour ce lecteur seulement (12 h).
pub fn adresse(id: Uuid, nom: &str, lecteur: Uuid) -> String {
    format!("/api/africanites/medias/{id}/{nom}?{}", publication::signature_pour("africanite", id, nom, lecteur))
}

pub fn signature_valide(id: Uuid, nom: &str, lecteur: Uuid, exp: i64, sig: &str) -> bool {
    publication::signature_valide("africanite", id, nom, lecteur, exp, sig)
}

/// Un nom de fichier à nous : UUID et extension connue.
pub fn nom_sur(nom: &str) -> bool {
    let Some((base, ext)) = nom.rsplit_once('.') else { return false };
    Uuid::parse_str(base).is_ok() && matches!(ext, "jpg" | "mp4")
}

fn effacer(nom: &str) {
    if nom_sur(nom) || nom.ends_with(".source") {
        let _ = std::fs::remove_file(dossier().join(nom));
    }
}

/// Efface les fichiers d'un statut, du coffre ou de l'ancienne adresse publique.
fn effacer_fichiers(upload_dir: &str, fichier: Option<&str>, vignette: Option<&str>, media_url: Option<&str>) {
    if let Some(f) = fichier {
        effacer(f);
    }
    if let Some(v) = vignette {
        effacer(v);
    }
    // Anciens statuts (migration 36) : /uploads/africanites/<uuid>.<ext>.
    if let Some(nom) = media_url.and_then(|u| u.strip_prefix("/uploads/africanites/")) {
        if !nom.contains('/') && !nom.contains("..") && !nom.is_empty() {
            let _ = std::fs::remove_file(format!("{upload_dir}/africanites/{nom}"));
        }
    }
}

/// Efface tout de suite les fichiers d'un statut retiré par son auteur.
pub async fn detruire(pool: &PgPool, upload_dir: &str, id: Uuid) -> Result<(), sqlx::Error> {
    let ligne: Option<(Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "UPDATE social.africanite SET media_detruit_at = NOW()
          WHERE id = $1 AND media_detruit_at IS NULL
          RETURNING fichier, vignette, media_url",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if let Some((f, v, m)) = ligne {
        effacer_fichiers(upload_dir, f.as_deref(), v.as_deref(), m.as_deref());
    }
    Ok(())
}

/// Une tournée de purge : les fichiers des statuts échus ou retirés sont
/// effacés du disque, et `media_detruit_at` le note. Rend le nombre purgé.
pub async fn purger(pool: &PgPool, upload_dir: &str) -> Result<usize, sqlx::Error> {
    let lignes: Vec<(Uuid, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, fichier, vignette, media_url FROM social.africanite
          WHERE media_detruit_at IS NULL
            AND (fichier IS NOT NULL OR media_url IS NOT NULL)
            AND (expire_at <= NOW() OR deleted_at IS NOT NULL)
          ORDER BY expire_at
          LIMIT 500",
    )
    .fetch_all(pool)
    .await?;
    for (id, f, v, m) in &lignes {
        effacer_fichiers(upload_dir, f.as_deref(), v.as_deref(), m.as_deref());
        sqlx::query("UPDATE social.africanite SET media_detruit_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
    }
    Ok(lignes.len())
}

/// La tournée périodique de purge, démarrée par `main.rs`.
pub fn demarrer_purge(pool: PgPool, upload_dir: String) {
    tokio::spawn(async move {
        loop {
            match purger(&pool, &upload_dir).await {
                Ok(0) => {}
                Ok(n) => log::info!("Africanité : {n} fichier(s) de statut échu effacé(s)"),
                Err(e) => log::error!("Africanité : purge interrompue : {e}"),
            }
            tokio::time::sleep(PURGE_TOUR).await;
        }
    });
}

// ── Conversion des vidéos ───────────────────────────────────────────────────

const MOTIF_ILLISIBLE: &str =
    "Votre vidéo n'a pas pu être lue : votre Africanité est retirée. Filmez en MP4 ou MOV, puis publiez-la de nouveau.";

/// `source` : nom du fichier reçu, sous le dossier d'Africanité.
pub fn lancer_conversion(pool: PgPool, id: Uuid, source: String) {
    tokio::spawn(async move {
        let Ok(_tour) = UNE_A_LA_FOIS.acquire().await else { return };
        if let Err(e) = convertir(&pool, id, &source).await {
            log::error!("Vidéo de l'Africanité {id} : {e}");
        }
    });
}

async fn convertir(pool: &PgPool, id: Uuid, source: &str) -> Result<(), sqlx::Error> {
    let voulue: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.africanite
                        WHERE id = $1 AND deleted_at IS NULL AND expire_at > NOW()
                          AND traitement = 'conversion' AND fichier = $2)",
    )
    .bind(id)
    .bind(source)
    .fetch_one(pool)
    .await?;
    if !voulue {
        effacer(source);
        return Ok(());
    }
    match video::convertir_coupe(dossier().join(source), Some(VIDEO_SECONDES)).await {
        Ok(nom) => {
            let (fichier, vignette) = (format!("{nom}.mp4"), format!("{nom}.jpg"));
            let n = sqlx::query(
                "UPDATE social.africanite SET traitement = 'prete', fichier = $3, vignette = $4
                  WHERE id = $1 AND fichier = $2 AND traitement = 'conversion' AND deleted_at IS NULL",
            )
            .bind(id)
            .bind(source)
            .bind(&fichier)
            .bind(&vignette)
            .execute(pool)
            .await?
            .rows_affected();
            if n == 0 {
                effacer(&fichier);
                effacer(&vignette);
            }
        }
        Err(e) => {
            log::warn!("Vidéo de l'Africanité {id} illisible : {e}");
            let auteur: Option<Uuid> = sqlx::query_scalar(
                "UPDATE social.africanite SET deleted_at = NOW(), media_detruit_at = NOW()
                  WHERE id = $1 AND deleted_at IS NULL RETURNING auteur_id",
            )
            .bind(id)
            .fetch_optional(pool)
            .await?;
            if let Some(auteur) = auteur {
                notification::creer_notification(pool, auteur, notification::africanite::VIDEO_ILLISIBLE, MOTIF_ILLISIBLE, Some("/"))
                    .await;
            }
        }
    }
    Ok(())
}

/// Au démarrage : relance les conversions coupées par un arrêt.
pub async fn reprendre(pool: PgPool) {
    let lignes: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, fichier FROM social.africanite
          WHERE traitement = 'conversion' AND fichier IS NOT NULL AND deleted_at IS NULL AND expire_at > NOW()
          ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_else(|e| {
        log::error!("Vidéos d'Africanité à reprendre illisibles : {e}");
        Vec::new()
    });
    for (id, source) in lignes {
        lancer_conversion(pool.clone(), id, source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn le_defi_change_a_minuit_utc_et_tourne_sur_quatre_jours() {
        let midi = Utc.with_ymd_and_hms(2026, 12, 21, 12, 0, 0).unwrap();
        let soir = Utc.with_ymd_and_hms(2026, 12, 21, 23, 59, 59).unwrap();
        let lendemain = Utc.with_ymd_and_hms(2026, 12, 22, 0, 0, 0).unwrap();
        assert_eq!(defi_du_jour(midi), defi_du_jour(soir));
        assert_ne!(defi_du_jour(soir), defi_du_jour(lendemain));
        assert_eq!(fin_du_jour(midi), lendemain);
        let mut vus: Vec<&str> = (0..4).map(|j| defi_du_jour(midi + chrono::Duration::days(j))).collect();
        vus.sort();
        vus.dedup();
        assert_eq!(vus.len(), 4);
    }

    #[test]
    fn noms_de_fichier_et_defis() {
        assert!(nom_sur(&format!("{}.jpg", Uuid::new_v4())));
        assert!(!nom_sur("../coffre.jpg"));
        assert!(!nom_sur(&format!("{}.svg", Uuid::new_v4())));
        assert!(defi_connu("nappy"));
        assert!(!defi_connu("autre"));
    }

    #[test]
    fn les_defis_suivent_la_migration_84() {
        let sql = include_str!("../../doc/bd/schemas/84_social_africanite_defis.sql");
        for d in DEFIS {
            assert!(sql.contains(&format!("'{d}'")), "défi absent du CHECK : {d}");
        }
    }

    #[test]
    fn une_signature_d_africanite_ne_vaut_pas_pour_le_fil() {
        let (id, lecteur) = (Uuid::new_v4(), Uuid::new_v4());
        let q = adresse(id, "a.jpg", lecteur);
        let exp: i64 = q.split("exp=").nth(1).unwrap().split('&').next().unwrap().parse().unwrap();
        let sig = q.split("sig=").nth(1).unwrap();
        assert!(signature_valide(id, "a.jpg", lecteur, exp, sig));
        assert!(!publication::verifier_signature(id, "a.jpg", lecteur, exp, sig));
        assert!(!signature_valide(id, "a.jpg", Uuid::new_v4(), exp, sig));
    }
}
