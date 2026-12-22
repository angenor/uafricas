//! Événements : suivre à distance et « Me prévenir » (fil v2, étape 5 ;
//! `Bouillons/africans-fil-v2/NOTE.md`, partie 10 ; migration 85).
//!
//! Le rappel part UNE fois, 15 minutes avant le début : la tournée marque
//! `envoye_at` par un seul `UPDATE … WHERE envoye_at IS NULL RETURNING`,
//! AVANT d'envoyer quoi que ce soit. Deux tournées (ou deux instances)
//! ne peuvent donc pas prévenir deux fois. La cloche part d'office,
//! l'e-mail seulement si le membre l'a coché (décision n° 8), avec un
//! lien de désabonnement par jeton.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::models::notification;

/// Les trois réponses à « Comment le suivre à distance ? ».
pub const SUIVIS: [&str; 3] = ["africalive", "page", "sur_place"];
/// Le rappel part au plus tôt ce délai avant le début.
pub const AVANCE_MINUTES: i64 = 15;
/// Passé ce délai après le début, un rappel non envoyé n'est plus envoyé.
const RETARD_TOLERE_MINUTES: i64 = 5;
/// Cadence de la tournée : une minute, pour tenir « 15 minutes avant ».
const CADENCE_SECONDES: u64 = 60;
const LIEN_MAX: usize = 500;

/// Valide une réponse et rend `(suivi, lien)` à enregistrer.
/// « Une page » exige un lien `https://` ; les deux autres n'en gardent pas.
pub fn valider_suivi(suivi: Option<&str>, lien: Option<&str>) -> Result<(Option<String>, Option<String>), ApiErreur> {
    let suivi = suivi.map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| {
        ApiErreur::Validation("Dites comment suivre l'événement à distance.".into())
    })?;
    if !SUIVIS.contains(&suivi) {
        return Err(ApiErreur::Validation("Mode de suivi inconnu.".into()));
    }
    if suivi != "page" {
        return Ok((Some(suivi.to_string()), None));
    }
    let lien = lien.map(str::trim).filter(|l| !l.is_empty()).ok_or_else(|| {
        ApiErreur::Validation("Donnez le lien de la page, du direct ou de la visio.".into())
    })?;
    if !lien_https_valide(lien) {
        return Err(ApiErreur::Validation("Le lien doit commencer par https:// et désigner une adresse.".into()));
    }
    Ok((Some("page".into()), Some(lien.to_string())))
}

/// Un lien `https://` vers un hôte réel, sans espace, de 500 caractères au plus.
pub fn lien_https_valide(lien: &str) -> bool {
    let Some(reste) = lien.strip_prefix("https://") else { return false };
    let hote = reste.split(['/', '?', '#']).next().unwrap_or("");
    lien.len() <= LIEN_MAX
        && !lien.chars().any(|c| c.is_whitespace() || c.is_control())
        && hote.contains('.')
        && !hote.starts_with('.')
        && !hote.ends_with('.')
        && !hote.contains('@')
}

/// Ce que la tournée a fait.
#[derive(Debug, Default, PartialEq)]
pub struct Bilan {
    pub cloches: usize,
    pub emails: usize,
    pub echecs: usize,
}

#[derive(sqlx::FromRow)]
struct AEnvoyer {
    membre_id: Uuid,
    evenement_id: Uuid,
    par_email: bool,
    jeton: Uuid,
    titre: String,
    date_heure_debut: DateTime<Utc>,
    suivi: Option<String>,
}

/// Démarre la tournée des rappels (toutes les minutes).
pub fn demarrer(pool: PgPool, smtp: SmtpConfig) {
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        loop {
            intervalle.tick().await;
            match tournee(&pool, &smtp, Utc::now()).await {
                Ok(b) if b.cloches > 0 => log::info!("Rappels d'événements : {b:?}"),
                Ok(_) => {}
                Err(e) => log::error!("Rappels d'événements : tournée en échec : {e}"),
            }
        }
    });
}

/// Une tournée. Rejouable : `envoye_at` fait l'unicité.
pub async fn tournee(pool: &PgPool, smtp: &SmtpConfig, maintenant: DateTime<Utc>) -> Result<Bilan, sqlx::Error> {
    let lots: Vec<AEnvoyer> = sqlx::query_as(
        "UPDATE media_content.evenement_rappel r SET envoye_at = $1
           FROM media_content.evenement e
          WHERE r.evenement_id = e.id
            AND r.envoye_at IS NULL
            AND e.deleted_at IS NULL AND e.etat = 'publie'
            AND e.date_heure_debut <= $1 + make_interval(mins => $2)
            AND e.date_heure_debut >  $1 - make_interval(mins => $3)
        RETURNING r.membre_id, r.evenement_id, r.par_email, r.jeton,
                  e.titre, e.date_heure_debut, e.suivi",
    )
    .bind(maintenant)
    .bind(AVANCE_MINUTES as i32)
    .bind(RETARD_TOLERE_MINUTES as i32)
    .fetch_all(pool)
    .await?;

    let mut bilan = Bilan::default();
    for r in lots {
        let minutes = (r.date_heure_debut - maintenant).num_minutes().max(0);
        let quand = if minutes == 0 { "commence maintenant".to_string() } else { format!("commence dans {minutes} min") };
        let lien = format!("/evenements/{}", r.evenement_id);
        let message = format!("« {} » {quand}.", r.titre);
        notification::creer_notification(pool, r.membre_id, notification::evenement::RAPPEL, &message, Some(&lien)).await;
        bilan.cloches += 1;
        if r.par_email {
            match envoyer_email(pool, smtp, &r, &message).await {
                Ok(true) => bilan.emails += 1,
                Ok(false) => {}
                Err(_) => bilan.echecs += 1,
            }
        }
    }
    Ok(bilan)
}

