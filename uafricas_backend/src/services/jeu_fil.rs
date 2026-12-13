//! Les cartes de jeu du fil d'actualité (feature 016).
//!
//! Le serveur choisit le CONTENU (quelle manche, quelle affirmation, quels
//! résultats, pour qui) ; la page d'accueil choisit la PLACE et intercale
//! (research R1, R2). Chaque famille est bornée pour qu'un fil de 30
//! publications ne soit pas dominé par le jeu (SC-002).

use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu::{EpreuveRow, ReponseJoueur, EPREUVE_COLONNES};
use crate::models::jeu_bataille::*;
use crate::services::jeu as moteur;
use crate::services::jeu_bataille as batailles;

const MAX_BATAILLES: usize = 3;
const MAX_RESULTATS_BATAILLE: i64 = 2;
const MAX_DUELS: i64 = 2;

/// Toutes les cartes du fil pour `lecteur` (None = visiteur). Une famille en
/// échec est journalisée et omise : le fil ne casse jamais pour le jeu.
pub async fn cartes_du_fil(pool: &PgPool, lecteur: Option<Uuid>) -> Vec<CarteJeu> {
    let mut cartes = Vec::new();

    match cartes_bataille(pool, lecteur).await {
        Ok(c) => cartes.extend(c),
        Err(e) => log::error!("Fil de jeu : batailles indisponibles : {e}"),
    }
    match carte_vrai_ou_fake(pool, lecteur).await {
        Ok(Some(c)) => cartes.push(c),
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : vrai ou fake indisponible : {e}"),
    }
    match cartes_resultats_bataille(pool).await {
        // Jamais deux cartes de la même bataille dans un fil : la manche en
        // cours prime sur un résultat passé, la fin de bataille sur le
        // résultat de sa dernière manche (spec, cas limites).
        Ok(resultats) => {
            let mut vues: Vec<Uuid> = cartes.iter().filter_map(bataille_de).collect();
            for carte in resultats {
                if let Some(id) = bataille_de(&carte) {
                    if vues.contains(&id) {
                        continue;
                    }
                    vues.push(id);
                }
                cartes.push(carte);
            }
        }
        Err(e) => log::error!("Fil de jeu : résultats de bataille indisponibles : {e}"),
    }
    match cartes_match_tournoi(pool, lecteur).await {
        Ok(c) => cartes.extend(c),
        Err(e) => log::error!("Fil de jeu : matchs de tournoi indisponibles : {e}"),
    }
    match cartes_joute(pool, lecteur).await {
        Ok(c) => cartes.extend(c),
        Err(e) => log::error!("Fil de jeu : joutes indisponibles : {e}"),
    }
    // Le direct passe en tête : c'est ce qui se joue maintenant (feature 018).
    match crate::services::jeu_direct::carte_direct(pool, lecteur).await {
        Ok(Some(c)) => {
            // Un résultat reste à sa place ; un match à venir ou en jeu passe en tête.
            let rang = if c.etat.phase == "termine" { cartes.len() } else { 0 };
            cartes.insert(rang, CarteJeu::Direct { id: format!("direct:{}", c.r#match.id), carte: c });
        }
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : direct indisponible : {e}"),
    }
    match crate::services::jeu_direct::carte_grand_quiz(pool).await {
        Ok(Some(c)) => {
            let rang = if c.phase == "termine" { cartes.len() } else { 0 };
            cartes.insert(rang, CarteJeu::GrandQuiz { id: format!("quiz:{}", c.quiz.id), carte: c });
        }
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : grand quiz indisponible : {e}"),
    }
    // La Journée d'un pays (feature 019) : en tête le jour J, à sa place la veille.
    match crate::services::jeu_journee::carte(pool).await {
        Ok(Some(c)) => {
            let rang = if c.phase == "aujourdhui" { 0 } else { cartes.len() };
            cartes.insert(rang, CarteJeu::JourneePays { id: format!("journee:{}", c.journee.id), carte: c });
        }
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : journée d'un pays indisponible : {e}"),
    }
    // La Fresque d'Afrique ouverte (feature 019) passe en tête.
    match crate::services::jeu_fresque::carte(pool).await {
        Ok(Some(c)) => {
            let rang = if c.phase == "ouverte" { 0 } else { cartes.len() };
            cartes.insert(rang, CarteJeu::Fresque { id: format!("fresque:{}", c.fresque.id), carte: c });
        }
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : fresque indisponible : {e}"),
    }
    match carte_podium(pool).await {
        Ok(Some(c)) => cartes.push(c),
        Ok(None) => {}
        Err(e) => log::error!("Fil de jeu : podium indisponible : {e}"),
    }
    if let Some(uid) = lecteur {
        match cartes_duel(pool, uid).await {
            Ok(c) => cartes.extend(c),
            Err(e) => log::error!("Fil de jeu : duels indisponibles : {e}"),
        }
    }
    cartes
}

fn bataille_de(carte: &CarteJeu) -> Option<Uuid> {
    match carte {
        CarteJeu::Bataille { carte, .. } => Some(carte.bataille.id),
        CarteJeu::ResultatManche { carte, .. } => Some(carte.bataille.id),
        CarteJeu::FinBataille { carte, .. } => Some(carte.bataille.id),
        _ => None,
    }
}

// ─── Batailles ───────────────────────────────────────────────────────────────

/// Jusqu'à 3 manches ouvertes, celles où le lecteur n'a pas encore voté en
/// premier. Chaque bataille est résolue avant d'être lue.
async fn cartes_bataille(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Vec<CarteJeu>, sqlx::Error> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.bataille WHERE etat = 'publiee' AND deleted_at IS NULL
          ORDER BY updated_at DESC LIMIT 20",
    )
    .fetch_all(pool)
    .await?;

    let mut a_voter = Vec::new();
    let mut deja_votees = Vec::new();
    for id in ids {
        batailles::resoudre_bataille(pool, id).await?;
        let mut conn = pool.acquire().await?;
        let Some(b) = batailles::charger_bataille(&mut conn, id).await? else { continue };
        let Some(m) = batailles::manche_ouverte(&mut conn, id).await? else { continue };
        drop(conn);
        let carte = batailles::carte_bataille(pool, &b, &m, lecteur, false).await?;
        let entree = CarteJeu::Bataille { id: format!("manche:{}", m.id), carte: carte.clone() };
        if carte.mon_vote.is_none() {
            a_voter.push(entree);
        } else {
            deja_votees.push(entree);
        }
        if a_voter.len() >= MAX_BATAILLES {
            break;
        }
    }
    a_voter.extend(deja_votees);
    a_voter.truncate(MAX_BATAILLES);
    Ok(a_voter)
}

/// Manches closes depuis moins de 48 h (la plus récente par bataille) et
/// batailles terminées depuis moins de 7 jours : 2 cartes au plus (FR-019).
async fn cartes_resultats_bataille(pool: &PgPool) -> Result<Vec<CarteJeu>, sqlx::Error> {
    let mut cartes = Vec::new();

    let terminees: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.bataille
          WHERE etat = 'terminee' AND deleted_at IS NULL AND terminee_at > NOW() - INTERVAL '7 days'
          ORDER BY terminee_at DESC LIMIT $1",
    )
    .bind(MAX_RESULTATS_BATAILLE)
    .fetch_all(pool)
    .await?;
    for id in terminees {
        let mut conn = pool.acquire().await?;
        let Some(b) = batailles::charger_bataille(&mut conn, id).await? else { continue };
        drop(conn);
        let champion = batailles::champion(pool, &b).await?;
        cartes.push(CarteJeu::FinBataille {
            id: format!("fin:{id}"),
            carte: CarteFinBataille {
                bataille: batailles::bref(&b),
                manches_gagnees: champion.as_ref().map_or(0, |c| c.manches_gagnees),
                champion: champion.map(|c| PhotoResultat {
                    libelle: c.libelle,
                    vignette_url: c.vignette_url,
                    serie: c.serie,
                }),
                terminee_at: b.terminee_at.unwrap_or(b.updated_at),
            },
        });
    }

    let reste = MAX_RESULTATS_BATAILLE - cartes.len() as i64;
    if reste > 0 {
        let manches: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT DISTINCT ON (m.bataille_id) m.bataille_id, m.id
               FROM jeu.manche_bataille m
               JOIN jeu.bataille b ON b.id = m.bataille_id
              WHERE m.close_at > NOW() - INTERVAL '48 hours' AND m.issue <> 'annulee'
                AND b.deleted_at IS NULL AND b.etat IN ('publiee', 'terminee')
              ORDER BY m.bataille_id, m.close_at DESC",
        )
        .fetch_all(pool)
        .await?;
        let deja: Vec<Uuid> = cartes.iter().filter_map(bataille_de).collect();
        for (bataille_id, manche_id) in
            manches.into_iter().filter(|(b, _)| !deja.contains(b)).take(reste as usize)
        {
            let mut conn = pool.acquire().await?;
            let Some(b) = batailles::charger_bataille(&mut conn, bataille_id).await? else { continue };
            drop(conn);
            if let Some(carte) = batailles::carte_resultat_manche(pool, &b, manche_id).await? {
                cartes.push(CarteJeu::ResultatManche { id: format!("resultat:{manche_id}"), carte });
            }
        }
    }
    Ok(cartes)
}

