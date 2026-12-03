//! Mini-jeux de carte (feature 021).
//! - `GET  /api/jeu/mystere/zones` (public) : zones jouables au Pays mystère
//! - `POST /api/jeu/mystere/parties` (membre) : lance une série
//! - `POST /api/jeu/parties/{id}/essai` (membre) : un essai sur la manche en cours
//! - `GET  /api/jeu/puzzle/records` (public ; records si membre)
//! - `POST /api/jeu/puzzle/parties` (membre) : lance un puzzle
//! - `POST /api/jeu/puzzle/parties/{id}/terminer` (membre)
//!
//! La Silhouette n'a pas de route : c'est un indice de « Pose le pays ».
//!
//! Le puzzle ne rapporte rien par pièce (décision du porteur) : la forme
//! d'une pièce dit où elle va, un script le résoudrait. Il garde un record et
//! verse une prime UNIQUE par zone. Risque accepté : un script qui attend une
//! seconde par pièce toucherait au plus 6 primes de 10.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{charger_partie_verrouillee, garde_joueur, joueur_optionnel, reponse_partie};
use crate::models::jeu::{PartieRow, PARTIE_COLONNES};
use crate::services::jeu::{self as moteur};
use crate::services::{jeu_mystere, jeu_pose};
use crate::ApiResponse;

/// Prime unique de la première complétion d'une zone au puzzle.
const PRIME_PUZZLE: i32 = 10;
/// En dessous d'une seconde par pièce, la partie ne compte pas.
const MS_MIN_PAR_PIECE: i64 = 1_000;

#[derive(Debug, Serialize)]
pub struct ZoneJouable {
    pub code: &'static str,
    pub libelle: &'static str,
    pub pays: Vec<String>,
    pub disponibles: i64,
}

#[derive(Debug, Deserialize)]
pub struct ZoneRequest {
    pub zone: String,
}

#[derive(Debug, Deserialize)]
pub struct EssaiRequest {
    pub rang: i16,
    pub pays: String,
}

fn zone_valide(zone: &str) -> Result<&'static str, ApiErreur> {
    jeu_pose::ZONES
        .iter()
        .find(|(c, _)| *c == zone.trim())
        .map(|(c, _)| *c)
        .ok_or_else(|| ApiErreur::NonTrouve("Zone inconnue".into()))
}

// ─── Pays mystère ────────────────────────────────────────────────────────────

/// GET /api/jeu/mystere/zones
pub async fn zones_mystere(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let mut zones = Vec::new();
    for (code, libelle) in jeu_pose::ZONES {
        zones.push(ZoneJouable {
            code,
            libelle,
            pays: jeu_pose::iso_de_zone(code),
            disponibles: jeu_mystere::compter_disponibles(&mut conn, code).await?,
        });
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(zones), error: None }))
}

/// POST /api/jeu/mystere/parties
pub async fn lancer_mystere(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<ZoneRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let zone = zone_valide(&body.zone)?;
    let regles = moteur::charger_regles(pool.get_ref()).await?;

    let mut tx = pool.begin().await?;
    // Une seule série ouverte : la précédente se clôt, sa manche affichée
    // compte sans réponse.
    let ouvertes = sqlx::query_as::<_, PartieRow>(&format!(
        "SELECT {PARTIE_COLONNES} FROM jeu.partie
          WHERE utilisateur_id = $1 AND etat = 'en_cours' AND cadre = 'mystere' FOR UPDATE"
    ))
    .bind(utilisateur_id)
    .fetch_all(&mut *tx)
    .await?;
    for mut ouverte in ouvertes {
        moteur::clore(&mut tx, &mut ouverte, &regles).await?;
    }

    let serie = jeu_mystere::composer_serie(&mut tx, utilisateur_id, zone).await?;
    if (serie.len() as i64) < jeu_mystere::MINIMUM_SERIE {
        return Err(ApiErreur::Conflit(
            "Il n'y a pas encore assez de pays mystères dans cette zone".into(),
        ));
    }
    sqlx::query("INSERT INTO jeu.joueur (utilisateur_id) VALUES ($1) ON CONFLICT (utilisateur_id) DO NOTHING")
        .bind(utilisateur_id)
        .execute(&mut *tx)
        .await?;
    let partie = sqlx::query_as::<_, PartieRow>(&format!(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, zone, epreuve_ids)
         VALUES ($1, 'afripulse', 'mystere', $2, $3)
         RETURNING {PARTIE_COLONNES}"
    ))
    .bind(utilisateur_id)
    .bind(zone)
    .bind(&serie)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(reponse_partie(&partie, &regles)),
        error: None,
    }))
}

