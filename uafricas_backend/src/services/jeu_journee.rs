//! Journée d'un pays (feature 019, US1) : une fois par mois, un pays à
//! l'honneur ; ses épreuves rapportent un score multiplié le jour J.
//!
//! Le jour court de minuit à minuit UTC (heure d'Abidjan et de Dakar). Le
//! multiplicateur n'est défini qu'ici ([`multiplicateur_epreuve`]) : chaque
//! site qui crédite une bonne réponse l'appelle, aucun ne le recopie.

use chrono::{NaiveDate, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_evenement::*;
use crate::services::engagement;
use crate::services::jeu::{self as moteur, SERVABLE_SQL};

const FROM_JOURNEE: &str = "FROM jeu.journee_pays j JOIN shared.pays p ON p.id = j.pays_id";

pub fn aujourdhui() -> NaiveDate {
    Utc::now().date_naive()
}

pub fn phase(j: &JourneeRow) -> &'static str {
    let jour = aujourdhui();
    if j.jour > jour {
        "a_venir"
    } else if j.jour == jour {
        "aujourdhui"
    } else {
        "passee"
    }
}

/// Multiplicateur du score d'une bonne réponse à cette épreuve : celui de la
/// journée publiée du jour si l'épreuve porte sur son pays, sinon 1.
pub async fn multiplicateur_epreuve(conn: &mut PgConnection, epreuve_id: Uuid) -> Result<i32, sqlx::Error> {
    let m: Option<i16> = sqlx::query_scalar(
        "SELECT j.multiplicateur FROM jeu.journee_pays j
           JOIN jeu.epreuve e ON e.pays_id = j.pays_id
          WHERE e.id = $1 AND j.etat = 'publiee' AND j.jour = (NOW() AT TIME ZONE 'UTC')::date",
    )
    .bind(epreuve_id)
    .fetch_optional(conn)
    .await?;
    Ok(m.map_or(1, i32::from))
}

