//! « Sous le baobab » : lieux, personnalités, pratiques. Une fiche ne paraît
//! que relue par l'équipe (`verifie`), un souvenir que publié.

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::services::afroconnect as regles;
use crate::services::image_validation;
use crate::ApiResponse;

use super::avis_public::refus;
use super::commun::*;

pub const GENRES: [&str; 3] = ["lieu", "personnalite", "pratique"];
pub const TYPES_LIEU: [&str; 11] = ["ecole", "marche", "quartier", "ville", "travail", "fete", "route", "jeu", "pays", "emble", "autre"];
pub const THEMES: [&str; 13] = ["inn", "res", "ind", "sol", "sci", "ter", "art", "ega", "civ", "abo", "col", "apa", "al"];
pub const DOMAINES: [&str; 7] = ["entraide", "parole", "table", "musique", "mains", "terre", "memoire"];
const PROPOSITIONS_PAR_JOUR: i64 = 5;
const PHOTO_MAX: usize = 8 * 1024 * 1024;

pub fn theme_connu(genre: &str, theme: &str) -> bool {
    match genre {
        "lieu" => TYPES_LIEU.contains(&theme),
        "personnalite" => THEMES.contains(&theme),
        _ => DOMAINES.contains(&theme),
    }
}

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Serialize, sqlx::FromRow)]
struct Fiche {
    id: Uuid,
    slug: String,
    genre: String,
    nom: String,
    sous_titre: Option<String>,
    pays_code: Option<String>,
    pays_nom: Option<String>,
    theme: String,
    theme_2: Option<String>,
    allie: bool,
    resume: String,
    decor: Option<String>,
    contenu: serde_json::Value,
    source: Option<String>,
    garde: Option<String>,
    photo_url: Option<String>,
    photo_vignette: Option<String>,
    photo_credit: Option<String>,
}

const FICHE: &str = "SELECT f.id, f.slug, f.genre, f.nom, f.sous_titre, lower(f.pays_code) AS pays_code, p.nom AS pays_nom, f.theme, f.theme_2, f.allie, f.resume,
        f.decor, f.contenu, f.source, (SELECT g.sorte FROM retrouve_amis.baobab_garde g WHERE g.fiche_id = f.id AND g.membre_id = $1) AS garde,
        ph.url AS photo_url, ph.vignette_url AS photo_vignette, ph.credit AS photo_credit
   FROM retrouve_amis.baobab_fiche f LEFT JOIN shared.pays p ON p.code_iso2 = f.pays_code
        LEFT JOIN retrouve_amis.baobab_photo ph ON ph.fiche_id = f.id AND ph.etat = 'publie' WHERE f.verifie";

/// GET /api/retrouve-amis/baobab : toutes les fiches vérifiées, sans leur source ni leur récit long.
pub async fn lister_fiches(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req).ok();
    let l: Vec<Fiche> = sqlx::query_as(&format!("{FICHE} ORDER BY f.allie, f.nom LIMIT 1000")).bind(moi).fetch_all(pool.get_ref()).await?;
    Ok(ok(l))
}

#[derive(Serialize, sqlx::FromRow)]
struct Souvenir {
    id: Uuid,
    decennie: i32,
    texte: String,
    aussi: i64,
    moi_aussi: bool,
}

/// GET /api/retrouve-amis/baobab/{slug}
pub async fn detail_fiche(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req).ok();
    let slug = path.into_inner();
    let fiche: Fiche = sqlx::query_as(&format!("{FICHE} AND f.slug = $2"))
        .bind(moi)
        .bind(&slug)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’est pas en ligne.".into()))?;
    let souvenirs: Vec<Souvenir> = sqlx::query_as(
        "SELECT s.id, s.decennie, s.texte, (SELECT COUNT(*) FROM retrouve_amis.baobab_moi_aussi m WHERE m.souvenir_id = s.id) AS aussi,
                EXISTS(SELECT 1 FROM retrouve_amis.baobab_moi_aussi m WHERE m.souvenir_id = s.id AND m.membre_id = $2) AS moi_aussi
           FROM retrouve_amis.baobab_souvenir s JOIN retrouve_amis.baobab_fiche f ON f.id = s.fiche_id
          WHERE f.slug = $1 AND s.etat = 'publie' ORDER BY s.decennie, s.created_at LIMIT 300",
    )
    .bind(&slug)
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "fiche": fiche, "souvenirs": souvenirs })))
}

