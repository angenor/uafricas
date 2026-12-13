//! Règles partagées de l'internationalisation du front-office (feature 015).
//!
//! Fonctions pures, utilisées par l'API publique et le back-office : formats
//! de code de langue et de clé (mêmes motifs que les CHECK de 39_i18n.sql),
//! extraction des paramètres nommés `{xxx}`, empreinte d'un dictionnaire.

use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

/// Code BCP-47 court : `^[a-z]{2,3}(-[A-Z]{2})?$` (« fr », « pt », « fr-CA »).
pub fn code_langue_valide(code: &str) -> bool {
    let (base, region) = match code.split_once('-') {
        Some((b, r)) => (b, Some(r)),
        None => (code, None),
    };
    let base_ok = (2..=3).contains(&base.len()) && base.bytes().all(|c| c.is_ascii_lowercase());
    let region_ok = match region {
        None => true,
        Some(r) => r.len() == 2 && r.bytes().all(|c| c.is_ascii_uppercase()),
    };
    base_ok && region_ok
}

/// Clé de traduction : `^[a-z0-9_]+(\.[a-zA-Z0-9_]+)+$`, 200 caractères au plus.
pub fn cle_valide(cle: &str) -> bool {
    if cle.is_empty() || cle.len() > 200 {
        return false;
    }
    let mut segments = cle.split('.');
    let premier = segments.next().unwrap_or("");
    let premier_ok = !premier.is_empty()
        && premier.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
    let mut nb_suivants = 0;
    for s in segments {
        if s.is_empty() || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return false;
        }
        nb_suivants += 1;
    }
    premier_ok && nb_suivants >= 1 && premier.len() <= 60
}

/// Module d'une clé : son premier segment.
pub fn module_de(cle: &str) -> &str {
    cle.split('.').next().unwrap_or(cle)
}

/// Paramètres nommés d'une valeur vue-i18n : `{n}`, `{ nom }`, `{0}`.
///
/// Les littéraux (`{'@'}`) ne sont pas des paramètres : seul un identifiant
/// `[A-Za-z0-9_]+`, éventuellement entouré d'espaces, en est un. Le résultat
/// est un ensemble : l'ordre et la répétition (formes plurielles) n'importent
/// pas, seule la présence compte.
pub fn parametres(valeur: &str) -> BTreeSet<String> {
    let mut resultat = BTreeSet::new();
    let mut reste = valeur;
    while let Some(debut) = reste.find('{') {
        let apres = &reste[debut + 1..];
        match apres.find('}') {
            Some(fin) => {
                let contenu = apres[..fin].trim();
                if !contenu.is_empty()
                    && contenu.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                {
                    resultat.insert(contenu.to_string());
                }
                reste = &apres[fin + 1..];
            }
            None => break,
        }
    }
    resultat
}

/// Vrai si `valeur` porte exactement les mêmes paramètres que `reference`.
pub fn parametres_coherents(valeur: &str, reference: &str) -> bool {
    parametres(valeur) == parametres(reference)
}

/// Empreinte courte (16 hexadécimaux) d'un dictionnaire : sert de `version` et
/// d'ETag. Calculée sur le CONTENU et non sur `max(updated_at)` : la
/// suppression d'une traduction ne fait monter aucun `updated_at`, alors
/// qu'elle change bien le dictionnaire servi.
pub fn empreinte(code: &str, messages: &BTreeMap<String, String>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(code.as_bytes());
    for (cle, valeur) in messages {
        hasher.update([0u8]);
        hasher.update(cle.as_bytes());
        hasher.update([1u8]);
        hasher.update(valeur.as_bytes());
    }
    let octets = hasher.finalize();
    octets.iter().take(8).map(|o| format!("{:02x}", o)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert!(code_langue_valide("fr"));
        assert!(code_langue_valide("fr-CA"));
        assert!(!code_langue_valide("FR"));
        assert!(!code_langue_valide("fr-ca"));
        assert!(cle_valide("media.tele.vedette_titre"));
        assert!(cle_valide("jeu.score.nbPoints"));
        assert!(!cle_valide("media"));
        assert!(!cle_valide("Media.tele"));
        assert!(!cle_valide("media..tele"));
    }

    #[test]
    fn extraction_parametres() {
        let p = parametres("aucun | un | {n} programmes de { nom } {'@'}");
        assert_eq!(p.into_iter().collect::<Vec<_>>(), vec!["n", "nom"]);
        assert!(parametres_coherents("{n} shows", "{n} programmes"));
        assert!(!parametres_coherents("{count} shows", "{n} programmes"));
    }
}
