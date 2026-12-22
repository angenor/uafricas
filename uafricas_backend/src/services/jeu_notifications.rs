//! Notifications du jeu (feature 024) : résultat de ligue, série en danger,
//! matchs de tournoi, dans la cloche ET par e-mail.
//!
//! **La seule tâche de fond du jeu.** Le porteur du projet a choisi l'e-mail
//! en sachant qu'écrire à un membre qui ne revient pas exige une tournée
//! périodique (décision du 2026-12-03). Tout le reste du jeu reste résolu à la
//! lecture ; la tournée ne fait qu'appeler les mêmes résolutions.
//!
//! Trois règles :
//! 1. **Une clé, un envoi.** Chaque notification est d'abord inscrite dans
//!    `jeu.envoi_notification` (clé unique) ; seule l'inscription qui réussit
//!    envoie. Deux tournées, ou deux instances, n'écrivent jamais deux fois.
//! 2. **L'e-mail se mérite** : compte actif, adresse vérifiée, pas de
//!    désabonnement. Chaque e-mail porte son lien de désabonnement.
//! 3. **Un échec d'e-mail est noté, pas retenté** : la cloche a déjà reçu la
//!    notification.

use chrono::{Duration, Timelike, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::services::jeu_ligue::{figer_resultat, semaine_de};

/// Lots traités par tournée et par type : borne le temps d'une tournée.
const LOT: i64 = 500;
/// La série « en danger » ne s'annonce qu'en fin de journée UTC.
const HEURE_SERIE: u32 = 17;

#[derive(Debug, Default, serde::Serialize)]
pub struct BilanTournee {
    pub ligue: i64,
    pub serie: i64,
    pub tournoi: i64,
    pub emails: i64,
    pub emails_en_echec: i64,
}

struct Notification<'a> {
    cle: String,
    utilisateur_id: Uuid,
    /// `jeu_ligue`, `jeu_serie`, `jeu_tournoi`.
    type_: &'a str,
    titre: String,
    message: String,
    lien: String,
}

/// Démarre la tournée périodique. `JEU_TOURNEE_MINUTES` (15 par défaut) ;
/// 0 la désactive (une instance sur plusieurs, par exemple).
pub fn demarrer(pool: PgPool, smtp: SmtpConfig) {
    let minutes: u64 = std::env::var("JEU_TOURNEE_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(15);
    if minutes == 0 {
        log::info!("Notifications du jeu : tournée désactivée (JEU_TOURNEE_MINUTES=0)");
        return;
    }
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(minutes * 60));
        // La première tournée attend une minute : le serveur finit de démarrer.
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        loop {
            intervalle.tick().await;
            match tournee(&pool, &smtp).await {
                Ok(b) if b.ligue + b.serie + b.tournoi > 0 => log::info!("Notifications du jeu : {b:?}"),
                Ok(_) => {}
                Err(e) => log::error!("Notifications du jeu : tournée en échec : {e}"),
            }
        }
    });
}

/// Une tournée complète. Rejouable à volonté : les clés font l'idempotence.
pub async fn tournee(pool: &PgPool, smtp: &SmtpConfig) -> Result<BilanTournee, sqlx::Error> {
    let mut bilan = BilanTournee::default();
    let mut a_envoyer: Vec<Notification> = Vec::new();

    resultats_de_ligue(pool, &mut a_envoyer).await?;
    bilan.ligue = a_envoyer.len() as i64;
    series_en_danger(pool, &mut a_envoyer).await?;
    bilan.serie = a_envoyer.len() as i64 - bilan.ligue;
    let avant = a_envoyer.len() as i64;
    matchs_de_tournoi(pool, &mut a_envoyer).await?;
    bilan.tournoi = a_envoyer.len() as i64 - avant;

    for n in &a_envoyer {
        match publier(pool, smtp, n).await {
            Ok(Some(true)) => bilan.emails += 1,
            Ok(Some(false)) => bilan.emails_en_echec += 1,
            Ok(None) => {}
            Err(e) => log::error!("Notification {} : {e}", n.cle),
        }
    }
    Ok(bilan)
}

