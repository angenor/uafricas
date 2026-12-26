//! Goodways : règles et nouvelles (`Bouillons/goodways-v1`, migration 101).
//!
//! Une reprise devient publique après la première réponse « Oui, ça tient ».
//! Les nouvelles se prennent à 30, 90 et 365 jours : un courriel et une cloche,
//! une seule relance par échéance. La tournée marque la ligne AVANT d'envoyer
//! (`INSERT … ON CONFLICT DO NOTHING`, `UPDATE … WHERE relancee_le IS NULL`) :
//! deux tournées ne peuvent pas écrire deux fois.
//!
//! Le lien du courriel est signé (HMAC de l'identifiant) : il répond pour une
//! seule nouvelle, une seule fois, et n'ouvre aucun compte.

use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use ring::hmac;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::models::notification;

/// Adresse de la page.
pub const PAGE: &str = "/universite/gouvernance/goodways";
/// Une pratique que tout le monde peut lire (alias `b`).
pub const PUBLIEE: &str = "b.type_pratique = 'bonne' AND b.etat = 'publie' AND b.deleted_at IS NULL";
/// Une branche visible de tous (alias `r`).
pub const BRANCHE_PUBLIQUE: &str = "r.publique_le IS NOT NULL AND r.retiree_le IS NULL";

pub const THEMES: [&str; 20] = [
    "sante", "alim", "ecole", "agri", "eau", "corruption", "argent", "services", "paix", "infra", "environnement", "dechets",
    "emploi", "numerique", "valeurs", "femmes", "savoirs", "tourisme", "retour", "afro",
];

pub const RECIT_MIN: usize = 15;
pub const RECIT_MAX: usize = 500;

/// On relance une fois, ce délai après le premier courriel…
const RELANCE_JOURS: i32 = 7;
/// …et le lien répond encore ce délai après le dernier envoi.
pub const LIEN_JOURS: i32 = 30;
const CADENCE_SECONDES: u64 = 900;
/// Une tournée n'écrit pas à plus de monde que cela : le reste part à la suivante.
const LOT: i64 = 200;

/// Catégorie historique (CHECK de la migration 72) où le fil range un thème.
pub fn categorie_du_theme(theme: Option<&str>) -> &'static str {
    match theme {
        Some("sante" | "alim") => "sante",
        Some("ecole" | "savoirs") => "education",
        Some("agri" | "eau" | "environnement" | "dechets") => "environnement",
        Some("corruption" | "argent") => "transparence",
        Some("services") => "service_public_exemplaire",
        Some("paix" | "valeurs") => "civisme",
        Some("infra" | "emploi" | "numerique" | "tourisme") => "innovation_sociale",
        Some("femmes" | "retour" | "afro") => "solidarite",
        _ => "autre",
    }
}

/// Titre d'un récit, le temps que l'équipe en donne un meilleur : sa première phrase, 90 caractères au plus.
pub fn titre_du_recit(recit: &str) -> String {
    let phrase = recit.split(['.', '!', '?', '\n']).map(str::trim).find(|p| p.chars().count() >= 8).unwrap_or(recit.trim());
    if phrase.chars().count() <= 90 {
        return phrase.to_string();
    }
    let court: String = phrase.chars().take(89).collect();
    let coupe = court.rfind(' ').filter(|i| *i > 40).unwrap_or(court.len());
    format!("{}…", court[..coupe].trim_end_matches([',', ';', ':', ' ']))
}

// ── Le lien signé ───────────────────────────────────────────────────────────

static CLE: LazyLock<hmac::Key> = LazyLock::new(|| {
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET est requis");
    hmac::Key::new(hmac::HMAC_SHA256, format!("goodways-nouvelle:{secret}").as_bytes())
});

pub fn signer(nouvelle: Uuid) -> String {
    hmac::sign(&CLE, nouvelle.as_bytes()).as_ref().iter().map(|o| format!("{o:02x}")).collect()
}

pub fn signature_valide(nouvelle: Uuid, cle: &str) -> bool {
    if cle.len() != 64 || !cle.is_ascii() {
        return false;
    }
    let octets: Option<Vec<u8>> = (0..32).map(|i| u8::from_str_radix(&cle[2 * i..2 * i + 2], 16).ok()).collect();
    octets.is_some_and(|o| hmac::verify(&CLE, nouvelle.as_bytes(), &o).is_ok())
}

// ── La tournée ──────────────────────────────────────────────────────────────

#[derive(Debug, Default, PartialEq)]
pub struct Bilan {
    pub cloches: usize,
    pub courriels: usize,
    pub echecs: usize,
}

#[derive(sqlx::FromRow)]
struct ADemander {
    id: Uuid,
    membre_id: Uuid,
    ville: String,
    titre: String,
    echeance: i16,
}

