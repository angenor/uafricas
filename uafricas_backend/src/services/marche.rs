//! AfroZmarket v2 (migration 120) : règles partagées par les routes du marché.
//! Le niveau d'un compte se lit en base (`marketplace.niveau_compte`), jamais ici.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;

/// Cinq membres différents signalent un compte : ses annonces sont masquées,
/// et seule l'équipe peut le rétablir.
pub const SEUIL_SIGNALEMENTS: i64 = 5;
/// Un état de route est sûr quand trois membres différents le disent.
pub const VOIX_ROUTE: i64 = 3;
/// Un prix se montre quand trois personnes le disent : l'auteur et deux autres.
pub const CONFIRMATIONS_PRIX: i64 = 2;
/// Une donnée relue paraît après deux confirmations, ou celle d'un officiel.
pub const CONFIRMATIONS_DONNEE: i64 = 2;
pub const CODE_MINUTES: i32 = 10;
pub const CODE_ESSAIS: i16 = 5;
pub const CODE_ENVOIS_JOUR: i16 = 3;

/// Les routes qu'on n'affiche jamais en avant (conflits ou frontières fermées).
pub const ROUTES_SENSIBLES: [&str; 5] = ["dz-ma", "bi-rw", "cd-rw", "bj-ne", "er-et"];

/// La clé d'une frontière : les deux codes, dans l'ordre alphabétique.
pub fn cle_route(a: &str, b: &str) -> Option<String> {
    let (a, b) = (a.trim().to_lowercase(), b.trim().to_lowercase());
    let bon = |c: &str| c.len() == 2 && c.bytes().all(|x| x.is_ascii_lowercase());
    if !bon(&a) || !bon(&b) || a == b {
        return None;
    }
    Some(if a < b { format!("{a}-{b}") } else { format!("{b}-{a}") })
}

/// Un numéro réduit à ses chiffres, ou rien s'il n'en a pas de 8 à 15.
pub fn chiffres(telephone: &str) -> Option<String> {
    let c: String = telephone.chars().filter(char::is_ascii_digit).collect();
    (8..=15).contains(&c.len()).then_some(c)
}

pub fn hacher_code(membre: Uuid, code: &str) -> String {
    hex(&Sha256::digest(format!("marche:{membre}:{code}").as_bytes()))
}

fn hex(o: &[u8]) -> String {
    o.iter().map(|b| format!("{b:02x}")).collect()
}

/// Les quatre derniers caractères d'une pièce, en capitales.
pub fn quatre(valeur: &str) -> Option<String> {
    let v: String = valeur.trim().to_uppercase();
    (v.len() == 4 && v.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).then_some(v)
}

/// L'état d'une route : les voix des membres, un officiel, ce que dit la presse.
/// Une fermeture signalée l'emporte sur une « ouverte » qui n'est pas confirmée.
pub fn etat_route(voix: &[(String, bool)], presse: Option<&str>) -> (Option<String>, bool) {
    if let Some((e, _)) = voix.iter().find(|(_, officiel)| *officiel) {
        return (Some(e.clone()), true);
    }
    let compte = |e: &str| voix.iter().filter(|(v, _)| v == e).count() as i64;
    let sur = ["fermee", "lente", "ouverte"].into_iter().filter(|e| compte(e) >= VOIX_ROUTE).max_by_key(|e| compte(e));
    if let Some(e) = sur {
        return (Some(e.into()), true);
    }
    if compte("fermee") > 0 || presse == Some("fermee") {
        return (Some("fermee".into()), false);
    }
    let dit = ["lente", "ouverte"].into_iter().filter(|e| compte(e) > 0).max_by_key(|e| compte(e));
    (dit.map(str::to_string).or_else(|| presse.map(str::to_string)), false)
}

// ── Passerelle SMS ──────────────────────────────────────────────────────────

/// `SMS_URL` reçoit un POST JSON `{from, to, text}` avec `SMS_JETON` en porteur.
/// Vide : aucun code ne part, le téléphone reste seulement déclaré.
pub fn sms_configure() -> bool {
    std::env::var("SMS_URL").is_ok_and(|u| u.starts_with("https://"))
}

