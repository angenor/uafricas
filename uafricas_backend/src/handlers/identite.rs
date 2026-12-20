//! Niveau d'identification des membres (migration 69).
//!
//! Le niveau (1 à 3) est public : c'est le point de couleur près du nom. Ce
//! qui le fonde ne l'est jamais. Le numéro de téléphone n'est pas servi ici,
//! et la pièce d'identité, chiffrée par `services::coffre`, n'est lue que par
//! l'équipe (`handlers::admin::identites`) puis effacée dès sa décision.

use std::collections::HashMap;

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::services::{audit, coffre as chiffrement};
use crate::ApiResponse;

/// Dossier des pièces sous `COFFRE_DIR`, à côté des coffres familiaux dont
/// l'identifiant est toujours un UUID v4 : aucun ne peut être celui-ci.
pub const DOSSIER: Uuid = Uuid::nil();
const TAILLE_MAX: usize = 10 * 1024 * 1024;
const MEMBRES_PAR_APPEL: usize = 100;
const DEPOTS_PAR_SEMAINE: i64 = 5;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Deserialize)]
pub struct NiveauxQuery {
    /// UUID séparés par des virgules
    pub ids: String,
}

/// GET /api/utilisateurs/niveaux?ids=… : niveau de plusieurs membres d'un coup.
/// Un compte inactif ou inconnu est absent de la réponse.
pub async fn niveaux(
    pool: web::Data<PgPool>,
    query: web::Query<NiveauxQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let ids: Vec<Uuid> = query
        .ids
        .split(',')
        .filter_map(|s| Uuid::parse_str(s.trim()).ok())
        .take(MEMBRES_PAR_APPEL)
        .collect();
    let lignes: Vec<(Uuid, i16)> = sqlx::query_as(
        "SELECT id, iam.niveau_identification(telephone, documents_verifie)
           FROM iam.utilisateur
          WHERE id = ANY($1) AND deleted_at IS NULL AND etat = 'actif'",
    )
    .bind(&ids)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().collect::<HashMap<_, _>>()))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct MaPiece {
    pub type_piece: String,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub created_at: DateTime<Utc>,
    pub decide_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct MonIdentification {
    pub niveau: i16,
    /// Le dépôt est-il possible sur ce serveur (clé de chiffrement présente) ?
    pub depot_ouvert: bool,
    pub piece: Option<MaPiece>,
}

async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<(Uuid, i16), ApiErreur> {
    let uid = extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".into()))?;
    let niveau: i16 = sqlx::query_scalar(
        "SELECT iam.niveau_identification(telephone, documents_verifie)
           FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL AND etat = 'actif'",
    )
    .bind(uid)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::AccesInterdit("Compte inactif.".into()))?;
    Ok((uid, niveau))
}