/// POST /api/jeu/parties/{id}/essai
pub async fn essai(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<EssaiRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let regles = moteur::charger_regles(pool.get_ref()).await?;

    let mut tx = pool.begin().await?;
    let mut partie = charger_partie_verrouillee(&mut tx, path.into_inner(), utilisateur_id).await?;
    let (resultat, vient_de_finir) =
        jeu_mystere::essayer(&mut tx, &mut partie, &regles, body.rang, &body.pays).await?;
    tx.commit().await?;

    if vient_de_finir {
        moteur::apres_fin_de_partie(pool.get_ref(), &partie).await;
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(resultat), error: None }))
}

// ─── Puzzle ──────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RecordPuzzle {
    pub zone: String,
    pub temps_ms: i32,
    pub erreurs: i16,
    pub atteint_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct ZonePuzzle {
    pub code: &'static str,
    pub libelle: &'static str,
    pub pays: Vec<String>,
    pub record: Option<RecordPuzzle>,
}

#[derive(Debug, Serialize)]
pub struct PuzzleLance {
    pub id: Uuid,
    pub zone: String,
    pub pieces: i16,
}

#[derive(Debug, Deserialize)]
pub struct TerminerPuzzleRequest {
    pub erreurs: i16,
}

#[derive(Debug, Serialize)]
pub struct BilanPuzzle {
    pub zone: String,
    pub temps_ms: i32,
    pub erreurs: i16,
    /// `terminee`, ou `suspecte` si trop rapide pour compter.
    pub etat: String,
    pub nouveau_record: bool,
    pub record: Option<RecordPuzzle>,
    /// Prime versée par CETTE partie (0 si la zone était déjà complétée).
    pub prime: i32,
}

/// GET /api/jeu/puzzle/records : les zones, et les records du membre connecté.
pub async fn records_puzzle(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let records: Vec<RecordPuzzle> = match joueur_optionnel(&req) {
        None => Vec::new(),
        Some(uid) => sqlx::query_as(
            "SELECT zone, temps_ms, erreurs, atteint_at FROM jeu.record_puzzle WHERE utilisateur_id = $1",
        )
        .bind(uid)
        .fetch_all(pool.get_ref())
        .await?,
    };
    let mut records = records;
    let zones: Vec<ZonePuzzle> = jeu_pose::ZONES
        .iter()
        .map(|(code, libelle)| {
            let record = records.iter().position(|r| r.zone == *code).map(|i| records.swap_remove(i));
            ZonePuzzle { code, libelle, pays: jeu_pose::iso_de_zone(code), record }
        })
        .collect();
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(zones), error: None }))
}

/// POST /api/jeu/puzzle/parties : le chrono part ici, côté serveur.
pub async fn lancer_puzzle(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<ZoneRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let zone = zone_valide(&body.zone)?;
    let pieces = jeu_pose::iso_de_zone(zone).len() as i16;

    let mut tx = pool.begin().await?;
    // Un puzzle ouvert à la fois : le précédent est abandonné (sans record).
    sqlx::query(
        "DELETE FROM jeu.puzzle_partie WHERE utilisateur_id = $1 AND etat = 'en_cours'",
    )
    .bind(utilisateur_id)
    .execute(&mut *tx)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.puzzle_partie (utilisateur_id, zone, pieces) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(utilisateur_id)
    .bind(zone)
    .bind(pieces)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(PuzzleLance { id, zone: zone.to_string(), pieces }),
        error: None,
    }))
}

