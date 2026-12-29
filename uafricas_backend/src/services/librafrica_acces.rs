//! Librafrica, étape 5 (migration 107) : la copie protégée et les durées.
//!
//! Une copie est chiffrée POUR UN APPAREIL. L'appareil crée une paire de clés
//! P-256 dont la moitié privée n'en sort jamais (WebCrypto, non extractible) ;
//! le serveur tire une paire jetable, en déduit une clé AES-256-GCM (ECDH puis
//! HKDF-SHA256), chiffre, et l'oublie. Le fichier envoyé à quelqu'un d'autre ne
//! contient que du texte chiffré.
//!
//! Le fichier : `LBRCOP1\n`, longueur de l'en-tête (4 octets), en-tête JSON,
//! puis le texte chiffré. L'en-tête est authentifié : le changer casse la copie.

use ring::rand::{SecureRandom, SystemRandom};
use ring::{aead, agreement, hkdf};
use serde_json::Value;
use uuid::Uuid;

const MAGIE: &[u8; 8] = b"LBRCOP1\n";
const CONTEXTE: &[u8] = b"librafrica-copie-1";

/// Un accès se donne pour une semaine, un mois ou un an.
pub const DUREES: [i32; 3] = [7, 30, 365];
/// Changements d'appareil permis en un an, par personne et par titre.
pub const DEPLACEMENTS_PAR_AN: i64 = 2;
/// Au-delà, l'appareil se reconnecte : l'auteur a pu retirer son accord.
pub const JOURS_SANS_CONNEXION: i64 = 30;
/// L'auteur du dépôt a ce délai pour répondre à un signalement.
pub const JOURS_POUR_REPONDRE: i64 = 14;
/// Signalements jugés faux qui suspendent le compte.
pub const FAUX_MAX: i64 = 3;

/// Ce qu'un lecteur peut demander en plus de lire et garder.
pub const USAGES_DEMANDES: [&str; 3] = ["trad", "cours", "impr"];
pub const QUALITES: [&str; 5] = ["auteur", "coauteur", "editeur", "commanditaire", "cite"];

/// Seules ces formes s'affichent dans la page, donc se gardent protégées.
pub fn protegeable(forme: Option<&str>) -> bool {
    matches!(forme, Some("pdf" | "photo" | "son"))
}

fn hex(o: &[u8]) -> String {
    o.iter().map(|b| format!("{b:02x}")).collect()
}

/// Chiffre `clair` pour la clé publique d'un appareil (point P-256 non compressé).
pub fn proteger(copie: Uuid, cle_appareil: &[u8], mut entete: Value, clair: Vec<u8>) -> Result<Vec<u8>, String> {
    let alea = SystemRandom::new();
    let rate = |_| "Chiffrement impossible".to_string();
    let jetable = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &alea).map_err(rate)?;
    let publique = jetable.compute_public_key().map_err(rate)?;
    let mut iv = [0u8; 12];
    alea.fill(&mut iv).map_err(rate)?;
    entete["copie"] = copie.to_string().into();
    entete["cle"] = hex(publique.as_ref()).into();
    entete["iv"] = hex(&iv).into();
    let entete = serde_json::to_vec(&entete).map_err(|e| e.to_string())?;

    let pair = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, cle_appareil);
    let cle = agreement::agree_ephemeral(jetable, &pair, |secret| {
        let mut cle = [0u8; 32];
        hkdf::Salt::new(hkdf::HKDF_SHA256, copie.as_bytes())
            .extract(secret)
            .expand(&[CONTEXTE], &aead::AES_256_GCM)
            .and_then(|o| o.fill(&mut cle))
            .map(|_| cle)
    })
    .map_err(|_| "La clé de cet appareil n’est pas valable.".to_string())?
    .map_err(rate)?;

    let mut corps = clair;
    aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_256_GCM, &cle).map_err(rate)?)
        .seal_in_place_append_tag(aead::Nonce::assume_unique_for_key(iv), aead::Aad::from(&entete), &mut corps)
        .map_err(rate)?;
    let mut sortie = Vec::with_capacity(12 + entete.len() + corps.len());
    sortie.extend_from_slice(MAGIE);
    sortie.extend_from_slice(&(entete.len() as u32).to_be_bytes());
    sortie.extend_from_slice(&entete);
    sortie.append(&mut corps);
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn point() -> Vec<u8> {
        let k = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &SystemRandom::new()).unwrap();
        k.compute_public_key().unwrap().as_ref().to_vec()
    }

    #[test]
    fn la_copie_ne_laisse_rien_lire() {
        let clair = b"Les greniers de terre".to_vec();
        let c = proteger(Uuid::new_v4(), &point(), json!({ "titre": "Essai" }), clair.clone()).unwrap();
        assert!(c.starts_with(MAGIE));
        assert!(!c.windows(clair.len()).any(|w| w == clair));
        let n = u32::from_be_bytes(c[8..12].try_into().unwrap()) as usize;
        let e: Value = serde_json::from_slice(&c[12..12 + n]).unwrap();
        assert_eq!((e["titre"].as_str(), e["cle"].as_str().unwrap().len()), (Some("Essai"), 130));
        assert_eq!(c.len(), 12 + n + clair.len() + 16);
    }

    #[test]
    fn une_cle_fausse_est_refusee() {
        for k in [vec![], vec![4u8; 65], vec![0u8; 65], point()[..64].to_vec()] {
            assert!(proteger(Uuid::new_v4(), &k, json!({}), vec![1]).is_err());
        }
    }

    #[test]
    fn un_word_ne_se_garde_pas_protege() {
        assert!(protegeable(Some("pdf")) && !protegeable(Some("word")) && !protegeable(Some("epub")) && !protegeable(None));
    }
}
