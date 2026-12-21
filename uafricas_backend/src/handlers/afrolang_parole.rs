// ════════════════════════════════════════════════════════════════════════════
// AfroLang, étape 2 : le tour de parole en salle (migration 79)
//
// « Les timides savent quand parler » (note du 18/12/2026, §4) : une personne
// demande la parole, la modération la donne ou la refuse, toute la salle voit qui
// l'a. L'état vit en base (`afrolang.demande_parole`, `session.parole_a`) ; chaque
// changement est annoncé à la salle par un paquet LiveKit `moderation.parole`,
// sur lequel les navigateurs relisent l'état ici (on ne croit pas le paquet).
//
//   GET    /api/afrolang/sessions/{id}/parole            présent : qui parle, qui attend
//   POST   /api/afrolang/sessions/{id}/parole/demande    présent : demander la parole
//   DELETE /api/afrolang/sessions/{id}/parole/demande    présent : retirer sa demande
//   POST   /api/afrolang/sessions/{id}/parole/donner     modération : { utilisateur_id }
//   POST   /api/afrolang/sessions/{id}/parole/refuser    modération : { utilisateur_id }
//   POST   /api/afrolang/sessions/{id}/parole/rendre     celui qui parle, ou la modération
//   POST   /api/afrolang/sessions/{id}/reaction          présent : { animal }, montré à toute la salle
//   PUT    /api/afrolang/sessions/{id}/etat-salle        modération : { theme, tableau }, dans la room
//
// Donner la parole n'ouvre pas le micro de force : la personne l'ouvre elle-même.
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::LivekitConfig;
use crate::errors::ApiErreur;
use crate::handlers::afrolang::{diffuser_moderation, est_moderateur_actif, verifier_participant_actif};
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::ApiResponse;

/// Demandes en attente au plus par séance : au-delà, la file ne sert plus.
const DEMANDES_MAX: i64 = 50;

#[derive(Deserialize)]
pub struct CorpsCible {
    utilisateur_id: Uuid,
}

fn connecte(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req).ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))
}

/// État du tour de parole : qui l'a, depuis quand, et la file des demandes.
/// Une personne sortie de la salle ne garde ni la parole ni sa demande.
async fn etat(pool: &PgPool, session_id: Uuid) -> Result<Value, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        r#"
        SELECT jsonb_build_object(
          'parole_a', (SELECT jsonb_build_object(
                          'utilisateur_id', u.id::text,
                          'nom', btrim(COALESCE(u.prenom, '') || ' ' || u.nom),
                          'depuis', (EXTRACT(EPOCH FROM s.parole_depuis) * 1000)::bigint)
                         FROM iam.utilisateur u
                        WHERE u.id = s.parole_a
                          AND EXISTS (SELECT 1 FROM afrolang.session_participant p
                                       WHERE p.session_id = s.id AND p.utilisateur_id = u.id
                                         AND p.quitte_at IS NULL)),
          'demandes', COALESCE((
              SELECT jsonb_agg(jsonb_build_object(
                       'utilisateur_id', u.id::text,
                       'nom', btrim(COALESCE(u.prenom, '') || ' ' || u.nom),
                       'depuis', (EXTRACT(EPOCH FROM d.demandee_at) * 1000)::bigint)
                     ORDER BY d.demandee_at)
                FROM afrolang.demande_parole d
                JOIN iam.utilisateur u ON u.id = d.utilisateur_id
                JOIN afrolang.session_participant p
                  ON p.session_id = d.session_id AND p.utilisateur_id = d.utilisateur_id
                 AND p.quitte_at IS NULL
               WHERE d.session_id = s.id), '[]'::jsonb))
          FROM afrolang.session s
         WHERE s.id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Séance introuvable.".into()))?;
    Ok(v)
}

async fn session_en_cours(pool: &PgPool, session_id: Uuid) -> Result<(), ApiErreur> {
    let en_cours: Option<bool> =
        sqlx::query_scalar("SELECT etat = 'en_cours' FROM afrolang.session WHERE id = $1")
            .bind(session_id)
            .fetch_optional(pool)
            .await?;
    match en_cours {
        Some(true) => Ok(()),
        Some(false) => Err(ApiErreur::Validation("La séance est terminée.".into())),
        None => Err(ApiErreur::NonTrouve("Séance introuvable.".into())),
    }
}

/// Annonce le changement à la salle, puis rend l'état à qui a agi.
async fn annoncer(pool: &PgPool, livekit: &LivekitConfig, session_id: Uuid) -> Result<HttpResponse, ApiErreur> {
    let v = etat(pool, session_id).await?;
    diffuser_moderation(livekit, session_id, "parole", json!({ "session_id": session_id })).await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(v), error: None }))
}

/// GET /api/afrolang/sessions/{id}/parole
pub async fn lire(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    verifier_participant_actif(pool.get_ref(), session_id, uid).await?;
    let mut v = etat(pool.get_ref(), session_id).await?;
    // Qui modère : la salle montre la carte de la modération à qui y a droit ;
    // le serveur revérifie chaque geste.
    v["je_modere"] = json!(est_moderateur_actif(pool.get_ref(), session_id, uid).await?.is_some());
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(v), error: None }))
}

