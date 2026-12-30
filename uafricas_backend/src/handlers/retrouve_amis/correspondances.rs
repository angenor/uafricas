//! Le double accord. Une correspondance réunit l'auteur d'un avis (A) et la
//! personne qui y répond ou qu'un rapprochement désigne (B). Tant que les deux
//! n'ont pas dit oui, personne n'a de nom. Au second oui, une conversation
//! s'ouvre dans la messagerie : aucun numéro n'est échangé ici.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::models::retrouve_amis::*;
use crate::services::messagerie_directe::ecrire;
use crate::services::messagerie_sse::RegistreSse;
use crate::services::audit;
use crate::ApiResponse;

use super::avis_public::{mot_prive, refus, separes, verifier_secret};
use super::commun::*;

/// L'autre personne, une fois les deux d'accord.
#[derive(Serialize)]
struct Autre {
    id: Uuid,
    prenom: String,
    photo_url: Option<String>,
}

#[derive(Serialize)]
struct Rencontre {
    id: Uuid,
    etat: String,
    /// auteur ou cible.
    mon_role: &'static str,
    /// J'ai déjà dit oui, l'autre pas encore.
    j_attends: bool,
    /// reponse : la question secrète a trouvé sa réponse. rapprochement : le site l'a calculé.
    origine: &'static str,
    score: f64,
    criteres: Vec<String>,
    /// L'avis de l'auteur.
    avis: AvisCarte,
    /// Mon propre avis, quand deux avis se répondent et que je suis B.
    question: Option<String>,
    /// Le premier mot de l'autre, lu dès qu'il a dit oui.
    mot: Option<String>,
    autre: Option<Autre>,
    /// Coordonnées échangées avant Afroconnect : elles restent lisibles.
    anciennes_coordonnees: Option<serde_json::Value>,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct Ligne {
    #[sqlx(flatten)]
    carte: AvisCarteRow,
    c_id: Uuid,
    c_etat: String,
    c_score: f64,
    c_details: serde_json::Value,
    c_mots_a: Option<serde_json::Value>,
    c_mots_b: Option<serde_json::Value>,
    c_le: DateTime<Utc>,
    question: Option<String>,
    b_id: Uuid,
    autre_id: Uuid,
    autre_prenom: String,
    autre_photo: Option<String>,
}

/// B est un membre, ou l'auteur de l'avis qui répond à celui de A.
const DE: &str = "retrouve_amis.correspondance c
    JOIN retrouve_amis.avis_recherche a ON a.id = c.avis_id
    LEFT JOIN retrouve_amis.avis_recherche a2 ON a2.id = c.cible_avis_id";
const B: &str = "COALESCE(c.cible_utilisateur_id, a2.auteur_id)";

async fn lire(pool: &PgPool, moi: Uuid, id: Option<Uuid>) -> Result<Vec<Rencontre>, ApiErreur> {
    let lignes: Vec<Ligne> = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES}, a.question, c.id AS c_id, c.etat::text AS c_etat, c.score::float8 AS c_score,
                COALESCE(c.details_score, '{{}}'::jsonb) AS c_details, c.coordonnees_a AS c_mots_a, c.coordonnees_b AS c_mots_b, c.created_at AS c_le,
                {B} AS b_id, o.id AS autre_id, o.prenom AS autre_prenom, o.photo_url AS autre_photo
           FROM {DE}
           JOIN iam.utilisateur u ON u.id = a.auteur_id
           LEFT JOIN shared.pays p ON p.id = a.pays_id
           JOIN iam.utilisateur o ON o.id = CASE WHEN a.auteur_id = $1 THEN {B} ELSE a.auteur_id END AND o.deleted_at IS NULL
          WHERE (a.auteur_id = $1 OR {B} = $1) AND ($2::uuid IS NULL OR c.id = $2)
            AND a.deleted_at IS NULL AND a.etat <> 'suspendu' AND c.etat NOT IN ('declinee', 'archivee')
            AND (c.etat = 'mutuelle' OR c.expire_at IS NULL OR c.expire_at > NOW())
            AND NOT EXISTS (SELECT 1 FROM social.blocage x WHERE (x.bloqueur_id = $1 AND x.bloque_id = o.id) OR (x.bloqueur_id = o.id AND x.bloque_id = $1))
          ORDER BY (c.etat = 'mutuelle'), c.created_at DESC LIMIT 100"
    ))
    .bind(moi)
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|l| {
            let auteur = l.carte.auteur_id == moi && l.b_id != moi;
            let (mien, sien) = if auteur { ("acceptee_a", l.c_mots_b) } else { ("acceptee_b", l.c_mots_a) };
            let mutuelle = l.c_etat == "mutuelle";
            let sien = sien.unwrap_or_default();
            let texte = |k: &str| sien.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|v| !v.is_empty()).map(String::from);
            let anciennes = mutuelle && ["email", "telephone", "whatsapp"].iter().any(|k| texte(k).is_some());
            // Le nom d'un avis anonyme se découvre, lui aussi, au second oui.
            Rencontre {
                id: l.c_id,
                j_attends: l.c_etat == mien,
                mon_role: if auteur { "auteur" } else { "cible" },
                origine: if l.c_details.get("source").and_then(|s| s.as_str()) == Some("reponse_publique") { "reponse" } else { "rapprochement" },
                score: l.c_score,
                criteres: construire_criteres_communs(&l.c_details),
                question: l.question.filter(|_| !auteur && ["en_attente", "acceptee_a"].contains(&l.c_etat.as_str())),
                avis: l.carte.en_carte(),
                mot: texte("mot"),
                autre: mutuelle.then_some(Autre { id: l.autre_id, prenom: l.autre_prenom, photo_url: l.autre_photo }),
                anciennes_coordonnees: anciennes.then_some(sien),
                etat: l.c_etat,
                created_at: l.c_le,
            }
        })
        .collect())
}

