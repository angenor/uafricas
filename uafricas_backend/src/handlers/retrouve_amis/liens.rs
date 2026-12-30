//! « Vos liens » : alertes par lieu ou par recherche, et leurs signaux. Les
//! amis, les demandes et les messages restent ceux du site.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::notification;
use crate::services::afroconnect::{nom_public, plat, LIENS};
use crate::ApiResponse;

use super::avis_public::refus;
use super::commun::*;

const ALERTES_MAX: i64 = 40;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Serialize, sqlx::FromRow)]
struct Alerte {
    id: Uuid,
    genre: String,
    mots: String,
    pays_code: String,
    lien: String,
}

#[derive(sqlx::FromRow)]
struct SignalRow {
    id: Uuid,
    genre: String,
    lieu: String,
    slug: Option<String>,
    titre: Option<String>,
    prenom_recherche: Option<String>,
    surnom: Option<String>,
    nom_recherche: Option<String>,
    prenom: Option<String>,
    nouveau: bool,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct Signal {
    id: Uuid,
    genre: String,
    lieu: String,
    slug: Option<String>,
    /// Le nom public de l'avis, ou le prénom de la personne passée par ce lieu.
    nom: String,
    nouveau: bool,
    created_at: DateTime<Utc>,
}

/// GET /api/retrouve-amis/liens
pub async fn mes_liens(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let alertes: Vec<Alerte> = sqlx::query_as("SELECT id, genre, mots, pays_code, lien FROM retrouve_amis.alerte WHERE membre_id = $1 ORDER BY created_at")
        .bind(moi)
        .fetch_all(pool.get_ref())
        .await?;
    let rythme: Option<String> = sqlx::query_scalar("SELECT rythme FROM retrouve_amis.reglage WHERE membre_id = $1").bind(moi).fetch_optional(pool.get_ref()).await?;
    // Un signal de lieu ne tient que tant que l'autre membre garde son accord.
    let signaux: Vec<SignalRow> = sqlx::query_as(&format!(
        "SELECT s.id, s.genre, s.lieu, a.slug, a.titre, a.prenom_recherche, a.surnom, a.nom_recherche, u.prenom, s.lu_at IS NULL AS nouveau, s.created_at
           FROM retrouve_amis.signal s
           LEFT JOIN retrouve_amis.avis_recherche a ON a.id = s.avis_id
           LEFT JOIN iam.utilisateur u ON u.id = s.autre_id
          WHERE s.membre_id = $1
            AND ((s.genre = 'avis' AND {})
              OR (s.genre = 'lieu' AND u.deleted_at IS NULL AND retrouve_amis.accord_donne(s.autre_id, 'croisement')
                  AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $1))))
          ORDER BY s.created_at DESC LIMIT 60",
        crate::services::afroconnect::AVIS_VISIBLE
    ))
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    let signaux: Vec<Signal> = signaux
        .into_iter()
        .map(|s| Signal {
            nom: if s.genre == "avis" {
                nom_public(s.titre.as_deref(), s.prenom_recherche.as_deref(), s.surnom.as_deref(), s.nom_recherche.as_deref().unwrap_or_default())
            } else {
                s.prenom.unwrap_or_default()
            },
            id: s.id,
            genre: s.genre,
            lieu: s.lieu,
            slug: s.slug,
            nouveau: s.nouveau,
            created_at: s.created_at,
        })
        .collect();
    Ok(ok(serde_json::json!({
        "alertes": alertes, "rythme": rythme.unwrap_or_else(|| "semaine".into()), "signaux": signaux,
        "groupes": super::groupes::en_attente(&pool, moi).await?,
    })))
}

#[derive(Deserialize)]
pub struct SaisieAlerte {
    genre: String,
    #[serde(default)]
    mots: String,
    #[serde(default)]
    pays: String,
    #[serde(default)]
    lien: String,
}

/// POST /api/retrouve-amis/alertes
/// Demander une alerte vaut accord pour être prévenu ; il se retire dans « Vos données ».
pub async fn poser_alerte(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<SaisieAlerte>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let mots: String = body.mots.trim().chars().take(120).collect();
    let pays = body.pays.trim().to_uppercase();
    let lien = if LIENS.contains(&body.lien.as_str()) { body.lien.as_str() } else { "" };
    if !["lieu", "avis"].contains(&body.genre.as_str()) || pays.len() > 2 || (body.genre == "lieu" && (mots.is_empty() || pays.is_empty())) || (mots.is_empty() && pays.is_empty() && lien.is_empty()) {
        return refus("Précisez ce que nous devons surveiller.");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.alerte WHERE membre_id = $1").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= ALERTES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Vous suivez déjà quarante lieux ou recherches.".into()));
    }
    sqlx::query("INSERT INTO retrouve_amis.alerte (membre_id, genre, mots, pays_code, lien) VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING")
        .bind(moi)
        .bind(&body.genre)
        .bind(&mots)
        .bind(&pays)
        .bind(lien)
        .execute(pool.get_ref())
        .await?;
    super::route::noter_accord(&pool, moi, "messages", true).await?;
    mes_liens(req, pool).await
}

/// DELETE /api/retrouve-amis/alertes/{id}
pub async fn retirer_alerte(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    sqlx::query("DELETE FROM retrouve_amis.alerte WHERE id = $1 AND membre_id = $2").bind(path.into_inner()).bind(moi).execute(pool.get_ref()).await?;
    mes_liens(req, pool).await
}

#[derive(Deserialize)]
pub struct Rythme {
    rythme: String,
}