pub fn demarrer(pool: PgPool, smtp: SmtpConfig) {
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        loop {
            intervalle.tick().await;
            match tournee(&pool, &smtp, Utc::now()).await {
                Ok(b) if b.cloches > 0 => log::info!("Nouvelles Goodways : {b:?}"),
                Ok(_) => {}
                Err(e) => log::error!("Nouvelles Goodways : tournée en échec : {e}"),
            }
        }
    });
}

/// Une reprise à qui l'on peut encore écrire (alias `r`, pratique `b`).
const SUIVIE: &str = "r.retiree_le IS NULL AND NOT r.sans_courriel AND b.etat = 'publie' AND b.deleted_at IS NULL
      AND NOT EXISTS (SELECT 1 FROM governance.goodways_nouvelle s WHERE s.reprise_id = r.id AND s.reponse = 'stop')";

pub async fn tournee(pool: &PgPool, smtp: &SmtpConfig, maintenant: DateTime<Utc>) -> Result<Bilan, sqlx::Error> {
    // Une échéance dépassée par la suivante ne se demande plus : une seule question à la fois.
    let premieres: Vec<ADemander> = sqlx::query_as(&format!(
        "WITH dues AS (
            SELECT DISTINCT ON (r.id) r.id AS reprise_id, r.membre_id, r.ville, b.titre, e.j AS echeance
              FROM governance.goodways_reprise r
              JOIN governance.bad_habit b ON b.id = r.pratique_id
              CROSS JOIN (VALUES (30), (90), (365)) e(j)
             WHERE {SUIVIE} AND r.created_at + make_interval(days => e.j) <= $1
             ORDER BY r.id, e.j DESC
        ), choix AS (
            SELECT d.* FROM dues d
             WHERE NOT EXISTS (SELECT 1 FROM governance.goodways_nouvelle n WHERE n.reprise_id = d.reprise_id AND n.echeance = d.echeance)
             LIMIT {LOT}
        ), ecrites AS (
            INSERT INTO governance.goodways_nouvelle (reprise_id, echeance, envoyee_le)
            SELECT reprise_id, echeance, $1 FROM choix
            ON CONFLICT (reprise_id, echeance) DO NOTHING
            RETURNING id, reprise_id, echeance
        )
        SELECT w.id, c.membre_id, c.ville, c.titre, w.echeance FROM ecrites w JOIN choix c ON c.reprise_id = w.reprise_id"
    ))
    .bind(maintenant)
    .fetch_all(pool)
    .await?;

    let relances: Vec<ADemander> = sqlx::query_as(&format!(
        "UPDATE governance.goodways_nouvelle n SET relancee_le = $1
           FROM governance.goodways_reprise r, governance.bad_habit b
          WHERE n.id IN (SELECT x.id FROM governance.goodways_nouvelle x
                          WHERE x.reponse IS NULL AND x.relancee_le IS NULL
                            AND x.envoyee_le <= $1 - make_interval(days => {RELANCE_JOURS})
                            AND x.envoyee_le >  $1 - make_interval(days => {LIEN_JOURS})
                          ORDER BY x.envoyee_le LIMIT {LOT})
            AND n.relancee_le IS NULL AND n.reponse IS NULL
            AND r.id = n.reprise_id AND b.id = r.pratique_id AND {SUIVIE}
            AND NOT EXISTS (SELECT 1 FROM governance.goodways_nouvelle p WHERE p.reprise_id = r.id AND p.echeance > n.echeance)
        RETURNING n.id, r.membre_id, r.ville, b.titre, n.echeance"
    ))
    .bind(maintenant)
    .fetch_all(pool)
    .await?;

    let mut bilan = Bilan::default();
    for (n, relance) in premieres.iter().map(|n| (n, false)).chain(relances.iter().map(|n| (n, true))) {
        let message = format!("À {}, ça tient ? Donnez des nouvelles de « {} ».", n.ville, n.titre);
        let lien = format!("{PAGE}?vue=suivi&nouvelle={}", n.id);
        notification::creer_notification(pool, n.membre_id, "goodways.nouvelle", &message, Some(&lien)).await;
        bilan.cloches += 1;
        match envoyer(pool, smtp, n, relance).await {
            Ok(true) => bilan.courriels += 1,
            Ok(false) => {}
            Err(()) => bilan.echecs += 1,
        }
    }
    Ok(bilan)
}

