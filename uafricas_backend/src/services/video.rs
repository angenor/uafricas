//! Vidéos déposées par les membres (feature 019, défis vidéo ; spec 015).
//!
//! La plateforme NE CONVERTIT PAS : elle mesure la durée, recopie les flux tels
//! quels dans un conteneur propre, sans AUCUNE métadonnée (la position où la
//! vidéo a été filmée en fait partie : `location`,
//! `com.apple.quicktime.location.ISO6709`), et tire une image d'aperçu.
//!
//! ffprobe et ffmpeg sont des programmes externes (image Docker du backend) :
//! ils sont appelés dans `spawn_blocking`, jamais sur un fil d'actix.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::errors::ApiErreur;

/// 60 secondes, plus une seconde de tolérance (« 1:00 » affiché par le téléphone).
pub const DUREE_MAX_MS: i64 = 61_000;
pub const POIDS_MAX: u64 = 100 * 1024 * 1024;

pub struct VideoTraitee {
    /// Chemin du fichier propre, à côté de la source.
    pub fichier: PathBuf,
    pub vignette: PathBuf,
    pub duree_ms: i32,
    pub poids_octets: i64,
}

fn illisible() -> ApiErreur {
    ApiErreur::Validation(
        "Vidéo illisible : sa durée n'a pas pu être établie. Filmez en MP4 ou MOV, ou essayez un autre format.".into(),
    )
}

/// Durée (ms), conteneur (`format_name`) et présence d'une piste vidéo.
fn sonder(source: &Path) -> Result<(i64, String), ApiErreur> {
    let sortie = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration,format_name:stream=codec_type",
               "-of", "default=noprint_wrappers=1"])
        .arg(source)
        .output()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("ffprobe indisponible : {e}")))?;
    if !sortie.status.success() {
        return Err(illisible());
    }
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let mut duree = None;
    let mut format = String::new();
    let mut video = false;
    for ligne in texte.lines() {
        if let Some(v) = ligne.strip_prefix("duration=") {
            duree = v.trim().parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0);
        } else if let Some(v) = ligne.strip_prefix("format_name=") {
            format = v.trim().to_string();
        } else if ligne.trim() == "codec_type=video" {
            video = true;
        }
    }
    let duree = duree.ok_or_else(illisible)?;
    if !video {
        return Err(illisible());
    }
    Ok(((duree * 1000.0).round() as i64, format))
}

fn lancer(args: &[&std::ffi::OsStr]) -> Result<(), ApiErreur> {
    let sortie = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .output()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("ffmpeg indisponible : {e}")))?;
    if sortie.status.success() {
        Ok(())
    } else {
        log::warn!("ffmpeg : {}", String::from_utf8_lossy(&sortie.stderr));
        Err(ApiErreur::Validation("Cette vidéo n'a pas pu être traitée : essayez un autre format (MP4 ou MOV).".into()))
    }
}

