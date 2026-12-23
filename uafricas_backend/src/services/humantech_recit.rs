//! Récits enregistrés de Humantech (migration 96) : la voix, 2 h au plus, ou
//! une vidéo, 30 min au plus, enregistrées par le navigateur (WebM, ou MP4 sous
//! Safari) ou choisies dans un fichier de 500 Mo au plus.
//!
//! La plateforme NE CONVERTIT PAS : elle reconnaît le fichier à ses premiers
//! octets, recopie les flux tels quels dans un conteneur propre, sans AUCUNE
//! métadonnée, puis mesure la durée sur la copie. La recopie est aussi ce qui
//! donne sa durée à un WebM du navigateur : MediaRecorder l'écrit sans durée.
//!
//! Fichiers sous `COFFRE_DIR/humantech/` (que Nginx ne sert pas), nom opaque.
//! ffmpeg et ffprobe sont appelés dans `spawn_blocking`.

use std::path::{Path, PathBuf};
use std::process::Command;

use uuid::Uuid;

use crate::errors::ApiErreur;

/// 500 Mo, comme la page (`TAILLE_MAX_MO`, en millions d'octets).
pub const POIDS_MAX: u64 = 500_000_000;
/// Durées de la page (`DUREE_MAX`), plus cinq secondes de tolérance.
pub const DUREE_AUDIO_MAX_S: f64 = 2.0 * 3600.0 + 5.0;
pub const DUREE_VIDEO_MAX_S: f64 = 30.0 * 60.0 + 5.0;

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("humantech")
}

/// Un nom de fichier à nous : UUID et extension connue, rien d'autre.
pub fn nom_sur(nom: &str) -> bool {
    let Some((base, ext)) = nom.rsplit_once('.') else { return false };
    Uuid::parse_str(base).is_ok() && matches!(ext, "webm" | "mp4" | "m4a" | "ogg" | "mp3" | "wav")
}

pub struct RecitTraite {
    pub nom: String,
    pub mime: &'static str,
    pub duree_s: i32,
    pub poids_octets: i64,
}

#[derive(Clone, Copy, PartialEq)]
enum Conteneur {
    Webm,
    Mp4,
    Ogg,
    Mp3,
    Wav,
}

/// Le conteneur, reconnu à ses premiers octets. Une liste de lecture déguisée
/// ferait ouvrir à ffmpeg les fichiers qu'elle désigne : rien d'autre ne passe.
fn reconnaitre(source: &Path) -> Option<Conteneur> {
    use std::io::Read;
    let mut tete = [0u8; 12];
    std::fs::File::open(source).and_then(|mut f| f.read_exact(&mut tete)).ok()?;
    if tete.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        Some(Conteneur::Webm)
    } else if matches!(&tete[4..8], b"ftyp" | b"moov" | b"mdat" | b"wide" | b"free" | b"skip") {
        Some(Conteneur::Mp4)
    } else if tete.starts_with(b"OggS") {
        Some(Conteneur::Ogg)
    } else if tete.starts_with(b"RIFF") && &tete[8..12] == b"WAVE" {
        Some(Conteneur::Wav)
    } else if tete.starts_with(b"ID3") || (tete[0] == 0xFF && tete[1] & 0xE0 == 0xE0) {
        Some(Conteneur::Mp3)
    } else {
        None
    }
}

fn illisible() -> ApiErreur {
    ApiErreur::Validation(
        "Ce fichier ne se lit pas. Enregistrez depuis la page, ou choisissez un fichier MP3, M4A, WebM ou MP4.".into(),
    )
}

/// Durée (s) et présence d'une piste vidéo, d'une piste audio.
fn sonder(fichier: &Path) -> Result<(f64, bool, bool), ApiErreur> {
    let sortie = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration:stream=codec_type", "-of", "default=noprint_wrappers=1"])
        .arg(fichier)
        .output()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("ffprobe indisponible : {e}")))?;
    if !sortie.status.success() {
        return Err(illisible());
    }
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let mut duree = None;
    let (mut video, mut audio) = (false, false);
    for ligne in texte.lines() {
        if let Some(v) = ligne.strip_prefix("duration=") {
            duree = v.trim().parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0);
        } else if ligne.trim() == "codec_type=video" {
            video = true;
        } else if ligne.trim() == "codec_type=audio" {
            audio = true;
        }
    }
    Ok((duree.ok_or_else(illisible)?, video, audio))
}