/// Ces courriels font partie de l'engagement, annoncés au moment où le membre
/// s'engage : ils partent sans autre réglage, au compte actif et vérifié, et
/// portent « Ne plus me demander ».
async fn envoyer(pool: &PgPool, smtp: &SmtpConfig, n: &ADemander, relance: bool) -> Result<bool, ()> {
    let dest: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT email, prenom FROM iam.utilisateur
          WHERE id = $1 AND etat::text = 'actif' AND email_verifie AND deleted_at IS NULL",
    )
    .bind(n.membre_id)
    .fetch_optional(pool)
    .await
    .map_err(|_| ())?;
    let Some((email, prenom)) = dest else { return Ok(false) };
    let sujet = format!("À {}, ça tient ? - Goodways, AfricanS", n.ville);
    match crate::email::envoyer_html(smtp, &email, &sujet, corps(smtp, prenom.as_deref(), n, relance)).await {
        Ok(_) => Ok(true),
        Err(e) => {
            log::warn!("Nouvelles Goodways : courriel {} non envoyé : {e:?}", n.id);
            Err(())
        }
    }
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn duree(echeance: i16) -> &'static str {
    match echeance {
        30 => "un mois",
        90 => "trois mois",
        _ => "un an",
    }
}

fn corps(smtp: &SmtpConfig, prenom: Option<&str>, n: &ADemander, relance: bool) -> String {
    let base = smtp.frontend_url.trim_end_matches('/');
    let lien = |suite: &str| format!("{base}{PAGE}?vue=suivi&amp;nouvelle={}&amp;cle={}&amp;{suite}", n.id, signer(n.id));
    let salut = prenom.map(|p| format!("Bonjour {},", echapper(p))).unwrap_or_else(|| "Bonjour,".into());
    let boutons: String = [("oui", "Oui, ça tient", "#1C8C1C"), ("dur", "C’est dur", "#A74916"), ("stop", "On a arrêté", "#4A4238")]
        .iter()
        .map(|(r, mot, fond)| {
            format!(
                r#"<a href="{}" style="display:block;margin:0 0 10px;background:{fond};color:#ffffff;text-decoration:none;text-align:center;padding:14px 20px;border-radius:8px;font-weight:bold;font-size:17px">{mot}</a>"#,
                lien(&format!("reponse={r}"))
            )
        })
        .collect();
    let debut = if relance { "Un petit rappel : vous" } else { "Vous" };
    format!(
        r#"<!DOCTYPE html><html lang="fr"><body style="margin:0;background:#F1EADC;font-family:Arial,sans-serif;color:#2A251E">
<table width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:24px">
<table width="560" cellpadding="0" cellspacing="0" style="background:#FFFDF8;border:1px solid #DDD1BB;border-radius:8px;padding:28px">
<tr><td style="font-size:16px;line-height:1.5;padding-bottom:8px">{salut}</td></tr>
<tr><td style="font-size:16px;line-height:1.5;padding-bottom:12px">{debut} avez repris « {titre} » il y a {duree}.</td></tr>
<tr><td style="font-size:24px;line-height:1.3;padding-bottom:18px;font-family:Georgia,serif">À {ville}, ça tient ?</td></tr>
<tr><td>{boutons}</td></tr>
<tr><td style="font-size:14px;color:#6E6352;padding-top:10px;line-height:1.5">Un clic suffit, sans vous reconnecter. Votre première réponse « Oui, ça tient » fait paraître votre branche sur l’arbre de l’idée.</td></tr>
<tr><td style="font-size:12px;color:#6E6352;padding-top:18px;line-height:1.5"><a href="{arret}" style="color:#6E6352">Ne plus me demander de nouvelles de cette reprise</a>.</td></tr>
</table></td></tr></table></body></html>"#,
        titre = echapper(&n.titre),
        ville = echapper(&n.ville),
        duree = duree(n.echeance),
        arret = lien("arret=1"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titre_tire_du_recit() {
        assert_eq!(titre_du_recit("Les grands lisent aux petits. Chaque samedi."), "Les grands lisent aux petits");
        assert_eq!(titre_du_recit("Oui. On plante un arbre par naissance !"), "On plante un arbre par naissance");
        let long = titre_du_recit(&"élève motivé ".repeat(20));
        assert!(long.chars().count() <= 90 && long.ends_with('…'));
        assert_eq!(titre_du_recit("court"), "court");
    }

    #[test]
    fn categorie_connue_pour_chaque_theme() {
        for t in THEMES {
            assert_ne!(categorie_du_theme(Some(t)), "autre", "{t}");
        }
        assert_eq!(categorie_du_theme(None), "autre");
    }

    #[test]
    fn un_lien_ne_vaut_que_pour_sa_nouvelle() {
        // SAFETY : test à un seul fil sur cette variable, posée avant la première lecture de CLE.
        if std::env::var("JWT_SECRET").is_err() {
            unsafe { std::env::set_var("JWT_SECRET", "essai") };
        }
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let cle = signer(a);
        assert!(signature_valide(a, &cle));
        assert!(!signature_valide(b, &cle));
        assert!(!signature_valide(a, &cle[..62]));
        assert!(!signature_valide(a, &"é".repeat(32)));
    }
}
