//! Bataille des alliances (feature 017) : joutes entre peuples liés par une
//! alliance à plaisanterie (research R10).
//!
//! Les manches ont des horaires DÉRIVÉS de l'ouverture de la joute (la manche
//! n s'ouvre à `ouverture + (n − 1) × durée`), et se tranchent à la lecture,
//! sous verrou de la ligne de la joute : aucune tâche de fond.

use chrono::{DateTime, Duration, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_alliance::*;
use crate::models::jeu_ligue::GriotSemaine;
use crate::services::{engagement, jeu_ligue};

pub const NOMBRE_MANCHES: i16 = 3;
pub const TEXTE_MAX: usize = 280;
/// Au-delà de ce nombre de signalements distincts, la réplique est suspendue
/// (même seuil et même comparateur que les concours : `> 10`).
pub const SEUIL_SIGNALEMENTS: i64 = 10;
const NOM: &str = "TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, ''))";

pub fn ouverture_manche(j: &JouteRow, numero: i16) -> DateTime<Utc> {
    j.ouverture_at + Duration::hours(i64::from(j.duree_manche_heures) * i64::from(numero - 1))
}

pub fn echeance_manche(j: &JouteRow, numero: i16) -> DateTime<Utc> {
    ouverture_manche(j, numero) + Duration::hours(i64::from(j.duree_manche_heures))
}

pub async fn charger_joute(conn: &mut PgConnection, id: Uuid) -> Result<Option<JouteRow>, sqlx::Error> {
    sqlx::query_as::<_, JouteRow>(&format!(
        "SELECT {COLONNES_JOUTE} FROM jeu.joute j WHERE j.id = $1 AND j.deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

async fn manches(conn: &mut PgConnection, joute_id: Uuid) -> Result<Vec<MancheJouteRow>, sqlx::Error> {
    sqlx::query_as::<_, MancheJouteRow>(
        "SELECT id, joute_id, numero, defi, close_at, issue, replique_gagnante_id
           FROM jeu.manche_joute WHERE joute_id = $1 ORDER BY numero",
    )
    .bind(joute_id)
    .fetch_all(conn)
    .await
}

/// Tranche les manches échues d'une joute publiée et, après la dernière,
/// désigne le camp vainqueur. Une seule fois, même en lectures simultanées.
pub async fn resoudre_joute(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    {
        let mut conn = pool.acquire().await?;
        let Some(j) = charger_joute(&mut conn, id).await? else { return Ok(()) };
        if j.etat != "publiee" || j.close_at.is_some() || echeance_manche(&j, 1) > Utc::now() {
            return Ok(());
        }
    }

    let mut tx = pool.begin().await?;
    let Some(j) = sqlx::query_as::<_, JouteRow>(&format!(
        "SELECT {COLONNES_JOUTE} FROM jeu.joute j WHERE j.id = $1 AND j.deleted_at IS NULL FOR UPDATE"
    ))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(());
    };
    if j.etat != "publiee" || j.close_at.is_some() {
        return Ok(());
    }

    let maintenant = Utc::now();
    for m in manches(&mut tx, id).await? {
        if m.close_at.is_none() && echeance_manche(&j, m.numero) <= maintenant {
            trancher_manche(&mut tx, m.id).await?;
        }
    }

    let toutes = manches(&mut tx, id).await?;
    if toutes.len() as i16 == NOMBRE_MANCHES && toutes.iter().all(|m| m.close_at.is_some()) {
        let a = toutes.iter().filter(|m| m.issue.as_deref() == Some("a")).count();
        let b = toutes.iter().filter(|m| m.issue.as_deref() == Some("b")).count();
        let vainqueur = match a.cmp(&b) {
            std::cmp::Ordering::Greater => Some("a"),
            std::cmp::Ordering::Less => Some("b"),
            std::cmp::Ordering::Equal => None,
        };
        sqlx::query("UPDATE jeu.joute SET close_at = NOW(), vainqueur = $2, updated_at = NOW() WHERE id = $1")
            .bind(id)
            .bind(vainqueur)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

/// Le gagnant d'une manche : la réplique publiée qui a le plus de voix
/// comptées (la plus ancienne à égalité dans un même camp). Deux camps à
/// égalité en tête : égalité ; aucune réplique : manche nulle (FR-036).
async fn trancher_manche(conn: &mut PgConnection, manche_id: Uuid) -> Result<(), sqlx::Error> {
    let classees: Vec<(Uuid, String, i32)> = sqlx::query_as(
        "SELECT id, camp::text, voix FROM jeu.replique
          WHERE manche_id = $1 AND etat = 'publiee' ORDER BY voix DESC, created_at ASC",
    )
    .bind(manche_id)
    .fetch_all(&mut *conn)
    .await?;

    let (issue, gagnante) = match classees.first() {
        None => ("nulle".to_string(), None),
        Some((id, camp, voix)) => {
            let rival = classees.iter().find(|(_, c, _)| c != camp);
            if rival.is_some_and(|(_, _, v)| v == voix) {
                ("egalite".to_string(), None)
            } else {
                (camp.trim().to_string(), Some(*id))
            }
        }
    };
    sqlx::query(
        "UPDATE jeu.manche_joute SET close_at = NOW(), issue = $2, replique_gagnante_id = $3
          WHERE id = $1 AND close_at IS NULL",
    )
    .bind(manche_id)
    .bind(issue)
    .bind(gagnante)
    .execute(conn)
    .await?;
    Ok(())
}

/// La manche ouverte maintenant, ou une erreur claire.
fn manche_ouverte<'m>(j: &JouteRow, toutes: &'m [MancheJouteRow], numero: i16) -> Result<&'m MancheJouteRow, ApiErreur> {
    let m = toutes
        .iter()
        .find(|m| m.numero == numero)
        .ok_or_else(|| ApiErreur::NonTrouve("Manche introuvable".into()))?;
    let maintenant = Utc::now();
    if m.close_at.is_some() || maintenant >= echeance_manche(j, numero) {
        return Err(ApiErreur::Conflit("Cette manche est terminée".into()));
    }
    if maintenant < ouverture_manche(j, numero) {
        return Err(ApiErreur::Conflit("Cette manche n'est pas encore ouverte".into()));
    }
    Ok(m)
}

async fn joute_publiee(pool: &PgPool, id: Uuid) -> Result<(JouteRow, Vec<MancheJouteRow>), ApiErreur> {
    resoudre_joute(pool, id).await?;
    let mut conn = pool.acquire().await?;
    let j = charger_joute(&mut conn, id)
        .await?
        .filter(|j| j.etat == "publiee")
        .ok_or_else(|| ApiErreur::NonTrouve("Joute introuvable".into()))?;
    let m = manches(&mut conn, id).await?;
    Ok((j, m))
}

// ─── Répliques ───────────────────────────────────────────────────────────────

/// Soumet une réplique. Le camp est choisi à la PREMIÈRE réplique et vaut pour
/// toute la joute (FR-032) ; une réplique en attente ou publiée par manche.
pub async fn soumettre(
    pool: &PgPool,
    upload_dir: &str,
    uid: Uuid,
    joute_id: Uuid,
    numero: i16,
    camp_demande: Option<String>,
    texte: String,
    audio: Option<Vec<u8>>,
) -> Result<MaReplique, ApiErreur> {
    let (j, toutes) = joute_publiee(pool, joute_id).await?;
    let manche = manche_ouverte(&j, &toutes, numero)?;

    let texte = texte.trim().to_string();
    if texte.is_empty() || texte.chars().count() > TEXTE_MAX {
        return Err(ApiErreur::Validation(format!("La réplique fait de 1 à {TEXTE_MAX} caractères")));
    }

    let audio_url = match audio.filter(|a| !a.is_empty()) {
        None => None,
        Some(octets) => {
            if octets.len() > crate::handlers::admin::jeu::TAILLE_MAX_AUDIO_EPREUVE {
                return Err(ApiErreur::Validation("Audio trop lourd : 1 Mo au plus (environ 30 secondes)".into()));
            }
            let ext = crate::handlers::admin::jeu::format_audio(&octets)
                .ok_or_else(|| ApiErreur::Validation("Format sonore non reconnu : MP3, OGG, M4A ou WAV".into()))?;
            let dossier = std::path::Path::new(upload_dir).join("jeu/alliances");
            std::fs::create_dir_all(&dossier)
                .map_err(|e| ApiErreur::Upload(format!("Impossible de créer le répertoire : {e}")))?;
            let nom = format!("{}.{ext}", Uuid::new_v4());
            std::fs::write(dossier.join(&nom), &octets)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier : {e}")))?;
            Some(format!("/uploads/jeu/alliances/{nom}"))
        }
    };

    let mut tx = pool.begin().await?;
    let existant: Option<String> = sqlx::query_scalar(
        "SELECT camp::text FROM jeu.camp_joute WHERE joute_id = $1 AND utilisateur_id = $2",
    )
    .bind(joute_id)
    .bind(uid)
    .fetch_optional(&mut *tx)
    .await?;
    let demande = camp_demande.map(|c| c.trim().to_lowercase()).filter(|c| !c.is_empty());
    let camp = match (existant, demande) {
        (Some(c), Some(d)) if c.trim() != d => {
            return Err(ApiErreur::Conflit("Vous avez déjà choisi votre camp pour cette joute".into()));
        }
        (Some(c), _) => c.trim().to_string(),
        (None, Some(d)) if d == "a" || d == "b" => {
            sqlx::query("INSERT INTO jeu.camp_joute (joute_id, utilisateur_id, camp) VALUES ($1, $2, $3)")
                .bind(joute_id)
                .bind(uid)
                .bind(&d)
                .execute(&mut *tx)
                .await?;
            d
        }
        _ => return Err(ApiErreur::Validation("Choisissez votre camp".into())),
    };

    let insere = sqlx::query_as::<_, MaReplique>(
        "INSERT INTO jeu.replique (manche_id, auteur_id, camp, texte, audio_url)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (manche_id, auteur_id) WHERE etat IN ('en_attente', 'publiee') DO NOTHING
         RETURNING id, texte, audio_url, etat, motif_rejet",
    )
    .bind(manche.id)
    .bind(uid)
    .bind(&camp)
    .bind(&texte)
    .bind(&audio_url)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(replique) = insere else {
        return Err(ApiErreur::Conflit(
            "Vous avez déjà une réplique en attente ou publiée pour cette manche".into(),
        ));
    };
    tx.commit().await?;
    Ok(replique)
}

/// Vote pour une réplique publiée d'une manche ouverte, jamais la sienne ; une
/// fois par manche ; voix comptée si le compte existait à l'ouverture.
pub async fn voter(pool: &PgPool, uid: Uuid, joute_id: Uuid, numero: i16, replique_id: Uuid) -> Result<(), ApiErreur> {
    let (j, toutes) = joute_publiee(pool, joute_id).await?;
    let manche = manche_ouverte(&j, &toutes, numero)?;

    let mut tx = pool.begin().await?;
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "SELECT auteur_id FROM jeu.replique WHERE id = $1 AND manche_id = $2 AND etat = 'publiee' FOR UPDATE",
    )
    .bind(replique_id)
    .bind(manche.id)
    .fetch_optional(&mut *tx)
    .await?;
    let auteur = auteur.ok_or_else(|| ApiErreur::NonTrouve("Réplique introuvable dans cette manche".into()))?;
    if auteur == uid {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas voter pour votre propre réplique".into()));
    }
    let comptee: bool = sqlx::query_scalar("SELECT created_at < $2 FROM iam.utilisateur WHERE id = $1")
        .bind(uid)
        .bind(ouverture_manche(&j, numero))
        .fetch_one(&mut *tx)
        .await?;
    let insere = sqlx::query(
        "INSERT INTO jeu.voix_replique (manche_id, utilisateur_id, replique_id, comptee)
         VALUES ($1, $2, $3, $4) ON CONFLICT (manche_id, utilisateur_id) DO NOTHING",
    )
    .bind(manche.id)
    .bind(uid)
    .bind(replique_id)
    .bind(comptee)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    if insere && comptee {
        sqlx::query("UPDATE jeu.replique SET voix = voix + 1 WHERE id = $1")
            .bind(replique_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Signale une réplique ; au-delà du seuil, elle est suspendue (FR-040).
pub async fn signaler(pool: &PgPool, uid: Uuid, replique_id: Uuid, motif: &str) -> Result<(), ApiErreur> {
    let motif = motif.trim();
    if motif.is_empty() {
        return Err(ApiErreur::Validation("Dites-nous ce qui ne va pas".into()));
    }
    let auteur: Option<Uuid> = sqlx::query_scalar("SELECT auteur_id FROM jeu.replique WHERE id = $1")
        .bind(replique_id)
        .fetch_optional(pool)
        .await?;
    match auteur {
        None => return Err(ApiErreur::NonTrouve("Réplique introuvable".into())),
        Some(a) if a == uid => return Err(ApiErreur::Validation("On ne signale pas sa propre réplique".into())),
        _ => {}
    }
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO jeu.signalement_replique (replique_id, utilisateur_id, motif)
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(replique_id)
    .bind(uid)
    .bind(motif.chars().take(30).collect::<String>())
    .execute(&mut *tx)
    .await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.signalement_replique WHERE replique_id = $1")
        .bind(replique_id)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE jeu.replique SET nombre_signalements = $2,
                etat = CASE WHEN $2 > $3 AND etat = 'publiee' THEN 'suspendue' ELSE etat END
          WHERE id = $1",
    )
    .bind(replique_id)
    .bind(n as i32)
    .bind(SEUIL_SIGNALEMENTS as i32)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

// ─── Lecture ─────────────────────────────────────────────────────────────────

pub async fn charger_alliance(conn: &mut PgConnection, id: Uuid) -> Result<AllianceRow, sqlx::Error> {
    sqlx::query_as::<_, AllianceRow>(
        "SELECT id, peuple_a, peuple_b, description, pays, created_at FROM jeu.alliance WHERE id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await
}

/// Le détail d'une joute publiée, vu par `lecteur` (None = visiteur).
pub async fn detail(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<JouteDetail, ApiErreur> {
    let (j, toutes) = joute_publiee(pool, id).await?;
    let mut conn = pool.acquire().await?;
    let alliance = charger_alliance(&mut conn, j.alliance_id).await?;
    let mon_camp: Option<String> = match lecteur {
        Some(uid) => sqlx::query_scalar("SELECT camp::text FROM jeu.camp_joute WHERE joute_id = $1 AND utilisateur_id = $2")
            .bind(id)
            .bind(uid)
            .fetch_optional(&mut *conn)
            .await?,
        None => None,
    };

    let maintenant = Utc::now();
    let mut vues = Vec::new();
    for m in &toutes {
        let ouverte_at = ouverture_manche(&j, m.numero);
        let echeance_at = echeance_manche(&j, m.numero);
        let etat = if m.close_at.is_some() || maintenant >= echeance_at {
            "close"
        } else if maintenant < ouverte_at {
            "a_venir"
        } else {
            "ouverte"
        };
        let mon_vote: Option<Uuid> = match lecteur {
            Some(uid) => sqlx::query_scalar("SELECT replique_id FROM jeu.voix_replique WHERE manche_id = $1 AND utilisateur_id = $2")
                .bind(m.id)
                .bind(uid)
                .fetch_optional(&mut *conn)
                .await?,
            None => None,
        };
        let voix_visibles = etat == "close" || mon_vote.is_some();
        let lignes: Vec<(Uuid, String, Uuid, String, String, Option<String>, i32)> = sqlx::query_as(&format!(
            "SELECT r.id, r.camp::text, r.auteur_id, {NOM}, r.texte, r.audio_url, r.voix
               FROM jeu.replique r JOIN iam.utilisateur u ON u.id = r.auteur_id
              WHERE r.manche_id = $1 AND r.etat = 'publiee'
              ORDER BY {ordre}",
            ordre = if voix_visibles { "r.voix DESC, r.created_at" } else { "r.created_at" }
        ))
        .bind(m.id)
        .fetch_all(&mut *conn)
        .await?;
        let repliques = lignes
            .into_iter()
            .map(|(rid, camp, auteur_id, auteur, texte, audio_url, voix)| RepliquePublique {
                id: rid,
                camp: camp.trim().to_string(),
                auteur_id,
                auteur,
                texte,
                audio_url,
                voix: voix_visibles.then_some(voix),
                gagnante: m.replique_gagnante_id == Some(rid),
            })
            .collect();
        let ma_replique = match lecteur {
            Some(uid) => sqlx::query_as::<_, MaReplique>(
                "SELECT id, texte, audio_url, etat, motif_rejet FROM jeu.replique
                  WHERE manche_id = $1 AND auteur_id = $2 ORDER BY created_at DESC LIMIT 1",
            )
            .bind(m.id)
            .bind(uid)
            .fetch_optional(&mut *conn)
            .await?,
            None => None,
        };
        vues.push(MancheVue {
            numero: m.numero,
            defi: m.defi.clone(),
            ouverte_at,
            echeance_at,
            etat,
            issue: m.issue.clone(),
            repliques,
            ma_replique,
            mon_vote,
        });
    }

    let score = ScoreJoute {
        a: toutes.iter().filter(|m| m.issue.as_deref() == Some("a")).count() as i32,
        b: toutes.iter().filter(|m| m.issue.as_deref() == Some("b")).count() as i32,
    };
    Ok(JouteDetail {
        vainqueur: j.vainqueur.clone().map(|v| v.trim().to_string()),
        close: j.close_at.is_some(),
        joute: j,
        alliance,
        mon_camp: mon_camp.map(|c| c.trim().to_string()),
        manches: vues,
        score,
    })
}

/// Joutes publiées : en cours d'abord, puis closes depuis moins de 30 jours.
pub async fn lister(pool: &PgPool) -> Result<Vec<JouteListee>, sqlx::Error> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.joute WHERE etat = 'publiee' AND deleted_at IS NULL AND close_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    for id in ids {
        resoudre_joute(pool, id).await?;
    }
    sqlx::query_as::<_, JouteListee>(
        "SELECT j.id, j.titre, a.peuple_a, a.peuple_b, j.ouverture_at, j.duree_manche_heures,
                j.vainqueur::text, j.close_at
           FROM jeu.joute j JOIN jeu.alliance a ON a.id = j.alliance_id
          WHERE j.etat = 'publiee' AND j.deleted_at IS NULL
            AND (j.close_at IS NULL OR j.close_at > NOW() - INTERVAL '30 days')
          ORDER BY (j.close_at IS NULL) DESC, j.ouverture_at DESC",
    )
    .fetch_all(pool)
    .await
}

// ─── Griot de la semaine ─────────────────────────────────────────────────────

/// Le Griot de la semaine : parmi les répliques gagnantes des manches closes
/// la semaine PRÉCÉDENTE, celle qui a reçu le plus de voix comptées. Attribue
/// au passage (idempotent) la distinction « Griot ».
pub async fn griot_semaine(pool: &PgPool) -> Result<Option<GriotSemaine>, sqlx::Error> {
    let semaine = jeu_ligue::semaine_de(Utc::now()) - Duration::days(7);
    let ligne: Option<(Uuid, Uuid, String, String, String)> = sqlx::query_as(&format!(
        "SELECT r.id, r.auteur_id, {NOM}, r.texte, j.titre
           FROM jeu.manche_joute m
           JOIN jeu.replique r ON r.id = m.replique_gagnante_id AND r.etat = 'publiee'
           JOIN jeu.joute j ON j.id = m.joute_id AND j.deleted_at IS NULL
           JOIN iam.utilisateur u ON u.id = r.auteur_id AND u.deleted_at IS NULL
          WHERE m.close_at >= ($1::date::timestamp AT TIME ZONE 'UTC')
            AND m.close_at <  (($1::date + 7)::timestamp AT TIME ZONE 'UTC')
          ORDER BY r.voix DESC, r.created_at ASC LIMIT 1"
    ))
    .bind(semaine)
    .fetch_optional(pool)
    .await?;

    let Some((replique_id, auteur_id, auteur, texte, joute)) = ligne else { return Ok(None) };
    engagement::attribuer(
        pool, auteur_id, "jeu_griot_semaine", Some("replique"), Some(replique_id),
        &format!("jeu:griot:{semaine}"),
    )
    .await;
    Ok(Some(GriotSemaine { utilisateur_id: auteur_id, auteur, replique: texte, joute }))
}

/// Verse une réplique gagnante dans Codimoi, au nom de son auteur (FR-038).
pub async fn verser_codimoi(pool: &PgPool, replique_id: Uuid) -> Result<Uuid, ApiErreur> {
    let mut tx = pool.begin().await?;
    let ligne: Option<(Uuid, String, Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT r.auteur_id, r.texte, r.codimoi_id,
                EXISTS(SELECT 1 FROM jeu.manche_joute m WHERE m.replique_gagnante_id = r.id)
           FROM jeu.replique r WHERE r.id = $1 AND r.etat = 'publiee' FOR UPDATE",
    )
    .bind(replique_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (auteur, texte, deja, gagnante) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Réplique introuvable".into()))?;
    if deja.is_some() {
        return Err(ApiErreur::Conflit("Cette réplique est déjà dans Codimoi".into()));
    }
    if !gagnante {
        return Err(ApiErreur::Conflit("Seule une réplique gagnante de manche peut être versée".into()));
    }
    let codimoi_id: Uuid = sqlx::query_scalar(
        "INSERT INTO culture.codimoi (type, contenu, explication, cree_par, etat)
         VALUES ('proverbe_adage', $1, 'Réplique gagnante d''une Bataille des alliances.', $2, 'publie')
         RETURNING id",
    )
    .bind(&texte)
    .bind(auteur)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("UPDATE jeu.replique SET codimoi_id = $2 WHERE id = $1")
        .bind(replique_id)
        .bind(codimoi_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(codimoi_id)
}
