//! Batailles photo « Qui l'emporte ? » (feature 016) : le cycle du roi de la
//! colline, le vote, la cote Elo et les fichiers des photos.
//!
//! **Aucune tâche de fond.** Toute lecture ou écriture qui touche une bataille
//! appelle d'abord `resoudre_bataille`, sur le modèle de `resoudre_duel` et
//! `resoudre_concours` : une manche échue est close par la première lecture qui
//! la voit, sous verrou de la ligne `jeu.bataille` (research R3). L'index
//! unique partiel `uq_manche_ouverte` en est la ceinture.

use chrono::Utc;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_bataille::*;
use crate::services::image_validation;
use crate::services::jeu as moteur;

/// Facteur de variation de la cote Elo (research R5) : une voix déplace de 12
/// points la cote de deux photos égales.
pub const K_ELO: f64 = 24.0;

/// Une photo est PRÉSENTABLE si l'administration ne l'a pas retirée et si sa
/// fiche d'origine, quand elle en a une, est encore visible. Même règle que
/// `SERVABLE_SQL`, sans l'empreinte : corriger le texte d'une recette ne retire
/// pas sa photo d'une bataille. S'emploie sur l'alias `p`.
pub const PRESENTABLE_SQL: &str = "(p.retiree_at IS NULL AND (p.type_source IS NULL OR COALESCE(
        (SELECT s.visible FROM jeu.v_source s
          WHERE s.type_source = p.type_source AND s.source_id = p.source_id), FALSE)))";

/// Nouvelle cote de A après une confrontation contre B. `score` vaut 1 si A
/// l'emporte, 0 sinon.
pub fn nouvelle_elo(ra: f64, rb: f64, score: f64) -> f64 {
    let attendu = 1.0 / (1.0 + 10f64.powf((rb - ra) / 400.0));
    ra + K_ELO * (score - attendu)
}

// ─── Lectures élémentaires ───────────────────────────────────────────────────