/// Envoi par `curl`, déjà dans l'image ; l'adresse, le jeton et le texte passent
/// par l'entrée standard, jamais par la ligne de commande.
fn envoyer_sms_bloquant(vers: &str, texte: &str) -> Result<(), String> {
    let url = std::env::var("SMS_URL").map_err(|_| "SMS_URL absente")?;
    let jeton = std::env::var("SMS_JETON").unwrap_or_default();
    let de = std::env::var("SMS_EXPEDITEUR").unwrap_or_else(|_| "AfricanS".into());
    let corps = json!({ "from": de, "to": format!("+{vers}"), "text": texte }).to_string();
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], " ");
    let conf = format!(
        "url = \"{}\"\nheader = \"Content-Type: application/json\"\nheader = \"Authorization: Bearer {}\"\ndata-raw = \"{}\"\n",
        q(&url), q(&jeton), q(&corps)
    );
    let mut p = Command::new("curl")
        .args(["--silent", "--fail", "--max-time", "15", "--proto", "=https", "--output", "/dev/null", "--config", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    p.stdin.take().ok_or("entrée fermée")?.write_all(conf.as_bytes()).map_err(|e| e.to_string())?;
    let s = p.wait().map_err(|e| e.to_string())?;
    if s.success() { Ok(()) } else { Err(format!("curl : {s}")) }
}

pub async fn envoyer_sms(vers: String, texte: String) -> Result<(), ApiErreur> {
    let r = tokio::task::spawn_blocking(move || envoyer_sms_bloquant(&vers, &texte)).await;
    match r {
        Ok(Ok(())) => Ok(()),
        autre => {
            log::error!("SMS non envoyé : {autre:?}");
            Err(ApiErreur::Validation("Le message n’est pas parti. Réessayez dans un moment.".into()))
        }
    }
}

/// Au démarrage : la base sait si un code par téléphone est exigé.
pub async fn noter_passerelle(pool: PgPool) {
    let actif = sms_configure();
    if let Err(e) = sqlx::query("UPDATE marketplace.reglage SET sms_actif = $1, updated_at = NOW() WHERE sms_actif <> $1")
        .bind(actif)
        .execute(&pool)
        .await
    {
        log::error!("Réglage du marché non écrit : {e}");
    }
}

// ── Ratifications ───────────────────────────────────────────────────────────

const RATIFICATIONS: &str = include_str!("../constants/zlecaf_ratifications.json");

/// Le fichier relu chaque lundi, sinon le relevé livré avec le site. Un fichier
/// abîmé ne casse rien : le dernier relevé connu reste servi.
pub fn ratifications(upload_dir: &str) -> Value {
    let livre: Value = serde_json::from_str(RATIFICATIONS).unwrap_or(Value::Null);
    let lu = std::fs::read_to_string(format!("{upload_dir}/zlecaf/ratifications.json")).ok();
    match lu.and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        Some(v) if v["pas_ratifie"].is_array() && v["tarifs_publies"].is_array() && v["releve_le"].is_string() => v,
        _ => livre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(l: &[(&str, bool)]) -> Vec<(String, bool)> {
        l.iter().map(|(e, o)| (e.to_string(), *o)).collect()
    }

    #[test]
    fn cle_d_une_route() {
        assert_eq!(cle_route("SN", "ci").as_deref(), Some("ci-sn"));
        assert_eq!(cle_route("ci", "ci"), None);
        assert_eq!(cle_route("ci'", "sn"), None);
        assert!(ROUTES_SENSIBLES.iter().all(|r| cle_route(&r[..2], &r[3..]).as_deref() == Some(*r)));
    }

    #[test]
    fn etat_d_une_route() {
        assert_eq!(etat_route(&[], None), (None, false));
        assert_eq!(etat_route(&v(&[("ouverte", false); 2]), None), (Some("ouverte".into()), false));
        assert_eq!(etat_route(&v(&[("ouverte", false); 3]), Some("fermee")), (Some("ouverte".into()), true));
        // Une fermeture signalée l'emporte sur une « ouverte » pas encore confirmée.
        assert_eq!(etat_route(&v(&[("ouverte", false), ("ouverte", false), ("fermee", false)]), None), (Some("fermee".into()), false));
        assert_eq!(etat_route(&v(&[("ouverte", false)]), Some("fermee")), (Some("fermee".into()), false));
        assert_eq!(etat_route(&v(&[("fermee", false), ("lente", true)]), None), (Some("lente".into()), true));
    }

    #[test]
    fn telephone_et_piece() {
        assert_eq!(chiffres("+225 07 00 00 00 01").as_deref(), Some("2250700000001"));
        assert_eq!(chiffres("12 34"), None);
        assert_eq!(quatre(" a12z ").as_deref(), Some("A12Z"));
        assert_eq!(quatre("A12"), None);
        assert_eq!(quatre("A1234"), None);
    }

    #[test]
    fn un_code_ne_vaut_que_pour_son_membre() {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        assert_ne!(hacher_code(a, "123456"), hacher_code(b, "123456"));
        assert_eq!(hacher_code(a, "123456"), hacher_code(a, "123456"));
    }

    #[test]
    fn un_fichier_de_ratifications_abime_garde_le_dernier_releve() {
        let d = std::env::temp_dir().join(format!("marche-{}", Uuid::new_v4()));
        let dossier = d.to_string_lossy().to_string();
        let livre = ratifications(&dossier);
        assert!(livre["pas_ratifie"].as_array().is_some_and(|a| !a.is_empty()));
        std::fs::create_dir_all(d.join("zlecaf")).unwrap();
        std::fs::write(d.join("zlecaf/ratifications.json"), "{ abîmé").unwrap();
        assert_eq!(ratifications(&dossier), livre);
        std::fs::write(d.join("zlecaf/ratifications.json"), r#"{"pas_ratifie":[],"tarifs_publies":[],"releve_le":"2027-01-04"}"#).unwrap();
        assert_eq!(ratifications(&dossier)["releve_le"], "2027-01-04");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