fn traiter_bloquant(source: PathBuf, apercu_s: f64) -> Result<VideoTraitee, ApiErreur> {
    let poids = std::fs::metadata(&source).map(|m| m.len()).unwrap_or(0);
    if poids > POIDS_MAX {
        return Err(ApiErreur::Validation(format!(
            "Vidéo trop lourde : {} Mo pour {} Mo au plus. Filmez en 1080p plutôt qu'en 4K.",
            poids / (1024 * 1024),
            POIDS_MAX / (1024 * 1024)
        )));
    }
    let (duree_ms, format) = sonder(&source)?;
    if duree_ms > DUREE_MAX_MS {
        return Err(ApiErreur::Validation(format!(
            "Vidéo trop longue : {} s pour 60 s au plus. Raccourcissez-la avant de la déposer.",
            (duree_ms + 500) / 1000
        )));
    }

    // La source s'appelle `<uuid>.source` : le fichier propre et la vignette
    // prennent le même nom, avec leur extension.
    let webm = format.contains("webm");
    let base = source.with_extension("");
    let fichier = base.with_extension(if webm { "webm" } else { "mp4" });
    let vignette = base.with_extension("jpg");

    // Recopie des flux sans conversion, sans aucune métadonnée globale ni de flux.
    let mut args: Vec<&std::ffi::OsStr> = vec!["-i".as_ref(), source.as_os_str(),
        "-map".as_ref(), "0:v:0".as_ref(), "-map".as_ref(), "0:a:0?".as_ref(),
        "-c".as_ref(), "copy".as_ref(),
        "-map_metadata".as_ref(), "-1".as_ref(),
        "-map_metadata:s:v".as_ref(), "-1".as_ref(), "-map_metadata:s:a".as_ref(), "-1".as_ref(),
        "-map_chapters".as_ref(), "-1".as_ref()];
    if !webm {
        args.push(std::ffi::OsStr::new("-movflags"));
        args.push(std::ffi::OsStr::new("+faststart"));
    }
    args.push(fichier.as_os_str());
    lancer(&args)?;

    // L'image d'aperçu, prise au moment choisi (bornée à la durée).
    let t = apercu_s.clamp(0.0, ((duree_ms - 100).max(0) as f64) / 1000.0);
    let t = format!("{t:.2}");
    lancer(&["-ss".as_ref(), t.as_ref(), "-i".as_ref(), fichier.as_os_str(),
             "-frames:v".as_ref(), "1".as_ref(), "-vf".as_ref(), "scale='min(480,iw)':-2".as_ref(),
             "-q:v".as_ref(), "4".as_ref(), vignette.as_os_str()])?;

    let _ = std::fs::remove_file(&source);
    let poids_octets = std::fs::metadata(&fichier).map(|m| m.len() as i64).unwrap_or(poids as i64);
    Ok(VideoTraitee { fichier, vignette, duree_ms: duree_ms as i32, poids_octets })
}

/// Contrôle et nettoie une vidéo déposée. La source est supprimée en cas de
/// succès comme d'échec : un dépôt refusé ne laisse rien sur le disque.
pub async fn traiter(source: PathBuf, apercu_s: f64) -> Result<VideoTraitee, ApiErreur> {
    let copie = source.clone();
    let res = tokio::task::spawn_blocking(move || traiter_bloquant(source, apercu_s))
        .await
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement vidéo interrompu : {e}")))?;
    if res.is_err() {
        let _ = std::fs::remove_file(&copie);
    }
    res
}

// ─── Vidéos d'Africalive : jusqu'à cinq minutes, converties ─────────────────

/// Cinq minutes, plus une seconde de tolérance.
pub const DUREE_LONGUE_MAX_MS: i64 = 301_000;
pub const POIDS_LONGUE_MAX: u64 = 300 * 1024 * 1024;

/// MP4, MOV, 3GP ou WebM, reconnu à ses premiers octets. Une liste de lecture
/// déguisée en vidéo ferait ouvrir à ffmpeg les fichiers qu'elle désigne.
fn signature_connue(source: &Path) -> bool {
    use std::io::Read;
    let mut tete = [0u8; 12];
    if std::fs::File::open(source).and_then(|mut f| f.read_exact(&mut tete)).is_err() {
        return false;
    }
    tete.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
        || matches!(&tete[4..8], b"ftyp" | b"moov" | b"mdat" | b"wide" | b"free" | b"skip")
}

/// Contrôle une vidéo à l'arrivée, sans la convertir. Rend sa durée (ms).
pub async fn controler_longue(source: PathBuf) -> Result<i32, ApiErreur> {
    controler_duree(source, DUREE_LONGUE_MAX_MS).await
}

