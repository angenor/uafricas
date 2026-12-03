//! Ligues hebdomadaires, série d'activité et titres de module (feature 017).
//!
//! **Aucune tâche du lundi.** Un membre est placé dans une ligue à son premier
//! gain de score de la semaine (`placer`, appelée par `jeu::crediter`, l'unique
//! chemin des gains) ; le résultat de sa semaine précédente est calculé et
//! FIGÉ à ce moment-là (research R1, R2). Classements et zones se calculent à
//! la lecture (R3).

use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use sqlx::{Acquire, PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_ligue::*;
use crate::services::engagement;

pub const TAILLE_LIGUE: i64 = 30;
pub const DIVISION_MIN: i16 = 1;
pub const DIVISION_MAX: i16 = 5;
const NOM: &str = "TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, ''))";

/// Lundi de la semaine (temps universel) qui contient `instant`.
pub fn semaine_de(instant: DateTime<Utc>) -> NaiveDate {
    let jour = instant.date_naive();
    jour - Duration::days(i64::from(jour.weekday().num_days_from_monday()))
}

/// Fin de la semaine ouverte le lundi `semaine` : dimanche 23:59:59 UTC.
pub fn fin_de_semaine(semaine: NaiveDate) -> DateTime<Utc> {
    let lundi_suivant = (semaine + Duration::days(7)).and_hms_opt(0, 0, 0).expect("minuit");
    Utc.from_utc_datetime(&lundi_suivant) - Duration::seconds(1)
}

/// Zone d'un rang dans une ligue de `effectif` membres (research R3).
pub fn zone(rang: i32, effectif: i32, score: i64, division: i16) -> &'static str {
    let (montee, descente) = if effectif >= 20 { (7, 5) } else { ((effectif / 4).max(1), effectif / 6) };
    if rang <= montee && score > 0 && division < DIVISION_MAX {
        "montee"
    } else if rang > effectif - descente && division > DIVISION_MIN {
        "descente"
    } else {
        "maintien"
    }
}

/// Classement d'une ligue : score de jeu non annulé gagné pendant SA semaine ;
/// à égalité, le premier à avoir atteint son score passe devant.
async fn classement(
    conn: &mut PgConnection,
    ligue_id: Uuid,
    lecteur: Option<Uuid>,
) -> Result<(i16, Vec<LigneLigue>), sqlx::Error> {
    let division: i16 = sqlx::query_scalar("SELECT division_rang FROM jeu.ligue WHERE id = $1")
        .bind(ligue_id)
        .fetch_one(&mut *conn)
        .await?;
    let lignes: Vec<(Uuid, String, Option<String>, i64)> = sqlx::query_as(&format!(
        "SELECT m.utilisateur_id, {NOM}, pa.nom, COALESCE(SUM(g.montant), 0)::bigint
           FROM jeu.membre_ligue m
           JOIN jeu.ligue l ON l.id = m.ligue_id
           JOIN iam.utilisateur u ON u.id = m.utilisateur_id
           LEFT JOIN shared.pays pa ON pa.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
           LEFT JOIN jeu.gain g ON g.utilisateur_id = m.utilisateur_id AND g.annule_at IS NULL
                 AND g.created_at >= (l.semaine::timestamp AT TIME ZONE 'UTC')
                 AND g.created_at <  ((l.semaine + 7)::timestamp AT TIME ZONE 'UTC')
          WHERE m.ligue_id = $1
          GROUP BY m.utilisateur_id, u.prenom, u.nom, pa.nom, m.place_at
          ORDER BY 4 DESC, MAX(g.created_at) ASC NULLS LAST, m.place_at"
    ))
    .bind(ligue_id)
    .fetch_all(&mut *conn)
    .await?;

    let effectif = lignes.len() as i32;
    let classement = lignes
        .into_iter()
        .enumerate()
        .map(|(i, (uid, nom, pays, score))| {
            let rang = i as i32 + 1;
            LigneLigue {
                rang,
                utilisateur_id: uid,
                nom,
                pays,
                score,
                zone: zone(rang, effectif, score, division),
                moi: lecteur == Some(uid),
            }
        })
        .collect();
    Ok((division, classement))
}

