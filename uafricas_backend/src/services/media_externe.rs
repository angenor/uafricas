//! Rapatriement des médias externes des épreuves (finitions, Lot 7).
//!
//! **Le défaut corrigé** : une épreuve « drapeau » servait l'URL
//! `https://flagcdn.com/ly.svg`. Le code du pays partait avec la question,
//! contre la règle « la bonne réponse ne part jamais avant la réponse ». Une
//! épreuve doit POSSÉDER son média, sous un nom qui ne dit rien : c'était déjà
//! la règle des photos copiées (research D4 de la feature 013), mais une URL
//! externe était gardée telle quelle faute de client HTTP.
//!
//! Le téléchargement passe par `curl` (déjà dans l'image d'exécution), appelé
//! comme ffmpeg dans `services::video` : aucune dépendance nouvelle. Garde-fous :
//! HTTPS seulement, hôtes autorisés seulement (pas de requête vers une adresse
//! saisie par un membre), 2 Mo et 15 s au plus, contenu reconnu comme image
//! par sa signature.

use std::path::Path;

use uuid::Uuid;

/// Hôtes d'où l'on accepte de rapatrier une image.
const HOTES_AUTORISES: &[&str] = &["flagcdn.com", "upload.wikimedia.org"];
const POIDS_MAX: u64 = 2 * 1024 * 1024;

/// Vrai si l'URL est externe (à rapatrier).
pub fn est_externe(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("http://") || u.starts_with("https://")
}

fn hote_autorise(url: &str) -> bool {
    let Some(reste) = url.strip_prefix("https://") else {
        return false;
    };
    let hote = reste.split(['/', '?', '#']).next().unwrap_or_default().to_lowercase();
    !hote.contains('@')
        && !hote.contains(':')
        && HOTES_AUTORISES.iter().any(|h| hote == *h || hote.ends_with(&format!(".{h}")))
}

/// Extension d'après la signature du fichier. `None` : ce n'est pas une image
/// reconnue.
fn extension(octets: &[u8]) -> Option<&'static str> {
    if octets.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if octets.starts_with(b"\xFF\xD8\xFF") {
        Some("jpg")
    } else if octets.len() > 12 && &octets[0..4] == b"RIFF" && &octets[8..12] == b"WEBP" {
        Some("webp")
    } else if octets.starts_with(b"GIF8") {
        Some("gif")
    } else {
        // SVG : du texte qui contient une balise <svg, sans rien d'actif. Servi
        // depuis /uploads, un SVG ouvert seul exécuterait ses scripts.
        let debut = String::from_utf8_lossy(&octets[..octets.len().min(4096)]).to_lowercase();
        let texte = String::from_utf8_lossy(octets).to_lowercase();
        (debut.contains("<svg") && !svg_actif(&texte)).then_some("svg")
    }
}

/// Script, lien `javascript:`, objet étranger ou attribut d'événement (`on…=`).
fn svg_actif(texte: &str) -> bool {
    if texte.contains("<script") || texte.contains("javascript:") || texte.contains("<foreignobject") {
        return true;
    }
    let o = texte.as_bytes();
    (1..o.len().saturating_sub(3)).any(|i| {
        o[i - 1].is_ascii_whitespace() && o[i] == b'o' && o[i + 1] == b'n' && {
            let mut j = i + 2;
            while j < o.len() && o[j].is_ascii_alphabetic() {
                j += 1;
            }
            j > i + 2 && j < o.len() && (o[j] == b'=' || o[j].is_ascii_whitespace())
        }
    })
}

/// Télécharge l'image et l'écrit sous `uploads/jeu/images/<uuid>.<ext>`.
/// Renvoie l'URL locale, ou `None` (hôte refusé, échec, pas une image) : la
/// source ne produit alors pas d'épreuve, plutôt qu'une épreuve qui fuit.
pub async fn rapatrier(upload_dir: &str, url: &str) -> Option<String> {
    let url = url.trim().to_string();
    if !hote_autorise(&url) {
        log::warn!("Média externe refusé (hôte non autorisé) : {url}");
        return None;
    }
    let dossier = Path::new(upload_dir).join("jeu/images");
    let dossier_s = dossier.clone();
    let url_s = url.clone();
    let resultat = tokio::task::spawn_blocking(move || -> Option<String> {
        std::fs::create_dir_all(&dossier_s).ok()?;
        let temporaire = dossier_s.join(format!("{}.telechargement", Uuid::new_v4()));
        let statut = std::process::Command::new("curl")
            .args(["-sSfL", "--proto", "=https", "--proto-redir", "=https", "--max-time", "15"])
            .arg("--max-filesize")
            .arg(POIDS_MAX.to_string())
            .arg("-o")
            .arg(&temporaire)
            .arg(&url_s)
            .status()
            .ok()?;
        let lu = statut.success().then(|| std::fs::read(&temporaire).ok()).flatten();
        let _ = std::fs::remove_file(&temporaire);
        let octets = lu?;
        if octets.is_empty() || octets.len() as u64 > POIDS_MAX {
            return None;
        }
        let ext = extension(&octets)?;
        let nom = format!("{}.{ext}", Uuid::new_v4());
        std::fs::write(dossier_s.join(&nom), &octets).ok()?;
        Some(format!("/uploads/jeu/images/{nom}"))
    })
    .await
    .ok()
    .flatten();
    if resultat.is_none() {
        log::warn!("Média externe non rapatrié : {url}");
    }
    resultat
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotes() {
        assert!(hote_autorise("https://flagcdn.com/ly.svg"));
        assert!(hote_autorise("https://upload.wikimedia.org/a/b.png"));
        assert!(!hote_autorise("http://flagcdn.com/ly.svg"));
        assert!(!hote_autorise("https://flagcdn.com.exemple.org/ly.svg"));
        assert!(!hote_autorise("https://user@flagcdn.com/ly.svg"));
        assert!(!hote_autorise("https://flagcdn.com:8443/ly.svg"));
        assert!(!hote_autorise("https://169.254.169.254/latest"));
    }

    #[test]
    fn signatures() {
        assert_eq!(extension(b"\x89PNG\r\n\x1a\nxxxx"), Some("png"));
        assert_eq!(extension(b"<?xml version=\"1.0\"?><svg></svg>"), Some("svg"));
        assert_eq!(extension(b"<svg><script>alert(1)</script></svg>"), None);
        assert_eq!(extension(b"<html>non</html>"), None);
        assert_eq!(extension(b"<svg onload=\"x()\"></svg>"), None);
        assert_eq!(extension(b"<svg><g fill=\"red\" font=\"x\"/></svg>"), Some("svg"));
    }
}
