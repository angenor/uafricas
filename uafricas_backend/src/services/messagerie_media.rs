//! Photos et messages vocaux de la messagerie (maquette du fil v2, § 7.4 ;
//! migration 93).
//!
//! Les fichiers vivent sous `COFFRE_DIR/messagerie/`, que Nginx ne sert pas.
//! Une photo est réencodée en JPEG (aucune métadonnée, position comprise) par
//! `publication::photo_propre` ; une voix est réencodée en MP3 mono par ffmpeg,
//! sans métadonnée, coupée à deux minutes. Chaque lecture passe par une adresse
//! signée pour un membre de la conversation, revérifiée à chaque demande.

use std::path::{Path, PathBuf};
use std::process::Command;

use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::services::publication;

/// Deux minutes de voix au plus.
pub const VOIX_DUREE_MAX_S: i16 = 120;
/// Ce que pèse au plus l'enregistrement envoyé par le navigateur.
pub const VOIX_POIDS_MAX: usize = 8 * 1024 * 1024;
/// Photos et voix envoyées par membre et par 24 h.
pub const MEDIAS_PAR_JOUR: i64 = 60;

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("messagerie")
}

/// Un nom de fichier à nous : UUID et extension connue, rien d'autre.
pub fn nom_sur(nom: &str) -> bool {
    let Some((base, ext)) = nom.rsplit_once('.') else { return false };
    Uuid::parse_str(base).is_ok() && matches!(ext, "jpg" | "mp3")
}

/// Adresse du fichier d'un message pour ce lecteur (12 h).
pub fn adresse(message: Uuid, nom: &str, lecteur: Uuid) -> String {
    format!("/api/messagerie/medias/{message}/{nom}?{}", publication::signature_pour("messagerie", message, nom, lecteur))
}

pub fn signature_valide(message: Uuid, nom: &str, lecteur: Uuid, exp: i64, sig: &str) -> bool {
    publication::signature_valide("messagerie", message, nom, lecteur, exp, sig)
}

/// Efface le fichier d'un message (suppression du message).
pub fn effacer(nom: &str) {
    if nom_sur(nom) {
        let _ = std::fs::remove_file(dossier().join(nom));
    }
}

/// Range une photo propre ; rend son nom.
pub fn ranger_photo(octets: &[u8]) -> Result<String, ApiErreur> {
    let propre = publication::photo_propre(octets).map_err(ApiErreur::Validation)?;
    std::fs::create_dir_all(dossier()).map_err(|e| ApiErreur::Upload(format!("Dossier indisponible : {e}")))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    std::fs::write(dossier().join(&nom), propre.octets).map_err(|e| ApiErreur::Upload(format!("Écriture impossible : {e}")))?;
    Ok(nom)
}

/// Les enregistrements que produisent les navigateurs : WebM/Opus (Chrome,
/// Firefox), MP4/AAC (Safari), Ogg, WAV ou MP3.
fn signature_audio(o: &[u8]) -> bool {
    if o.len() < 12 {
        return false;
    }
    o.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
        || o.starts_with(b"OggS")
        || (o.starts_with(b"RIFF") && &o[8..12] == b"WAVE")
        || &o[4..8] == b"ftyp"
        || o.starts_with(b"ID3")
        || (o[0] == 0xFF && o[1] & 0xE0 == 0xE0)
}

/// Réencode la voix d'un message. Bloquant : appeler depuis `spawn_blocking`.
pub fn ranger_voix(octets: &[u8]) -> Result<(String, i16), ApiErreur> {
    if octets.len() > VOIX_POIDS_MAX {
        return Err(ApiErreur::Validation("Message vocal trop lourd".into()));
    }
    convertir_voix(octets, &dossier(), VOIX_DUREE_MAX_S)
}

/// Réencode une voix en MP3 mono, sans métadonnée, coupée à `duree_max`
/// secondes, dans ce dossier. Rend `(nom, durée en secondes)`. Bloquant.
pub fn convertir_voix(octets: &[u8], dossier: &Path, duree_max: i16) -> Result<(String, i16), ApiErreur> {
    let illisible = || ApiErreur::Validation("Ce message vocal ne se lit pas. Réessayez.".into());
    if !signature_audio(octets) {
        return Err(illisible());
    }
    std::fs::create_dir_all(dossier).map_err(|e| ApiErreur::Upload(format!("Dossier indisponible : {e}")))?;
    let base = Uuid::new_v4();
    let source = dossier.join(format!("{base}.source"));
    let nom = format!("{base}.mp3");
    let cible = dossier.join(&nom);
    std::fs::write(&source, octets).map_err(|e| ApiErreur::Upload(format!("Écriture impossible : {e}")))?;
    let sortie = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(&source)
        .args(["-vn", "-map", "0:a:0", "-map_metadata", "-1", "-t", &duree_max.to_string(), "-ac", "1", "-b:a", "64k", "-f", "mp3"])
        .arg(&cible)
        .output();
    let _ = std::fs::remove_file(&source);
    let sortie = sortie.map_err(|e| ApiErreur::BaseDeDonnees(format!("ffmpeg indisponible : {e}")))?;
    if !sortie.status.success() {
        log::warn!("ffmpeg (voix) : {}", String::from_utf8_lossy(&sortie.stderr));
        let _ = std::fs::remove_file(&cible);
        return Err(illisible());
    }
    let duree = match duree_s(&cible) {
        Some(d) if d >= 1 => d.min(duree_max),
        _ => {
            let _ = std::fs::remove_file(&cible);
            return Err(ApiErreur::Validation("Message vocal trop court".into()));
        }
    };
    Ok((nom, duree))
}

fn duree_s(fichier: &Path) -> Option<i16> {
    let sortie = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"])
        .arg(fichier)
        .output()
        .ok()?;
    let d: f64 = String::from_utf8_lossy(&sortie.stdout).trim().parse().ok()?;
    d.is_finite().then(|| d.round() as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms_surs() {
        assert!(nom_sur(&format!("{}.jpg", Uuid::new_v4())));
        assert!(nom_sur(&format!("{}.mp3", Uuid::new_v4())));
        assert!(!nom_sur("../x.jpg"));
        assert!(!nom_sur(&format!("{}.source", Uuid::new_v4())));
    }

    #[test]
    fn signatures_audio() {
        assert!(signature_audio(&[0x1A, 0x45, 0xDF, 0xA3, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(signature_audio(b"OggS\0\0\0\0\0\0\0\0"));
        assert!(signature_audio(b"\0\0\0\x18ftypM4A "));
        assert!(!signature_audio(b"<?php echo 1;?>"));
    }
}