/// Place le membre dans une ligue de la semaine courante s'il n'en a pas.
/// Sous un point de sauvegarde : un échec du placement n'annule jamais le gain
/// qui l'a déclenché.
pub async fn placer(conn: &mut PgConnection, utilisateur_id: Uuid) {
    let resultat = async {
        let mut sp = conn.begin().await?;
        placer_interne(&mut sp, utilisateur_id).await?;
        sp.commit().await
    }
    .await;
    if let Err(e) = resultat {
        log::error!("Ligue : placement impossible pour {utilisateur_id} : {e}");
    }
}

async fn placer_interne(conn: &mut PgConnection, uid: Uuid) -> Result<(), sqlx::Error> {
    let semaine = semaine_de(Utc::now());
    let deja: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.membre_ligue WHERE utilisateur_id = $1 AND semaine = $2)",
    )
    .bind(uid)
    .bind(semaine)
    .fetch_one(&mut *conn)
    .await?;
    if deja {
        return Ok(());
    }

    // Division : dernière semaine jouée, son résultat (figé ici), puis une
    // descente par semaine pleine sans activité (research R2).
    let derniere: Option<(Uuid, NaiveDate, i16, Option<String>)> = sqlx::query_as(
        "SELECT ligue_id, semaine, division_rang, resultat FROM jeu.membre_ligue
          WHERE utilisateur_id = $1 AND semaine < $2 ORDER BY semaine DESC LIMIT 1",
    )
    .bind(uid)
    .bind(semaine)
    .fetch_optional(&mut *conn)
    .await?;

    let division = match derniere {
        None => DIVISION_MIN,
        Some((ligue_id, s0, d0, fige)) => {
            let res = match fige {
                Some(r) => r,
                None => figer_resultat(conn, ligue_id, uid).await?.0,
            };
            let delta: i16 = match res.as_str() {
                "montee" => 1,
                "descente" => -1,
                _ => 0,
            };
            let absences = ((semaine - s0).num_days() / 7 - 1).max(0) as i16;
            (d0 + delta - absences).clamp(DIVISION_MIN, DIVISION_MAX)
        }
    };

    // Une ligue de cette division et de cette semaine qui a de la place ; à
    // défaut, une nouvelle. `SKIP LOCKED` : deux placements simultanés ne
    // s'attendent pas, au pire ils ouvrent chacun une ligue.
    let ligue: Option<Uuid> = sqlx::query_scalar(
        "SELECT l.id FROM jeu.ligue l
          WHERE l.semaine = $1 AND l.division_rang = $2
            AND (SELECT COUNT(*) FROM jeu.membre_ligue m WHERE m.ligue_id = l.id) < $3
          ORDER BY l.numero LIMIT 1 FOR UPDATE SKIP LOCKED",
    )
    .bind(semaine)
    .bind(division)
    .bind(TAILLE_LIGUE)
    .fetch_optional(&mut *conn)
    .await?;
    let ligue_id = match ligue {
        Some(id) => id,
        None => {
            sqlx::query_scalar(
                "INSERT INTO jeu.ligue (semaine, division_rang, numero)
                 SELECT $1, $2, COALESCE(MAX(numero), 0) + 1
                   FROM jeu.ligue WHERE semaine = $1 AND division_rang = $2
                 RETURNING id",
            )
            .bind(semaine)
            .bind(division)
            .fetch_one(&mut *conn)
            .await?
        }
    };

    sqlx::query(
        "INSERT INTO jeu.membre_ligue (ligue_id, utilisateur_id, semaine, division_rang)
         VALUES ($1, $2, $3, $4) ON CONFLICT (utilisateur_id, semaine) DO NOTHING",
    )
    .bind(ligue_id)
    .bind(uid)
    .bind(semaine)
    .bind(division)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Fige le résultat d'un membre dans une ligue close (montée, maintien,