/// Comme `controler_longue`, pour une durée maximale choisie (avec la seconde
/// de tolérance comprise) : 3 minutes pour une publication du fil.
pub async fn controler_duree(source: PathBuf, max_ms: i64) -> Result<i32, ApiErreur> {
    tokio::task::spawn_blocking(move || {
        if !signature_connue(&source) {
            return Err(illisible());
        }
        let (duree_ms, _) = sonder(&source)?;
        if duree_ms > max_ms {
            return Err(ApiErreur::Validation(format!(
                "Vidéo trop longue : {} min {:02} s pour {} minutes au plus. Raccourcissez-la avant de l'envoyer.",
                duree_ms / 60_000,
                duree_ms % 60_000 / 1000,
                max_ms / 60_000
            )));
        }
        Ok(duree_ms as i32)
    })
    .await
    .map_err(|e| ApiErreur::BaseDeDonnees(format!("Contrôle vidéo interrompu : {e}")))?
}

/// Convertit en MP4 H.264 720p, sans métadonnée, et tire une image d'aperçu.
/// Les iPhone filment en HEVC, que tous les téléphones ne lisent pas, et cinq
/// minutes en 1080p pèsent trop pour une connexion mobile. Rend le nom commun
/// du `.mp4` et du `.jpg`, posés à côté de la source, effacée dans tous les cas.
pub async fn convertir(source: PathBuf) -> Result<String, ApiErreur> {
    convertir_coupe(source, None).await
}

/// Comme `convertir`, en ne gardant que les `max_s` premières secondes
/// (statuts d'Africanité : 30 s, décision n° 5).
pub async fn convertir_coupe(source: PathBuf, max_s: Option<u32>) -> Result<String, ApiErreur> {
    tokio::task::spawn_blocking(move || {
        let coupe = max_s.map(|s| s.to_string());
        let nom = uuid::Uuid::new_v4().to_string();
        let fichier = source.with_file_name(format!("{nom}.mp4"));
        let vignette = source.with_file_name(format!("{nom}.jpg"));
        // La coupe se pose AVANT l'entrée : ffmpeg ne lit pas au-delà.
        let mut tete: Vec<&std::ffi::OsStr> = Vec::new();
        if let Some(c) = coupe.as_deref() {
            tete.push("-t".as_ref());
            tete.push(c.as_ref());
        }
        tete.push("-i".as_ref());
        tete.push(source.as_os_str());
        let res = lancer(&[tete.as_slice(), &[
            "-map".as_ref(), "0:v:0".as_ref(), "-map".as_ref(), "0:a:0?".as_ref(),
            "-vf".as_ref(),
            "scale='if(gte(iw,ih),trunc(min(1280,iw)/2)*2,-2)':'if(gte(iw,ih),-2,trunc(min(1280,ih)/2)*2)',format=yuv420p".as_ref(),
            "-fpsmax".as_ref(), "30".as_ref(),
            "-c:v".as_ref(), "libx264".as_ref(), "-preset".as_ref(), "veryfast".as_ref(),
            "-crf".as_ref(), "26".as_ref(), "-threads".as_ref(), "2".as_ref(),
            "-c:a".as_ref(), "aac".as_ref(), "-b:a".as_ref(), "96k".as_ref(), "-ac".as_ref(), "2".as_ref(),
            "-map_metadata".as_ref(), "-1".as_ref(), "-map_chapters".as_ref(), "-1".as_ref(),
            "-movflags".as_ref(), "+faststart".as_ref(), fichier.as_os_str()]].concat())
            .and_then(|_| {
                // L'image à une seconde ; la première si la vidéo est plus courte.
                let apercu = |t: &str| lancer(&["-ss".as_ref(), t.as_ref(), "-i".as_ref(), fichier.as_os_str(),
                    "-frames:v".as_ref(), "1".as_ref(), "-vf".as_ref(), "scale='min(720,iw)':-2".as_ref(),
                    "-q:v".as_ref(), "4".as_ref(), vignette.as_os_str()]);
                apercu("1")?;
                if !vignette.exists() { apercu("0")?; }
                Ok(())
            });
        let _ = std::fs::remove_file(&source);
        if res.is_err() {
            let _ = std::fs::remove_file(&fichier);
            let _ = std::fs::remove_file(&vignette);
        }
        res.map(|_| nom)
    })
    .await
    .map_err(|e| ApiErreur::BaseDeDonnees(format!("Conversion vidéo interrompue : {e}")))?
}