// ─── Vrai ou fake ? ──────────────────────────────────────────────────────────

const FILTRE_VRAI_OU_FAKE: &str = "AND e.module_code = 'factcheck' AND e.forme = 'vrai_ou_faux'";

/// Une affirmation que le lecteur n'a jamais jouée. L'ordre est stable sur la
/// journée (graine = lecteur + date) : la même carte revient tant qu'elle n'est
/// pas répondue. Jamais de bonne réponse dans la carte (FR-017).
async fn carte_vrai_ou_fake(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Option<CarteJeu>, sqlx::Error> {
    let graine = lecteur.map(|u| u.to_string()).unwrap_or_default();
    let ligne: Option<(Uuid, String, Vec<String>)> = sqlx::query_as(&format!(
        "SELECT e.id, e.enonce, e.propositions {servable} {filtre}
           AND ($1::uuid IS NULL OR NOT EXISTS (
                SELECT 1 FROM jeu.reponse r WHERE r.utilisateur_id = $1 AND r.epreuve_id = e.id))
         ORDER BY md5(e.id::text || $2 || CURRENT_DATE::text) LIMIT 1",
        servable = moteur::SERVABLE_SQL,
        filtre = FILTRE_VRAI_OU_FAKE,
    ))
    .bind(lecteur)
    .bind(graine)
    .fetch_optional(pool)
    .await?;

    Ok(ligne.map(|(id, enonce, propositions)| CarteJeu::VraiOuFake {
        id: format!("epreuve:{id}"),
        carte: CarteVraiOuFake { epreuve_id: id, enonce, propositions },
    }))
}

/// Répond à une affirmation depuis le fil : une partie de cadre `'fil'` d'une
/// seule épreuve (research R9). Idempotent : un second envoi renvoie la même
/// correction, sans nouveau gain.
pub async fn repondre_vrai_ou_fake(
    pool: &PgPool,
    utilisateur_id: Uuid,
    epreuve_id: Uuid,
    proposition: i16,
) -> Result<(bool, CorrectionVraiOuFake), ApiErreur> {
    let epreuve = sqlx::query_as::<_, EpreuveRow>(&format!(
        "SELECT {EPREUVE_COLONNES} {servable} {filtre} AND e.id = $1",
        servable = moteur::SERVABLE_SQL,
        filtre = FILTRE_VRAI_OU_FAKE,
    ))
    .bind(epreuve_id)
    .fetch_optional(pool)
    .await?;

    // Déjà répondue depuis le fil : même correction, rien d'écrit.
    let existante: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT r.id, r.issue FROM jeu.reponse r
          WHERE r.utilisateur_id = $1 AND r.epreuve_id = $2 AND r.cadre = 'fil'",
    )
    .bind(utilisateur_id)
    .bind(epreuve_id)
    .fetch_optional(pool)
    .await?;
    if let Some((reponse_id, issue)) = existante {
        let correction = correction(pool, epreuve_id, &issue, reponse_id).await?;
        return Ok((false, correction));
    }

    let epreuve = epreuve.ok_or_else(|| ApiErreur::NonTrouve("Affirmation indisponible".into()))?;
    let deja_jouee: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.reponse WHERE utilisateur_id = $1 AND epreuve_id = $2)",
    )
    .bind(utilisateur_id)
    .bind(epreuve_id)
    .fetch_one(pool)
    .await?;
    if deja_jouee {
        return Err(ApiErreur::Conflit("Vous avez déjà répondu à cette affirmation".into()));
    }

    let reponse = ReponseJoueur { cle: Some(proposition), ..Default::default() };
    let bonne = moteur::evaluer(&epreuve, &reponse, None, None)?.unwrap_or(false);
    let issue = if bonne { "bonne" } else { "mauvaise" };

    let mut tx = pool.begin().await?;
    let partie_id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.partie
            (utilisateur_id, module_code, cadre, epreuve_ids, rang_courant, etat, bonnes, terminee_at)
         VALUES ($1, 'factcheck', 'fil', ARRAY[$2::uuid], 1, 'terminee', $3, NOW())
         RETURNING id",
    )
    .bind(utilisateur_id)
    .bind(epreuve_id)
    .bind(i16::from(bonne))
    .fetch_one(&mut *tx)
    .await?;

    // L'unicité `uq_reponse_fil` est le verrou : deux envois simultanés ne
    // créent qu'une réponse, le second repart en arrière sans rien écrire.
    let reponse_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO jeu.reponse
            (partie_id, utilisateur_id, epreuve_id, cadre, rang, proposition_choisie, issue)
         VALUES ($1, $2, $3, 'fil', 1, $4, $5)
         ON CONFLICT (utilisateur_id, epreuve_id) WHERE cadre = 'fil' DO NOTHING
         RETURNING id",
    )
    .bind(partie_id)
    .bind(utilisateur_id)
    .bind(epreuve_id)
    .bind(proposition)
    .bind(issue)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(reponse_id) = reponse_id else {
        tx.rollback().await?;
        return Err(ApiErreur::Conflit("Vous avez déjà répondu à cette affirmation".into()));
    };

    if bonne {
        let regles = moteur::charger_regles(&mut *tx).await?;
        let montant = regles.score_pour(epreuve.difficulte)
            * crate::services::jeu_journee::multiplicateur_epreuve(&mut tx, epreuve.id).await?;
        moteur::crediter(
            &mut tx,
            utilisateur_id,
            montant,
            "partie",
            reponse_id,
            Some("factcheck"),
            &format!("reponse:{reponse_id}"),
        )
        .await?;
        sqlx::query("UPDATE jeu.partie SET score_gagne = $2 WHERE id = $1")
            .bind(partie_id)
            .bind(montant)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    crate::services::jeu_journee::apres_partie(pool, utilisateur_id, partie_id).await;

    Ok((true, correction(pool, epreuve_id, issue, reponse_id).await?))
}