/// GET /api/retrouve-amis/correspondances
pub async fn lister_correspondances(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req)?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(lire(&pool, moi, None).await?), error: None }))
}

/// GET /api/retrouve-amis/correspondances/{id}
pub async fn detail_correspondance(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req)?;
    let r = lire(&pool, moi, Some(path.into_inner())).await?.pop().ok_or_else(|| ApiErreur::NonTrouve("Cette rencontre n’est plus ouverte.".into()))?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(r), error: None }))
}

#[derive(sqlx::FromRow)]
struct Paire {
    avis_id: Uuid,
    etat: String,
    a: Uuid,
    b: Uuid,
    reponse_hachee: Option<String>,
}

async fn paire(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<Paire, ApiErreur> {
    let p: Option<Paire> = sqlx::query_as(&format!(
        "SELECT a.id AS avis_id, c.etat::text AS etat, a.auteur_id AS a, {B} AS b, a.reponse_hachee
           FROM {DE} WHERE c.id = $1 AND (a.auteur_id = $2 OR {B} = $2) AND a.deleted_at IS NULL AND a.etat <> 'suspendu'"
    ))
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    p.ok_or_else(|| ApiErreur::NonTrouve("Cette rencontre n’est plus ouverte.".into()))
}

/// Dire oui : le premier mot, et la réponse à la question secrète pour B.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DireOui {
    mot: String,
    reponse: String,
}