pub async fn charger_bataille(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<BatailleRow>, sqlx::Error> {
    sqlx::query_as::<_, BatailleRow>(&format!(
        "SELECT {COLONNES_BATAILLE} FROM jeu.bataille WHERE id = $1 AND deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn manche_ouverte(
    conn: &mut PgConnection,
    bataille_id: Uuid,
) -> Result<Option<MancheRow>, sqlx::Error> {
    sqlx::query_as::<_, MancheRow>(&format!(
        "SELECT {COLONNES_MANCHE} FROM jeu.manche_bataille WHERE bataille_id = $1 AND close_at IS NULL"
    ))
    .bind(bataille_id)
    .fetch_optional(conn)
    .await
}

pub async fn charger_photo(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<PhotoBatailleRow>, sqlx::Error> {
    sqlx::query_as::<_, PhotoBatailleRow>(&format!(
        "SELECT {COLONNES_PHOTO} FROM jeu.photo_bataille p WHERE p.id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn est_presentable(conn: &mut PgConnection, photo_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT {PRESENTABLE_SQL} FROM jeu.photo_bataille p WHERE p.id = $1"
    ))
    .bind(photo_id)
    .fetch_optional(conn)
    .await
    .map(|v: Option<bool>| v.unwrap_or(false))
}

/// Nombre de photos présentables d'une bataille (garde de la publication).
pub async fn compter_presentables(conn: &mut PgConnection, bataille_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM jeu.photo_bataille p WHERE p.bataille_id = $1 AND {PRESENTABLE_SQL}"
    ))
    .bind(bataille_id)
    .fetch_one(conn)
    .await
}

/// Le tenant courant quand aucune manche n'est ouverte : celui que la dernière
/// manche close a laissé en place, s'il est encore présentable.
async fn tenant_apres_derniere_manche(
    conn: &mut PgConnection,
    bataille_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let derniere: Option<MancheRow> = sqlx::query_as::<_, MancheRow>(&format!(
        "SELECT {COLONNES_MANCHE} FROM jeu.manche_bataille
          WHERE bataille_id = $1 AND close_at IS NOT NULL ORDER BY numero DESC LIMIT 1"
    ))
    .bind(bataille_id)
    .fetch_optional(&mut *conn)
    .await?;

    let Some(m) = derniere else { return Ok(None) };
    let candidats = match m.issue.as_deref() {
        Some("challenger") => [m.challenger_id, m.tenant_id],
        _ => [m.tenant_id, m.challenger_id],
    };
    for c in candidats {
        if est_presentable(conn, c).await? {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

// ─── Le cycle ────────────────────────────────────────────────────────────────

/// Fait avancer une bataille publiée jusqu'à l'instant présent : clôt la manche
/// échue (ou devenue impossible), ouvre la suivante, ou termine la bataille.
///
/// Lit d'abord sans verrou et ne verrouille que si une transition est due :
/// la plupart des lectures du fil ne prennent aucun verrou.
pub async fn resoudre_bataille(pool: &PgPool, bataille_id: Uuid) -> Result<(), sqlx::Error> {
    {
        let mut conn = pool.acquire().await?;
        let Some(b) = charger_bataille(&mut conn, bataille_id).await? else { return Ok(()) };
        if b.etat != "publiee" {
            return Ok(());
        }
        if let Some(m) = manche_ouverte(&mut conn, bataille_id).await? {
            let due = m.echeance_at <= Utc::now()
                || !est_presentable(&mut conn, m.tenant_id).await?
                || !est_presentable(&mut conn, m.challenger_id).await?;
            if !due {
                return Ok(());
            }
        }
    }

    let mut tx = pool.begin().await?;
    // Le verrou : deux lectures simultanées d'une manche échue ne la closent
    // qu'une fois, la seconde relisant l'état laissé par la première.
    let etat: Option<String> = sqlx::query_scalar(
        "SELECT etat FROM jeu.bataille WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(bataille_id)
    .fetch_optional(&mut *tx)
    .await?;
    if etat.as_deref() != Some("publiee") {
        tx.rollback().await?;
        return Ok(());
    }

    let tenant_suivant: Option<Uuid>;
    let ouverte = manche_ouverte(&mut tx, bataille_id).await?;
    if let Some(m) = ouverte {
        let tenant_ok = est_presentable(&mut tx, m.tenant_id).await?;
        let challenger_ok = est_presentable(&mut tx, m.challenger_id).await?;

        let (issue, gagnant) = if !tenant_ok || !challenger_ok {
            // Photo retirée ou fiche dépubliée en cours de manche : on annule,
            // sans victoire pour personne (FR-014).
            tenant_suivant = if tenant_ok {
                Some(m.tenant_id)
            } else if challenger_ok {
                Some(m.challenger_id)
            } else {
                None
            };
            ("annulee", None)
        } else if m.echeance_at <= Utc::now() {
            let (issue, gagnant) = if m.voix_tenant > m.voix_challenger {
                ("tenant", Some(m.tenant_id))
            } else if m.voix_challenger > m.voix_tenant {
                ("challenger", Some(m.challenger_id))
            } else if m.voix_tenant == 0 {
                ("sans_voix", None)
            } else {
                ("egalite", None)
            };
            // Égalité et absence de voix : le tenant reste, sans victoire (FR-007).
            tenant_suivant = Some(gagnant.unwrap_or(m.tenant_id));

            sqlx::query(
                "UPDATE jeu.photo_bataille SET manches_jouees = manches_jouees + 1
                  WHERE id = ANY($1)",
            )
            .bind(vec![m.tenant_id, m.challenger_id])
            .execute(&mut *tx)
            .await?;
            if let Some(g) = gagnant {
                let perdant = if g == m.tenant_id { m.challenger_id } else { m.tenant_id };
                sqlx::query(
                    "UPDATE jeu.photo_bataille
                        SET manches_gagnees = manches_gagnees + 1, serie = serie + 1
                      WHERE id = $1",
                )
                .bind(g)
                .execute(&mut *tx)
                .await?;
                sqlx::query("UPDATE jeu.photo_bataille SET serie = 0 WHERE id = $1")
                    .bind(perdant)
                    .execute(&mut *tx)
                    .await?;
            }
            (issue, gagnant)
        } else {
            // Une autre lecture a déjà fait la transition.
            tx.rollback().await?;
            return Ok(());
        };

        sqlx::query(
            "UPDATE jeu.manche_bataille SET close_at = NOW(), issue = $2, gagnant_id = $3 WHERE id = $1",
        )
        .bind(m.id)
        .bind(issue)
        .bind(gagnant)
        .execute(&mut *tx)
        .await?;
    } else {
        tenant_suivant = tenant_apres_derniere_manche(&mut tx, bataille_id).await?;
    }

    ouvrir_manche_suivante(&mut tx, bataille_id, tenant_suivant).await?;
    tx.commit().await?;
    Ok(())
}

/// Ouvre la manche suivante, ou termine la bataille quand la file est épuisée.
async fn ouvrir_manche_suivante(
    conn: &mut PgConnection,
    bataille_id: Uuid,
    tenant: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    let deja_jouee: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.manche_bataille WHERE bataille_id = $1)",
    )
    .bind(bataille_id)
    .fetch_one(&mut *conn)
    .await?;

    // Pas de tenant : première manche, ou tenant devenu impossible. La photo
    // présentable de plus petit rang prend la place.
    let tenant = match tenant {
        Some(t) => Some(t),
        None => sqlx::query_scalar(&format!(
            "SELECT p.id FROM jeu.photo_bataille p
              WHERE p.bataille_id = $1 AND {PRESENTABLE_SQL}
              ORDER BY p.a_concouru DESC, p.rang LIMIT 1"
        ))
        .bind(bataille_id)
        .fetch_optional(&mut *conn)
        .await?,
    };
    let Some(tenant) = tenant else { return Ok(()) };

    let challenger: Option<Uuid> = sqlx::query_scalar(&format!(
        "SELECT p.id FROM jeu.photo_bataille p
          WHERE p.bataille_id = $1 AND p.id <> $2 AND NOT p.a_concouru AND {PRESENTABLE_SQL}
          ORDER BY p.rang LIMIT 1"
    ))
    .bind(bataille_id)
    .bind(tenant)
    .fetch_optional(&mut *conn)
    .await?;

    let Some(challenger) = challenger else {
        // File épuisée : le tenant est sacré champion (FR-008). Une bataille
        // qui n'a jamais joué reste publiée, sans manche, jusqu'à l'ajout
        // d'une photo.
        if deja_jouee {
            sqlx::query(
                "UPDATE jeu.bataille
                    SET etat = 'terminee', terminee_at = NOW(), champion_id = $2, updated_at = NOW()
                  WHERE id = $1",
            )
            .bind(bataille_id)
            .bind(tenant)
            .execute(&mut *conn)
            .await?;
        }
        return Ok(());
    };

    sqlx::query(
        "INSERT INTO jeu.manche_bataille (bataille_id, numero, tenant_id, challenger_id, echeance_at)
         SELECT $1,
                COALESCE((SELECT MAX(numero) FROM jeu.manche_bataille WHERE bataille_id = $1), 0) + 1,
                $2, $3,
                NOW() + make_interval(hours => b.duree_manche_heures)
           FROM jeu.bataille b WHERE b.id = $1",
    )
    .bind(bataille_id)
    .bind(tenant)
    .bind(challenger)
    .execute(&mut *conn)
    .await?;

    sqlx::query("UPDATE jeu.photo_bataille SET a_concouru = TRUE WHERE id = ANY($1)")
        .bind(vec![tenant, challenger])
        .execute(&mut *conn)
        .await?;
    Ok(())
}

// ─── Le vote ─────────────────────────────────────────────────────────────────

pub enum IssueVote {
    /// Vote enregistré (ou déjà présent) : la carte à jour.
    Carte(CarteBataille),
    /// La manche n'est plus ouverte : son résultat, pour affichage.
    Close(Option<CarteResultatManche>),
}

/// Vote d'un membre actif (la garde est faite par le handler).
///
/// Idempotent : l'unicité `(manche_id, utilisateur_id)` ne laisse passer qu'une
/// voix, quel que soit le nombre de requêtes ; un second choix est ignoré.
pub async fn voter(
    pool: &PgPool,
    utilisateur_id: Uuid,
    bataille_id: Uuid,
    requete: &VoterRequest,
) -> Result<IssueVote, ApiErreur> {
    resoudre_bataille(pool, bataille_id).await?;

    let mut tx = pool.begin().await?;
    let bataille = charger_bataille(&mut tx, bataille_id)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Bataille introuvable".into()))?;
    if bataille.etat != "publiee" {
        return Err(ApiErreur::Conflit("Cette bataille n'est pas ouverte au vote".into()));
    }

    // Verrou de la manche : les voix d'une même manche, et donc les mises à
    // jour de cote de ses deux photos, sont sérialisées.
    let manche = sqlx::query_as::<_, MancheRow>(&format!(
        "SELECT {COLONNES_MANCHE} FROM jeu.manche_bataille
          WHERE id = $1 AND bataille_id = $2 FOR UPDATE"
    ))
    .bind(requete.manche_id)
    .bind(bataille_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Manche introuvable".into()))?;

    if manche.close_at.is_some() || manche.echeance_at <= Utc::now() {
        tx.rollback().await?;
        let resultat = carte_resultat_manche(pool, &bataille, manche.id).await?;
        return Ok(IssueVote::Close(resultat));
    }
    if requete.photo_id != manche.tenant_id && requete.photo_id != manche.challenger_id {
        return Err(ApiErreur::Validation("Cette photo ne participe pas à cette manche".into()));
    }

    // Compte créé après l'ouverture de la manche : voix enregistrée, jamais
    // comptée, sans le dire (R6).
    let (comptee, pays_id): (bool, Option<Uuid>) = sqlx::query_as(
        "SELECT created_at < $2, COALESCE(pays_origine_id, pays_residence_id)
           FROM iam.utilisateur WHERE id = $1",
    )
    .bind(utilisateur_id)
    .bind(manche.ouverte_at)
    .fetch_one(&mut *tx)
    .await?;

    let inseree: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO jeu.voix_bataille (manche_id, utilisateur_id, photo_id, comptee, pays_id)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (manche_id, utilisateur_id) DO NOTHING
         RETURNING id",
    )
    .bind(manche.id)
    .bind(utilisateur_id)
    .bind(requete.photo_id)
    .bind(comptee)
    .bind(pays_id)
    .fetch_optional(&mut *tx)
    .await?;

    if inseree.is_some() && comptee {
        let pour_tenant = requete.photo_id == manche.tenant_id;
        sqlx::query(
            "UPDATE jeu.manche_bataille
                SET voix_tenant = voix_tenant + $2::int, voix_challenger = voix_challenger + $3::int
              WHERE id = $1",
        )
        .bind(manche.id)
        .bind(i32::from(pour_tenant))
        .bind(i32::from(!pour_tenant))
        .execute(&mut *tx)
        .await?;

        let perdant = if pour_tenant { manche.challenger_id } else { manche.tenant_id };
        let (eg, ep): (f64, f64) = sqlx::query_as(
            "SELECT (SELECT elo FROM jeu.photo_bataille WHERE id = $1),
                    (SELECT elo FROM jeu.photo_bataille WHERE id = $2)",
        )
        .bind(requete.photo_id)
        .bind(perdant)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE jeu.photo_bataille SET elo = CASE id WHEN $1 THEN $3 ELSE $4 END
              WHERE id IN ($1, $2)",
        )
        .bind(requete.photo_id)
        .bind(perdant)
        .bind(nouvelle_elo(eg, ep, 1.0))
        .bind(nouvelle_elo(ep, eg, 0.0))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let manche = sqlx::query_as::<_, MancheRow>(&format!(
        "SELECT {COLONNES_MANCHE} FROM jeu.manche_bataille WHERE id = $1"
    ))
    .bind(manche.id)
    .fetch_one(pool)
    .await?;
    let carte = carte_bataille(pool, &bataille, &manche, Some(utilisateur_id), false).await?;
    Ok(IssueVote::Carte(carte))
}

// ─── Cartes ──────────────────────────────────────────────────────────────────

pub fn bref(b: &BatailleRow) -> BatailleBref {
    BatailleBref {
        id: b.id,
        titre: b.titre.clone(),
        question: b.question.clone(),
        projet_servi: b.projet_servi,
    }
}

async fn photo_carte(
    conn: &mut PgConnection,
    photo: &PhotoBatailleRow,
    grand: bool,
) -> Result<PhotoCarte, sqlx::Error> {
    let lien = moteur::lien_source(conn, photo.type_source.as_deref(), photo.source_id).await?;
    Ok(PhotoCarte {
        photo_id: photo.id,
        libelle: photo.libelle.clone(),
        vignette_url: photo.vignette_url.clone(),
        image_url: grand.then(|| photo.image_url.clone()),
        serie: photo.serie,
        lien_source: lien,
    })
}

async fn pays_majoritaire(
    conn: &mut PgConnection,
    manche_id: Uuid,
    photo_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT pa.nom FROM jeu.voix_bataille v JOIN shared.pays pa ON pa.id = v.pays_id
          WHERE v.manche_id = $1 AND v.photo_id = $2 AND v.comptee
          GROUP BY pa.id, pa.nom ORDER BY COUNT(*) DESC, MIN(v.created_at) LIMIT 1",
    )
    .bind(manche_id)
    .bind(photo_id)
    .fetch_optional(conn)
    .await
}

fn pourcentages(pour_a: i32, pour_b: i32) -> (i32, i32) {
    let total = pour_a + pour_b;
    if total == 0 {
        return (50, 50);
    }
    let a = ((f64::from(pour_a) * 100.0) / f64::from(total)).round() as i32;
    (a, 100 - a)
}

/// La carte d'une manche ouverte, vue par `lecteur` (None = visiteur).
pub async fn carte_bataille(
    pool: &PgPool,
    bataille: &BatailleRow,
    manche: &MancheRow,
    lecteur: Option<Uuid>,
    grand: bool,
) -> Result<CarteBataille, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let tenant = charger_photo(&mut conn, manche.tenant_id).await?.ok_or(sqlx::Error::RowNotFound)?;
    let challenger =
        charger_photo(&mut conn, manche.challenger_id).await?.ok_or(sqlx::Error::RowNotFound)?;

    let mon_vote: Option<Uuid> = match lecteur {
        Some(uid) => sqlx::query_scalar(
            "SELECT photo_id FROM jeu.voix_bataille WHERE manche_id = $1 AND utilisateur_id = $2",
        )
        .bind(manche.id)
        .bind(uid)
        .fetch_optional(&mut *conn)
        .await?,
        None => None,
    };

    // Les pourcentages ne se montrent qu'à celui qui a voté (FR-025).
    let resultat = if mon_vote.is_some() {
        let (pt, pc) = pourcentages(manche.voix_tenant, manche.voix_challenger);
        Some(ResultatVote {
            tenant: ResultatPhoto {
                pourcentage: pt,
                pays: pays_majoritaire(&mut conn, manche.id, tenant.id).await?,
            },
            challenger: ResultatPhoto {
                pourcentage: pc,
                pays: pays_majoritaire(&mut conn, manche.id, challenger.id).await?,
            },
        })
    } else {
        None
    };

    Ok(CarteBataille {
        bataille: bref(bataille),
        manche: MancheCarte {
            id: manche.id,
            numero: manche.numero,
            echeance_at: manche.echeance_at,
            voix_total: i64::from(manche.voix_tenant + manche.voix_challenger),
            tenant: photo_carte(&mut conn, &tenant, grand).await?,
            challenger: photo_carte(&mut conn, &challenger, grand).await?,
        },
        mon_vote,
        resultat,
    })
}

fn photo_resultat(p: &PhotoBatailleRow) -> PhotoResultat {
    PhotoResultat { libelle: p.libelle.clone(), vignette_url: p.vignette_url.clone(), serie: p.serie }
}

/// La carte de résultat d'une manche close (`None` : manche encore ouverte ou
/// annulée, qui n'a rien à annoncer).
pub async fn carte_resultat_manche(
    pool: &PgPool,
    bataille: &BatailleRow,
    manche_id: Uuid,
) -> Result<Option<CarteResultatManche>, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let m = sqlx::query_as::<_, MancheRow>(&format!(
        "SELECT {COLONNES_MANCHE} FROM jeu.manche_bataille WHERE id = $1"
    ))
    .bind(manche_id)
    .fetch_one(&mut *conn)
    .await?;
    let (Some(close_at), Some(issue)) = (m.close_at, m.issue.clone()) else { return Ok(None) };
    if issue == "annulee" {
        return Ok(None);
    }
    let tenant = charger_photo(&mut conn, m.tenant_id).await?;
    let challenger = charger_photo(&mut conn, m.challenger_id).await?;
    let (gagnant, perdant, voix_g) = match (issue.as_str(), tenant, challenger) {
        ("challenger", Some(t), Some(c)) => (Some(c), Some(t), m.voix_challenger),
        (_, Some(t), Some(c)) => (Some(t), Some(c), m.voix_tenant),
        _ => (None, None, 0),
    };
    let total = m.voix_tenant + m.voix_challenger;
    Ok(Some(CarteResultatManche {
        bataille: bref(bataille),
        numero: m.numero,
        issue,
        gagnant: gagnant.as_ref().map(photo_resultat),
        perdant: perdant.as_ref().map(photo_resultat),
        pourcentage_gagnant: (total > 0).then(|| pourcentages(voix_g, total - voix_g).0),
        voix_total: i64::from(total),
        close_at,
    }))
}

pub async fn champion(
    pool: &PgPool,
    bataille: &BatailleRow,
) -> Result<Option<PhotoBatailleRow>, sqlx::Error> {
    let Some(id) = bataille.champion_id else { return Ok(None) };
    let mut conn = pool.acquire().await?;
    charger_photo(&mut conn, id).await
}

pub async fn classement(pool: &PgPool, bataille_id: Uuid) -> Result<Vec<LigneClassement>, sqlx::Error> {
    sqlx::query_as::<_, LigneClassement>(
        "SELECT p.id AS photo_id, p.libelle, p.vignette_url, ROUND(p.elo)::int AS elo,
                p.manches_jouees, p.manches_gagnees, p.serie
           FROM jeu.photo_bataille p
          WHERE p.bataille_id = $1 AND p.retiree_at IS NULL
          ORDER BY p.elo DESC, p.manches_gagnees DESC, p.rang",
    )
    .bind(bataille_id)
    .fetch_all(pool)
    .await
}

pub async fn historique(
    pool: &PgPool,
    bataille_id: Uuid,
    limite: i64,
) -> Result<Vec<LigneHistorique>, sqlx::Error> {
    sqlx::query_as::<_, LigneHistorique>(
        // Les voix d'une manche OUVERTE restent cachées : la carte ne montre
        // les pourcentages qu'après le vote (FR-025), l'historique non plus.
        "SELECT m.numero, t.libelle AS tenant, c.libelle AS challenger, m.issue,
                CASE WHEN m.issue IS NULL THEN 0 ELSE m.voix_tenant END AS voix_tenant,
                CASE WHEN m.issue IS NULL THEN 0 ELSE m.voix_challenger END AS voix_challenger,
                m.close_at
           FROM jeu.manche_bataille m
           JOIN jeu.photo_bataille t ON t.id = m.tenant_id
           JOIN jeu.photo_bataille c ON c.id = m.challenger_id
          WHERE m.bataille_id = $1
          ORDER BY m.numero DESC LIMIT $2",
    )
    .bind(bataille_id)
    .bind(limite)
    .fetch_all(pool)
    .await
}

/// La page publique d'une bataille (FR-013). Une bataille en brouillon ou
/// supprimée n'existe pas pour le public.
pub async fn bataille_publique(
    pool: &PgPool,
    id: Uuid,
    lecteur: Option<Uuid>,
) -> Result<BataillePublique, ApiErreur> {
    resoudre_bataille(pool, id).await?;
    let mut conn = pool.acquire().await?;
    let b = charger_bataille(&mut conn, id)
        .await?
        .filter(|b| b.etat == "publiee" || b.etat == "terminee")
        .ok_or_else(|| ApiErreur::NonTrouve("Bataille introuvable".into()))?;
    let ouverte = manche_ouverte(&mut conn, id).await?;
    drop(conn);

    // La cote des deux photos en lice bouge à chaque voix : la publier
    // trahirait qui mène avant le vote (FR-025). Elles sont dans l'arène,
    // le classement ne montre que les autres.
    let en_lice: Vec<Uuid> = ouverte.as_ref().map(|m| vec![m.tenant_id, m.challenger_id]).unwrap_or_default();
    let carte = match ouverte {
        Some(m) => Some(carte_bataille(pool, &b, &m, lecteur, true).await?),
        None => None,
    };
    let mut lignes = classement(pool, id).await?;
    lignes.retain(|l| !en_lice.contains(&l.photo_id));
    Ok(BataillePublique {
        bataille: bref(&b),
        etat: b.etat.clone(),
        champion: champion(pool, &b).await?.as_ref().map(photo_resultat),
        carte,
        classement: lignes,
        historique: historique(pool, id, 50).await?,
    })
}

// ─── Fichiers des photos (R8) ────────────────────────────────────────────────

/// Écrit grand format et vignette sous `uploads/jeu/batailles/`.
pub fn enregistrer_fichiers(
    upload_dir: &str,
    grand: &[u8],
    vignette: &[u8],
) -> Result<(String, String), ApiErreur> {
    let dossier = std::path::Path::new(upload_dir).join("jeu/batailles");
    std::fs::create_dir_all(&dossier)
        .map_err(|e| ApiErreur::Upload(format!("Impossible de créer le répertoire : {e}")))?;
    let nom = Uuid::new_v4();
    std::fs::write(dossier.join(format!("{nom}.jpg")), grand)
        .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier : {e}")))?;
    std::fs::write(dossier.join(format!("{nom}_v.jpg")), vignette)
        .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier : {e}")))?;
    Ok((
        format!("/uploads/jeu/batailles/{nom}.jpg"),
        format!("/uploads/jeu/batailles/{nom}_v.jpg"),
    ))
}

/// Requête de l'image d'une fiche, par type de source. La photo de couverture
/// d'un site prime sur sa galerie ; une recette n'a qu'une galerie.
pub fn image_source_sql(type_source: &str) -> Option<&'static str> {
    match type_source {
        "recette_culinaire" => Some(
            "SELECT rc.images[1] FROM country_profile.recette_culinaire rc WHERE rc.id = $1",
        ),
        "site_touristique" => Some(
            "SELECT COALESCE(NULLIF(st.image_url, ''), st.images[1])
               FROM country_profile.site_touristique st WHERE st.id = $1",
        ),
        "personnalite_connue" => Some(
            "SELECT pc.portrait_url FROM country_profile.personnalite_connue pc WHERE pc.id = $1",
        ),
        _ => None,
    }
}