#[derive(Deserialize)]
pub struct Garder {
    /// cle, transmet, apprend, reconnu ; nul pour retirer.
    sorte: Option<String>,
}

/// PUT /api/retrouve-amis/baobab/{slug}/garde
pub async fn garder(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>, body: web::Json<Garder>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let fiche: Uuid = sqlx::query_scalar("SELECT id FROM retrouve_amis.baobab_fiche WHERE slug = $1 AND verifie")
        .bind(path.as_str())
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’est pas en ligne.".into()))?;
    match body.sorte.as_deref() {
        None => sqlx::query("DELETE FROM retrouve_amis.baobab_garde WHERE fiche_id = $1 AND membre_id = $2").bind(fiche).bind(moi).execute(pool.get_ref()).await?,
        Some(s) if ["cle", "transmet", "apprend", "reconnu"].contains(&s) => {
            sqlx::query("INSERT INTO retrouve_amis.baobab_garde (fiche_id, membre_id, sorte) VALUES ($1, $2, $3) ON CONFLICT (fiche_id, membre_id) DO UPDATE SET sorte = EXCLUDED.sorte")
                .bind(fiche)
                .bind(moi)
                .bind(s)
                .execute(pool.get_ref())
                .await?
        }
        _ => return refus("Choix inconnu."),
    };
    Ok(ok(serde_json::json!({ "garde": body.sorte })))
}

#[derive(Deserialize)]
pub struct SaisieSouvenir {
    decennie: i32,
    texte: String,
}