async fn correction(
    pool: &PgPool,
    epreuve_id: Uuid,
    issue: &str,
    reponse_id: Uuid,
) -> Result<CorrectionVraiOuFake, ApiErreur> {
    let (bonne_reponse, explication, type_source, source_id): (Option<i16>, Option<String>, Option<String>, Option<Uuid>) =
        sqlx::query_as(
            "SELECT bonne_reponse, explication, type_source, source_id FROM jeu.epreuve WHERE id = $1",
        )
        .bind(epreuve_id)
        .fetch_one(pool)
        .await?;
    let part: Option<f64> = sqlx::query_scalar(
        "SELECT (100.0 * COUNT(*) FILTER (WHERE issue = 'bonne') / NULLIF(COUNT(*), 0))::float8
           FROM jeu.reponse WHERE epreuve_id = $1 AND issue IN ('bonne', 'mauvaise')",
    )
    .bind(epreuve_id)
    .fetch_one(pool)
    .await?;
    let score: Option<i32> = sqlx::query_scalar(
        "SELECT montant FROM jeu.gain WHERE cle_idempotence = $1 AND annule_at IS NULL",
    )
    .bind(format!("reponse:{reponse_id}"))
    .fetch_optional(pool)
    .await?;
    let mut conn = pool.acquire().await?;
    let lien = moteur::lien_source(&mut conn, type_source.as_deref(), source_id).await?;

    Ok(CorrectionVraiOuFake {
        issue: issue.to_string(),
        bonne_reponse: bonne_reponse.unwrap_or(0),
        explication,
        part_communaute: part.map_or(0, |p| p.round() as i32),
        score_gagne: score.unwrap_or(0),
        lien_source: lien,
    })
}

