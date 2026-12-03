//! Voix des conteurs (feature 027, research R5).
//!
//! Un enregistrement est un MP3 court, rattaché à un fragment de narration.
//! Il est recopié par ffmpeg SANS aucune métadonnée (`-map_metadata -1`) : une
//! étiquette ID3 peut porter le nom, le lieu ou la date d'un enregistrement que
//! la source n'a pas demandé à rendre public. Copie du flux, sans réencodage.

use std::path::Path;
use std::process::Command;

use crate::errors::ApiErreur;

/// Taille maximale d'un fragment enregistré : environ 90 s à 128 kbit/s.
pub const TAILLE_MAX_FRAGMENT: usize = 1_536 * 1024;

/// Recopie `source` vers `cible` en MP3, flux audio intact, métadonnées retirées.
pub fn nettoyer_mp3(source: &Path, cible: &Path) -> Result<(), ApiErreur> {
    let taille = std::fs::metadata(source)
        .map_err(|e| ApiErreur::Upload(format!("Fichier illisible : {e}")))?
        .len() as usize;
    if taille > TAILLE_MAX_FRAGMENT {
        return Err(ApiErreur::Validation(
            "Enregistrement trop lourd : 1,5 Mo au plus par fragment (environ 90 secondes)".into(),
        ));
    }
    let sortie = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(source)
        .args(["-map", "0:a:0", "-map_metadata", "-1", "-c:a", "copy", "-f", "mp3"])
        .arg(cible)
        .output()
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("ffmpeg indisponible : {e}")))?;
    if !sortie.status.success() {
        log::warn!("ffmpeg (voix de conte) : {}", String::from_utf8_lossy(&sortie.stderr));
        let _ = std::fs::remove_file(cible);
        return Err(ApiErreur::Validation("Cet enregistrement ne se lit pas comme un MP3".into()));
    }
    Ok(())
}
