//! Coffre-fort familial (migration 59) : chiffrement des documents.
//!
//! Chiffrement « en enveloppe » : chaque document a sa propre clé AES-256-GCM,
//! tirée au hasard ; cette clé est elle-même chiffrée par la clé du serveur
//! (`COFFRE_CLE`, 32 octets en base64, jamais en base) et rangée dans
//! `coffre.document.cle_chiffree`. L'identifiant du document est la donnée
//! associée des deux chiffrements : un fichier recopié sous un autre document
//! ne se déchiffre pas.
//!
//! Les fichiers vivent sous `COFFRE_DIR` (défaut `./coffre`), HORS de
//! `uploads/` que Nginx sert à tous. Sans `COFFRE_CLE`, le coffre est fermé.

use std::path::PathBuf;
use std::sync::OnceLock;

use base64::Engine;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::errors::ApiErreur;

/// 25 Mo par fichier.
pub const TAILLE_MAX_FICHIER: usize = 25 * 1024 * 1024;
/// 500 Mo par coffre.
pub const QUOTA_COFFRE: i64 = 500 * 1024 * 1024;

struct ConfigCoffre {
    cle: LessSafeKey,
    dossier: PathBuf,
}

static CONFIG: OnceLock<Option<ConfigCoffre>> = OnceLock::new();

fn config() -> Result<&'static ConfigCoffre, ApiErreur> {
    CONFIG
        .get_or_init(|| {
            let brute = std::env::var("COFFRE_CLE").ok()?;
            let octets = match base64::engine::general_purpose::STANDARD.decode(brute.trim()) {
                Ok(o) if o.len() == 32 => o,
                _ => {
                    log::error!("COFFRE_CLE doit être 32 octets encodés en base64 : coffre fermé");
                    return None;
                }
            };
            let cle = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &octets).ok()?);
            let dossier = PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into()));
            Some(ConfigCoffre { cle, dossier })
        })
        .as_ref()
        .ok_or_else(|| ApiErreur::Validation("Le coffre-fort n'est pas activé sur ce serveur.".into()))
}

/// Le coffre est-il utilisable (clé présente et valide) ?
pub fn actif() -> bool {
    config().is_ok()
}

fn interne(msg: &str) -> ApiErreur {
    ApiErreur::Upload(msg.to_string())
}

/// `nonce ‖ texte chiffré ‖ étiquette`.
fn sceller(cle: &LessSafeKey, associee: &[u8], clair: &[u8]) -> Result<Vec<u8>, ApiErreur> {
    let mut nonce = [0u8; NONCE_LEN];
    SystemRandom::new().fill(&mut nonce).map_err(|_| interne("Aléa indisponible."))?;
    let mut tampon = clair.to_vec();
    cle.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(associee), &mut tampon)
        .map_err(|_| interne("Chiffrement impossible."))?;
    let mut sortie = nonce.to_vec();
    sortie.extend_from_slice(&tampon);
    Ok(sortie)
}

fn ouvrir(cle: &LessSafeKey, associee: &[u8], scelle: &[u8]) -> Result<Vec<u8>, ApiErreur> {
    if scelle.len() < NONCE_LEN {
        return Err(interne("Document illisible."));
    }
    let (nonce, reste) = scelle.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| interne("Document illisible."))?;
    let mut tampon = reste.to_vec();
    let clair_len = cle
        .open_in_place(nonce, Aad::from(associee), &mut tampon)
        .map_err(|_| interne("Document illisible ou altéré."))?
        .len();
    tampon.truncate(clair_len);
    Ok(tampon)
}

fn chemin(coffre_id: Uuid, document_id: Uuid) -> Result<PathBuf, ApiErreur> {
    Ok(config()?.dossier.join(coffre_id.to_string()).join(document_id.to_string()))
}

/// Empreinte SHA-256 du fichier en clair (hexadécimal).
pub fn empreinte(clair: &[u8]) -> String {
    Sha256::digest(clair).iter().map(|b| format!("{b:02x}")).collect()
}

/// Chiffre et écrit le document ; renvoie sa clé chiffrée, à ranger en base.
pub fn deposer(coffre_id: Uuid, document_id: Uuid, clair: &[u8]) -> Result<Vec<u8>, ApiErreur> {
    let conf = config()?;
    let mut cle_doc = [0u8; 32];
    SystemRandom::new().fill(&mut cle_doc).map_err(|_| interne("Aléa indisponible."))?;
    let cle = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &cle_doc).map_err(|_| interne("Clé invalide."))?);
    let associee = document_id.as_bytes();
    let contenu = sceller(&cle, associee, clair)?;
    let cle_chiffree = sceller(&conf.cle, associee, &cle_doc)?;

    let cible = chemin(coffre_id, document_id)?;
    let dossier = cible.parent().ok_or_else(|| interne("Chemin invalide."))?;
    std::fs::create_dir_all(dossier).map_err(|e| interne(&format!("Création du dossier : {e}")))?;
    // Écriture puis renommage : jamais de fichier à moitié écrit sous le bon nom.
    let provisoire = cible.with_extension("partiel");
    std::fs::write(&provisoire, &contenu).map_err(|e| interne(&format!("Écriture : {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&provisoire, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&provisoire, &cible).map_err(|e| interne(&format!("Écriture : {e}")))?;
    Ok(cle_chiffree)
}

/// Relit et déchiffre un document, puis vérifie son empreinte.
pub fn lire(coffre_id: Uuid, document_id: Uuid, cle_chiffree: &[u8], empreinte_attendue: &str) -> Result<Vec<u8>, ApiErreur> {
    let conf = config()?;
    let associee = document_id.as_bytes();
    let cle_doc = ouvrir(&conf.cle, associee, cle_chiffree)?;
    let cle = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &cle_doc).map_err(|_| interne("Clé invalide."))?);
    let contenu = std::fs::read(chemin(coffre_id, document_id)?)
        .map_err(|_| ApiErreur::NonTrouve("Fichier introuvable.".into()))?;
    let clair = ouvrir(&cle, associee, &contenu)?;
    if empreinte(&clair) != empreinte_attendue {
        return Err(interne("Document altéré."));
    }
    Ok(clair)
}

/// Efface le fichier d'un document (sans erreur s'il manque déjà).
pub fn effacer(coffre_id: Uuid, document_id: Uuid) {
    if let Ok(c) = chemin(coffre_id, document_id) {
        let _ = std::fs::remove_file(c);
    }
}

/// Efface tout le dossier d'un coffre.
pub fn effacer_coffre(coffre_id: Uuid) {
    if let Ok(conf) = config() {
        let _ = std::fs::remove_dir_all(conf.dossier.join(coffre_id.to_string()));
    }
}

/// Type reconnu par la signature : PDF, JPEG, PNG ou WebP. Rien d'autre.
pub fn type_reconnu(o: &[u8]) -> Option<&'static str> {
    if o.starts_with(b"%PDF-") {
        Some("application/pdf")
    } else if o.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if o.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else if o.len() > 12 && &o[0..4] == b"RIFF" && &o[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sceller_puis_ouvrir() {
        let cle = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &[7u8; 32]).unwrap());
        let id = Uuid::new_v4();
        let s = sceller(&cle, id.as_bytes(), b"livre de famille").unwrap();
        assert_eq!(ouvrir(&cle, id.as_bytes(), &s).unwrap(), b"livre de famille");
        // Sous un autre document, le même contenu ne s'ouvre pas.
        assert!(ouvrir(&cle, Uuid::new_v4().as_bytes(), &s).is_err());
    }
}