/// E-mail au compte actif et vérifié seulement. `Ok(false)` : pas d'adresse.
async fn envoyer_email(pool: &PgPool, smtp: &SmtpConfig, r: &AEnvoyer, message: &str) -> Result<bool, ()> {
    let dest: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT email, prenom FROM iam.utilisateur
          WHERE id = $1 AND etat::text = 'actif' AND email_verifie AND deleted_at IS NULL",
    )
    .bind(r.membre_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    let Some((email, prenom)) = dest else { return Ok(false) };
    let html = corps_email(smtp, prenom.as_deref(), r, message);
    let resultat = crate::email::envoyer_html(smtp, &email, &format!("{} - AfricanS", r.titre), html).await;
    let erreur = resultat.as_ref().err().map(|e| format!("{e:?}"));
    let _ = sqlx::query(
        "UPDATE media_content.evenement_rappel SET email_at = NOW(), email_erreur = $3
          WHERE evenement_id = $1 AND membre_id = $2",
    )
    .bind(r.evenement_id)
    .bind(r.membre_id)
    .bind(&erreur)
    .execute(pool)
    .await;
    if erreur.is_some() { Err(()) } else { Ok(true) }
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn corps_email(smtp: &SmtpConfig, prenom: Option<&str>, r: &AEnvoyer, message: &str) -> String {
    let base = smtp.frontend_url.trim_end_matches('/');
    let lien = format!("{base}/evenements/{}", r.evenement_id);
    let desabonnement = format!("{base}/evenements/desabonnement?jeton={}", r.jeton);
    let bouton = match r.suivi.as_deref() {
        Some("africalive") => "Rejoindre le direct",
        _ => "Voir l'événement",
    };
    let salut = prenom.map(|p| format!("Bonjour {},", echapper(p))).unwrap_or_else(|| "Bonjour,".into());
    format!(
        r#"<!DOCTYPE html><html lang="fr"><body style="margin:0;background:#f4efe6;font-family:Arial,sans-serif;color:#2b1d14">
<table width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:24px">
<table width="560" cellpadding="0" cellspacing="0" style="background:#fffdf8;border:1px solid #e3d8c6;border-radius:8px;padding:28px">
<tr><td style="font-size:15px;line-height:1.5;padding-bottom:8px">{salut}</td></tr>
<tr><td style="font-size:18px;font-weight:bold;line-height:1.4;padding-bottom:20px">{message}</td></tr>
<tr><td><a href="{lien}" style="display:inline-block;background:#A74916;color:#ffffff;text-decoration:none;padding:12px 20px;border-radius:4px;font-weight:bold">{bouton}</a></td></tr>
<tr><td style="font-size:12px;color:#7a6a5a;padding-top:24px;line-height:1.5">Vous recevez cet e-mail parce que vous avez demandé à être prévenu de cet événement sur AfricanS.
<a href="{desabonnement}" style="color:#7a6a5a">Ne plus recevoir d'e-mail pour ce rappel</a>.</td></tr>
</table></td></tr></table></body></html>"#,
        message = echapper(message),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suivi_valide_et_lien() {
        assert!(valider_suivi(None, None).is_err());
        assert!(valider_suivi(Some("radio"), None).is_err());
        assert_eq!(valider_suivi(Some("sur_place"), Some("https://x.org")).unwrap(), (Some("sur_place".into()), None));
        assert_eq!(valider_suivi(Some("africalive"), None).unwrap(), (Some("africalive".into()), None));
        assert!(valider_suivi(Some("page"), None).is_err());
        assert!(valider_suivi(Some("page"), Some("http://facebook.com/e/1")).is_err());
        assert!(valider_suivi(Some("page"), Some("javascript:alert(1)")).is_err());
        assert!(valider_suivi(Some("page"), Some("https://localhost")).is_err());
        assert!(valider_suivi(Some("page"), Some("https://a.b@evil.com")).is_err());
        assert!(valider_suivi(Some("page"), Some("https://zoom.us/j/1 2")).is_err());
        assert_eq!(
            valider_suivi(Some("page"), Some(" https://www.facebook.com/events/123 ")).unwrap(),
            (Some("page".into()), Some("https://www.facebook.com/events/123".into()))
        );
    }
}
