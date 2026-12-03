//! Le direct (feature 018) : Match en direct et Grand Quiz.
//!
//! Aucune tâche de fond. Le déroulé se CALCULE depuis l'heure de début ; les
//! transitions qui écrivent (clôture du match, éliminations du quiz, crédit
//! des bonnes réponses) se résolvent à la lecture, sous `FOR UPDATE` de la
//! ligne du match ou du quiz, donc une seule fois même en lectures simultanées.

use chrono::{DateTime, Duration, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu::{EpreuveRow, EPREUVE_COLONNES};
use crate::models::jeu_direct::*;
use crate::services::jeu::{self as moteur, SERVABLE_SQL};
use crate::services::engagement;

const NOM: &str = "TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, ''))";
/// Tolérance réseau accordée à une réponse de quiz après la fin du chrono. La
/// révélation n'est servie qu'APRÈS elle : sinon un joueur lirait la bonne
/// réponse et répondrait encore dans la marge.
pub const TOLERANCE_QUIZ_S: i64 = 2;
/// Fenêtre de publication vidéo des créateurs : 15 min avant le début.
pub const AVANCE_VIDEO_MIN: i64 = 15;

// ═══ MATCH EN DIRECT ═════════════════════════════════════════════════════════

pub fn fin_match(m: &MatchDirectRow) -> DateTime<Utc> {
    m.debut_at + Duration::minutes(i64::from(m.duree_minutes))
}

pub fn sprint_match(m: &MatchDirectRow) -> DateTime<Utc> {
    fin_match(m) - Duration::seconds(i64::from(m.sprint_secondes))
}

pub fn phase_match(m: &MatchDirectRow, maintenant: DateTime<Utc>) -> &'static str {
    if m.etat == "annule" {
        "annule"
    } else if maintenant < m.debut_at {
        "a_venir"
    } else if maintenant >= fin_match(m) {
        "termine"
    } else if maintenant >= sprint_match(m) {
        "sprint"
    } else {
        "en_cours"
    }
}