/// Résultat de la semaine qui vient de se clore, pour chaque membre placé.
async fn resultats_de_ligue(pool: &PgPool, sortie: &mut Vec<Notification<'_>>) -> Result<(), sqlx::Error> {
    let semaine = semaine_de(Utc::now()) - Duration::days(7);
    let membres: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT m.ligue_id, m.utilisateur_id FROM jeu.membre_ligue m
          WHERE m.semaine = $1
            AND NOT EXISTS (SELECT 1 FROM jeu.envoi_notification e
                             WHERE e.cle = 'ligue:' || m.utilisateur_id || ':' || $1::text)
          LIMIT $2",
    )
    .bind(semaine)
    .bind(LOT)
    .fetch_all(pool)
    .await?;

    for (ligue_id, uid) in membres {
        let mut conn = pool.acquire().await?;
        let (resultat, rang, effectif) = figer_resultat(&mut conn, ligue_id, uid).await?;
        let division: String = sqlx::query_scalar(
            "SELECT d.libelle FROM jeu.ligue l JOIN jeu.division d ON d.rang = l.division_rang WHERE l.id = $1",
        )
        .bind(ligue_id)
        .fetch_one(&mut *conn)
        .await?;
        let (titre, phrase) = match resultat.as_str() {
            "montee" => ("Vous montez de division !", format!("Vous finissez {rang}ᵉ sur {effectif} en ligue {division} : vous montez d'une division.")),
            "descente" => ("Votre ligue de la semaine", format!("Vous finissez {rang}ᵉ sur {effectif} en ligue {division} : vous descendez d'une division. Une bonne semaine suffit à remonter.")),
            _ => ("Votre ligue de la semaine", format!("Vous finissez {rang}ᵉ sur {effectif} en ligue {division} : vous restez dans votre division.")),
        };
        sortie.push(Notification {
            cle: format!("ligue:{uid}:{semaine}"),
            utilisateur_id: uid,
            type_: "jeu_ligue",
            titre: titre.to_string(),
            message: phrase,
            lien: "/activites/ligue".into(),
        });
    }
    Ok(())
}

/// Série d'activité d'au moins 3 jours, rien joué aujourd'hui, aucun gel en
/// réserve : elle s'arrête ce soir si le membre ne joue pas.
async fn series_en_danger(pool: &PgPool, sortie: &mut Vec<Notification<'_>>) -> Result<(), sqlx::Error> {
    let maintenant = Utc::now();
    if maintenant.hour() < HEURE_SERIE {
        return Ok(());
    }
    let aujourdhui = maintenant.date_naive();
    let membres: Vec<(Uuid, i16)> = sqlx::query_as(
        "SELECT j.utilisateur_id, j.serie_activite FROM jeu.joueur j
          WHERE j.serie_activite >= 3 AND j.gels = 0
            AND j.dernier_jour_activite = $1::date - 1
            AND NOT EXISTS (SELECT 1 FROM jeu.envoi_notification e
                             WHERE e.cle = 'serie:' || j.utilisateur_id || ':' || $1::text)
          LIMIT $2",
    )
    .bind(aujourdhui)
    .bind(LOT)
    .fetch_all(pool)
    .await?;
    for (uid, jours) in membres {
        sortie.push(Notification {
            cle: format!("serie:{uid}:{aujourdhui}"),
            utilisateur_id: uid,
            type_: "jeu_serie",
            titre: format!("Votre série de {jours} jours s'arrête ce soir"),
            message: format!(
                "Vous jouez depuis {jours} jours d'affilée. Une partie, un vote ou un défi aujourd'hui suffit à garder votre série."
            ),
            lien: "/activites".into(),
        });
    }
    Ok(())
}