/// descente) et le renvoie, avec son rang et l'effectif. La SEULE définition :
/// le placement de la semaine suivante et la tournée des notifications
/// (feature 024) passent par elle, et donnent donc le même résultat. Un
/// résultat déjà figé n'est jamais réécrit.
pub async fn figer_resultat(
    conn: &mut PgConnection,
    ligue_id: Uuid,
    uid: Uuid,
) -> Result<(String, i32, i32), sqlx::Error> {
    let (_, lignes) = classement(conn, ligue_id, None).await?;
    let effectif = lignes.len() as i32;
    let (zone, rang) = lignes
        .iter()
        .find(|l| l.utilisateur_id == uid)
        .map_or(("maintien", effectif), |l| (l.zone, l.rang));
    let fige: Option<String> = sqlx::query_scalar(
        "UPDATE jeu.membre_ligue SET resultat = COALESCE(resultat, $3)
          WHERE ligue_id = $1 AND utilisateur_id = $2
          RETURNING resultat",
    )
    .bind(ligue_id)
    .bind(uid)
    .bind(zone)
    .fetch_optional(&mut *conn)
    .await?;
    Ok((fige.unwrap_or_else(|| zone.to_string()), rang, effectif))
}

async fn division(conn: &mut PgConnection, rang: i16) -> Result<Division, sqlx::Error> {
    sqlx::query_as::<_, Division>("SELECT code, libelle, rang FROM jeu.division WHERE rang = $1")
        .bind(rang)
        .fetch_one(conn)
        .await
}

/// La ligue d'un membre et son classement (page de la ligue).
pub async fn ligue_detail(pool: &PgPool, ligue_id: Uuid, lecteur: Option<Uuid>) -> Result<LigueDetail, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let semaine: Option<NaiveDate> = sqlx::query_scalar("SELECT semaine FROM jeu.ligue WHERE id = $1")
        .bind(ligue_id)
        .fetch_optional(&mut *conn)
        .await?;
    let semaine = semaine.ok_or_else(|| ApiErreur::NonTrouve("Ligue introuvable".into()))?;
    let (rang_division, membres) = classement(&mut conn, ligue_id, lecteur).await?;
    Ok(LigueDetail {
        id: ligue_id,
        semaine,
        division: division(&mut conn, rang_division).await?,
        fin_semaine: fin_de_semaine(semaine),
        membres,
    })
}

/// Le tableau de bord du joueur : ligue en cours, semaine précédente, série.
/// Attribue au passage (idempotent) la distinction Kilimandjaro.
pub async fn tableau_joueur(pool: &PgPool, uid: Uuid) -> Result<TableauJoueur, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let semaine = semaine_de(Utc::now());

    let courante: Option<Uuid> = sqlx::query_scalar(
        "SELECT ligue_id FROM jeu.membre_ligue WHERE utilisateur_id = $1 AND semaine = $2",
    )
    .bind(uid)
    .bind(semaine)
    .fetch_optional(&mut *conn)
    .await?;
    let ligue = match courante {
        Some(ligue_id) => {
            let (d, lignes) = classement(&mut conn, ligue_id, Some(uid)).await?;
            let moi = lignes.iter().find(|l| l.moi);
            if d == DIVISION_MAX {
                engagement::attribuer(
                    pool, uid, "jeu_division_kilimandjaro", Some("ligue"), Some(ligue_id),
                    &format!("jeu:kilimandjaro:{uid}"),
                )
                .await;
            }
            Some(LigueEnCours {
                id: ligue_id,
                division: division(&mut conn, d).await?,
                rang: moi.map_or(0, |l| l.rang),
                effectif: lignes.len() as i32,
                score_semaine: moi.map_or(0, |l| l.score),
                zone: moi.map_or("maintien", |l| l.zone),
                fin_semaine: fin_de_semaine(semaine),
            })
        }
        None => None,
    };

    let precedente: Option<(Uuid, i16, Option<String>)> = sqlx::query_as(
        "SELECT ligue_id, division_rang, resultat FROM jeu.membre_ligue
          WHERE utilisateur_id = $1 AND semaine = $2",
    )
    .bind(uid)
    .bind(semaine - Duration::days(7))
    .fetch_optional(&mut *conn)
    .await?;
    let semaine_precedente = match precedente {
        Some((ligue_id, d, fige)) => {
            let (_, lignes) = classement(&mut conn, ligue_id, Some(uid)).await?;
            let moi = lignes.iter().find(|l| l.moi);
            Some(SemainePrecedente {
                division: division(&mut conn, d).await?.libelle,
                rang: moi.map_or(0, |l| l.rang),
                resultat: fige.unwrap_or_else(|| moi.map_or("maintien", |l| l.zone).to_string()),
            })
        }
        None => None,
    };

    let ligne: Option<(i16, i16, i16, Option<NaiveDate>)> = sqlx::query_as(
        "SELECT serie_activite, serie_activite_max, gels, dernier_jour_activite
           FROM jeu.joueur WHERE utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_optional(&mut *conn)
    .await?;
    let aujourdhui = Utc::now().date_naive();
    let serie = match ligne {
        Some((jours, meilleure, gels, Some(der))) => {
            // Une série que les gels ne peuvent plus sauver est déjà rompue :
            // l'afficher intacte jusqu'à la prochaine activité tromperait.
            let manques = (aujourdhui - der).num_days() - 1;
            let vivante = manques <= i64::from(gels);
            SerieJoueur {
                jours: if vivante { i32::from(jours) } else { 0 },
                meilleure: i32::from(meilleure),
                gels,
                joue_aujourdhui: der == aujourdhui,
            }
        }
        Some((_, meilleure, gels, None)) => {
            SerieJoueur { jours: 0, meilleure: i32::from(meilleure), gels, joue_aujourdhui: false }
        }
        None => SerieJoueur { jours: 0, meilleure: 0, gels: 0, joue_aujourdhui: false },
    };

    Ok(TableauJoueur { ligue, semaine_precedente, serie, griot: None })
}

