//! Tournois à élimination directe (feature 017, research R6 à R9).
//!
//! Le tournoi est un MODE du concours : dépôt, modération, jury, primes et
//! notifications restent ceux de la feature 014. Ce service ne fait que le
//! tableau : sa constitution, l'enchaînement des tours, le vote et les lignes
//! de résultats. Tout se résout à la lecture, sous verrou de la ligne du
//! concours : deux lectures simultanées d'un tour échu n'ouvrent qu'un tour.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_concours::{ConcoursRow, CONCOURS_COLONNES};
use crate::services::jeu_concours::{self as cycle, LigneClassement};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MatchRow {
    pub id: Uuid,
    pub concours_id: Uuid,
    pub tour: i16,
    pub position: i16,
    pub a_id: Option<Uuid>,
    pub b_id: Option<Uuid>,
    pub seed_a: Option<i16>,
    pub seed_b: Option<i16>,
    pub ouvert_at: Option<DateTime<Utc>>,
    pub echeance_at: Option<DateTime<Utc>>,
    pub voix_a: i32,
    pub voix_b: i32,
    pub vainqueur_id: Option<Uuid>,
    pub close_at: Option<DateTime<Utc>>,
}

const COLONNES_MATCH: &str = "id, concours_id, tour, position, a_id, b_id, seed_a, seed_b, ouvert_at, \
     echeance_at, voix_a, voix_b, vainqueur_id, close_at";

/// Une photo dans un match : JAMAIS son auteur avant les résultats (FR-024).
#[derive(Debug, Clone, Serialize)]
pub struct PhotoMatch {
    pub participation_id: Uuid,
    pub media_url: String,
    pub legende: Option<String>,
    pub seed: Option<i16>,
    /// Tournoi vidéo (feature 024) : l'aperçu et la durée de la vidéo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vignette_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duree_ms: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchPublic {
    pub id: Uuid,
    pub tour: i16,
    pub position: i16,
    pub a: Option<PhotoMatch>,
    pub b: Option<PhotoMatch>,
    pub ouvert: bool,
    pub echeance_at: Option<DateTime<Utc>>,
    /// Voix comptées : seulement pour qui a voté, ou une fois le match tranché.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voix_a: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voix_b: Option<i32>,
    pub vainqueur_id: Option<Uuid>,
    pub mon_vote: Option<Uuid>,
    /// Le lecteur est l'auteur d'une des deux photos : il ne vote pas.
    pub ma_photo: bool,
}

#[derive(Debug, Serialize)]
pub struct TourPublic {
    pub tour: i16,
    pub libelle: String,
    pub matchs: Vec<MatchPublic>,
}

#[derive(Debug, Serialize)]
pub struct TableauPublic {
    pub tours: Vec<TourPublic>,
    pub nombre_tours: i16,
}

/// Libellé d'un tour selon le nombre de matchs qu'il compte.
pub fn libelle_tour(matchs_du_tour: usize) -> String {
    match matchs_du_tour {
        1 => "Finale".into(),
        2 => "Demi-finales".into(),
        4 => "Quarts de finale".into(),
        8 => "Huitièmes de finale".into(),
        16 => "Seizièmes de finale".into(),
        n => format!("Tour de {} photos", n * 2),
    }
}

/// L'ordre standard des têtes de série dans un tableau de `places` places :
/// 1 contre la dernière, 2 contre l'avant-dernière, et les deux meilleures ne
/// se croisent qu'en finale (research R7).
pub fn ordre_tetes(places: usize) -> Vec<usize> {
    let mut ordre = vec![1usize, 2];
    while ordre.len() < places {
        let n = ordre.len() * 2 + 1;
        ordre = ordre.iter().flat_map(|&s| [s, n - s]).collect();
    }
    ordre
}

