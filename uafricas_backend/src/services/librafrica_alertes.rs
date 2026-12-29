//! Librafrica : un titre arrive, ceux qui l'attendaient sont prévenus
//! (migration 108).
//!
//! Qui : ceux qui ont posé une question à laquelle il répond (même pays, même
//! domaine), ceux qui ont dit « Nous aussi », ceux qui ont réservé ce sujet,
//! et ceux qui suivent une recherche ou un pays. Une personne reçoit UN message
//! par titre, le plus précis. `livre.librafrica_annonce_le` est posé par un
//! seul `UPDATE … RETURNING`, avant tout envoi : un titre n'est annoncé qu'une
//! fois, même remis en ligne plus tard. Un accord incomplet ou un litige attend.

use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::handlers::librafrica::{en_ligne, Titre};
use crate::handlers::librafrica_depot::{echapper, PAGE};
use crate::models::notification::creer_notification;
use crate::services::librafrica::repond;

const CADENCE_SECONDES: u64 = 300;

pub fn demarrer(pool: PgPool, smtp: SmtpConfig) {
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        loop {
            intervalle.tick().await;
            match tournee(&pool, &smtp).await {
                Ok(n) if n > 0 => log::info!("Librafrica : {n} personnes prévenues d'un nouveau titre"),
                Ok(_) => {}
                Err(e) => log::error!("Librafrica, alertes : tournée en échec : {e}"),
            }
            if let Err(e) = crate::handlers::librafrica_reponse::tournee(&pool).await {
                log::error!("Librafrica, réponses privées : tournée en échec : {e}");
            }
            if let Err(e) = crate::handlers::librafrica_usages::relancer(&pool).await {
                log::error!("Librafrica, promesses : relance en échec : {e}");
            }
        }
    });
}

#[derive(sqlx::FromRow)]
struct Attente {
    membre: Uuid,
    pays: String,
    domaine: String,
    /// Vide : un sujet réservé sans question.
    texte: Option<String>,
}

pub async fn tournee(pool: &PgPool, smtp: &SmtpConfig) -> Result<usize, sqlx::Error> {
    let nouveaux: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE media_content.livre SET librafrica_annonce_le = NOW()
          WHERE librafrica_annonce_le IS NULL AND etat = 'publie' AND deleted_at IS NULL
            AND NOT media_content.librafrica_bloque(id)
            AND (media_content.librafrica_en_regle(id)
                 OR NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = livre.id))
          RETURNING id",
    )
    .fetch_all(pool)
    .await?;
    if nouveaux.is_empty() {
        return Ok(0);
    }
    let attentes: Vec<Attente> = sqlx::query_as(
        "SELECT q.membre_id AS membre, q.pays::TEXT AS pays, q.domaine, q.texte
           FROM media_content.librafrica_question q WHERE q.masquee_le IS NULL AND q.retiree_le IS NULL
         UNION ALL
         SELECT a.membre_id, q.pays::TEXT, q.domaine, q.texte
           FROM media_content.librafrica_question_aussi a JOIN media_content.librafrica_question q ON q.id = a.question_id
          WHERE q.masquee_le IS NULL AND q.retiree_le IS NULL
         UNION ALL
         SELECT s.membre_id, s.pays::TEXT, s.domaine, NULL
           FROM media_content.librafrica_sujet s WHERE s.rendu_le IS NULL AND s.jusqu_au > NOW()",
    )
    .fetch_all(pool)
    .await?;
    let alertes: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT membre_id, genre, valeur FROM media_content.librafrica_alerte ORDER BY genre DESC, created_at")
            .fetch_all(pool)
            .await?;
    let auteurs: HashMap<Uuid, Uuid> = sqlx::query_as::<_, (Uuid, Uuid)>("SELECT id, cree_par FROM media_content.livre WHERE id = ANY($1)")
        .bind(&nouveaux)
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();

    let mut n = 0;
    for t in en_ligne(pool).await?.into_iter().filter(|t| nouveaux.contains(&t.id)) {
        let lien = format!("{PAGE}?titre={}", t.reference());
        for (membre, message) in messages(&t, &attentes, &alertes) {
            if auteurs.get(&t.id) == Some(&membre) {
                continue;
            }
            creer_notification(pool, membre, "librafrica.arrivee", &message, Some(&lien)).await;
            envoyer(pool, smtp, membre, &message, &lien).await;
            n += 1;
        }
    }
    Ok(n)
}

fn messages(t: &Titre, attentes: &[Attente], alertes: &[(Uuid, String, String)]) -> HashMap<Uuid, String> {
    let nom = t.titre_court.as_deref().unwrap_or(&t.titre);
    let mut m = HashMap::new();
    for a in attentes {
        let communs = a.texte.as_deref().map_or(0, |q| t.mots_communs(q));
        if repond(&a.pays, &a.domaine, &t.territoires, t.domaine_cle.as_deref(), communs) {
            m.entry(a.membre).or_insert_with(|| match &a.texte {
                Some(q) => format!("Un travail parle peut-être de votre question « {q} » : « {nom} »."),
                None => format!("Un travail arrive sur le sujet que vous avez réservé : « {nom} »."),
            });
        }
    }
    for (membre, genre, valeur) in alertes {
        let bon = if genre == "pays" { t.territoires.contains(valeur) } else { t.repond_a(valeur) };
        if bon {
            m.entry(*membre).or_insert_with(|| {
                if genre == "pays" {
                    format!("Un titre arrive dans un pays que vous suivez : « {nom} ».")
                } else {
                    format!("Un titre arrive pour votre recherche « {valeur} » : « {nom} ».")
                }
            });
        }
    }
    m
}

/// L'e-mail suit le réglage « Recevoir aussi un e-mail » des notifications.
async fn envoyer(pool: &PgPool, smtp: &SmtpConfig, membre: Uuid, message: &str, lien: &str) {
    let vers: Option<String> = sqlx::query_scalar(
        "SELECT u.email FROM iam.utilisateur u
          WHERE u.id = $1 AND u.etat::text = 'actif' AND u.email_verifie AND u.deleted_at IS NULL
            AND COALESCE((SELECT g.courriel AND g.applications FROM social.reglage_notification g WHERE g.membre_id = u.id), FALSE)",
    )
    .bind(membre)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    let Some(vers) = vers else { return };
    let base = smtp.frontend_url.trim_end_matches('/');
    let html = format!(
        "<p>Bonjour,</p><p>{}</p><p><a href=\"{base}{lien}\">Voir le titre</a></p><p>L’équipe AfricanS</p>\
         <p><small><a href=\"{base}/notifications\">Régler mes notifications</a></small></p>",
        echapper(message)
    );
    if let Err(e) = crate::email::envoyer_html(smtp, &vers, "Librafrica : un titre arrive", html).await {
        log::warn!("Librafrica : alerte non envoyée : {e:?}");
    }
}
