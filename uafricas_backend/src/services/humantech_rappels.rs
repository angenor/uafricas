//! Humantech : rappels avant une rencontre acceptée (migration 96a).
//!
//! Deux rappels, aux DEUX personnes : la veille (24 h avant) et 15 minutes
//! avant. Chacun part une seule fois : la tournée pose `rappel_veille_at`
//! ou `rappel_at` par un seul `UPDATE … WHERE … IS NULL RETURNING`, AVANT
//! d'envoyer quoi que ce soit (même règle que `evenement_rappels`).
//!
//! La cloche part d'office. L'e-mail suit le réglage « Recevoir aussi un
//! e-mail » des notifications (famille « applications »), pour un compte
//! actif et vérifié seulement. Une rencontre acceptée moins d'une heure
//! avant n'a pas de rappel de la veille, seulement celui du quart d'heure.
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::handlers::humantech::ESPACE_MEMBRE;
use crate::models::notification;

/// Le rappel de la veille part dans les 24 h qui précèdent…
const VEILLE_HEURES: i32 = 24;
/// …mais pas s'il reste moins d'une heure : celui du quart d'heure suffit.
const VEILLE_PLANCHER_MINUTES: i32 = 60;
/// Le dernier rappel part 15 minutes avant le début.
const AVANCE_MINUTES: i32 = 15;
/// Passé ce délai après le début, un rappel non envoyé ne part plus.
const RETARD_TOLERE_MINUTES: i32 = 5;
const CADENCE_SECONDES: u64 = 60;

/// Formats tenus en ligne : la salle de visio leur est ouverte.
pub const FORMATS_EN_LIGNE: [&str; 2] = ["En visio", "Veillée en direct"];
/// La salle ouvre ce délai avant le début…
pub const SALLE_AVANT_MINUTES: i64 = 10;
/// …et ferme ce délai après la fin prévue.
pub const SALLE_APRES_MINUTES: i64 = 30;

#[derive(Debug, Default, PartialEq)]
pub struct Bilan {
    pub cloches: usize,
    pub emails: usize,
    pub echecs: usize,
}

#[derive(sqlx::FromRow)]
struct ARappeler {
    id: Uuid,
    bibliotheque_id: Uuid,
    demandeur_id: Uuid,
    sujet: String,
    format: String,
    heure: String,
    fuseau: String,
    debut_at: DateTime<Utc>,
}

pub fn demarrer(pool: PgPool, smtp: SmtpConfig) {
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        loop {
            intervalle.tick().await;
            match tournee(&pool, &smtp, Utc::now()).await {
                Ok(b) if b.cloches > 0 => log::info!("Rappels Humantech : {b:?}"),
                Ok(_) => {}
                Err(e) => log::error!("Rappels Humantech : tournée en échec : {e}"),
            }
        }
    });
}

const RETOUR: &str = "RETURNING r.id, r.bibliotheque_id, r.demandeur_id, r.sujet, r.format,
                      to_char(r.heure, 'HH24:MI') AS heure, r.fuseau, r.debut_at";

/// Une tournée. Rejouable : les deux colonnes font l'unicité.
pub async fn tournee(pool: &PgPool, smtp: &SmtpConfig, maintenant: DateTime<Utc>) -> Result<Bilan, sqlx::Error> {
    // Le quart d'heure d'abord : une rencontre qui y entre ne recevra plus
    // le rappel de la veille (il est marqué en même temps).
    let derniers: Vec<ARappeler> = sqlx::query_as(&format!(
        "UPDATE iam.humantech_rencontre r
            SET rappel_at = $1, rappel_veille_at = COALESCE(r.rappel_veille_at, $1)
          WHERE r.statut = 'acceptee' AND r.rappel_at IS NULL
            AND r.debut_at <= $1 + make_interval(mins => $2)
            AND r.debut_at >  $1 - make_interval(mins => $3)
        {RETOUR}"
    ))
    .bind(maintenant)
    .bind(AVANCE_MINUTES)
    .bind(RETARD_TOLERE_MINUTES)
    .fetch_all(pool)
    .await?;

    let veilles: Vec<ARappeler> = sqlx::query_as(&format!(
        "UPDATE iam.humantech_rencontre r SET rappel_veille_at = $1
          WHERE r.statut = 'acceptee' AND r.rappel_veille_at IS NULL
            AND r.debut_at <= $1 + make_interval(hours => $2)
            AND r.debut_at >  $1 + make_interval(mins => $3)
        {RETOUR}"
    ))
    .bind(maintenant)
    .bind(VEILLE_HEURES)
    .bind(VEILLE_PLANCHER_MINUTES)
    .fetch_all(pool)
    .await?;

    let mut bilan = Bilan::default();
    for (r, bientot) in derniers.iter().map(|r| (r, true)).chain(veilles.iter().map(|r| (r, false))) {
        for (moi, autre) in [(r.bibliotheque_id, r.demandeur_id), (r.demandeur_id, r.bibliotheque_id)] {
            let message = message_rappel(pool, r, autre, bientot, maintenant).await;
            notification::creer_notification_de(pool, moi, autre, "humantech.rencontre_rappel", &message, Some(ESPACE_MEMBRE)).await;
            bilan.cloches += 1;
            match envoyer_email(pool, smtp, moi, r, &message).await {
                Ok(true) => bilan.emails += 1,
                Ok(false) => {}
                Err(()) => bilan.echecs += 1,
            }
        }
    }
    Ok(bilan)
}