/// POST /api/afrolang/sessions/{id}/parole/demande
pub async fn demander(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    session_en_cours(pool, session_id).await?;
    verifier_participant_actif(pool, session_id, uid).await?;
    let nombre: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM afrolang.demande_parole WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(pool)
        .await?;
    if nombre >= DEMANDES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Beaucoup de personnes attendent déjà la parole.".into()));
    }
    sqlx::query(
        "INSERT INTO afrolang.demande_parole (session_id, utilisateur_id)
         SELECT $1, $2 WHERE NOT EXISTS (SELECT 1 FROM afrolang.session WHERE id = $1 AND parole_a = $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(session_id)
    .bind(uid)
    .execute(pool)
    .await?;
    annoncer(pool, livekit.get_ref(), session_id).await
}

/// DELETE /api/afrolang/sessions/{id}/parole/demande
pub async fn retirer_demande(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    sqlx::query("DELETE FROM afrolang.demande_parole WHERE session_id = $1 AND utilisateur_id = $2")
        .bind(session_id)
        .bind(uid)
        .execute(pool)
        .await?;
    annoncer(pool, livekit.get_ref(), session_id).await
}

async fn exiger_moderation(pool: &PgPool, session_id: Uuid, uid: Uuid) -> Result<(), ApiErreur> {
    est_moderateur_actif(pool, session_id, uid)
        .await?
        .map(|_| ())
        .ok_or_else(|| ApiErreur::AccesInterdit("La modération de la salle donne la parole.".into()))
}

/// POST /api/afrolang/sessions/{id}/parole/donner : la parole passe à une
/// personne présente ; sa demande est close.
pub async fn donner(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<CorpsCible>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    session_en_cours(pool, session_id).await?;
    exiger_moderation(pool, session_id, uid).await?;
    let cible = corps.utilisateur_id;
    verifier_participant_actif(pool, session_id, cible)
        .await
        .map_err(|_| ApiErreur::Validation("Cette personne n'est plus dans la salle.".into()))?;
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE afrolang.session SET parole_a = $2, parole_depuis = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(session_id)
        .bind(cible)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM afrolang.demande_parole WHERE session_id = $1 AND utilisateur_id = $2")
        .bind(session_id)
        .bind(cible)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    annoncer(pool, livekit.get_ref(), session_id).await
}

/// POST /api/afrolang/sessions/{id}/parole/refuser : la demande est close, sans
/// autre suite.
pub async fn refuser(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<CorpsCible>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    exiger_moderation(pool, session_id, uid).await?;
    sqlx::query("DELETE FROM afrolang.demande_parole WHERE session_id = $1 AND utilisateur_id = $2")
        .bind(session_id)
        .bind(corps.utilisateur_id)
        .execute(pool)
        .await?;
    annoncer(pool, livekit.get_ref(), session_id).await
}

/// POST /api/afrolang/sessions/{id}/parole/rendre : « Fini ? » La personne qui
/// parle rend la parole, ou la modération la reprend.
pub async fn rendre(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    let parle: Option<bool> =
        sqlx::query_scalar("SELECT parole_a IS NOT DISTINCT FROM $2 FROM afrolang.session WHERE id = $1")
            .bind(session_id)
            .bind(uid)
            .fetch_optional(pool)
            .await?;
    match parle {
        None => return Err(ApiErreur::NonTrouve("Séance introuvable.".into())),
        Some(true) => {}
        Some(false) => exiger_moderation(pool, session_id, uid).await?,
    }
    sqlx::query("UPDATE afrolang.session SET parole_a = NULL, parole_depuis = NULL, updated_at = NOW() WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await?;
    annoncer(pool, livekit.get_ref(), session_id).await
}

/// Les réactions de la salle (la ronde des animaux, `app/afrolang/ronde.js`).
const ANIMAUX: [&str; 10] = [
    "jaime", "fierte", "rire", "bizarre", "triste", "pasaime", "partage", "appris", "cheznous", "reconnais",
];

#[derive(Deserialize)]
pub struct CorpsReaction {
    animal: String,
}

/// POST /api/afrolang/sessions/{id}/reaction : une réaction montrée à toute la
/// salle. Le canal de données de LiveKit est réservé à la modération : le
/// serveur diffuse après avoir vérifié la présence. Rien n'est gardé.
pub async fn reagir(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<CorpsReaction>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    let animal = corps.animal.trim();
    if !ANIMAUX.contains(&animal) {
        return Err(ApiErreur::Validation("Réaction inconnue.".into()));
    }
    session_en_cours(pool, session_id).await?;
    verifier_participant_actif(pool, session_id, uid).await?;
    diffuser_moderation(
        livekit.get_ref(),
        session_id,
        "reaction",
        json!({ "session_id": session_id, "animal": animal, "identite": uid }),
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({})), error: None }))
}

#[derive(Deserialize)]
pub struct CorpsEtatSalle {
    theme: String,
    tableau: bool,
}

/// PUT /api/afrolang/sessions/{id}/etat-salle : le thème du jour et le tableau
/// ouvert, réglés par la modération. L'état vit dans les métadonnées de la room
/// LiveKit (le temps de la séance, rien en base) : qui entre ensuite le reçoit.
pub async fn etat_salle(
    pool: web::Data<PgPool>,
    livekit: web::Data<LivekitConfig>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<CorpsEtatSalle>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = connecte(&req)?;
    let session_id = chemin.into_inner();
    let pool = pool.get_ref();
    session_en_cours(pool, session_id).await?;
    if est_moderateur_actif(pool, session_id, uid).await?.is_none() {
        return Err(ApiErreur::AccesInterdit("La modération de la salle règle le thème et le tableau.".into()));
    }
    let theme: String = corps.theme.trim().chars().take(80).collect();
    let etat = json!({ "theme": theme, "tableau": corps.tableau });
    crate::services::livekit_moderation::fixer_metadata_room(
        livekit.get_ref(),
        &format!("afrolang-{}", session_id),
        &etat.to_string(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(etat), error: None }))
}