fn traiter_bloquant(source: &Path, video: bool) -> Result<RecitTraite, ApiErreur> {
    let conteneur = reconnaitre(source).ok_or_else(illisible)?;
    let (ext, mime) = match (conteneur, video) {
        (Conteneur::Webm, true) => ("webm", "video/webm"),
        (Conteneur::Mp4, true) => ("mp4", "video/mp4"),
        (_, true) => return Err(ApiErreur::Validation("Pour une vidéo, choisissez un fichier MP4, MOV ou WebM.".into())),
        (Conteneur::Webm, false) => ("webm", "audio/webm"),
        (Conteneur::Mp4, false) => ("m4a", "audio/mp4"),
        (Conteneur::Ogg, false) => ("ogg", "audio/ogg"),
        (Conteneur::Mp3, false) => ("mp3", "audio/mpeg"),
        (Conteneur::Wav, false) => ("wav", "audio/wav"),
    };
    let nom = format!("{}.{ext}", Uuid::new_v4());
    let cible = dossier().join(&nom);

    // Recopie des flux sans conversion, sans aucune métadonnée. Pour la voix,
    // l'audio seul : une pochette ou une image intégrée ne suit pas.
    let mut args: Vec<&std::ffi::OsStr> = vec!["-i".as_ref(), source.as_os_str()];
    if video {
        args.extend(["-map", "0:v:0", "-map", "0:a:0?"].map(std::ffi::OsStr::new));
    } else {
        args.extend(["-map", "0:a:0", "-vn"].map(std::ffi::OsStr::new));
    }
    args.extend(
        ["-c", "copy", "-map_metadata", "-1", "-map_metadata:s:v", "-1", "-map_metadata:s:a", "-1", "-map_chapters", "-1"]
            .map(std::ffi::OsStr::new),
    );
    if matches!(ext, "mp4" | "m4a") {
        args.extend(["-movflags", "+faststart"].map(std::ffi::OsStr::new));
    }
    args.push(cible.as_os_str());
    let sortie = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(&args)
        .output()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("ffmpeg indisponible : {e}")))?;
    if !sortie.status.success() {
        let _ = std::fs::remove_file(&cible);
        log::warn!("humantech : recopie refusée par ffmpeg : {}", String::from_utf8_lossy(&sortie.stderr));
        return Err(illisible());
    }

    let controle = (|| {
        let (duree, a_video, a_audio) = sonder(&cible)?;
        if video && !a_video || !video && !a_audio {
            return Err(illisible());
        }
        let max = if video { DUREE_VIDEO_MAX_S } else { DUREE_AUDIO_MAX_S };
        if duree > max {
            return Err(ApiErreur::Validation(if video {
                "Vidéo trop longue : 30 minutes au plus.".into()
            } else {
                "Enregistrement trop long : 2 heures au plus.".into()
            }));
        }
        Ok(duree)
    })();
    match controle {
        Ok(duree) => Ok(RecitTraite {
            nom,
            mime,
            duree_s: duree.round().max(1.0) as i32,
            poids_octets: std::fs::metadata(&cible).map(|m| m.len() as i64).unwrap_or(0),
        }),
        Err(e) => {
            let _ = std::fs::remove_file(&cible);
            Err(e)
        }
    }
}

/// Contrôle et nettoie un récit déposé. La source est supprimée en cas de
/// succès comme d'échec : un dépôt refusé ne laisse rien sur le disque.
pub async fn traiter(source: PathBuf, video: bool) -> Result<RecitTraite, ApiErreur> {
    tokio::task::spawn_blocking(move || {
        let res = traiter_bloquant(&source, video);
        let _ = std::fs::remove_file(&source);
        res
    })
    .await
    .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement du récit interrompu : {e}")))?
}

/// Efface un fichier de récit (refus, retrait). Sans effet sur un nom étranger.
pub fn effacer(nom: &str) {
    if nom_sur(nom) {
        let _ = std::fs::remove_file(dossier().join(nom));
    }
}