// ─── Titres de module (research R5) ──────────────────────────────────────────

pub async fn titres_module(pool: &PgPool, code: &str) -> Result<TitresModule, sqlx::Error> {
    let champion = sqlx::query_as::<_, Champion>(&format!(
        "SELECT g.utilisateur_id, {NOM} AS nom, SUM(g.montant)::bigint AS score
           FROM jeu.gain g JOIN iam.utilisateur u ON u.id = g.utilisateur_id AND u.deleted_at IS NULL
          WHERE g.module_code = $1 AND g.annule_at IS NULL AND g.created_at > NOW() - INTERVAL '90 days'
          GROUP BY g.utilisateur_id, u.prenom, u.nom
          ORDER BY 3 DESC, MAX(g.created_at) ASC LIMIT 1"
    ))
    .bind(code)
    .fetch_optional(pool)
    .await?;
    let legende = sqlx::query_as::<_, Legende>(&format!(
        "SELECT r.utilisateur_id, {NOM} AS nom, COUNT(DISTINCT r.created_at::date)::bigint AS jours
           FROM jeu.reponse r
           JOIN jeu.epreuve e ON e.id = r.epreuve_id
           JOIN iam.utilisateur u ON u.id = r.utilisateur_id AND u.deleted_at IS NULL
          WHERE e.module_code = $1 AND r.created_at > NOW() - INTERVAL '90 days'
          GROUP BY r.utilisateur_id, u.prenom, u.nom
          ORDER BY 3 DESC, MIN(r.created_at) ASC LIMIT 1"
    ))
    .bind(code)
    .fetch_optional(pool)
    .await?;
    Ok(TitresModule { champion, legende })
}

/// Les titres qu'un membre détient aujourd'hui, pour son profil.
pub async fn titres_membre(pool: &PgPool, uid: Uuid) -> Result<Vec<TitreMembre>, sqlx::Error> {
    let modules: Vec<(String, String)> =
        sqlx::query_as("SELECT code, libelle FROM jeu.module WHERE ouvert ORDER BY code")
            .fetch_all(pool)
            .await?;
    let mut titres = Vec::new();
    for (code, libelle) in modules {
        let t = titres_module(pool, &code).await?;
        if t.champion.as_ref().is_some_and(|c| c.utilisateur_id == uid) {
            titres.push(TitreMembre { titre: "champion", module: Some(code.clone()), libelle: format!("Champion {libelle}") });
        }
        if t.legende.as_ref().is_some_and(|l| l.utilisateur_id == uid) {
            titres.push(TitreMembre { titre: "legende", module: Some(code), libelle: format!("Légende locale {libelle}") });
        }
    }
    Ok(titres)
}