/// POST /api/jeu/puzzle/parties/{id}/terminer : temps mesuré par le serveur,
/// record et prime unique.
pub async fn terminer_puzzle(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    body: web::Json<TerminerPuzzleRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    if body.erreurs < 0 {
        return Err(ApiErreur::Validation("Nombre d'erreurs invalide".into()));
    }
    let id = path.into_inner();

    let mut tx = pool.begin().await?;
    let ligne: Option<(String, i16, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT zone, pieces, etat, debut_at FROM jeu.puzzle_partie
          WHERE id = $1 AND utilisateur_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(utilisateur_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (zone, pieces, etat, debut_at) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Puzzle introuvable".into()))?;
    if etat != "en_cours" {
        return Err(ApiErreur::Conflit("Ce puzzle est déjà terminé".into()));
    }

    let temps_ms = (chrono::Utc::now() - debut_at).num_milliseconds().clamp(0, i64::from(i32::MAX));
    let suspecte = temps_ms < i64::from(pieces) * MS_MIN_PAR_PIECE;
    let etat = if suspecte { "suspecte" } else { "terminee" };
    sqlx::query(
        "UPDATE jeu.puzzle_partie SET etat = $2, fin_at = NOW(), erreurs = $3, temps_ms = $4 WHERE id = $1",
    )
    .bind(id)
    .bind(etat)
    .bind(body.erreurs)
    .bind(temps_ms as i32)
    .execute(&mut *tx)
    .await?;

    let mut nouveau_record = false;
    let mut prime = 0;
    if !suspecte {
        nouveau_record = sqlx::query(
            "INSERT INTO jeu.record_puzzle (utilisateur_id, zone, temps_ms, erreurs, partie_id)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (utilisateur_id, zone) DO UPDATE
                SET temps_ms = EXCLUDED.temps_ms, erreurs = EXCLUDED.erreurs,
                    partie_id = EXCLUDED.partie_id, atteint_at = NOW()
              WHERE EXCLUDED.temps_ms < jeu.record_puzzle.temps_ms
                 OR (EXCLUDED.temps_ms = jeu.record_puzzle.temps_ms
                     AND EXCLUDED.erreurs < jeu.record_puzzle.erreurs)",
        )
        .bind(utilisateur_id)
        .bind(&zone)
        .bind(temps_ms as i32)
        .bind(body.erreurs)
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected()
            == 1;
        sqlx::query("INSERT INTO jeu.joueur (utilisateur_id) VALUES ($1) ON CONFLICT (utilisateur_id) DO NOTHING")
            .bind(utilisateur_id)
            .execute(&mut *tx)
            .await?;
        if moteur::crediter(
            &mut tx,
            utilisateur_id,
            PRIME_PUZZLE,
            "puzzle",
            id,
            None,
            &format!("puzzle:{utilisateur_id}:{zone}"),
        )
        .await?
        {
            prime = PRIME_PUZZLE;
        }
    }
    let record: Option<RecordPuzzle> = sqlx::query_as(
        "SELECT zone, temps_ms, erreurs, atteint_at FROM jeu.record_puzzle
          WHERE utilisateur_id = $1 AND zone = $2",
    )
    .bind(utilisateur_id)
    .bind(&zone)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;

    if !suspecte {
        moteur::noter_activite(pool.get_ref(), utilisateur_id).await;
    }

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(BilanPuzzle {
            zone,
            temps_ms: temps_ms as i32,
            erreurs: body.erreurs,
            etat: etat.to_string(),
            nouveau_record,
            record,
            prime,
        }),
        error: None,
    }))
}