/// Copie, nettoie et réduit l'image d'une fiche. Seules les images locales
/// (`/uploads/…`) sont acceptées : copier une image externe demanderait un
/// client HTTP, que le backend n'a pas.
pub async fn copier_photo_source(
    pool: &PgPool,
    upload_dir: &str,
    type_source: &str,
    source_id: Uuid,
) -> Result<(String, String), ApiErreur> {
    let sql = image_source_sql(type_source)
        .ok_or_else(|| ApiErreur::Validation("Type de source inconnu".into()))?;
    let url: Option<String> =
        sqlx::query_scalar(sql).bind(source_id).fetch_optional(pool).await?.flatten();
    let url = url.filter(|u| !u.trim().is_empty())
        .ok_or_else(|| ApiErreur::Validation("Cette fiche n'a pas de photo".into()))?;
    let relatif = url
        .trim()
        .strip_prefix("/uploads/")
        .filter(|r| !r.contains(".."))
        .ok_or_else(|| {
            ApiErreur::Validation("Seules les photos hébergées sur la plateforme peuvent être reprises".into())
        })?;
    let octets = std::fs::read(std::path::Path::new(upload_dir).join(relatif))
        .map_err(|_| ApiErreur::Validation("Le fichier de cette photo est introuvable".into()))?;
    let (grand, vignette) =
        image_validation::photo_et_vignette(&octets).map_err(|e| ApiErreur::Validation(e.message()))?;
    enregistrer_fichiers(upload_dir, &grand, &vignette)
}