/// Matchs de tournoi : l'auteur apprend que sa participation entre en match,
/// puis qu'elle gagne ou est éliminée. Les tableaux sont d'abord avancés par
/// la résolution habituelle.
async fn matchs_de_tournoi(pool: &PgPool, sortie: &mut Vec<Notification<'_>>) -> Result<(), sqlx::Error> {
    let tournois: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.concours
          WHERE mode = 'tournoi' AND etat = 'actif' AND vote_debut <= NOW()
            AND (tableau_fin_at IS NULL OR tableau_fin_at > NOW() - interval '2 days')",
    )
    .fetch_all(pool)
    .await?;
    for id in &tournois {
        if let Err(e) = crate::services::jeu_concours::resoudre_concours(pool, *id).await {
            log::error!("Tournée : tournoi {id} non résolu : {e:?}");
        }
    }
    if tournois.is_empty() {
        return Ok(());
    }

    // (match, concours, titre, tour, matchs du tour, participation, auteur, ouvert, vainqueur)
    #[allow(clippy::type_complexity)]
    let lignes: Vec<(Uuid, Uuid, String, i16, i64, Uuid, Uuid, bool, Option<Uuid>)> = sqlx::query_as(
        "SELECT m.id, c.id, c.titre, m.tour,
                (SELECT COUNT(*) FROM jeu.match_tournoi x WHERE x.concours_id = m.concours_id AND x.tour = m.tour),
                p.id, p.auteur_id, m.close_at IS NULL, m.vainqueur_id
           FROM jeu.match_tournoi m
           JOIN jeu.concours c ON c.id = m.concours_id
           JOIN jeu.participation p ON p.id IN (m.a_id, m.b_id)
          WHERE m.concours_id = ANY($1) AND m.ouvert_at IS NOT NULL
            AND m.a_id IS NOT NULL AND m.b_id IS NOT NULL
            AND (m.close_at IS NULL OR m.close_at > NOW() - interval '2 days')",
    )
    .bind(&tournois)
    .fetch_all(pool)
    .await?;

    for (match_id, concours_id, titre, _tour, matchs_du_tour, participation, auteur, ouvert, vainqueur) in lignes {
        let tour = crate::services::jeu_tournoi::libelle_tour(matchs_du_tour as usize).to_lowercase();
        let lien = format!("/activites/concours/{concours_id}");
        let (cle, titre_n, message) = if ouvert {
            (
                format!("tournoi:match:{match_id}:{auteur}"),
                format!("Votre participation joue en {tour}"),
                format!("Dans « {titre} », votre participation dispute son match de {tour}. Le vote est ouvert."),
            )
        } else if vainqueur == Some(participation) {
            (
                format!("tournoi:fin:{match_id}:{auteur}"),
                format!("Qualifiée en {tour} !"),
                format!("Dans « {titre} », votre participation remporte son match de {tour}."),
            )
        } else {
            (
                format!("tournoi:fin:{match_id}:{auteur}"),
                "Fin du parcours dans le tournoi".to_string(),
                format!("Dans « {titre} », votre participation s'arrête en {tour}. Bravo d'être allée jusque-là."),
            )
        };
        let deja: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM jeu.envoi_notification WHERE cle = $1)")
            .bind(&cle)
            .fetch_one(pool)
            .await?;
        if !deja {
            sortie.push(Notification { cle, utilisateur_id: auteur, type_: "jeu_tournoi", titre: titre_n, message, lien });
        }
    }
    Ok(())
}

