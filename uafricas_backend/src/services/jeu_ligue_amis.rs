//! Ligues entre amis (feature 024) : le classement de la semaine entre un
//! membre et ses amis, et les ligues privées rejointes par code.
//!
//! Aucune montée ni descente : ce sont des comparaisons. Le score compté est
//! celui des ligues (score de jeu non annulé gagné pendant la semaine UTC),
//! calculé à la lecture.

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use rand::Rng;
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::services::jeu_ligue::{fin_de_semaine, semaine_de};

pub const MEMBRES_MAX: i64 = 50;
pub const LIGUES_MAX_PAR_MEMBRE: i64 = 10;
/// Sans 0, O, 1 ni I : un code se lit et se dicte sans ambiguïté.
const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[derive(Debug, Serialize)]
pub struct LigneAmi {
    pub rang: i32,
    pub utilisateur_id: Uuid,
    pub nom: String,
    pub pays: Option<String>,
    pub score: i64,
    pub moi: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassementSemaine {
    pub semaine: NaiveDate,
    pub fin_semaine: DateTime<Utc>,
    pub lignes: Vec<LigneAmi>,
}

#[derive(Debug, Serialize)]
pub struct ClassementAmis {
    /// Nombre d'amis (le membre exclu).
    pub amis: i64,
    pub en_cours: ClassementSemaine,
    pub precedente: ClassementSemaine,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct LiguePriveeResume {
    pub id: Uuid,
    pub nom: String,
    pub code: String,
    pub createur: bool,
    pub membres: i64,
}

#[derive(Debug, Serialize)]
pub struct Vainqueur {
    pub semaine: NaiveDate,
    pub nom: String,
    pub score: i64,
}

#[derive(Debug, Serialize)]
pub struct LiguePriveeDetail {
    pub id: Uuid,
    pub nom: String,
    pub code: String,
    pub createur: bool,
    pub en_cours: ClassementSemaine,
    pub precedente: ClassementSemaine,
    /// Vainqueurs des quatre dernières semaines closes (score > 0).
    pub vainqueurs: Vec<Vainqueur>,
}

/// Classement d'un ensemble de membres sur une semaine.
async fn classement(
    conn: &mut PgConnection,
    membres: &[Uuid],
    semaine: NaiveDate,
    lecteur: Uuid,
) -> Result<ClassementSemaine, sqlx::Error> {
    let debut = Utc.from_utc_datetime(&semaine.and_hms_opt(0, 0, 0).expect("minuit"));
    let fin = debut + Duration::days(7);
    let lignes: Vec<(Uuid, String, Option<String>, i64)> = sqlx::query_as(
        "SELECT u.id, TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')), pa.nom,
                COALESCE(SUM(g.montant), 0)::bigint
           FROM unnest($1::uuid[]) AS m(id)
           JOIN iam.utilisateur u ON u.id = m.id AND u.deleted_at IS NULL
           LEFT JOIN shared.pays pa ON pa.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
           LEFT JOIN jeu.gain g ON g.utilisateur_id = u.id AND g.annule_at IS NULL
                 AND g.created_at >= $2 AND g.created_at < $3
          GROUP BY u.id, u.prenom, u.nom, pa.nom
          ORDER BY 4 DESC, MAX(g.created_at) ASC NULLS LAST, 2",
    )
    .bind(membres)
    .bind(debut)
    .bind(fin)
    .fetch_all(conn)
    .await?;
    Ok(ClassementSemaine {
        semaine,
        fin_semaine: fin_de_semaine(semaine),
        lignes: lignes
            .into_iter()
            .enumerate()
            .map(|(i, (uid, nom, pays, score))| LigneAmi {
                rang: i as i32 + 1,
                utilisateur_id: uid,
                nom,
                pays,
                score,
                moi: uid == lecteur,
            })
            .collect(),
    })
}

/// Les amis d'un membre, sans ceux qu'un blocage sépare (dans un sens ou
/// dans l'autre).
async fn amis(conn: &mut PgConnection, uid: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END AS ami
           FROM social.amitie a
          WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1)
            AND NOT EXISTS (
                SELECT 1 FROM social.blocage b
                 WHERE (b.bloqueur_id = $1 AND b.bloque_id IN (a.utilisateur_a_id, a.utilisateur_b_id))
                    OR (b.bloque_id = $1 AND b.bloqueur_id IN (a.utilisateur_a_id, a.utilisateur_b_id)))",
    )
    .bind(uid)
    .fetch_all(conn)
    .await
}

/// Le classement de la semaine entre le membre et ses amis.
pub async fn classement_amis(pool: &PgPool, uid: Uuid) -> Result<ClassementAmis, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let mut membres = amis(&mut conn, uid).await?;
    let nb_amis = membres.len() as i64;
    membres.push(uid);
    let semaine = semaine_de(Utc::now());
    Ok(ClassementAmis {
        amis: nb_amis,
        en_cours: classement(&mut conn, &membres, semaine, uid).await?,
        precedente: classement(&mut conn, &membres, semaine - Duration::days(7), uid).await?,
    })
}