async fn poser_souvenir(pool: &PgPool, fiche: Uuid, moi: Uuid, decennie: i32, texte: &str) -> Result<(), ApiErreur> {
    let Some(texte) = regles::propre(Some(texte.to_string()), 160) else { return refus("Écrivez votre souvenir.") };
    if regles::porte_des_coordonnees(&texte) {
        return refus("Retirez le numéro, l’adresse e-mail ou le lien.");
    }
    if !(1920..=2030).contains(&decennie) || decennie % 10 != 0 {
        return refus("Choisissez une époque.");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.baobab_souvenir WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '1 day'").bind(moi).fetch_one(pool).await?;
    if n >= 20 {
        return Err(ApiErreur::LimiteAtteinte("Vous avez partagé vingt souvenirs aujourd’hui. Revenez demain.".into()));
    }
    sqlx::query("INSERT INTO retrouve_amis.baobab_souvenir (fiche_id, membre_id, decennie, texte) VALUES ($1, $2, $3, $4)").bind(fiche).bind(moi).bind(decennie).bind(&texte).execute(pool).await?;
    Ok(())
}

/// POST /api/retrouve-amis/baobab/{slug}/photos (multipart : `credit`, `photo`).
/// Réencodée ici, donc sans métadonnée ; montrée après validation seulement.
pub async fn proposer_photo(req: HttpRequest, pool: web::Data<PgPool>, upload_dir: web::Data<String>, path: web::Path<String>, mut payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let fiche: Uuid = sqlx::query_scalar("SELECT id FROM retrouve_amis.baobab_fiche WHERE slug = $1 AND verifie AND genre <> 'pratique'")
        .bind(path.as_str())
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’est pas en ligne.".into()))?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.baobab_photo WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '1 day'").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= PROPOSITIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez proposé cinq photos aujourd’hui. Revenez demain.".into()));
    }
    let (mut credit, mut photo) = (None, None);
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Envoi illisible : {e}")))?;
        let nom = champ.name().unwrap_or_default().to_string();
        let max = if nom == "photo" { PHOTO_MAX } else { 1024 };
        let mut octets = Vec::new();
        while let Some(m) = champ.next().await {
            let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi illisible : {e}")))?;
            if octets.len() + m.len() > max {
                return refus(if nom == "photo" { "La photo dépasse 8 Mo." } else { "Envoi illisible." });
            }
            octets.extend_from_slice(&m);
        }
        match nom.as_str() {
            "photo" if !octets.is_empty() => photo = Some(octets),
            "credit" => credit = regles::propre(String::from_utf8(octets).ok(), 80),
            _ => {}
        }
    }
    let Some(credit) = credit.filter(|c| c.chars().count() >= 2) else { return refus("Indiquez l’auteur et les droits de la photo.") };
    let Some(photo) = photo else { return refus("Choisissez une photo.") };
    let (grande, vignette) = web::block(move || image_validation::photo_et_vignette(&photo))
        .await
        .map_err(|e| ApiErreur::Upload(e.to_string()))?
        .map_err(|e| ApiErreur::Validation(e.message()))?;
    let nom = Uuid::new_v4();
    let dossier = std::path::Path::new(upload_dir.as_str()).join("retrouve-amis").join("baobab");
    let ecrire = |e: std::io::Error| ApiErreur::Upload(format!("Photo non enregistrée : {e}"));
    tokio::fs::create_dir_all(&dossier).await.map_err(ecrire)?;
    tokio::fs::write(dossier.join(format!("{nom}.jpg")), grande).await.map_err(ecrire)?;
    tokio::fs::write(dossier.join(format!("{nom}-v.jpg")), vignette).await.map_err(ecrire)?;
    sqlx::query("INSERT INTO retrouve_amis.baobab_photo (fiche_id, membre_id, url, vignette_url, credit) VALUES ($1, $2, $3, $4, $5)")
        .bind(fiche)
        .bind(moi)
        .bind(format!("/uploads/retrouve-amis/baobab/{nom}.jpg"))
        .bind(format!("/uploads/retrouve-amis/baobab/{nom}-v.jpg"))
        .bind(&credit)
        .execute(pool.get_ref())
        .await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "etat": "en_attente" })), error: None }))
}

/// POST /api/retrouve-amis/baobab/{slug}/souvenirs : relu avant de paraître.
pub async fn ajouter_souvenir(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>, body: web::Json<SaisieSouvenir>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let fiche: Uuid = sqlx::query_scalar("SELECT id FROM retrouve_amis.baobab_fiche WHERE slug = $1 AND verifie")
        .bind(path.as_str())
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’est pas en ligne.".into()))?;
    poser_souvenir(&pool, fiche, moi, body.decennie, &body.texte).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "etat": "en_attente" })), error: None }))
}

/// PUT|DELETE /api/retrouve-amis/baobab/souvenirs/{id}/moi-aussi
pub async fn moi_aussi(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let sql = if req.method() == actix_web::http::Method::PUT {
        "INSERT INTO retrouve_amis.baobab_moi_aussi (souvenir_id, membre_id) SELECT id, $2 FROM retrouve_amis.baobab_souvenir WHERE id = $1 AND etat = 'publie' ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM retrouve_amis.baobab_moi_aussi WHERE souvenir_id = $1 AND membre_id = $2"
    };
    sqlx::query(sql).bind(id).bind(moi).execute(pool.get_ref()).await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.baobab_moi_aussi WHERE souvenir_id = $1").bind(id).fetch_one(pool.get_ref()).await?;
    Ok(ok(serde_json::json!({ "aussi": n })))
}

#[derive(Deserialize)]
pub struct Proposition {
    genre: String,
    theme: String,
    nom: String,
    #[serde(default)]
    sous_titre: String,
    #[serde(default)]
    pays: String,
    /// Un accomplissement, le bien qu'elle fait, ou le premier souvenir d'un lieu.
    texte: String,
    #[serde(default)]
    source: String,
    decennie: Option<i32>,
}

