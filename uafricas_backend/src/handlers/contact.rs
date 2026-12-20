//! Formulaire de contact : le message d'un visiteur part par e-mail à l'équipe
//! (`CONTACT_EMAIL`), rien n'est gardé en base. Route ouverte sans compte, donc
//! protégée par un champ piège et une limite d'envois par adresse IP.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use actix_web::{web, HttpRequest, HttpResponse};
use lettre::Address;
use serde::Deserialize;

use crate::config::SmtpConfig;
use crate::email;
use crate::errors::ApiErreur;
use crate::ApiResponse;

// Bornes reprises par `FormulaireContact.vue` (attributs `maxlength`).
const NOM_MAX: usize = 120;
const EMAIL_MAX: usize = 254;
const SUJET_MAX: usize = 150;
const MESSAGE_MIN: usize = 10;
const MESSAGE_MAX: usize = 5000;

const ENVOIS_PAR_FENETRE: usize = 5;
const FENETRE: Duration = Duration::from_secs(3600);

/// Envois récents par adresse. En mémoire : un redémarrage remet à zéro.
#[derive(Clone, Default)]
pub struct LimiteContact {
    envois: Arc<Mutex<HashMap<IpAddr, Vec<Instant>>>>,
}

impl LimiteContact {
    pub fn new() -> Self {
        Self::default()
    }

    /// Réserve un envoi ; `false` quand l'adresse a épuisé les siens. Les
    /// entrées périmées sont retirées au passage, la table ne grossit donc pas.
    fn reserver(&self, ip: IpAddr, maintenant: Instant) -> bool {
        let mut envois = self.envois.lock().unwrap_or_else(|e| e.into_inner());
        envois.retain(|_, dates| {
            dates.retain(|d| maintenant.duration_since(*d) < FENETRE);
            !dates.is_empty()
        });
        let dates = envois.entry(ip).or_default();
        if dates.len() >= ENVOIS_PAR_FENETRE {
            return false;
        }
        dates.push(maintenant);
        true
    }
}

/// Adresse du visiteur. `X-Real-IP` est écrit par Nginx et n'est cru que si la
/// connexion vient du réseau interne ; `X-Forwarded-For` est ignoré, car son
/// premier maillon est choisi par le client.
/// Une IPv6 compte pour son /64 : un seul abonné dispose de tout le bloc.
fn adresse_visiteur(req: &HttpRequest) -> Option<IpAddr> {
    let pair = req.peer_addr()?.ip();
    let interne = match pair {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private(),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local(),
    };
    let ip = if interne {
        req.headers()
            .get("X-Real-IP")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(pair)
    } else {
        pair
    };
    Some(match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let s = v6.segments();
            IpAddr::V6(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
        }
        v4 => v4,
    })
}

#[derive(Deserialize)]
pub struct MessageContact {
    #[serde(default)]
    nom: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    sujet: String,
    #[serde(default)]
    message: String,
    /// Champ piège, invisible dans le formulaire : seul un robot le remplit.
    #[serde(default)]
    site_web: String,
}

/// Texte d'une seule ligne, non vide et borné. Les caractères de contrôle sont
/// refusés : ce texte finit dans les en-têtes du courriel.
fn ligne(valeur: &str, champ: &str, max: usize) -> Result<String, ApiErreur> {
    let v = valeur.trim();
    if v.is_empty() {
        return Err(ApiErreur::Validation(format!("Le champ « {champ} » est obligatoire.")));
    }
    if v.chars().count() > max {
        return Err(ApiErreur::Validation(format!("Le champ « {champ} » dépasse {max} caractères.")));
    }
    if v.chars().any(char::is_control) {
        return Err(ApiErreur::Validation(format!("Le champ « {champ} » contient des caractères interdits.")));
    }
    Ok(v.to_string())
}