async fn charger_match(conn: &mut PgConnection, id: Uuid, verrou: bool) -> Result<Option<MatchDirectRow>, sqlx::Error> {
    sqlx::query_as::<_, MatchDirectRow>(&format!(
        "SELECT {COLONNES_MATCH} FROM jeu.match_direct
          WHERE id = $1 AND deleted_at IS NULL AND etat IN ('publie', 'annule'){}",
        if verrou { " FOR UPDATE" } else { "" }
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Lit un match publié et le clôt s'il est échu : vainqueur (le plus de points)
/// ou nul, fixé une seule fois (FR-006).
pub async fn match_a_jour(pool: &PgPool, id: Uuid) -> Result<MatchDirectRow, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let m = charger_match(&mut conn, id, false)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Match introuvable".into()))?;
    drop(conn);
    if m.etat != "publie" || m.close_at.is_some() || Utc::now() < fin_match(&m) {
        return Ok(m);
    }

    let mut tx = pool.begin().await?;
    let Some(m) = charger_match(&mut tx, id, true).await? else {
        return Err(ApiErreur::NonTrouve("Match introuvable".into()));
    };
    if m.close_at.is_some() {
        tx.commit().await?;
        return Ok(m);
    }
    let m = sqlx::query_as::<_, MatchDirectRow>(&format!(
        "UPDATE jeu.match_direct
            SET vainqueur = CASE WHEN points_a > points_b THEN 'a'
                                 WHEN points_b > points_a THEN 'b' END,
                close_at = NOW(), updated_at = NOW()
          WHERE id = $1
          RETURNING {COLONNES_MATCH}"
    ))
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(m)
}

async fn camp_de(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<Option<String>, sqlx::Error> {
    let Some(uid) = lecteur else { return Ok(None) };
    sqlx::query_scalar("SELECT camp::text FROM jeu.voix_direct WHERE match_id = $1 AND utilisateur_id = $2")
        .bind(id)
        .bind(uid)
        .fetch_optional(pool)
        .await
}

pub fn etat_de(m: &MatchDirectRow, mon_camp: Option<String>) -> EtatMatch {
    let maintenant = Utc::now();
    EtatMatch {
        phase: phase_match(m, maintenant),
        serveur_maintenant: maintenant,
        debut_at: m.debut_at,
        fin_at: fin_match(m),
        sprint_at: sprint_match(m),
        points_a: m.points_a,
        points_b: m.points_b,
        soutiens_a: m.soutiens_a,
        soutiens_b: m.soutiens_b,
        vainqueur: m.vainqueur.clone(),
        mon_camp,
    }
}

pub async fn etat_match(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<EtatMatch, ApiErreur> {
    let m = match_a_jour(pool, id).await?;
    Ok(etat_de(&m, camp_de(pool, id, lecteur).await?))
}

async fn pays_bref(pool: &PgPool, id: Uuid) -> Result<PaysBref, sqlx::Error> {
    sqlx::query_as::<_, PaysBref>("SELECT id, nom, LOWER(code_iso2) AS code_iso2 FROM shared.pays WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
}

async fn nom_membre(pool: &PgPool, id: Option<Uuid>) -> Result<Option<String>, sqlx::Error> {
    let Some(id) = id else { return Ok(None) };
    sqlx::query_scalar(&format!("SELECT {NOM} FROM iam.utilisateur u WHERE u.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn public_de(pool: &PgPool, m: &MatchDirectRow) -> Result<MatchPublic, sqlx::Error> {
    Ok(MatchPublic {
        id: m.id,
        titre: m.titre.clone(),
        theme: m.theme.clone(),
        format: m.format.clone(),
        debut_at: m.debut_at,
        fin_at: fin_match(m),
        sprint_at: sprint_match(m),
        pays_a: pays_bref(pool, m.pays_a_id).await?,
        pays_b: pays_bref(pool, m.pays_b_id).await?,
        createur_a: nom_membre(pool, m.createur_a_id).await?,
        createur_b: nom_membre(pool, m.createur_b_id).await?,
    })
}

pub async fn detail_match(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<MatchDetail, ApiErreur> {
    let m = match_a_jour(pool, id).await?;
    Ok(MatchDetail {
        r#match: public_de(pool, &m).await?,
        etat: etat_de(&m, camp_de(pool, id, lecteur).await?),
    })
}

/// Matchs publiés : à venir dans les 7 jours, en cours, terminés depuis moins
/// de 7 jours. Les plus proches de « maintenant » d'abord.
pub async fn lister_matchs(pool: &PgPool) -> Result<Vec<MatchDetail>, ApiErreur> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.match_direct
          WHERE deleted_at IS NULL AND etat = 'publie'
            AND debut_at < NOW() + INTERVAL '7 days'
            AND debut_at + make_interval(mins => duree_minutes) > NOW() - INTERVAL '7 days'
          ORDER BY ABS(EXTRACT(EPOCH FROM (debut_at - NOW()))) LIMIT 30",
    )
    .fetch_all(pool)
    .await?;
    let mut sortie = Vec::with_capacity(ids.len());
    for id in ids {
        sortie.push(detail_match(pool, id, None).await?);
    }
    Ok(sortie)
}

/// Vote gratuit : une voix par membre et par match, 2 points pendant le sprint.
/// Une voix d'un compte créé après le début est enregistrée mais jamais
/// comptée (même règle que les batailles). Idempotent : une seconde voix est
/// ignorée et l'état renvoyé.
pub async fn voter(pool: &PgPool, uid: Uuid, id: Uuid, camp: &str) -> Result<EtatMatch, ApiErreur> {
    if camp != "a" && camp != "b" {
        return Err(ApiErreur::Validation("Camp inconnu".into()));
    }
    let mut tx = pool.begin().await?;
    let m = charger_match(&mut tx, id, true)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Match introuvable".into()))?;
    let phase = phase_match(&m, Utc::now());
    if m.close_at.is_some() || !matches!(phase, "en_cours" | "sprint") {
        return Err(ApiErreur::Conflit("Ce match n'est pas en cours".into()));
    }
    let points: i16 = if phase == "sprint" { 2 } else { 1 };
    let insere: Option<bool> = sqlx::query_scalar(
        "INSERT INTO jeu.voix_direct (match_id, utilisateur_id, camp, points, comptee, pays_id)
         SELECT $1, u.id, $3, $4, u.created_at < $5, COALESCE(u.pays_origine_id, u.pays_residence_id)
           FROM iam.utilisateur u WHERE u.id = $2
         ON CONFLICT (match_id, utilisateur_id) DO NOTHING
         RETURNING comptee",
    )
    .bind(id)
    .bind(uid)
    .bind(camp)
    .bind(points)
    .bind(m.debut_at)
    .fetch_optional(&mut *tx)
    .await?;
    if insere == Some(true) {
        let sql = if camp == "a" {
            "UPDATE jeu.match_direct SET points_a = points_a + $2, soutiens_a = soutiens_a + 1 WHERE id = $1"
        } else {
            "UPDATE jeu.match_direct SET points_b = points_b + $2, soutiens_b = soutiens_b + 1 WHERE id = $1"
        };
        sqlx::query(sql).bind(id).bind(i32::from(points)).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    if insere.is_some() {
        moteur::noter_activite(pool, uid).await;
    }
    etat_match(pool, id, Some(uid)).await
}

/// Le match tel qu'un créateur ou un spectateur le rejoint en vidéo.
pub fn fenetre_video_ouverte(m: &MatchDirectRow, maintenant: DateTime<Utc>) -> bool {
    m.format == "createurs"
        && m.etat == "publie"
        && maintenant >= m.debut_at - Duration::minutes(AVANCE_VIDEO_MIN)
        && maintenant < fin_match(m)
}

// ═══ GRAND QUIZ ══════════════════════════════════════════════════════════════

/// Où en est un quiz à l'instant donné : phase, numéro de question, fin de la
/// phase affichée. La question k occupe `[T0 + (k−1)(D+P), +D)` ; la
/// révélation suit, une fois la tolérance réseau écoulée.
pub fn calendrier(q: &GrandQuizRow, maintenant: DateTime<Utc>) -> (&'static str, i16, Option<DateTime<Utc>>) {
    if q.etat == "annule" {
        return ("annule", 0, None);
    }
    let d = i64::from(q.duree_question_s);
    let cycle = d + i64::from(q.pause_s);
    let ecoule_ms = (maintenant - q.debut_at).num_milliseconds();
    if ecoule_ms < 0 {
        return ("attente", 0, Some(q.debut_at));
    }
    let k = ecoule_ms / (cycle * 1000) + 1;
    if k > i64::from(q.nombre_questions) {
        return ("termine", q.nombre_questions, None);
    }
    let debut_k = q.debut_at + Duration::seconds((k - 1) * cycle);
    let dans = ecoule_ms - (k - 1) * cycle * 1000;
    let phase = if dans < (d + TOLERANCE_QUIZ_S) * 1000 { "question" } else { "revelation" };
    let fin = if phase == "question" { debut_k + Duration::seconds(d) } else { debut_k + Duration::seconds(cycle) };
    (phase, k as i16, Some(fin))
}

/// Fin de la fenêtre de réponse (chrono + tolérance) de la question k.
fn cloture_question(q: &GrandQuizRow, k: i16) -> DateTime<Utc> {
    let cycle = i64::from(q.duree_question_s) + i64::from(q.pause_s);
    q.debut_at + Duration::seconds((i64::from(k) - 1) * cycle + i64::from(q.duree_question_s) + TOLERANCE_QUIZ_S)
}

fn fin_quiz(q: &GrandQuizRow) -> DateTime<Utc> {
    let cycle = i64::from(q.duree_question_s) + i64::from(q.pause_s);
    q.debut_at + Duration::seconds(cycle * i64::from(q.nombre_questions))
}

/// Graine stable de l'ordre des propositions d'une question : relu chaque
/// seconde, l'ordre ne doit pas danser.
fn graine(quiz_id: Uuid, numero: i16) -> u64 {
    let b = quiz_id.as_bytes();
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) ^ (numero as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// `verrou` : `""`, `" FOR UPDATE"` (traitement) ou `" FOR SHARE"` (réponse :
/// une réponse et le traitement de sa question ne se croisent jamais).
async fn charger_quiz(conn: &mut PgConnection, id: Uuid, verrou: &str) -> Result<Option<GrandQuizRow>, sqlx::Error> {
    sqlx::query_as::<_, GrandQuizRow>(&format!(
        "SELECT {COLONNES_QUIZ} FROM jeu.grand_quiz
          WHERE id = $1 AND deleted_at IS NULL AND etat IN ('publie', 'annule'){verrou}"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

async fn epreuve_de(conn: &mut PgConnection, q: &GrandQuizRow, k: i16) -> Result<Option<EpreuveRow>, sqlx::Error> {
    let Some(id) = q.epreuve_ids.as_ref().and_then(|v| v.get(k as usize - 1)).copied() else {
        return Ok(None);
    };
    sqlx::query_as::<_, EpreuveRow>(&format!("SELECT {EPREUVE_COLONNES} FROM jeu.epreuve e WHERE e.id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Neutralisée : l'épreuve a été retirée (ou n'est plus servable) entre le
/// tirage et son passage. Personne n'est éliminé à cette question.
async fn est_neutralisee(conn: &mut PgConnection, q: &GrandQuizRow, k: i16) -> Result<bool, sqlx::Error> {
    let Some(id) = q.epreuve_ids.as_ref().and_then(|v| v.get(k as usize - 1)).copied() else {
        return Ok(true);
    };
    let servable: bool = sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 {SERVABLE_SQL} AND e.id = $1)"))
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(!servable)
}

/// La position (à partir de 1) de la bonne réponse dans l'ordre servi.
fn position_bonne(e: &EpreuveRow, quiz_id: Uuid, k: i16) -> Option<i16> {
    let servie = moteur::servir_stable(e, graine(quiz_id, k));
    servie
        .propositions
        .iter()
        .position(|p| Some(p.cle) == e.bonne_reponse)
        .map(|i| i as i16 + 1)
}

/// Traite, sous verrou du quiz, toutes les questions dont la fenêtre de réponse
/// est close et qui ne l'ont pas encore été : éliminations, bonnes réponses
/// comptées et créditées. À la dernière, clôt le quiz et distingue les
/// vainqueurs (après le COMMIT).
pub async fn resoudre_quiz(pool: &PgPool, id: Uuid) -> Result<(), ApiErreur> {
    {
        let mut conn = pool.acquire().await?;
        let Some(q) = charger_quiz(&mut conn, id, "").await? else {
            return Err(ApiErreur::NonTrouve("Quiz introuvable".into()));
        };
        if q.etat != "publie" || q.close_at.is_some() || q.derniere_traitee >= q.nombre_questions
            || Utc::now() < cloture_question(&q, q.derniere_traitee + 1)
        {
            return Ok(());
        }
    }

    let mut tx = pool.begin().await?;
    let Some(q) = charger_quiz(&mut tx, id, " FOR UPDATE").await? else { return Ok(()) };
    if q.etat != "publie" || q.close_at.is_some() {
        return Ok(());
    }
    let maintenant = Utc::now();
    let regles = moteur::charger_regles(&mut *tx).await?;
    let mut k = q.derniere_traitee + 1;
    while k <= q.nombre_questions && maintenant >= cloture_question(&q, k) {
        if !est_neutralisee(&mut tx, &q, k).await? {
            sqlx::query(
                "UPDATE jeu.participant_quiz p SET elimine_a = $2
                  WHERE p.quiz_id = $1 AND p.elimine_a IS NULL
                    AND NOT EXISTS (SELECT 1 FROM jeu.reponse_quiz r
                                     WHERE r.quiz_id = p.quiz_id AND r.utilisateur_id = p.utilisateur_id
                                       AND r.numero = $2 AND r.correcte)",
            )
            .bind(id)
            .bind(k)
            .execute(&mut *tx)
            .await?;
            let gagnants: Vec<Uuid> = sqlx::query_scalar(
                "UPDATE jeu.participant_quiz p SET bonnes = bonnes + 1
                   FROM jeu.reponse_quiz r
                  WHERE r.quiz_id = p.quiz_id AND r.utilisateur_id = p.utilisateur_id
                    AND p.quiz_id = $1 AND r.numero = $2 AND r.correcte
                  RETURNING p.utilisateur_id",
            )
            .bind(id)
            .bind(k)
            .fetch_all(&mut *tx)
            .await?;
            if let Some(e) = epreuve_de(&mut tx, &q, k).await? {
                let montant = regles.score_pour(e.difficulte);
                for uid in gagnants {
                    moteur::crediter(
                        &mut tx, uid, montant, "quiz", id, Some(e.module_code.as_str()),
                        &format!("quiz:{id}:{uid}:{k}"),
                    )
                    .await?;
                }
            }
        }
        k += 1;
    }
    let traitee = k - 1;
    let termine = traitee >= q.nombre_questions;
    sqlx::query(
        "UPDATE jeu.grand_quiz SET derniere_traitee = $2,
                close_at = CASE WHEN $3 THEN NOW() ELSE close_at END, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(traitee)
    .bind(termine)
    .execute(&mut *tx)
    .await?;
    let vainqueurs = if termine { vainqueurs_ids(&mut tx, id).await? } else { Vec::new() };
    tx.commit().await?;

    for uid in vainqueurs {
        engagement::attribuer(
            pool, uid, "jeu_quiz_vainqueur", Some("grand_quiz"), Some(id),
            &format!("jeu:quiz:{id}:{uid}"),
        )
        .await;
    }
    Ok(())
}

/// Les survivants ; à défaut, les éliminés à la question la plus avancée (FR-018).
async fn vainqueurs_ids(conn: &mut PgConnection, id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT utilisateur_id FROM jeu.participant_quiz
          WHERE quiz_id = $1
            AND COALESCE(elimine_a, 32767) = (SELECT MAX(COALESCE(elimine_a, 32767))
                                                FROM jeu.participant_quiz WHERE quiz_id = $1)",
    )
    .bind(id)
    .fetch_all(conn)
    .await
}

pub async fn inscrire(pool: &PgPool, uid: Uuid, id: Uuid) -> Result<(), ApiErreur> {
    let mut conn = pool.acquire().await?;
    let q = charger_quiz(&mut conn, id, "")
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Quiz introuvable".into()))?;
    if q.etat != "publie" {
        return Err(ApiErreur::Conflit("Ce quiz a été annulé".into()));
    }
    if Utc::now() >= q.debut_at + Duration::seconds(i64::from(q.duree_question_s)) {
        return Err(ApiErreur::Conflit("Les inscriptions sont closes : la première question est passée".into()));
    }
    sqlx::query(
        "INSERT INTO jeu.participant_quiz (quiz_id, utilisateur_id, pays_id)
         SELECT $1, u.id, COALESCE(u.pays_origine_id, u.pays_residence_id) FROM iam.utilisateur u WHERE u.id = $2
         ON CONFLICT (quiz_id, utilisateur_id) DO NOTHING",
    )
    .bind(id)
    .bind(uid)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Enregistre une réponse sans dire si elle est juste (FR-017).
pub async fn repondre(pool: &PgPool, uid: Uuid, id: Uuid, numero: i16, proposition: i16) -> Result<(), ApiErreur> {
    resoudre_quiz(pool, id).await?;
    let mut tx = pool.begin().await?;
    let q = charger_quiz(&mut tx, id, " FOR SHARE")
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Quiz introuvable".into()))?;
    let (phase, courant, _) = calendrier(&q, Utc::now());
    if q.etat != "publie" || phase != "question" || courant != numero {
        return Err(ApiErreur::Conflit("Trop tard : cette question est close".into()));
    }
    let elimine: Option<Option<i16>> = sqlx::query_scalar(
        "SELECT elimine_a FROM jeu.participant_quiz WHERE quiz_id = $1 AND utilisateur_id = $2",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(&mut *tx)
    .await?;
    match elimine {
        None => return Err(ApiErreur::Conflit("Vous n'êtes pas inscrit à ce quiz".into())),
        Some(Some(_)) => return Err(ApiErreur::Conflit("Vous avez été éliminé".into())),
        Some(None) => {}
    }
    let e = epreuve_de(&mut tx, &q, numero)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Question introuvable".into()))?;
    let servie = moteur::servir_stable(&e, graine(id, numero));
    let cle = usize::try_from(proposition - 1)
        .ok()
        .and_then(|i| servie.propositions.get(i))
        .map(|p| p.cle)
        .ok_or_else(|| ApiErreur::Validation("Proposition inconnue".into()))?;
    let insere = sqlx::query(
        "INSERT INTO jeu.reponse_quiz (quiz_id, utilisateur_id, numero, proposition, correcte)
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(uid)
    .bind(numero)
    .bind(proposition)
    .bind(Some(cle) == e.bonne_reponse)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    tx.commit().await?;
    if !insere {
        return Err(ApiErreur::Conflit("Vous avez déjà répondu à cette question".into()));
    }
    moteur::noter_activite(pool, uid).await;
    Ok(())
}

async fn survivants_par_pays(pool: &PgPool, id: Uuid) -> Result<Vec<SurvivantsPays>, sqlx::Error> {
    sqlx::query_as::<_, SurvivantsPays>(
        "SELECT COALESCE(pa.nom, 'Sans pays') AS pays, COUNT(*) AS survivants
           FROM jeu.participant_quiz p LEFT JOIN shared.pays pa ON pa.id = p.pays_id
          WHERE p.quiz_id = $1 AND p.elimine_a IS NULL
          GROUP BY pa.nom ORDER BY survivants DESC, pays LIMIT 12",
    )
    .bind(id)
    .fetch_all(pool)
    .await
}

async fn resultat(pool: &PgPool, id: Uuid) -> Result<ResultatQuiz, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let ids = vainqueurs_ids(&mut conn, id).await?;
    let vainqueurs = sqlx::query_as::<_, VainqueurQuiz>(&format!(
        "SELECT {NOM} AS nom, pa.nom AS pays
           FROM jeu.participant_quiz p JOIN iam.utilisateur u ON u.id = p.utilisateur_id
           LEFT JOIN shared.pays pa ON pa.id = p.pays_id
          WHERE p.quiz_id = $1 AND p.utilisateur_id = ANY($2)
          ORDER BY p.bonnes DESC, nom LIMIT 50"
    ))
    .bind(id)
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let pays = sqlx::query_as::<_, PaysQuiz>(
        "SELECT COALESCE(pa.nom, 'Sans pays') AS pays,
                COUNT(*) FILTER (WHERE p.elimine_a IS NULL) AS survivants,
                COALESCE(SUM(p.bonnes), 0)::bigint AS bonnes
           FROM jeu.participant_quiz p LEFT JOIN shared.pays pa ON pa.id = p.pays_id
          WHERE p.quiz_id = $1
          GROUP BY pa.nom ORDER BY survivants DESC, bonnes DESC, pays LIMIT 20",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(ResultatQuiz { vainqueurs, pays })
}

pub async fn etat_quiz(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<EtatQuiz, ApiErreur> {
    resoudre_quiz(pool, id).await?;
    let mut conn = pool.acquire().await?;
    let q = charger_quiz(&mut conn, id, "")
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Quiz introuvable".into()))?;
    let maintenant = Utc::now();
    let (phase, numero, fin_phase_at) = calendrier(&q, maintenant);

    let mut question = None;
    let mut revelation = None;
    if phase == "question" || phase == "revelation" {
        if let Some(e) = epreuve_de(&mut conn, &q, numero).await? {
            if phase == "question" {
                let servie = moteur::servir_stable(&e, graine(id, numero));
                question = Some(QuestionQuiz {
                    enonce: e.enonce.clone(),
                    propositions: servie.propositions.into_iter().map(|p| p.texte).collect(),
                });
            } else {
                let neutralisee = est_neutralisee(&mut conn, &q, numero).await?;
                let (en_lice, justes): (i64, i64) = sqlx::query_as(
                    "SELECT COUNT(*) FILTER (WHERE p.elimine_a IS NULL OR p.elimine_a >= $2),
                            COUNT(*) FILTER (WHERE r.correcte)
                       FROM jeu.participant_quiz p
                       LEFT JOIN jeu.reponse_quiz r ON r.quiz_id = p.quiz_id
                            AND r.utilisateur_id = p.utilisateur_id AND r.numero = $2
                      WHERE p.quiz_id = $1",
                )
                .bind(id)
                .bind(numero)
                .fetch_one(&mut *conn)
                .await?;
                let survivants: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM jeu.participant_quiz WHERE quiz_id = $1 AND elimine_a IS NULL",
                )
                .bind(id)
                .fetch_one(&mut *conn)
                .await?;
                revelation = Some(RevelationQuiz {
                    bonne_reponse: position_bonne(&e, id, numero).unwrap_or(0),
                    part_correcte: if en_lice > 0 { (justes * 100 / en_lice) as i32 } else { 0 },
                    survivants,
                    neutralisee,
                });
            }
        }
    }

    let inscrits: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.participant_quiz WHERE quiz_id = $1")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

    let moi = match lecteur {
        None => None,
        Some(uid) => {
            let ligne: Option<Option<i16>> = sqlx::query_scalar(
                "SELECT elimine_a FROM jeu.participant_quiz WHERE quiz_id = $1 AND utilisateur_id = $2",
            )
            .bind(id)
            .bind(uid)
            .fetch_optional(&mut *conn)
            .await?;
            let reponse: Option<bool> = if numero > 0 {
                sqlx::query_scalar(
                    "SELECT correcte FROM jeu.reponse_quiz WHERE quiz_id = $1 AND utilisateur_id = $2 AND numero = $3",
                )
                .bind(id)
                .bind(uid)
                .bind(numero)
                .fetch_optional(&mut *conn)
                .await?
            } else {
                None
            };
            Some(MoiQuiz {
                inscrit: ligne.is_some(),
                elimine_a: ligne.flatten(),
                repondu: reponse.is_some(),
                // Jamais avant la révélation : la réponse partirait avant le chrono.
                correcte: if phase == "question" { None } else { reponse },
            })
        }
    };
    drop(conn);

    let resultat = if phase == "termine" { Some(resultat(pool, id).await?) } else { None };

    Ok(EtatQuiz {
        phase,
        serveur_maintenant: maintenant,
        id,
        titre: q.titre.clone(),
        debut_at: q.debut_at,
        nombre_questions: q.nombre_questions,
        numero,
        fin_phase_at,
        question,
        revelation,
        survivants_par_pays: survivants_par_pays(pool, id).await?,
        inscrits,
        moi,
        resultat,
    })
}

pub async fn lister_quiz(pool: &PgPool) -> Result<Vec<QuizListe>, sqlx::Error> {
    sqlx::query_as::<_, QuizListe>(
        "SELECT q.id, q.titre, q.debut_at, q.nombre_questions, q.duree_question_s, q.pause_s, q.close_at,
                (SELECT COUNT(*) FROM jeu.participant_quiz p WHERE p.quiz_id = q.id) AS inscrits
           FROM jeu.grand_quiz q
          WHERE q.deleted_at IS NULL AND q.etat = 'publie'
            AND q.debut_at < NOW() + INTERVAL '7 days'
            AND q.debut_at + make_interval(secs => (q.duree_question_s + q.pause_s) * q.nombre_questions)
                > NOW() - INTERVAL '7 days'
          ORDER BY ABS(EXTRACT(EPOCH FROM (q.debut_at - NOW()))) LIMIT 30",
    )
    .fetch_all(pool)
    .await
}

/// Tire les questions d'un quiz à sa publication : des épreuves à choix,
/// servables, sans média (faible bande passante), dans les modules retenus,
/// variées par le tirage commun. Erreur s'il n'y en a pas assez.
pub async fn tirer_questions(conn: &mut PgConnection, modules: &[String], nombre: i16) -> Result<Vec<Uuid>, ApiErreur> {
    let tirage = moteur::serie_variee_sql(
        "AND e.type_reponse = 'choix' AND e.media_url IS NULL AND e.module_code = ANY($1)",
        "FALSE",
    );
    let ids: Vec<Uuid> = sqlx::query_scalar(&format!("{tirage} LIMIT $2"))
        .bind(modules)
        .bind(i64::from(nombre))
        .fetch_all(conn)
        .await?;
    if ids.len() < nombre as usize {
        return Err(ApiErreur::Conflit(format!(
            "Pas assez d'épreuves à choix dans ces modules : {} disponibles pour {nombre} questions",
            ids.len()
        )));
    }
    Ok(ids)
}

pub fn fin_du_quiz(q: &GrandQuizRow) -> DateTime<Utc> {
    fin_quiz(q)
}

// ═══ Cartes du fil ═══════════════════════════════════════════════════════════

/// Au plus un match : celui en cours d'abord, puis le prochain dans les 24 h,
/// puis le dernier clos depuis moins de 24 h (carte de résultat).
pub async fn carte_direct(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Option<CarteDirect>, ApiErreur> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.match_direct
          WHERE deleted_at IS NULL AND etat = 'publie'
            AND debut_at < NOW() + INTERVAL '24 hours'
            AND debut_at + make_interval(mins => duree_minutes) > NOW() - INTERVAL '24 hours'
          ORDER BY (debut_at <= NOW() AND NOW() < debut_at + make_interval(mins => duree_minutes)) DESC,
                   (debut_at > NOW()) DESC,
                   ABS(EXTRACT(EPOCH FROM (debut_at - NOW())))
          LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some(id) = id else { return Ok(None) };
    let d = detail_match(pool, id, lecteur).await?;
    Ok(Some(CarteDirect { r#match: d.r#match, etat: d.etat }))
}

/// Au plus un quiz, selon le même ordre que les matchs.
pub async fn carte_grand_quiz(pool: &PgPool) -> Result<Option<CarteGrandQuiz>, ApiErreur> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.grand_quiz q
          WHERE deleted_at IS NULL AND etat = 'publie'
            AND debut_at < NOW() + INTERVAL '24 hours'
            AND debut_at + make_interval(secs => (duree_question_s + pause_s) * nombre_questions)
                > NOW() - INTERVAL '24 hours'
          ORDER BY (debut_at <= NOW() AND NOW() < debut_at
                      + make_interval(secs => (duree_question_s + pause_s) * nombre_questions)) DESC,
                   (debut_at > NOW()) DESC,
                   ABS(EXTRACT(EPOCH FROM (debut_at - NOW())))
          LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some(id) = id else { return Ok(None) };
    resoudre_quiz(pool, id).await?;
    let mut conn = pool.acquire().await?;
    let Some(q) = charger_quiz(&mut conn, id, "").await? else { return Ok(None) };
    let inscrits: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.participant_quiz WHERE quiz_id = $1")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    drop(conn);
    let (phase, _, _) = calendrier(&q, Utc::now());
    let resultat = if phase == "termine" { Some(resultat(pool, id).await?) } else { None };
    Ok(Some(CarteGrandQuiz {
        quiz: QuizBref { id, titre: q.titre, debut_at: q.debut_at, nombre_questions: q.nombre_questions },
        phase,
        inscrits,
        resultat,
    }))
}