// ─── Ligues privées ──────────────────────────────────────────────────────────

fn nouveau_code() -> String {
    let mut rng = rand::thread_rng();
    (0..6).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

/// Normalise un code saisi : majuscules, sans espaces ni tirets.
pub fn normaliser_code(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase()
}

fn controler_nom(nom: &str) -> Result<String, ApiErreur> {
    let nom = nom.trim().to_string();
    let n = nom.chars().count();
    if !(3..=40).contains(&n) {
        return Err(ApiErreur::Validation("Le nom d'une ligue compte de 3 à 40 caractères".into()));
    }
    Ok(nom)
}

async fn compter_mes_ligues(conn: &mut PgConnection, uid: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM jeu.membre_ligue_privee WHERE utilisateur_id = $1")
        .bind(uid)
        .fetch_one(conn)
        .await
}

pub async fn mes_ligues(pool: &PgPool, uid: Uuid) -> Result<Vec<LiguePriveeResume>, ApiErreur> {
    Ok(sqlx::query_as::<_, LiguePriveeResume>(
        "SELECT l.id, l.nom, l.code, l.createur_id = $1 AS createur,
                (SELECT COUNT(*) FROM jeu.membre_ligue_privee x WHERE x.ligue_id = l.id) AS membres
           FROM jeu.ligue_privee l
           JOIN jeu.membre_ligue_privee m ON m.ligue_id = l.id AND m.utilisateur_id = $1
          ORDER BY m.rejoint_at",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?)
}

pub async fn creer(pool: &PgPool, uid: Uuid, nom: &str) -> Result<Uuid, ApiErreur> {
    let nom = controler_nom(nom)?;
    let mut tx = pool.begin().await?;
    if compter_mes_ligues(&mut tx, uid).await? >= LIGUES_MAX_PAR_MEMBRE {
        return Err(ApiErreur::Conflit(format!(
            "Vous êtes déjà dans {LIGUES_MAX_PAR_MEMBRE} ligues : quittez-en une pour en créer une autre"
        )));
    }
    // Un code déjà pris est retiré au hasard ; quelques essais suffisent
    // largement (32⁶ ≈ un milliard de codes).
    let mut id = None;
    for _ in 0..5 {
        id = sqlx::query_scalar(
            "INSERT INTO jeu.ligue_privee (nom, code, createur_id) VALUES ($1, $2, $3)
             ON CONFLICT (code) DO NOTHING RETURNING id",
        )
        .bind(&nom)
        .bind(nouveau_code())
        .bind(uid)
        .fetch_optional(&mut *tx)
        .await?;
        if id.is_some() {
            break;
        }
    }
    let id: Uuid = id.ok_or_else(|| ApiErreur::Conflit("Code indisponible, réessayez".into()))?;
    sqlx::query("INSERT INTO jeu.membre_ligue_privee (ligue_id, utilisateur_id) VALUES ($1, $2)")
        .bind(id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn rejoindre(pool: &PgPool, uid: Uuid, code: &str) -> Result<Uuid, ApiErreur> {
    let code = normaliser_code(code);
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar("SELECT id FROM jeu.ligue_privee WHERE code = $1 FOR UPDATE")
        .bind(&code)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Aucune ligue ne porte ce code".into()))?;
    let deja: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.membre_ligue_privee WHERE ligue_id = $1 AND utilisateur_id = $2)",
    )
    .bind(id)
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    if deja {
        return Ok(id);
    }
    let effectif: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.membre_ligue_privee WHERE ligue_id = $1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if effectif >= MEMBRES_MAX {
        return Err(ApiErreur::Conflit(format!("Cette ligue est complète ({MEMBRES_MAX} membres)")));
    }
    if compter_mes_ligues(&mut tx, uid).await? >= LIGUES_MAX_PAR_MEMBRE {
        return Err(ApiErreur::Conflit(format!(
            "Vous êtes déjà dans {LIGUES_MAX_PAR_MEMBRE} ligues : quittez-en une pour rejoindre celle-ci"
        )));
    }
    sqlx::query("INSERT INTO jeu.membre_ligue_privee (ligue_id, utilisateur_id) VALUES ($1, $2)")
        .bind(id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}

/// Quitter une ligue. Si le créateur part, la ligue passe au plus ancien
/// membre ; si personne ne reste, elle disparaît.
pub async fn quitter(pool: &PgPool, uid: Uuid, id: Uuid) -> Result<(), ApiErreur> {
    let mut tx = pool.begin().await?;
    let createur: Option<Uuid> = sqlx::query_scalar("SELECT createur_id FROM jeu.ligue_privee WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let createur = createur.ok_or_else(|| ApiErreur::NonTrouve("Ligue introuvable".into()))?;
    let retire = sqlx::query("DELETE FROM jeu.membre_ligue_privee WHERE ligue_id = $1 AND utilisateur_id = $2")
        .bind(id)
        .bind(uid)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if retire == 0 {
        return Err(ApiErreur::NonTrouve("Vous n'êtes pas dans cette ligue".into()));
    }
    if createur == uid {
        let successeur: Option<Uuid> = sqlx::query_scalar(
            "SELECT utilisateur_id FROM jeu.membre_ligue_privee WHERE ligue_id = $1 ORDER BY rejoint_at LIMIT 1",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        match successeur {
            Some(s) => {
                sqlx::query("UPDATE jeu.ligue_privee SET createur_id = $2, updated_at = NOW() WHERE id = $1")
                    .bind(id)
                    .bind(s)
                    .execute(&mut *tx)
                    .await?;
            }
            None => {
                sqlx::query("DELETE FROM jeu.ligue_privee WHERE id = $1").bind(id).execute(&mut *tx).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Renommer, régénérer le code ou supprimer : réservé au créateur.
pub async fn modifier(
    pool: &PgPool,
    uid: Uuid,
    id: Uuid,
    nom: Option<&str>,
    nouveau_code_demande: bool,
) -> Result<(), ApiErreur> {
    let mut tx = pool.begin().await?;
    garde_createur(&mut tx, uid, id).await?;
    if let Some(nom) = nom {
        let nom = controler_nom(nom)?;
        sqlx::query("UPDATE jeu.ligue_privee SET nom = $2, updated_at = NOW() WHERE id = $1")
            .bind(id)
            .bind(nom)
            .execute(&mut *tx)
            .await?;
    }
    if nouveau_code_demande {
        let mut fait = false;
        for _ in 0..5 {
            let r = sqlx::query(
                "UPDATE jeu.ligue_privee SET code = $2, updated_at = NOW()
                  WHERE id = $1 AND NOT EXISTS (SELECT 1 FROM jeu.ligue_privee WHERE code = $2)",
            )
            .bind(id)
            .bind(nouveau_code())
            .execute(&mut *tx)
            .await?;
            if r.rows_affected() == 1 {
                fait = true;
                break;
            }
        }
        if !fait {
            return Err(ApiErreur::Conflit("Code indisponible, réessayez".into()));
        }
    }
    tx.commit().await?;
    Ok(())
}

pub async fn supprimer(pool: &PgPool, uid: Uuid, id: Uuid) -> Result<(), ApiErreur> {
    let mut tx = pool.begin().await?;
    garde_createur(&mut tx, uid, id).await?;
    sqlx::query("DELETE FROM jeu.ligue_privee WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

async fn garde_createur(conn: &mut PgConnection, uid: Uuid, id: Uuid) -> Result<(), ApiErreur> {
    let createur: Option<Uuid> = sqlx::query_scalar("SELECT createur_id FROM jeu.ligue_privee WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(conn)
        .await?;
    match createur {
        None => Err(ApiErreur::NonTrouve("Ligue introuvable".into())),
        Some(c) if c != uid => Err(ApiErreur::AccesInterdit("Seul le créateur de la ligue peut la modifier".into())),
        Some(_) => Ok(()),
    }
}

/// Détail d'une ligue, réservé à ses membres (404 sinon : on ne dit pas
/// qu'elle existe).
pub async fn detail(pool: &PgPool, uid: Uuid, id: Uuid) -> Result<LiguePriveeDetail, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let ligue: Option<(String, String, Uuid)> = sqlx::query_as(
        "SELECT l.nom, l.code, l.createur_id FROM jeu.ligue_privee l
          WHERE l.id = $1
            AND EXISTS (SELECT 1 FROM jeu.membre_ligue_privee m WHERE m.ligue_id = l.id AND m.utilisateur_id = $2)",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(&mut *conn)
    .await?;
    let (nom, code, createur) = ligue.ok_or_else(|| ApiErreur::NonTrouve("Ligue introuvable".into()))?;
    let membres: Vec<Uuid> = sqlx::query_scalar("SELECT utilisateur_id FROM jeu.membre_ligue_privee WHERE ligue_id = $1")
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;

    let semaine = semaine_de(Utc::now());
    let mut vainqueurs = Vec::new();
    for k in 1..=4 {
        let s = semaine - Duration::days(7 * k);
        let c = classement(&mut conn, &membres, s, uid).await?;
        if let Some(premier) = c.lignes.first().filter(|l| l.score > 0) {
            vainqueurs.push(Vainqueur { semaine: s, nom: premier.nom.clone(), score: premier.score });
        }
    }
    Ok(LiguePriveeDetail {
        id,
        nom,
        code,
        createur: createur == uid,
        en_cours: classement(&mut conn, &membres, semaine, uid).await?,
        precedente: classement(&mut conn, &membres, semaine - Duration::days(7), uid).await?,
        vainqueurs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_sans_ambiguite() {
        for _ in 0..200 {
            let c = nouveau_code();
            assert_eq!(c.len(), 6);
            assert!(!c.contains(['0', 'O', '1', 'I']), "{c}");
        }
        assert_eq!(normaliser_code(" ab-cd 23 "), "ABCD23");
    }
}