/// `POST /api/contact`
pub async fn envoyer_message(
    req: HttpRequest,
    limite: web::Data<LimiteContact>,
    smtp: web::Data<SmtpConfig>,
    corps: web::Json<MessageContact>,
) -> Result<HttpResponse, ApiErreur> {
    let recu = || HttpResponse::Ok().json(ApiResponse::<()> { success: true, data: None, error: None });

    // Même réponse qu'un envoi réussi : le robot n'apprend pas qu'il est repéré.
    if !corps.site_web.trim().is_empty() {
        log::info!("Formulaire de contact : message écarté par le champ piège");
        return Ok(recu());
    }

    let nom = ligne(&corps.nom, "Nom", NOM_MAX)?;
    let sujet = ligne(&corps.sujet, "Sujet", SUJET_MAX)?;
    let visiteur: Address = ligne(&corps.email, "E-mail", EMAIL_MAX)?
        .parse()
        .ok()
        .filter(|a: &Address| a.domain().contains('.'))
        .ok_or_else(|| ApiErreur::Validation("L'adresse e-mail n'est pas valide.".into()))?;
    let message = corps.message.trim();
    let longueur = message.chars().count();
    if !(MESSAGE_MIN..=MESSAGE_MAX).contains(&longueur) {
        return Err(ApiErreur::Validation(format!(
            "Le message doit compter entre {MESSAGE_MIN} et {MESSAGE_MAX} caractères."
        )));
    }

    // Réservé AVANT l'envoi : deux requêtes simultanées ne passent pas la borne.
    let ip = adresse_visiteur(&req)
        .ok_or_else(|| ApiErreur::Validation("Adresse du visiteur inconnue.".into()))?;
    if !limite.reserver(ip, Instant::now()) {
        return Err(ApiErreur::LimiteAtteinte(
            "Trop de messages envoyés. Réessayez dans une heure.".into(),
        ));
    }

    email::envoyer_message_contact(&smtp, &nom, visiteur, &sujet, message)
        .await
        .map_err(|e| {
            // Le détail SMTP reste dans les journaux, pas dans la réponse.
            log::error!("Formulaire de contact : envoi impossible : {e}");
            ApiErreur::BaseDeDonnees("Le message n'a pas pu être envoyé.".into())
        })?;
    Ok(recu())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test]
    fn limite_par_adresse_et_par_fenetre() {
        let limite = LimiteContact::new();
        let (a, b): (IpAddr, IpAddr) = ("192.0.2.1".parse().unwrap(), "192.0.2.2".parse().unwrap());
        let debut = Instant::now();
        for _ in 0..ENVOIS_PAR_FENETRE {
            assert!(limite.reserver(a, debut));
        }
        assert!(!limite.reserver(a, debut));
        assert!(limite.reserver(b, debut));
        assert!(limite.reserver(a, debut + FENETRE));
        assert_eq!(limite.envois.lock().unwrap().len(), 1, "l'adresse périmée est retirée");
    }

    #[test]
    fn x_real_ip_cru_du_seul_reseau_interne() {
        let requete = |pair: &str| {
            TestRequest::default()
                .peer_addr(pair.parse().unwrap())
                .insert_header(("X-Real-IP", "198.51.100.7"))
                .insert_header(("X-Forwarded-For", "203.0.113.9"))
                .to_http_request()
        };
        let lu = |pair: &str| adresse_visiteur(&requete(pair)).unwrap().to_string();
        assert_eq!(lu("172.18.0.5:1234"), "198.51.100.7");
        assert_eq!(lu("192.0.2.44:1234"), "192.0.2.44");
        assert_eq!(lu("[2001:db8:1:2:3:4:5:6]:1234"), "2001:db8:1:2::");
    }

    #[test]
    fn ligne_refuse_vide_trop_long_et_saut_de_ligne() {
        assert_eq!(ligne("  Awa  ", "Nom", 10).unwrap(), "Awa");
        assert!(ligne("   ", "Nom", 10).is_err());
        assert!(ligne("é".repeat(11).as_str(), "Nom", 10).is_err());
        assert!(ligne("Sujet\r\nBcc: x@y.z", "Sujet", 100).is_err());
    }
}