/// POST /api/retrouve-amis/correspondances/{id}/accepter
pub async fn accepter_correspondance(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    jwt: web::Data<JwtConfig>,
    path: web::Path<Uuid>,
    body: web::Json<DireOui>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let p = paire(&pool, id, moi).await?;
    let auteur = p.a == moi;
    let autre = if auteur { p.b } else { p.a };
    if separes(&pool, moi, autre).await? {
        return Err(ApiErreur::NonTrouve("Cette rencontre n’est plus ouverte.".into()));
    }
    if !auteur && ["en_attente", "acceptee_a"].contains(&p.etat.as_str()) && let Some(gardee) = &p.reponse_hachee {
        verifier_secret(&pool, &jwt.secret, p.avis_id, moi, gardee, &body.reponse).await?;
    }
    let mot = serde_json::json!({ "mot": mot_prive(&body.mot) });
    // Une seule écriture décide : deux « oui » au même instant font bien un accord.
    let (moi_oui, lui_oui, le, mots) =
        if auteur { ("acceptee_a", "acceptee_b", "accepte_par_a_at", "coordonnees_a") } else { ("acceptee_b", "acceptee_a", "accepte_par_b_at", "coordonnees_b") };
    let fait: Option<(String, Option<serde_json::Value>, Option<serde_json::Value>)> = sqlx::query_as(&format!(
        "UPDATE retrouve_amis.correspondance
            SET etat = CASE WHEN etat = '{lui_oui}' THEN 'mutuelle' ELSE '{moi_oui}' END::retrouve_amis.etat_correspondance,
                {le} = NOW(), {mots} = $2, updated_at = NOW()
          WHERE id = $1 AND etat IN ('en_attente', '{lui_oui}') AND (expire_at IS NULL OR expire_at > NOW())
          RETURNING etat::text, coordonnees_a, coordonnees_b"
    ))
    .bind(id)
    .bind(&mot)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some((etat, mots_a, mots_b)) = fait else { return refus("Vous avez déjà répondu.") };
    let mutuelle = etat == "mutuelle";
    if mutuelle {
        ouvrir_conversation(&pool, &sse, p.a, p.b, autre, mots_a, mots_b).await?;
    }
    sqlx::query(
        "INSERT INTO retrouve_amis.notification_retrouve (utilisateur_id, correspondance_id, type)
         VALUES ($1, $2, $3::retrouve_amis.type_notification)",
    )
    .bind(autre)
    .bind(id)
    .bind(if mutuelle { "coordonnees_partagees" } else { "acceptation_contact" })
    .execute(pool.get_ref())
    .await?;
    audit::log_action(
        pool.get_ref(), Some(moi), "UPDATE", "retrouve_amis", "correspondance", Some(id), None,
        Some(serde_json::json!({ "action": "accepter", "nouvel_etat": etat })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id, "etat": etat, "mutuelle": mutuelle, "membre_id": mutuelle.then_some(autre) })),
        error: None,
    }))
}

/// La conversation du site s'ouvre avec les premiers mots de chacun : celui
/// qui a dit oui le premier écrit le premier. `premier` : l'autre que moi.
async fn ouvrir_conversation(
    pool: &PgPool,
    sse: &RegistreSse,
    a: Uuid,
    b: Uuid,
    premier: Uuid,
    mots_a: Option<serde_json::Value>,
    mots_b: Option<serde_json::Value>,
) -> Result<(), ApiErreur> {
    let mot = |m: &Option<serde_json::Value>| m.as_ref().and_then(|v| v["mot"].as_str()).map(str::trim).unwrap_or_default().to_string();
    let mut suite = [(a, b, mot(&mots_a)), (b, a, mot(&mots_b))];
    if premier == b {
        suite.reverse();
    }
    sqlx::query(
        "INSERT INTO social.conversation (utilisateur_a_id, utilisateur_b_id) VALUES (LEAST($1, $2), GREATEST($1, $2))
         ON CONFLICT (utilisateur_a_id, utilisateur_b_id) DO NOTHING",
    )
    .bind(a)
    .bind(b)
    .execute(pool)
    .await?;
    for (de, vers, texte) in suite.iter().filter(|(_, _, t)| !t.is_empty()) {
        ecrire(pool, sse, *de, *vers, texte).await?;
    }
    Ok(())
}

/// POST /api/retrouve-amis/correspondances/{id}/refuser
/// Un non reste un non, sans explication : l'autre n'est pas prévenu.
pub async fn refuser_correspondance(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let p = paire(&pool, id, moi).await?;
    let n = sqlx::query(
        "UPDATE retrouve_amis.correspondance SET etat = 'declinee', updated_at = NOW()
          WHERE id = $1 AND etat IN ('en_attente', 'acceptee_a', 'acceptee_b')",
    )
    .bind(id)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return refus("Cette rencontre ne se refuse plus.");
    }
    sqlx::query(
        "INSERT INTO retrouve_amis.blacklist (utilisateur_a_id, utilisateur_b_id, correspondance_id)
         SELECT LEAST($1, $2), GREATEST($1, $2), $3 WHERE $1 <> $2 ON CONFLICT DO NOTHING",
    )
    .bind(p.a)
    .bind(p.b)
    .bind(id)
    .execute(pool.get_ref())
    .await?;
    audit::log_action(
        pool.get_ref(), Some(moi), "UPDATE", "retrouve_amis", "correspondance", Some(id), None,
        Some(serde_json::json!({ "action": "refuser" })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id })), error: None }))
}