async fn nom(pool: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar::<_, String>("SELECT btrim(COALESCE(prenom, '') || ' ' || COALESCE(nom, '')) FROM iam.utilisateur WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "votre interlocuteur".into())
}

async fn message_rappel(pool: &PgPool, r: &ARappeler, autre: Uuid, bientot: bool, maintenant: DateTime<Utc>) -> String {
    let avec = nom(pool, autre).await;
    let quand = if bientot {
        let minutes = (r.debut_at - maintenant).num_minutes().max(0);
        if minutes == 0 { "commence maintenant".to_string() } else { format!("commence dans {minutes} min") }
    } else {
        format!("a lieu demain à {} ({})", r.heure, r.fuseau)
    };
    let mut message = format!("Votre rencontre avec {avec} sur « {} » {quand}.", r.sujet);
    if FORMATS_EN_LIGNE.contains(&r.format.as_str()) {
        message.push_str(" La salle de visio s'ouvre 10 minutes avant, depuis Mon espace Humantech.");
    }
    message
}

/// E-mail si le membre l'a demandé et que son compte est actif et vérifié.
/// `Ok(false)` : pas d'e-mail à envoyer.
async fn envoyer_email(pool: &PgPool, smtp: &SmtpConfig, membre: Uuid, r: &ARappeler, message: &str) -> Result<bool, ()> {
    let dest: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT u.email, u.prenom FROM iam.utilisateur u
          WHERE u.id = $1 AND u.etat::text = 'actif' AND u.email_verifie AND u.deleted_at IS NULL
            AND COALESCE((SELECT g.courriel AND g.applications FROM social.reglage_notification g
                           WHERE g.membre_id = u.id), FALSE)",
    )
    .bind(membre)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    let Some((email, prenom)) = dest else { return Ok(false) };
    let html = corps_email(smtp, prenom.as_deref(), message);
    match crate::email::envoyer_html(smtp, &email, &format!("Rencontre Humantech : {} - AfricanS", r.sujet), html).await {
        Ok(_) => Ok(true),
        Err(e) => {
            log::warn!("Rappels Humantech : e-mail de la rencontre {} non envoyé : {e:?}", r.id);
            Err(())
        }
    }
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn corps_email(smtp: &SmtpConfig, prenom: Option<&str>, message: &str) -> String {
    let base = smtp.frontend_url.trim_end_matches('/');
    let lien = format!("{base}{ESPACE_MEMBRE}");
    let reglages = format!("{base}/notifications");
    let salut = prenom.map(|p| format!("Bonjour {},", echapper(p))).unwrap_or_else(|| "Bonjour,".into());
    format!(
        r#"<!DOCTYPE html><html lang="fr"><body style="margin:0;background:#f4efe6;font-family:Arial,sans-serif;color:#2b1d14">
<table width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:24px">
<table width="560" cellpadding="0" cellspacing="0" style="background:#fffdf8;border:1px solid #e3d8c6;border-radius:8px;padding:28px">
<tr><td style="font-size:15px;line-height:1.5;padding-bottom:8px">{salut}</td></tr>
<tr><td style="font-size:18px;font-weight:bold;line-height:1.4;padding-bottom:20px">{message}</td></tr>
<tr><td><a href="{lien}" style="display:inline-block;background:#A74916;color:#ffffff;text-decoration:none;padding:12px 20px;border-radius:4px;font-weight:bold">Mon espace Humantech</a></td></tr>
<tr><td style="font-size:12px;color:#7a6a5a;padding-top:24px;line-height:1.5">Vous recevez cet e-mail parce que vous avez demandé à recevoir vos notifications par e-mail sur AfricanS.
<a href="{reglages}" style="color:#7a6a5a">Régler mes notifications</a>.</td></tr>
</table></td></tr></table></body></html>"#,
        message = echapper(message),
    )
}