/// GET /api/identite
pub async fn mon_identification(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let (uid, niveau) = membre_actif(&pool, &req).await?;
    let piece = sqlx::query_as(
        "SELECT type_piece, etat, motif_refus, created_at, decide_at
           FROM iam.piece_identite WHERE utilisateur_id = $1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(uid)
    .fetch_optional(pool.get_ref())
    .await?;
    Ok(ok(MonIdentification { niveau, depot_ouvert: chiffrement::actif(), piece }))
}

struct Depot {
    type_piece: String,
    faces: Vec<(&'static str, Vec<u8>)>,
}

async fn lire_depot(mut payload: Multipart) -> Result<Depot, ApiErreur> {
    let mut depot = Depot { type_piece: String::new(), faces: Vec::new() };
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
        let nom = champ
            .content_disposition()
            .and_then(|c| c.get_name().map(str::to_string))
            .unwrap_or_default();
        let face = match nom.as_str() {
            "recto" => Some("recto"),
            "verso" => Some("verso"),
            _ => None,
        };
        let limite = if face.is_some() { TAILLE_MAX } else { 100 };
        let mut octets = Vec::new();
        while let Some(morceau) = champ.next().await {
            let data = morceau.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
            if octets.len() + data.len() > limite {
                return Err(ApiErreur::Validation("Fichier trop volumineux : 10 Mo au plus.".into()));
            }
            octets.extend_from_slice(&data);
        }
        match face {
            Some(f) if !octets.is_empty() && !depot.faces.iter().any(|(x, _)| *x == f) => depot.faces.push((f, octets)),
            None if nom == "type_piece" => depot.type_piece = String::from_utf8(octets).unwrap_or_default(),
            _ => {}
        }
    }
    Ok(depot)
}

/// POST /api/identite (multipart : type_piece, recto, verso facultatif)
pub async fn deposer(req: HttpRequest, pool: web::Data<PgPool>, payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let (uid, niveau) = membre_actif(&pool, &req).await?;
    match niveau {
        3 => return Err(ApiErreur::Conflit("Votre identité est déjà validée.".into())),
        1 => return Err(ApiErreur::Validation("Renseignez d'abord votre numéro de téléphone.".into())),
        _ => {}
    }
    if !chiffrement::actif() {
        return Err(ApiErreur::Validation("Le dépôt de pièces n'est pas ouvert sur ce serveur.".into()));
    }
    let recents: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM iam.piece_identite
          WHERE utilisateur_id = $1 AND created_at > NOW() - INTERVAL '7 days'",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    if recents >= DEPOTS_PAR_SEMAINE {
        return Err(ApiErreur::LimiteAtteinte("Trop de dépôts cette semaine. Réessayez dans quelques jours.".into()));
    }

    let depot = lire_depot(payload).await?;
    if !["passeport", "carte_identite"].contains(&depot.type_piece.as_str()) {
        return Err(ApiErreur::Validation("Choisissez passeport ou carte d'identité.".into()));
    }
    if !depot.faces.iter().any(|(f, _)| *f == "recto") {
        return Err(ApiErreur::Validation("Joignez la photo de votre pièce.".into()));
    }
    let mut types = Vec::with_capacity(depot.faces.len());
    for (_, octets) in &depot.faces {
        types.push(
            chiffrement::type_reconnu(octets)
                .ok_or_else(|| ApiErreur::Validation("Formats acceptés : PDF, JPEG, PNG ou WebP.".into()))?,
        );
    }

    let mut tx = pool.begin().await?;
    let piece_id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.piece_identite (utilisateur_id, type_piece) VALUES ($1, $2)
         ON CONFLICT (utilisateur_id) WHERE etat IN ('en_attente', 'validee') DO NOTHING
         RETURNING id",
    )
    .bind(uid)
    .bind(&depot.type_piece)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Une pièce est déjà en cours de contrôle.".into()))?;

    let mut ecrits: Vec<Uuid> = Vec::new();
    let resultat: Result<(), ApiErreur> = async {
        for ((face, octets), type_mime) in depot.faces.iter().zip(types) {
            let fichier_id = Uuid::new_v4();
            let cle = chiffrement::deposer(DOSSIER, fichier_id, octets)?;
            ecrits.push(fichier_id);
            sqlx::query(
                "INSERT INTO iam.piece_identite_fichier (id, piece_id, face, type_mime, cle_chiffree, empreinte)
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(fichier_id)
            .bind(piece_id)
            .bind(*face)
            .bind(type_mime)
            .bind(cle)
            .bind(chiffrement::empreinte(octets))
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    .await;
    if let Err(e) = resultat {
        ecrits.iter().for_each(|f| chiffrement::effacer(DOSSIER, *f));
        return Err(e);
    }

    audit::log_action(
        pool.get_ref(), Some(uid), "identite.depot", "iam", "piece_identite", Some(piece_id), None, None,
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(serde_json::json!({ "id": piece_id })))
}

/// DELETE /api/identite : le membre retire la pièce qui attend son contrôle.
pub async fn retirer(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(&pool, &req).await?;
    if !purger_en_attente(&pool, uid).await? {
        return Err(ApiErreur::NonTrouve("Aucune pièce en attente.".into()));
    }
    Ok(ok(serde_json::json!({ "retiree": true })))
}

/// Efface la pièce en attente d'un membre, fichiers compris (retrait par
/// lui-même, suppression du compte). Vrai s'il y en avait une.
pub async fn purger_en_attente(pool: &PgPool, utilisateur_id: Uuid) -> Result<bool, ApiErreur> {
    let mut tx = pool.begin().await?;
    let Some(piece_id) = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM iam.piece_identite WHERE utilisateur_id = $1 AND etat = 'en_attente' FOR UPDATE",
    )
    .bind(utilisateur_id)
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(false);
    };
    let fichiers = effacer_lignes(&mut tx, piece_id).await?;
    sqlx::query("DELETE FROM iam.piece_identite WHERE id = $1").bind(piece_id).execute(&mut *tx).await?;
    tx.commit().await?;
    fichiers.iter().for_each(|f| chiffrement::effacer(DOSSIER, *f));
    Ok(true)
}

/// Supprime les lignes (donc les clés) des fichiers d'une pièce et rend leurs
/// identifiants : les fichiers eux-mêmes s'effacent APRÈS le commit.
pub async fn effacer_lignes(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    piece_id: Uuid,
) -> Result<Vec<Uuid>, ApiErreur> {
    Ok(sqlx::query_scalar("DELETE FROM iam.piece_identite_fichier WHERE piece_id = $1 RETURNING id")
        .bind(piece_id)
        .fetch_all(&mut **tx)
        .await?)
}