// ─── Podium de concours ──────────────────────────────────────────────────────

async fn carte_podium(pool: &PgPool) -> Result<Option<CarteJeu>, sqlx::Error> {
    let concours: Option<(Uuid, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT id, titre, resultats_at FROM jeu.concours
          WHERE etat = 'resultats' AND resultats_at > NOW() - INTERVAL '7 days'
          ORDER BY resultats_at DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some((concours_id, titre, resultats_at)) = concours else { return Ok(None) };

    let podium: Vec<(i16, String, String)> = sqlx::query_as(
        "SELECT r.rang, TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')), p.media_url
           FROM jeu.resultat_concours r
           JOIN jeu.participation p ON p.id = r.participation_id
           JOIN iam.utilisateur u ON u.id = p.auteur_id
          WHERE r.concours_id = $1 AND r.rang <= 3 AND p.etat = 'publiee'
          ORDER BY r.rang LIMIT 3",
    )
    .bind(concours_id)
    .fetch_all(pool)
    .await?;
    if podium.is_empty() {
        return Ok(None);
    }
    Ok(Some(CarteJeu::PodiumConcours {
        id: format!("podium:{concours_id}"),
        carte: CartePodium {
            concours_id,
            titre,
            podium: podium
                .into_iter()
                .map(|(rang, auteur, url)| PlaceConcours { rang: i32::from(rang), auteur, vignette_url: url })
                .collect(),
            resultats_at,
        },
    }))
}

// ─── Duels entre amis ────────────────────────────────────────────────────────

/// Duels terminés par une victoire ou un nul depuis moins de 48 h, dont l'un
/// des joueurs est le lecteur ou l'un de ses amis (FR-021). Jamais pour un
/// visiteur.
async fn cartes_duel(pool: &PgPool, lecteur: Uuid) -> Result<Vec<CarteJeu>, sqlx::Error> {
    #[allow(clippy::type_complexity)]
    let duels: Vec<(Uuid, Uuid, Uuid, String, Option<Uuid>, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "WITH amis AS (
             SELECT CASE WHEN utilisateur_a_id = $1 THEN utilisateur_b_id ELSE utilisateur_a_id END AS id
               FROM social.amitie WHERE $1 IN (utilisateur_a_id, utilisateur_b_id)
             UNION SELECT $1)
         SELECT d.id, d.proposant_id, d.adversaire_id, d.issue, d.vainqueur_id, d.termine_at
           FROM jeu.duel d
          WHERE d.etat = 'termine' AND d.issue IN ('victoire', 'nul')
            AND d.termine_at > NOW() - INTERVAL '48 hours'
            AND (d.proposant_id IN (SELECT id FROM amis) OR d.adversaire_id IN (SELECT id FROM amis))
          ORDER BY d.termine_at DESC LIMIT $2",
    )
    .bind(lecteur)
    .bind(MAX_DUELS)
    .fetch_all(pool)
    .await?;

    let mut cartes = Vec::new();
    for (duel_id, a, b, issue, vainqueur_id, termine_at) in duels {
        let mut joueurs = Vec::new();
        for uid in [a, b] {
            let (nom, score): (String, Option<i16>) = sqlx::query_as(
                "SELECT TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')),
                        (SELECT p.bonnes FROM jeu.partie p WHERE p.duel_id = $2 AND p.utilisateur_id = u.id)
                   FROM iam.utilisateur u WHERE u.id = $1",
            )
            .bind(uid)
            .bind(duel_id)
            .fetch_one(pool)
            .await?;
            joueurs.push(JoueurDuel { id: uid, nom, score: i32::from(score.unwrap_or(0)) });
        }
        cartes.push(CarteJeu::Duel {
            id: format!("duel:{duel_id}"),
            carte: CarteDuel { duel_id, joueurs, issue, vainqueur_id, termine_at },
        });
    }
    Ok(cartes)
}