/// POST /api/retrouve-amis/baobab/propositions : invisible jusqu'à la relecture.
pub async fn proposer(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<Proposition>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let b = body.into_inner();
    if !GENRES.contains(&b.genre.as_str()) || !theme_connu(&b.genre, &b.theme) {
        return refus("Dites d’abord de quoi il s’agit.");
    }
    let Some(nom) = regles::propre(Some(b.nom), 60) else { return refus("Il manque son nom.") };
    let sous_titre = regles::propre(Some(b.sous_titre), 60);
    let texte = regles::propre(Some(b.texte), 300).unwrap_or_default();
    let source = regles::propre(Some(b.source), 200);
    if b.genre == "personnalite" && texte.chars().count() < 15 {
        return refus("Décrivez un accomplissement, en une phrase.");
    }
    if b.genre == "personnalite" && source.is_none() {
        return refus("Donnez une source : elle permet de vérifier.");
    }
    if texte.is_empty() {
        return refus("Ajoutez quelques mots.");
    }
    if [Some(&nom), sous_titre.as_ref(), Some(&texte)].into_iter().flatten().any(|t| regles::porte_des_coordonnees(t)) {
        return refus("Retirez le numéro, l’adresse e-mail ou le lien.");
    }
    let pays: Option<String> = sqlx::query_scalar("SELECT code_iso2 FROM shared.pays WHERE code_iso2 = upper(btrim($1)) AND actif").bind(&b.pays).fetch_optional(pool.get_ref()).await?;
    if pays.is_none() {
        return refus("Choisissez le pays.");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.baobab_fiche WHERE propose_par = $1 AND created_at > NOW() - INTERVAL '1 day'").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= PROPOSITIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez fait cinq propositions aujourd’hui. Revenez demain.".into()));
    }
    let deja: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM retrouve_amis.baobab_fiche WHERE genre = $1 AND verifie AND unaccent(lower(nom)) = unaccent(lower($2)))").bind(&b.genre).bind(&nom).fetch_one(pool.get_ref()).await?;
    if deja {
        return Err(ApiErreur::Conflit("Cette fiche existe déjà.".into()));
    }
    let slug = generer_slug_avis(&nom, None);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.baobab_fiche (genre, slug, nom, sous_titre, pays_code, theme, allie, resume, source, propose_par)
         VALUES ($1, $2, $3, $4, $5, $6, $6 = 'al', $7, $8, $9) RETURNING id",
    )
    .bind(&b.genre)
    .bind(slug)
    .bind(&nom)
    .bind(&sous_titre)
    .bind(&pays)
    .bind(&b.theme)
    .bind(if b.genre == "lieu" { "" } else { texte.as_str() })
    .bind(&source)
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if b.genre == "lieu" {
        poser_souvenir(&pool, id, moi, b.decennie.unwrap_or(1990), &texte.chars().take(160).collect::<String>()).await?;
    }
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "etat": "en_attente" })), error: None }))
}

#[derive(Serialize, sqlx::FromRow)]
struct MaProposition {
    genre: String,
    nom: String,
    resume: String,
    /// en_attente, en_ligne ou refusee.
    etat: String,
    motif: Option<String>,
    slug: Option<String>,
}

/// GET /api/retrouve-amis/baobab/propositions : les miennes.
pub async fn mes_propositions(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let l: Vec<MaProposition> = sqlx::query_as(
        "SELECT genre, nom, resume, CASE WHEN verifie THEN 'en_ligne' WHEN refuse_le IS NOT NULL THEN 'refusee' ELSE 'en_attente' END AS etat,
                motif_refus AS motif, CASE WHEN verifie THEN slug END AS slug
           FROM retrouve_amis.baobab_fiche WHERE propose_par = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(l))
}