async fn charger_verrouille(conn: &mut PgConnection, id: Uuid) -> Result<Option<ConcoursRow>, sqlx::Error> {
    sqlx::query_as::<_, ConcoursRow>(&format!(
        "SELECT {CONCOURS_COLONNES} FROM jeu.concours c WHERE c.id = $1 FOR UPDATE"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

async fn matchs(conn: &mut PgConnection, concours_id: Uuid) -> Result<Vec<MatchRow>, sqlx::Error> {
    sqlx::query_as::<_, MatchRow>(&format!(
        "SELECT {COLONNES_MATCH} FROM jeu.match_tournoi WHERE concours_id = $1 ORDER BY tour, position"
    ))
    .bind(concours_id)
    .fetch_all(conn)
    .await
}

/// Fait avancer le tableau d'un concours tournoi jusqu'à l'instant présent.
/// Le seuil de participations est vérifié avant par `resoudre_concours`.
pub async fn resoudre_tableau(pool: &PgPool, id: Uuid) -> Result<(), ApiErreur> {
    let mut tx = pool.begin().await?;
    let Some(c) = charger_verrouille(&mut tx, id).await? else { return Ok(()) };
    let maintenant = Utc::now();
    if c.mode != "tournoi" || c.etat != "actif" || maintenant < c.vote_debut || c.tableau_fin_at.is_some() {
        return Ok(());
    }
    let taille = i64::from(c.taille_tableau.unwrap_or(16));

    // 1. Qualification ou non, décidé une fois pour toutes (R6).
    let qualification = match c.qualification {
        Some(q) => q,
        None => {
            let q = cycle::compter_publiees(&mut *tx, id).await? > taille;
            sqlx::query("UPDATE jeu.concours SET qualification = $2, updated_at = NOW() WHERE id = $1")
                .bind(id)
                .bind(q)
                .execute(&mut *tx)
                .await?;
            q
        }
    };
    if qualification && maintenant < c.vote_fin {
        tx.commit().await?;
        return Ok(());
    }

    // 2. Constitution du tableau, si ce n'est pas déjà fait.
    let mut tous = matchs(&mut tx, id).await?;
    if tous.is_empty() {
        let entrants: Vec<Uuid> = if qualification {
            let mut ligne = c.clone();
            ligne.podium_jury = None;
            cycle::classement(&mut tx, &ligne)
                .await?
                .into_iter()
                .take(taille as usize)
                .map(|l| l.participation_id)
                .collect()
        } else {
            // Tirage au sort déterministe et rejouable.
            sqlx::query_scalar(
                "SELECT id FROM jeu.participation WHERE concours_id = $1 AND etat = 'publiee'
                  ORDER BY md5(id::text || concours_id::text) LIMIT $2",
            )
            .bind(id)
            .bind(taille)
            .fetch_all(&mut *tx)
            .await?
        };
        constituer(&mut tx, &c, &entrants, maintenant).await?;
        tous = matchs(&mut tx, id).await?;
    }

    // 3. Trancher le tour échu, ouvrir le suivant ou clore le tableau.
    let duree = Duration::hours(i64::from(c.duree_tour_heures.unwrap_or(24)));
    let nombre_tours = tous.iter().filter(|m| m.tour == 1).count().max(1).ilog2() as i16 + 1;
    loop {
        let tour = tous.iter().map(|m| m.tour).max().unwrap_or(1);
        let du_tour: Vec<&MatchRow> = tous.iter().filter(|m| m.tour == tour).collect();
        let ouverts: Vec<&MatchRow> = du_tour.iter().copied().filter(|m| m.close_at.is_none()).collect();

        if !ouverts.is_empty() {
            if ouverts.iter().any(|m| m.echeance_at.is_some_and(|e| e > maintenant)) {
                break;
            }
            for m in ouverts {
                trancher(&mut tx, m).await?;
            }
            tous = matchs(&mut tx, id).await?;
            continue;
        }

        if tour >= nombre_tours {
            sqlx::query("UPDATE jeu.concours SET tableau_fin_at = NOW(), updated_at = NOW() WHERE id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            break;
        }

        // Tour suivant : le vainqueur du match p va dans le match p / 2.
        let vainqueurs: Vec<(Option<Uuid>, Option<i16>)> = du_tour
            .iter()
            .map(|m| {
                let seed = if m.vainqueur_id == m.a_id { m.seed_a } else { m.seed_b };
                (m.vainqueur_id, seed)
            })
            .collect();
        for (q, paire) in vainqueurs.chunks(2).enumerate() {
            let (a, sa) = paire[0];
            let (b, sb) = paire.get(1).copied().unwrap_or((None, None));
            sqlx::query(
                "INSERT INTO jeu.match_tournoi
                    (concours_id, tour, position, a_id, b_id, seed_a, seed_b, ouvert_at, echeance_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                 ON CONFLICT (concours_id, tour, position) DO NOTHING",
            )
            .bind(id)
            .bind(tour + 1)
            .bind(q as i16)
            .bind(a)
            .bind(b)
            .bind(sa)
            .bind(sb)
            .bind(maintenant)
            .bind(maintenant + duree)
            .execute(&mut *tx)
            .await?;
        }
        tous = matchs(&mut tx, id).await?;
        // Un tour qui vient de s'ouvrir n'est jamais échu : la boucle s'arrête
        // au prochain passage.
    }

    tx.commit().await?;
    Ok(())
}

/// Place les entrants dans le tableau du premier tour. Les places au-delà du
/// nombre de photos sont des exemptions : leur match est tranché d'office.
async fn constituer(
    conn: &mut PgConnection,
    c: &ConcoursRow,
    entrants: &[Uuid],
    maintenant: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let n = entrants.len();
    if n < 2 {
        return Ok(());
    }
    let places = n.next_power_of_two().min(usize::from(c.taille_tableau.unwrap_or(16) as u16));
    let ordre = ordre_tetes(places);
    let duree = Duration::hours(i64::from(c.duree_tour_heures.unwrap_or(24)));

    for p in 0..places / 2 {
        let (sa, sb) = (ordre[2 * p], ordre[2 * p + 1]);
        let a = entrants.get(sa - 1).copied();
        let b = entrants.get(sb - 1).copied();
        let exemption = b.is_none();
        sqlx::query(
            "INSERT INTO jeu.match_tournoi
                (concours_id, tour, position, a_id, b_id, seed_a, seed_b, ouvert_at, echeance_at,
                 vainqueur_id, close_at)
             VALUES ($1, 1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             ON CONFLICT (concours_id, tour, position) DO NOTHING",
        )
        .bind(c.id)
        .bind(p as i16)
        .bind(a)
        .bind(b)
        .bind(sa as i16)
        .bind(b.map(|_| sb as i16))
        .bind((!exemption).then_some(maintenant))
        .bind((!exemption).then_some(maintenant + duree))
        .bind(if exemption { a } else { None })
        .bind(exemption.then_some(maintenant))
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query("UPDATE jeu.concours SET tableau_debut_at = $2, updated_at = NOW() WHERE id = $1")
        .bind(c.id)
        .bind(maintenant)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

async fn est_publiee(conn: &mut PgConnection, id: Option<Uuid>) -> Result<bool, sqlx::Error> {
    let Some(id) = id else { return Ok(false) };
    Ok(sqlx::query_scalar::<_, bool>("SELECT etat = 'publiee' FROM jeu.participation WHERE id = $1")
        .bind(id)
        .fetch_optional(conn)
        .await?
        .unwrap_or(false))
}

/// Tranche un match échu : le plus de voix comptées ; à égalité ou sans voix,
/// la meilleure tête de série ; une photo qui n'est plus publiée perd d'office.
async fn trancher(conn: &mut PgConnection, m: &MatchRow) -> Result<(), sqlx::Error> {
    let a_ok = est_publiee(conn, m.a_id).await?;
    let b_ok = est_publiee(conn, m.b_id).await?;
    let a_d_abord = m.seed_a.unwrap_or(i16::MAX) <= m.seed_b.unwrap_or(i16::MAX);
    let vainqueur = match (a_ok, b_ok) {
        (true, false) => m.a_id,
        (false, true) => m.b_id,
        (false, false) => None,
        (true, true) if m.voix_a > m.voix_b => m.a_id,
        (true, true) if m.voix_b > m.voix_a => m.b_id,
        _ if a_d_abord => m.a_id,
        _ => m.b_id,
    };
    sqlx::query("UPDATE jeu.match_tournoi SET vainqueur_id = $2, close_at = NOW() WHERE id = $1 AND close_at IS NULL")
        .bind(m.id)
        .bind(vainqueur)
        .execute(conn)
        .await?;
    Ok(())
}

// ─── Vote ────────────────────────────────────────────────────────────────────

/// Vote dans un match ouvert. Idempotent ; l'auteur d'une des deux photos ne
/// vote pas ; la voix d'un compte créé après l'ouverture du tour n'est pas
/// comptée (FR-020, FR-022).
pub async fn voter(
    pool: &PgPool,
    utilisateur_id: Uuid,
    concours_id: Uuid,
    match_id: Uuid,
    choix_id: Uuid,
) -> Result<MatchPublic, ApiErreur> {
    cycle::resoudre_concours(pool, concours_id).await?;

    let mut tx = pool.begin().await?;
    let m = sqlx::query_as::<_, MatchRow>(&format!(
        "SELECT {COLONNES_MATCH} FROM jeu.match_tournoi WHERE id = $1 AND concours_id = $2 FOR UPDATE"
    ))
    .bind(match_id)
    .bind(concours_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Match introuvable".into()))?;

    let ouvert = m.close_at.is_none() && m.echeance_at.is_some_and(|e| e > Utc::now());
    if !ouvert {
        return Err(ApiErreur::Conflit("Ce tour est terminé".into()));
    }
    if Some(choix_id) != m.a_id && Some(choix_id) != m.b_id {
        return Err(ApiErreur::Validation("Cette photo ne participe pas à ce match".into()));
    }
    let auteur: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.participation WHERE id = ANY($1) AND auteur_id = $2)",
    )
    .bind(vec![m.a_id, m.b_id].into_iter().flatten().collect::<Vec<_>>())
    .bind(utilisateur_id)
    .fetch_one(&mut *tx)
    .await?;
    if auteur {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas voter dans un match où figure votre photo".into()));
    }

    let mut comptee: bool = sqlx::query_scalar("SELECT created_at < $2 FROM iam.utilisateur WHERE id = $1")
        .bind(utilisateur_id)
        .bind(m.ouvert_at)
        .fetch_one(&mut *tx)
        .await?;

    // Tournoi vidéo (feature 024) : la voix ne compte que si le votant a ouvert
    // le match depuis au moins `min(plus courte, 20 s)`, mesuré par le serveur
    // (comme le vote à l'aveugle, spec 015 FR-017). Sinon : enregistrée, non
    // comptée.
    let format: String = sqlx::query_scalar("SELECT format FROM jeu.concours WHERE id = $1")
        .bind(concours_id)
        .fetch_one(&mut *tx)
        .await?;
    if format == "video" && comptee {
        let delai_ms: Option<i64> = sqlx::query_scalar(
            "SELECT LEAST(MIN(duree_ms), 20000)::bigint FROM jeu.participation WHERE id = ANY($1)",
        )
        .bind(vec![m.a_id, m.b_id].into_iter().flatten().collect::<Vec<_>>())
        .fetch_one(&mut *tx)
        .await?;
        let vue_depuis_ms: Option<i64> = sqlx::query_scalar(
            "SELECT (EXTRACT(EPOCH FROM (NOW() - vue_at)) * 1000)::bigint
               FROM jeu.vue_match WHERE match_id = $1 AND utilisateur_id = $2",
        )
        .bind(m.id)
        .bind(utilisateur_id)
        .fetch_optional(&mut *tx)
        .await?;
        comptee = matches!(vue_depuis_ms, Some(v) if v >= delai_ms.unwrap_or(20_000));
    }
    let insere = sqlx::query(
        "INSERT INTO jeu.voix_match (match_id, utilisateur_id, choix_id, comptee)
         VALUES ($1, $2, $3, $4) ON CONFLICT (match_id, utilisateur_id) DO NOTHING",
    )
    .bind(m.id)
    .bind(utilisateur_id)
    .bind(choix_id)
    .bind(comptee)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    if insere && comptee {
        let pour_a = Some(choix_id) == m.a_id;
        sqlx::query(
            "UPDATE jeu.match_tournoi SET voix_a = voix_a + $2::int, voix_b = voix_b + $3::int WHERE id = $1",
        )
        .bind(m.id)
        .bind(i32::from(pour_a))
        .bind(i32::from(!pour_a))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let mut conn = pool.acquire().await?;
    let m = sqlx::query_as::<_, MatchRow>(&format!("SELECT {COLONNES_MATCH} FROM jeu.match_tournoi WHERE id = $1"))
        .bind(match_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(match_public(&mut conn, &m, Some(utilisateur_id)).await?)
}

// ─── Lecture ─────────────────────────────────────────────────────────────────

async fn photo(conn: &mut PgConnection, id: Option<Uuid>, seed: Option<i16>) -> Result<Option<PhotoMatch>, sqlx::Error> {
    let Some(id) = id else { return Ok(None) };
    let ligne: Option<(String, Option<String>, Option<String>, Option<i32>)> = sqlx::query_as(
        "SELECT media_url, legende, vignette_url, duree_ms FROM jeu.participation WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(ligne.map(|(media_url, legende, vignette_url, duree_ms)| PhotoMatch {
        participation_id: id,
        media_url,
        legende,
        seed,
        vignette_url,
        duree_ms,
    }))
}

pub async fn match_public(
    conn: &mut PgConnection,
    m: &MatchRow,
    lecteur: Option<Uuid>,
) -> Result<MatchPublic, sqlx::Error> {
    let (mon_vote, ma_photo) = match lecteur {
        Some(uid) => {
            // Première ouverture du match par ce lecteur (feature 024) : le
            // délai de visionnage d'un tournoi vidéo se mesure depuis elle.
            if m.close_at.is_none() && m.ouvert_at.is_some() {
                sqlx::query(
                    "INSERT INTO jeu.vue_match (match_id, utilisateur_id) VALUES ($1, $2)
                     ON CONFLICT DO NOTHING",
                )
                .bind(m.id)
                .bind(uid)
                .execute(&mut *conn)
                .await?;
            }
            let vote: Option<Uuid> = sqlx::query_scalar(
                "SELECT choix_id FROM jeu.voix_match WHERE match_id = $1 AND utilisateur_id = $2",
            )
            .bind(m.id)
            .bind(uid)
            .fetch_optional(&mut *conn)
            .await?;
            let mienne: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM jeu.participation WHERE id = ANY($1) AND auteur_id = $2)",
            )
            .bind(vec![m.a_id, m.b_id].into_iter().flatten().collect::<Vec<_>>())
            .bind(uid)
            .fetch_one(&mut *conn)
            .await?;
            (vote, mienne)
        }
        None => (None, false),
    };
    let ouvert = m.close_at.is_none() && m.ouvert_at.is_some();
    let voix_visibles = !ouvert || mon_vote.is_some();
    Ok(MatchPublic {
        id: m.id,
        tour: m.tour,
        position: m.position,
        a: photo(conn, m.a_id, m.seed_a).await?,
        b: photo(conn, m.b_id, m.seed_b).await?,
        ouvert,
        echeance_at: m.echeance_at,
        voix_a: voix_visibles.then_some(m.voix_a),
        voix_b: voix_visibles.then_some(m.voix_b),
        vainqueur_id: m.vainqueur_id,
        mon_vote,
        ma_photo,
    })
}

/// Le tableau complet, tours passés et tour en cours (FR-026).
pub async fn tableau_public(pool: &PgPool, c: &ConcoursRow, lecteur: Option<Uuid>) -> Result<TableauPublic, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let tous = matchs(&mut conn, c.id).await?;
    let premier = tous.iter().filter(|m| m.tour == 1).count();
    let nombre_tours = if premier == 0 { 0 } else { premier.ilog2() as i16 + 1 };
    let mut tours: Vec<TourPublic> = Vec::new();
    for m in &tous {
        let public = match_public(&mut conn, m, lecteur).await?;
        match tours.last_mut() {
            Some(t) if t.tour == m.tour => t.matchs.push(public),
            _ => tours.push(TourPublic { tour: m.tour, libelle: String::new(), matchs: vec![public] }),
        }
    }
    for t in &mut tours {
        // Le libellé dit la taille du tour dans le tableau complet.
        t.libelle = libelle_tour(premier >> (t.tour - 1));
    }
    Ok(TableauPublic { tours, nombre_tours })
}

/// Matchs ouverts de tous les tournois en cours, pour les cartes du fil : un
/// lecteur ne reçoit jamais un match où figure sa propre photo.
pub async fn matchs_ouverts(pool: &PgPool, lecteur: Option<Uuid>) -> Result<Vec<(ConcoursRow, MatchPublic, String)>, ApiErreur> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.concours
          WHERE mode = 'tournoi' AND etat = 'actif' AND vote_debut <= NOW() AND tableau_fin_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    let mut resultat = Vec::new();
    for id in ids {
        let c = cycle::resoudre_concours(pool, id).await?;
        let mut conn = pool.acquire().await?;
        let tous = matchs(&mut conn, id).await?;
        let premier = tous.iter().filter(|m| m.tour == 1).count();
        for m in tous.iter().filter(|m| m.close_at.is_none() && m.ouvert_at.is_some()) {
            let public = match_public(&mut conn, m, lecteur).await?;
            if !public.ma_photo {
                resultat.push((c.clone(), public, libelle_tour(premier >> (m.tour - 1))));
            }
        }
    }
    Ok(resultat)
}

// ─── Résultats (research R9) ─────────────────────────────────────────────────

/// Les lignes de résultat d'un tournoi : rang selon le tour d'élimination
/// (vainqueur 1, finaliste 2, demi-finalistes 3, quarts 5…), podium du jury
/// en tête comme pour un concours ordinaire ; les photos non qualifiées
/// viennent après le tableau.
pub async fn lignes_resultats(conn: &mut PgConnection, c: &ConcoursRow) -> Result<Vec<LigneClassement>, sqlx::Error> {
    let tous = matchs(conn, c.id).await?;
    let premier = tous.iter().filter(|m| m.tour == 1).count().max(1);
    let nombre_tours = premier.ilog2() as i16 + 1;
    let places = (premier * 2) as i16;

    // Pour chaque photo du tableau : matchs joués et gagnés, tour d'élimination.
    let mut bilan: HashMap<Uuid, (i32, i32, Option<i16>)> = HashMap::new();
    for m in &tous {
        let vrai_match = m.a_id.is_some() && m.b_id.is_some();
        for p in [m.a_id, m.b_id].into_iter().flatten() {
            let e = bilan.entry(p).or_insert((0, 0, None));
            if vrai_match {
                e.1 += 1;
                if m.vainqueur_id == Some(p) {
                    e.0 += 1;
                }
            }
            if m.close_at.is_some() && m.vainqueur_id != Some(p) {
                e.2 = Some(m.tour);
            }
        }
    }

    let publiees: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT p.id, p.auteur_id FROM jeu.participation p
           JOIN iam.utilisateur u ON u.id = p.auteur_id AND u.deleted_at IS NULL AND u.etat::text <> 'suspendu'
          WHERE p.concours_id = $1 AND p.etat = 'publiee' ORDER BY p.created_at",
    )
    .bind(c.id)
    .fetch_all(&mut *conn)
    .await?;

    let podium = c.podium_jury.clone().unwrap_or_default();
    let mut lignes: Vec<LigneClassement> = publiees
        .into_iter()
        .map(|(participation_id, auteur_id)| {
            let (victoires, duels, elimine) = bilan.get(&participation_id).copied().unwrap_or((0, 0, None));
            let rang = match (bilan.contains_key(&participation_id), elimine) {
                (false, _) => places + 1,
                (true, None) => 1,
                (true, Some(t)) => (1i16 << (nombre_tours - t)) + 1,
            };
            LigneClassement {
                participation_id,
                auteur_id,
                rang,
                victoires,
                duels,
                taux: if duels > 0 { f64::from(victoires) / f64::from(duels) } else { 0.0 },
                sous_seuil: false,
                place_jury: podium.iter().position(|p| *p == participation_id).map(|i| (i + 1) as i16),
            }
        })
        .collect();

    // Le podium du jury prend la tête dans l'ordre qu'il a fixé ; le reste
    // garde son rang de tableau, décalé derrière le jury.
    if !podium.is_empty() {
        lignes.sort_by_key(|l| (l.place_jury.is_none(), l.place_jury.unwrap_or(0), l.rang));
        let jury = lignes.iter().filter(|l| l.place_jury.is_some()).count() as i16;
        for l in &mut lignes {
            l.rang = match l.place_jury {
                Some(p) => p,
                None => l.rang + jury,
            };
        }
    } else {
        lignes.sort_by_key(|l| l.rang);
    }
    Ok(lignes)
}