pub async fn charger(pool: &PgPool, id: Uuid) -> Result<Option<JourneeRow>, sqlx::Error> {
    sqlx::query_as::<_, JourneeRow>(&format!("SELECT {COLONNES_JOURNEE} {FROM_JOURNEE} WHERE j.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// La journée publiée du jour, s'il y en a une.
pub async fn du_jour(pool: &PgPool) -> Result<Option<JourneeRow>, sqlx::Error> {
    sqlx::query_as::<_, JourneeRow>(&format!(
        "SELECT {COLONNES_JOURNEE} {FROM_JOURNEE}
          WHERE j.etat = 'publiee' AND j.jour = (NOW() AT TIME ZONE 'UTC')::date"
    ))
    .fetch_optional(pool)
    .await
}

/// Les modules où l'on peut lancer une partie entière sur le pays. Les
/// épreuves dont la réponse est ce pays ne comptent pas : elles ne sont pas
/// tirées quand le pays est imposé (`moteur::composer_serie`).
async fn modules_jouables(pool: &PgPool, pays_id: Uuid) -> Result<Vec<ModuleJournee>, sqlx::Error> {
    let regles = moteur::charger_regles(pool).await?;
    let sans_reponse_pays = crate::services::jeu_tour::SANS_REPONSE_PAYS_SQL;
    sqlx::query_as::<_, ModuleJournee>(&format!(
        "SELECT mo.code, mo.libelle, mo.icone, COUNT(*) AS epreuves
           FROM jeu.module mo
           JOIN (SELECT e.id, e.module_code {SERVABLE_SQL} AND e.pays_id = $1 {sans_reponse_pays}) j ON j.module_code = mo.code
          WHERE mo.ouvert
          GROUP BY mo.code, mo.libelle, mo.icone, mo.ordre
         HAVING COUNT(*) >= $2
          ORDER BY mo.ordre"
    ))
    .bind(pays_id)
    .bind(i64::from(regles.taille_partie))
    .fetch_all(pool)
    .await
}

/// Membres qui ont répondu, ce jour-là, à une épreuve du pays.
const JOUEURS_SQL: &str = "FROM jeu.reponse r JOIN jeu.epreuve e ON e.id = r.epreuve_id
     WHERE e.pays_id = $1 AND r.issue <> 'injouable'
       AND r.created_at >= $2::date AT TIME ZONE 'UTC'
       AND r.created_at <  ($2::date + 1) AT TIME ZONE 'UTC'";

pub async fn detail(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<JourneeDetail, ApiErreur> {
    let j = charger(pool, id)
        .await?
        .filter(|j| j.etat == "publiee")
        .ok_or_else(|| ApiErreur::NonTrouve("Journée introuvable".into()))?;
    let modules = modules_jouables(pool, j.pays_id).await?;
    let concours = match j.concours_id {
        None => None,
        Some(cid) => sqlx::query_scalar::<_, String>("SELECT titre FROM jeu.concours WHERE id = $1 AND etat <> 'annule'")
            .bind(cid)
            .fetch_optional(pool)
            .await?
            .map(|titre| ConcoursBref { id: cid, titre }),
    };
    let joueurs: i64 = sqlx::query_scalar(&format!("SELECT COUNT(DISTINCT r.utilisateur_id) {JOUEURS_SQL}"))
        .bind(j.pays_id)
        .bind(j.jour)
        .fetch_one(pool)
        .await?;
    let j_ai_joue = match lecteur {
        None => false,
        Some(uid) => sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 {JOUEURS_SQL} AND r.utilisateur_id = $3)"))
            .bind(j.pays_id)
            .bind(j.jour)
            .bind(uid)
            .fetch_one(pool)
            .await?,
    };
    Ok(JourneeDetail { phase: phase(&j), journee: j, modules, concours, j_ai_joue, joueurs })
}

/// Journées publiées : la prochaine, celle du jour et les 6 dernières.
pub async fn lister(pool: &PgPool) -> Result<Vec<JourneeRow>, sqlx::Error> {
    sqlx::query_as::<_, JourneeRow>(&format!(
        "SELECT {COLONNES_JOURNEE} {FROM_JOURNEE}
          WHERE j.etat = 'publiee' AND j.jour >= (NOW() AT TIME ZONE 'UTC')::date - 200
          ORDER BY j.jour DESC LIMIT 12"
    ))
    .fetch_all(pool)
    .await
}

/// La carte du fil : la journée du jour, sinon celle de demain (annonce).
pub async fn carte(pool: &PgPool) -> Result<Option<CarteJournee>, sqlx::Error> {
    let j = sqlx::query_as::<_, JourneeRow>(&format!(
        "SELECT {COLONNES_JOURNEE} {FROM_JOURNEE}
          WHERE j.etat = 'publiee'
            AND j.jour BETWEEN (NOW() AT TIME ZONE 'UTC')::date AND (NOW() AT TIME ZONE 'UTC')::date + 1
          ORDER BY j.jour LIMIT 1"
    ))
    .fetch_optional(pool)
    .await?;
    Ok(j.map(|j| CarteJournee { phase: phase(&j), journee: j }))
}

/// Après une partie : si elle a touché une épreuve du pays de la journée du
/// jour, la journée compte pour la distinction, une fois (clé par journée).
pub async fn apres_partie(pool: &PgPool, utilisateur_id: Uuid, partie_id: Uuid) {
    let journee: Result<Option<Uuid>, sqlx::Error> = sqlx::query_scalar(
        "SELECT j.id FROM jeu.journee_pays j
          WHERE j.etat = 'publiee' AND j.jour = (NOW() AT TIME ZONE 'UTC')::date
            AND EXISTS (SELECT 1 FROM jeu.reponse r JOIN jeu.epreuve e ON e.id = r.epreuve_id
                         WHERE r.partie_id = $1 AND e.pays_id = j.pays_id AND r.issue <> 'injouable')",
    )
    .bind(partie_id)
    .fetch_optional(pool)
    .await;
    match journee {
        Ok(Some(jid)) => {
            engagement::attribuer(
                pool, utilisateur_id, "jeu_journee_pays", Some("journee_pays"), Some(jid),
                &format!("journee:{jid}:{utilisateur_id}"),
            )
            .await;
        }
        Ok(None) => {}
        Err(e) => log::error!("Journée d'un pays : distinction non évaluée pour {utilisateur_id} : {e}"),
    }
}