// ─── Matchs de tournoi (feature 017) ─────────────────────────────────────────

const MAX_MATCHS_TOURNOI: usize = 2;

/// Au plus 2 matchs ouverts, d'abord ceux où le lecteur n'a pas voté ; jamais
/// un match où figure sa propre photo (FR-025).
async fn cartes_match_tournoi(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Vec<CarteJeu>, ApiErreur> {
    let mut matchs = crate::services::jeu_tournoi::matchs_ouverts(pool, lecteur).await?;
    matchs.sort_by_key(|(_, m, _)| m.mon_vote.is_some());
    Ok(matchs
        .into_iter()
        .take(MAX_MATCHS_TOURNOI)
        .map(|(c, m, libelle)| CarteJeu::MatchTournoi {
            id: format!("match:{}", m.id),
            carte: CarteMatchTournoi {
                concours: ConcoursBref { id: c.id, titre: c.titre },
                tour_libelle: libelle,
                match_: m,
            },
        })
        .collect())
}

// ─── Bataille des alliances (feature 017) ────────────────────────────────────

/// Une carte de manche ouverte (celle que le lecteur n'a pas encore votée
/// d'abord) et une carte de joute close depuis moins de 48 h ; jamais deux
/// cartes de la même joute.
async fn cartes_joute(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Vec<CarteJeu>, ApiErreur> {
    use crate::services::jeu_alliance as alliances;
    let mut cartes = Vec::new();

    let mut ouvertes = Vec::new();
    for j in alliances::lister(pool).await? {
        if j.close_at.is_some() {
            continue;
        }
        let d = alliances::detail(pool, j.id, lecteur).await?;
        let Some(m) = d.manches.iter().find(|m| m.etat == "ouverte") else { continue };
        let carte = CarteJoute {
            joute: JouteBref { id: j.id, titre: j.titre.clone(), peuples: [j.peuple_a.clone(), j.peuple_b.clone()] },
            manche: MancheBref { numero: m.numero, defi: m.defi.clone(), echeance_at: m.echeance_at },
            repliques: m.repliques.iter().take(4).cloned().collect(),
            mon_camp: d.mon_camp.clone(),
            mon_vote: m.mon_vote,
            score: d.score.clone(),
        };
        ouvertes.push(carte);
    }
    ouvertes.sort_by_key(|c| c.mon_vote.is_some());
    let mut vues: Vec<Uuid> = Vec::new();
    if let Some(c) = ouvertes.into_iter().next() {
        vues.push(c.joute.id);
        cartes.push(CarteJeu::Joute { id: format!("joute:{}", c.joute.id), carte: c });
    }

    let closes: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT j.id, j.titre, a.peuple_a, a.peuple_b FROM jeu.joute j JOIN jeu.alliance a ON a.id = j.alliance_id
          WHERE j.etat = 'publiee' AND j.deleted_at IS NULL AND j.close_at > NOW() - INTERVAL '48 hours'
          ORDER BY j.close_at DESC LIMIT 3",
    )
    .fetch_all(pool)
    .await?;
    if let Some((id, titre, a, b)) = closes.into_iter().find(|(id, ..)| !vues.contains(id)) {
        let d = alliances::detail(pool, id, lecteur).await?;
        let griot = d
            .manches
            .iter()
            .flat_map(|m| m.repliques.iter().filter(|r| r.gagnante))
            .max_by_key(|r| r.voix.unwrap_or(0))
            .cloned();
        cartes.push(CarteJeu::ResultatJoute {
            id: format!("fin-joute:{id}"),
            carte: CarteResultatJoute {
                joute: JouteBref { id, titre, peuples: [a, b] },
                vainqueur: d.vainqueur,
                score: d.score,
                griot,
            },
        });
    }
    Ok(cartes)
}