/// PUT /api/retrouve-amis/alertes/rythme
pub async fn regler_rythme(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<Rythme>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    if !["aussitot", "semaine"].contains(&body.rythme.as_str()) {
        return refus("Rythme inconnu.");
    }
    sqlx::query("INSERT INTO retrouve_amis.reglage (membre_id, rythme) VALUES ($1, $2) ON CONFLICT (membre_id) DO UPDATE SET rythme = EXCLUDED.rythme")
        .bind(moi)
        .bind(&body.rythme)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "rythme": body.rythme })))
}

/// PATCH /api/retrouve-amis/signaux/lire
pub async fn lire_signaux(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    sqlx::query("UPDATE retrouve_amis.signal SET lu_at = NOW() WHERE membre_id = $1 AND lu_at IS NULL").bind(moi).execute(pool.get_ref()).await?;
    Ok(ok(serde_json::json!({ "lus": true })))
}

/// Prévenir tout de suite ceux qui l'ont choisi ; les autres le seront par la
/// tournée de la semaine. `notifie_at` est posé AVANT l'envoi.
async fn prevenir_aussitot(pool: &PgPool, ids: &[Uuid], message: &str, lien: &str) -> Result<(), ApiErreur> {
    let membres: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE retrouve_amis.signal s SET notifie_at = NOW() FROM retrouve_amis.reglage r
          WHERE s.id = ANY($1) AND r.membre_id = s.membre_id AND r.rythme = 'aussitot' AND s.notifie_at IS NULL
            AND retrouve_amis.accord_donne(s.membre_id, 'messages') RETURNING s.membre_id",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    for m in membres {
        notification::creer_notification(pool, m, "afroconnect.signal", message, Some(lien)).await;
    }
    Ok(())
}

/// Une étape vient d'être posée : ceux qui surveillent ce lieu reçoivent un signal.
pub(super) async fn signaler_etape(pool: &PgPool, moi: Uuid, etape: Uuid) -> Result<(), ApiErreur> {
    let lieu: Option<(String,)> = sqlx::query_as(
        "SELECT r.ville FROM retrouve_amis.parcours_trouvable r WHERE r.id = $1 AND r.ville IS NOT NULL AND NOT r.cache AND r.type_entree::text <> 'origine'
            AND retrouve_amis.accord_donne(r.utilisateur_id, 'croisement')",
    )
    .bind(etape)
    .fetch_optional(pool)
    .await?;
    let Some((lieu,)) = lieu else { return Ok(()) };
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.signal (membre_id, genre, lieu, autre_id)
         SELECT DISTINCT l.membre_id, 'lieu', $3, $2::uuid
           FROM retrouve_amis.alerte l JOIN retrouve_amis.parcours_trouvable r ON r.id = $1 JOIN shared.pays p ON p.id = r.pays_id
          WHERE l.genre = 'lieu' AND l.membre_id <> $2 AND l.pays_code = p.code_iso2
            AND unaccent(lower(btrim(l.mots))) = unaccent(lower(btrim(r.ville)))
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $2 AND b.bloque_id = l.membre_id) OR (b.bloqueur_id = l.membre_id AND b.bloque_id = $2))
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(etape)
    .bind(moi)
    .bind(&lieu)
    .fetch_all(pool)
    .await?;
    prevenir_aussitot(pool, &ids, &format!("Une personne passée par {lieu} vient de s’inscrire"), "/retrouve-amis/liens?onglet=signaux").await
}

/// Un avis vient de paraître : ceux qui surveillent cette recherche reçoivent un signal.
pub(super) async fn signaler_avis_paru(pool: &PgPool, avis: Uuid) -> Result<(), ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct Paru {
        auteur_id: Uuid,
        slug: String,
        lien: String,
        pays: Option<String>,
        texte: String,
        lieu: Option<String>,
    }
    let a: Paru = sqlx::query_as(
        "SELECT a.auteur_id, a.slug, a.lien, p.code_iso2 AS pays, COALESCE(a.localite_rencontre, a.ville) AS lieu,
                concat_ws(' ', a.titre, a.prenom_recherche, a.nom_recherche, a.surnom, a.localite_rencontre, a.ville, p.nom, a.description, a.periode_debut::text) AS texte
           FROM retrouve_amis.avis_recherche a LEFT JOIN shared.pays p ON p.id = a.pays_id WHERE a.id = $1",
    )
    .bind(avis)
    .fetch_one(pool)
    .await?;
    let texte = plat(&a.texte);
    let alertes: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT membre_id, mots FROM retrouve_amis.alerte l
          WHERE genre = 'avis' AND membre_id <> $1 AND (pays_code = '' OR pays_code = $2) AND (lien = '' OR lien = $3)
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $1 AND b.bloque_id = l.membre_id) OR (b.bloqueur_id = l.membre_id AND b.bloque_id = $1))",
    )
    .bind(a.auteur_id)
    .bind(a.pays.as_deref().unwrap_or_default())
    .bind(&a.lien)
    .fetch_all(pool)
    .await?;
    let membres: Vec<Uuid> = alertes.into_iter().filter(|(_, m)| plat(m).split(' ').all(|m| texte.contains(m))).map(|(id, _)| id).collect();
    if membres.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.signal (membre_id, genre, lieu, avis_id) SELECT DISTINCT m, 'avis', left(COALESCE($3, ''), 200), $2::uuid FROM unnest($1::uuid[]) m
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(&membres)
    .bind(avis)
    .bind(&a.lieu)
    .fetch_all(pool)
    .await?;
    prevenir_aussitot(pool, &ids, "Un nouvel avis correspond à votre recherche", &format!("/retrouve-amis/public/{}", a.slug)).await
}