/// Inscrit la notification (clé unique), l'écrit dans la cloche, puis envoie
/// l'e-mail s'il est permis. `None` : déjà envoyée, ou pas d'e-mail ;
/// `Some(true/false)` : e-mail envoyé ou en échec.
async fn publier(pool: &PgPool, smtp: &SmtpConfig, n: &Notification<'_>) -> Result<Option<bool>, sqlx::Error> {
    let inscrite = sqlx::query(
        "INSERT INTO jeu.envoi_notification (cle, utilisateur_id, type) VALUES ($1, $2, $3)
         ON CONFLICT (cle) DO NOTHING",
    )
    .bind(&n.cle)
    .bind(n.utilisateur_id)
    .bind(n.type_)
    .execute(pool)
    .await?
    .rows_affected()
        == 1;
    if !inscrite {
        return Ok(None);
    }

    crate::models::notification::creer_notification(
        pool,
        n.utilisateur_id,
        n.type_,
        &format!("{} — {}", n.titre, n.message),
        Some(&n.lien),
    )
    .await;

    // Destinataire : compte actif, adresse vérifiée, pas désabonné.
    let destinataire: Option<(String, Option<String>, Uuid)> = sqlx::query_as(
        "INSERT INTO jeu.preference_notification (utilisateur_id) VALUES ($1)
         ON CONFLICT (utilisateur_id) DO UPDATE SET utilisateur_id = EXCLUDED.utilisateur_id
         RETURNING (SELECT u.email FROM iam.utilisateur u
                     WHERE u.id = $1 AND u.etat::text = 'actif' AND u.email_verifie AND u.deleted_at IS NULL),
                   (SELECT u.prenom FROM iam.utilisateur u WHERE u.id = $1),
                   jeton_desabonnement",
    )
    .bind(n.utilisateur_id)
    .fetch_optional(pool)
    .await?
    .and_then(|(email, prenom, jeton): (Option<String>, Option<String>, Uuid)| email.map(|e| (e, prenom, jeton)));
    // « Recevoir aussi un e-mail » de la cloche (non coché par défaut) ET le
    // réglage propre au jeu : les deux doivent laisser passer.
    let emails_jeu: bool = sqlx::query_scalar(
        "SELECT p.emails_jeu AND COALESCE((SELECT r.courriel AND r.jeu FROM social.reglage_notification r
                                            WHERE r.membre_id = p.utilisateur_id), FALSE)
           FROM jeu.preference_notification p WHERE p.utilisateur_id = $1",
    )
        .bind(n.utilisateur_id)
        .fetch_one(pool)
        .await?;
    let Some((email, prenom, jeton)) = destinataire.filter(|_| emails_jeu) else {
        return Ok(None);
    };

    let html = corps_email(smtp, prenom.as_deref(), n, jeton);
    let resultat = crate::email::envoyer_html(smtp, &email, &format!("{} - AfricanS", n.titre), html).await;
    let ok = resultat.is_ok();
    sqlx::query("UPDATE jeu.envoi_notification SET email_at = NOW(), email_erreur = $2 WHERE cle = $1")
        .bind(&n.cle)
        .bind(resultat.err().map(|e| format!("{e:?}")))
        .execute(pool)
        .await?;
    Ok(Some(ok))
}

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn corps_email(smtp: &SmtpConfig, prenom: Option<&str>, n: &Notification<'_>, jeton: Uuid) -> String {
    let base = smtp.frontend_url.trim_end_matches('/');
    let lien = format!("{base}{}", n.lien);
    let desabonnement = format!("{base}/activites/desabonnement?jeton={jeton}");
    let salut = prenom.map(|p| format!("Bonjour {},", echapper(p))).unwrap_or_else(|| "Bonjour,".into());
    format!(
        r#"<!DOCTYPE html><html lang="fr"><body style="margin:0;background:#f5f5f5;font-family:Arial,sans-serif;color:#16161d">
<table width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:24px">
<table width="560" cellpadding="0" cellspacing="0" style="background:#ffffff;border-radius:12px;padding:28px">
<tr><td style="font-size:20px;font-weight:bold;color:#A74916;padding-bottom:12px">{titre}</td></tr>
<tr><td style="font-size:15px;line-height:1.5;padding-bottom:8px">{salut}</td></tr>
<tr><td style="font-size:15px;line-height:1.5;padding-bottom:20px">{message}</td></tr>
<tr><td><a href="{lien}" style="display:inline-block;background:#A74916;color:#ffffff;text-decoration:none;padding:12px 20px;border-radius:8px;font-weight:bold">Ouvrir les Activités</a></td></tr>
<tr><td style="font-size:12px;color:#8b8ba7;padding-top:24px;line-height:1.5">Vous recevez cet e-mail parce que vous jouez aux Activités d'AfricanS.
<a href="{desabonnement}" style="color:#8b8ba7">Ne plus recevoir les e-mails du jeu</a>.</td></tr>
</table></td></tr></table></body></html>"#,
        titre = echapper(&n.titre),
        message = echapper(&n.message),
    )
}
