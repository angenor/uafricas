// ════════════════════════════════════════════════════════════════════════════
// Service : photos de l'arbre généalogique, servies avec un jeton
// ════════════════════════════════════════════════════════════════════════════
//
// Une balise <img> n'envoie pas l'en-tête Authorization. L'API, elle, connaît
// le membre : elle signe donc l'adresse de chaque photo qu'elle lui donne.
// Sans jeton valide, `/uploads/personnes/…` répond 404 (voir `main.rs`).
// L'adresse garde sa forme : `/uploads/personnes/{fichier}?j={jeton}`.

use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// Dossier des photos de l'arbre, sous le dossier des dépôts.
pub const DOSSIER: &str = "personnes";
const PREFIXE: &str = "/uploads/personnes/";

/// Ni `sub` ni `iat` : ce jeton ne peut pas servir de jeton de session,
/// et un jeton de session (sans `photo_arbre`) n'ouvre pas de photo.
#[derive(Serialize, Deserialize)]
struct ClaimsPhoto {
    photo_arbre: String,
    exp: usize,
}

fn secret() -> Option<String> {
    std::env::var("JWT_SECRET").ok().filter(|s| !s.is_empty())
}

/// Entre une et deux heures. L'échéance tombe sur une heure ronde : l'adresse
/// reste la même pendant l'heure, et le navigateur garde l'image en mémoire.
fn echeance(maintenant: i64) -> usize {
    ((maintenant / 3600 + 2) * 3600) as usize
}

fn signer_avec(photo_url: &str, secret: &str, maintenant: i64) -> Option<String> {
    let nu = photo_url.split('?').next().unwrap_or(photo_url);
    let Some(fichier) = nu.strip_prefix(PREFIXE) else {
        // Photo rangée ailleurs : adresse inchangée.
        return Some(photo_url.to_string());
    };
    let claims = ClaimsPhoto { photo_arbre: fichier.to_string(), exp: echeance(maintenant) };
    let jeton = encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes())).ok()?;
    Some(format!("{nu}?j={jeton}"))
}

fn jeton_valide(fichier: &str, jeton: &str, secret: &str) -> bool {
    decode::<ClaimsPhoto>(jeton, &DecodingKey::from_secret(secret.as_bytes()), &Validation::default())
        .map(|d| d.claims.photo_arbre == fichier)
        .unwrap_or(false)
}

/// Adresse à donner au membre. À n'appeler que pour une personne qu'il a le
/// droit de voir. Sans secret configuré, aucune photo n'est donnée.
pub fn signer(photo_url: Option<String>) -> Option<String> {
    signer_avec(&photo_url?, &secret()?, Utc::now().timestamp())
}

/// `requete` est la partie après `?`. Vrai si elle porte un jeton pour ce fichier.
pub fn autorise(fichier: &str, requete: &str) -> bool {
    let Some(secret) = secret() else { return false };
    requete
        .split('&')
        .find_map(|p| p.strip_prefix("j="))
        .is_some_and(|jeton| jeton_valide(fichier, jeton, &secret))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jeton(url: &str) -> &str {
        url.split("?j=").nth(1).unwrap()
    }

    #[test]
    fn le_jeton_ouvre_sa_photo_et_aucune_autre() {
        let url = signer_avec("/uploads/personnes/a.jpg", "s", Utc::now().timestamp()).unwrap();
        assert!(jeton_valide("a.jpg", jeton(&url), "s"));
        assert!(!jeton_valide("b.jpg", jeton(&url), "s"));
        assert!(!jeton_valide("a.jpg", jeton(&url), "autre secret"));
    }

    #[test]
    fn un_jeton_perime_est_refuse() {
        let url = signer_avec("/uploads/personnes/a.jpg", "s", Utc::now().timestamp() - 3 * 3600).unwrap();
        assert!(!jeton_valide("a.jpg", jeton(&url), "s"));
    }

    #[test]
    fn signer_deux_fois_ne_double_pas_le_jeton() {
        let t = Utc::now().timestamp();
        let une = signer_avec("/uploads/personnes/a.jpg", "s", t).unwrap();
        assert_eq!(signer_avec(&une, "s", t).unwrap().matches("?j=").count(), 1);
    }

    #[test]
    fn une_photo_rangee_ailleurs_ne_change_pas() {
        assert_eq!(signer_avec("/uploads/avatars/a.jpg", "s", 0).unwrap(), "/uploads/avatars/a.jpg");
    }
}
