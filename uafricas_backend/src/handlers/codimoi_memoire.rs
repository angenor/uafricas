//! Codimoi, la bibliothèque mémorielle (migration 103), sous `/api/codimoi` :
//!
//!   GET    /accueil                      à la une, veillées, rendez-vous, plus aimés, proverbes
//!   GET    /stats?rubrique=&sujet=       comptes sur toute la base publique
//!   GET    /souvenirs                    liste filtrée, paginée par instantané
//!   POST   /souvenirs                    publier (multipart, clé d'idempotence)
//!   GET    /souvenirs/{id}               en grand, avec toutes les paroles
//!   PATCH  /souvenirs/{id}               { acces } ou { rendu }, l'auteur seul
//!   DELETE /souvenirs/{id}               l'auteur seul ; les fichiers partent
//!   PUT|DELETE /souvenirs/{id}/reactions/{cle}
//!   PUT|DELETE /souvenirs/{id}/{garde|reconnu|presence}
//!   POST   /souvenirs/{id}/{paroles|regards|reperes|corrections|vote|envoyer}
//!   PUT|DELETE /paroles/{id}/aime, DELETE /paroles/{id}, DELETE /{regards|reperes}/{id}
//!   POST   /signalements
//!   GET    /medias/{id}/{nom}            un fichier, droit vérifié
//!   GET    /moi, GET|PUT /preferences
//!   GET    /royaumes, PUT /royaumes/{id}/avis, POST /royaumes/{id}/mots, DELETE /royaumes/mots/{id}
//!   GET|POST /defi
//!
//! Un souvenir qu'on ne peut pas lire répond 404, comme un souvenir absent.

use std::collections::{HashMap, HashSet};

use actix_web::http::header::{HeaderValue, CACHE_CONTROL, X_CONTENT_TYPE_OPTIONS};
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::media_detention::exiger_utilisateur_id;
use crate::handlers::media_social::extraire_utilisateur_id;
use crate::handlers::publications::SignatureParams;
use crate::models::notification;
use crate::services::codimoi::{self as regle, Ligne, Verdict, NIVEAU, VISIBLE};
use crate::services::messagerie_sse::RegistreSse;
use crate::services::{engagement, messagerie_directe, messagerie_media, publication, reaction};
use crate::ApiResponse;

type Reponse = Result<HttpResponse, ApiErreur>;

fn ok(data: Value) -> Reponse {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}
fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Souvenir introuvable".into())
}
fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

/// Un compte actif : un compte suspendu lit, mais n'écrit pas.
async fn membre_actif(req: &HttpRequest, pool: &PgPool) -> Result<Uuid, ApiErreur> {
    let moi = exiger_utilisateur_id(req)?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if actif { Ok(moi) } else { Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail".into())) }
}

/// Un texte court : contrôles retirés, borné, conforme à la charte.
fn texte_propre(brut: &str, max: usize, vide: &str) -> Result<String, ApiErreur> {
    let t: String = brut.chars().filter(|c| !c.is_control() || *c == '\n').collect::<String>().trim().to_string();
    if t.is_empty() {
        return Err(invalide(vide));
    }
    if t.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{max} caractères au plus")));
    }
    if regle::moderer(&t) == Verdict::Refuse {
        return Err(invalide(regle::REFUS_CHARTE));
    }
    Ok(t)
}

struct Cible {
    auteur: Uuid,
    etat: String,
    format: String,
    sobre: bool,
    titre: String,
}

/// Le souvenir, si ce lecteur peut le voir.
async fn cible(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<Cible, ApiErreur> {
    let sql = format!("SELECT c.cree_par, c.etat, c.format, c.sobre, c.contenu FROM culture.codimoi c WHERE c.id = $2 AND {VISIBLE}");
    let l: Option<(Uuid, String, String, bool, String)> = sqlx::query_as(&sql).bind(lecteur).bind(id).fetch_optional(pool).await?;
    let (auteur, etat, format, sobre, titre) = l.ok_or_else(introuvable)?;
    Ok(Cible { auteur, etat, format, sobre, titre })
}

async fn prenom(pool: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar::<_, Option<String>>("SELECT prenom FROM iam.utilisateur WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .ok()
        .flatten()
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| "Un membre".into())
}

/// Le titre raccourci, pour la cloche.
fn court(t: &str) -> String {
    let t = t.replace('\n', " ");
    if t.chars().count() <= 60 { t } else { format!("{}…", t.chars().take(58).collect::<String>().trim_end()) }
}

async fn prevenir(pool: &PgPool, dest: Uuid, acteur: Uuid, genre: &str, message: &str, id: Uuid) {
    if dest != acteur {
        notification::creer_notification_de(pool, dest, acteur, genre, message, Some(&format!("/codi-moi?s={id}"))).await;
    }
}

// ── Lire ────────────────────────────────────────────────────────────────────

#[derive(Deserialize, Default)]
pub struct Filtre {
    rubrique: Option<String>,
    sujet: Option<String>,
    /// Code du pays, dans le lieu ou sur l'autre rive.
    pays: Option<String>,
    peuple: Option<String>,
    /// « Proverbes & Adages », « Histoire »… : regroupe des rubriques.
    categorie: Option<String>,
    preuve: Option<String>,
    fonds: Option<String>,
    q: Option<String>,
    /// tout | images | paroles | identifier | aimes | gardes | miens
    tri: Option<String>,
    /// Ce que le lecteur suit : codes de pays et rubriques, séparés par des virgules.
    suit_pays: Option<String>,
    suit_rubriques: Option<String>,
    /// L'instantané de la première page : rien de déjà vu ne bouge.
    avant: Option<DateTime<Utc>>,
    decalage: Option<i64>,
    limite: Option<i64>,
}

fn formats_du_fonds(f: &str) -> Option<Vec<String>> {
    let l: &[&str] = match f {
        "photo" => &["temps", "photos", "mystere", "rendezvous"],
        "document" => &["vote"],
        "parole" => &["parole"],
        "conte" => &["conte"],
        "son" => &["son"],
        "recit" => &["alliance", "recueil"],
        "images" => &["photos", "temps", "mystere", "conte", "son"],
        _ => return None,
    };
    Some(l.iter().map(|x| x.to_string()).collect())
}

fn liste(brut: Option<&str>, permis: impl Fn(&str) -> bool) -> Vec<String> {
    brut.unwrap_or("").split(',').map(str::trim).filter(|x| permis(x)).take(60).map(str::to_string).collect()
}

/// Émotions et apports donnés à un souvenir, « J'aime pas » exclu.
const AIMES: &str = "((SELECT COUNT(*) FROM social.reaction r WHERE r.type_objet = 'codimoi' AND r.objet_id = c.id AND r.animal <> 'pasaime')
   + (SELECT COUNT(*) FROM culture.codimoi_apport a WHERE a.codimoi_id = c.id))";

pub async fn lister(req: HttpRequest, pool: web::Data<PgPool>, f: web::Query<Filtre>) -> Reponse {
    let lecteur = extraire_utilisateur_id(&req);
    let pool = pool.get_ref();
    let tri = f.tri.as_deref().unwrap_or("tout");
    if matches!(tri, "gardes" | "miens") && lecteur.is_none() {
        return Err(ApiErreur::NonAutorise("Connectez-vous".into()));
    }
    let propre = |t: &Option<String>| t.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(|x| x.chars().take(160).collect::<String>());
    let categorie: Option<Vec<String>> =
        propre(&f.categorie).map(|c| regle::REFERENTIEL.rubriques.iter().filter(|r| r.site == c).map(|r| r.id.clone()).collect());
    let formats = match tri {
        "images" => formats_du_fonds("images"),
        "paroles" => formats_du_fonds("parole"),
        _ => f.fonds.as_deref().and_then(formats_du_fonds),
    };
    let q = propre(&f.q).map(|q| format!("%{}%", regle::simplifier(&q).replace(['%', '_', '\\'], " ")));
    let preuve = if tri == "identifier" { Some("identifier".to_string()) } else { propre(&f.preuve) };
    let suit_pays = liste(f.suit_pays.as_deref(), regle::code_pays_connu);
    let suit_rub = liste(f.suit_rubriques.as_deref(), |r| regle::rubrique(r).is_some());
    let avant = f.avant.unwrap_or_else(Utc::now);
    let decalage = f.decalage.unwrap_or(0).clamp(0, 100_000);
    let limite = f.limite.unwrap_or(12).clamp(1, 48);

    // Ce que l'on suit : un pays d'abord, une rubrique ensuite.
    let condition = format!(
        "{VISIBLE} AND c.created_at <= $2
         AND ($3::text IS NULL OR c.rubrique = $3)
         AND ($4::text IS NULL OR c.sujet = $4)
         AND ($5::text IS NULL OR $5 = ANY(c.pays_iso::text[]) OR c.rive_iso = $5)
         AND ($6::text IS NULL OR c.groupe_ethnique = $6)
         AND ($7::text[] IS NULL OR c.rubrique = ANY($7))
         AND ($8::text IS NULL OR ({NIVEAU}) = $8)
         AND ($9::text[] IS NULL OR c.format = ANY($9))
         AND ($10::text IS NULL OR LOWER(public.unaccent(CONCAT_WS(' ', c.contenu, c.explication, c.lieu, c.sujet, c.groupe_ethnique, c.nom_auteur_originel,
                (SELECT p.nom FROM shared.pays p WHERE p.id = c.pays_id)))) LIKE $10)
         AND ($11 <> 'gardes' OR EXISTS (SELECT 1 FROM culture.codimoi_garde g WHERE g.codimoi_id = c.id AND g.membre_id = $1))
         AND ($11 <> 'miens' OR (c.cree_par = $1 AND c.cle_idempotence IS NOT NULL))
         AND ($11 <> 'aimes' OR {AIMES} > 0)"
    );
    // Le fil : d'abord ce que je viens de publier, puis trois souvenirs suivis et
    // un venu d'ailleurs ; le fonds de proverbes et citations vient après les
    // souvenirs des membres, dans un ordre qui change chaque jour.
    let ordre = match tri {
        "aimes" => format!("{AIMES} DESC, c.created_at DESC"),
        "gardes" => "(SELECT g.created_at FROM culture.codimoi_garde g WHERE g.codimoi_id = c.id AND g.membre_id = $1) DESC".into(),
        _ => "c.created_at DESC, c.id".to_string(),
    };
    let sql = format!(
        "WITH base AS (
            SELECT {colonnes},
                   ROW_NUMBER() OVER (ORDER BY {ordre}) AS rang_simple,
                   (c.pays_iso::text[] && $12::text[] OR COALESCE(c.rive_iso = ANY($12::text[]), FALSE)
                    OR COALESCE(c.rubrique = ANY($13::text[]), FALSE)) AS suivi,
                   md5(c.id::text || ($2::timestamptz)::date::text) AS alea,
                   (c.cree_par = $1 AND c.cle_idempotence IS NOT NULL AND c.created_at > $2::timestamptz - INTERVAL '24 hours') AS frais,
                   (c.cle_idempotence IS NULL AND c.format = 'parole') AS reserve
              FROM culture.codimoi c WHERE {condition}
         ), rang AS (
            SELECT b.*, ROW_NUMBER() OVER (PARTITION BY b.reserve, b.suivi ORDER BY CASE WHEN b.reserve THEN b.alea END, b.rang_simple) - 1 AS k FROM base b
         )
         SELECT * FROM rang
          ORDER BY CASE WHEN $16 THEN 0 ELSE rang_simple END,
                   COALESCE(frais, FALSE) DESC, reserve,
                   CASE WHEN suivi THEN k + k / 3 ELSE 4 * k + 3 END, suivi DESC, rang_simple
          LIMIT $14 OFFSET $15",
        colonnes = regle::colonnes()
    );
    let lignes: Vec<Ligne> = sqlx::query_as(&sql)
        .bind(lecteur)
        .bind(avant)
        .bind(propre(&f.rubrique))
        .bind(propre(&f.sujet))
        .bind(propre(&f.pays))
        .bind(propre(&f.peuple))
        .bind(&categorie)
        .bind(&preuve)
        .bind(&formats)
        .bind(&q)
        .bind(tri)
        .bind(&suit_pays)
        .bind(&suit_rub)
        .bind(limite)
        .bind(decalage)
        .bind(matches!(tri, "tout" | "images" | "paroles" | "identifier"))
        .fetch_all(pool)
        .await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM culture.codimoi c WHERE {condition}"))
        .bind(lecteur)
        .bind(avant)
        .bind(propre(&f.rubrique))
        .bind(propre(&f.sujet))
        .bind(propre(&f.pays))
        .bind(propre(&f.peuple))
        .bind(&categorie)
        .bind(&preuve)
        .bind(&formats)
        .bind(&q)
        .bind(tri)
        .fetch_one(pool)
        .await?;
    let lus = decalage + lignes.len() as i64;
    let (souvenirs, membres) = regle::assembler(pool, lignes, lecteur, false).await?;
    ok(json!({
        "souvenirs": souvenirs, "membres": membres, "total": total, "avant": avant,
        "suite": (lus < total && !souvenirs.is_empty()).then_some(lus),
    }))
}

/// Des souvenirs visibles, avec cette condition et cet ordre (constantes du code).
async fn choisir(pool: &PgPool, lecteur: Option<Uuid>, condition: &str, ordre: &str, limite: i64) -> Result<Vec<Ligne>, sqlx::Error> {
    let sql = format!("SELECT {} FROM culture.codimoi c WHERE {VISIBLE} AND {condition} ORDER BY {ordre} LIMIT $2", regle::colonnes());
    sqlx::query_as(&sql).bind(lecteur).bind(limite).fetch_all(pool).await
}

pub async fn accueil(req: HttpRequest, pool: web::Data<PgPool>) -> Reponse {
    let lecteur = extraire_utilisateur_id(&req);
    let pool = pool.get_ref();
    // À la une : ce que l'équipe a mis en avant, sinon le dernier « deux époques ».
    let mut une = choisir(
        pool,
        lecteur,
        "c.etat = 'publie' AND EXISTS (SELECT 1 FROM engagement.mise_en_avant e WHERE e.type_objet = 'codimoi' AND e.objet_id = c.id)",
        "(SELECT MAX(e.created_at) FROM engagement.mise_en_avant e WHERE e.type_objet = 'codimoi' AND e.objet_id = c.id) DESC",
        1,
    )
    .await?;
    if une.is_empty() {
        une = choisir(pool, lecteur, "c.etat = 'publie' AND c.format = 'temps'", "c.created_at DESC", 1).await?;
    }
    // Les veillées ne montrent que des souvenirs vus de tous ou des miens.
    let veillees = choisir(pool, lecteur, "c.veillee_expire_at > NOW() AND c.etat IN ('publie', 'prive')", "c.created_at DESC", 40).await?;
    let rdv = choisir(
        pool,
        lecteur,
        "c.etat = 'publie' AND c.format = 'rendezvous' AND (c.donnees->>'le')::date >= CURRENT_DATE",
        "(c.donnees->>'le')::date",
        1,
    )
    .await?;
    let populaires = choisir(pool, lecteur, &format!("c.etat = 'publie' AND NOT c.sobre AND {AIMES} > 0"), &format!("{AIMES} DESC, c.created_at DESC"), 4).await?;
    let proverbes = choisir(
        pool,
        lecteur,
        "c.etat = 'publie' AND c.type = 'proverbe_adage' AND c.format = 'parole' AND COALESCE(c.explication, '') <> ''",
        "md5(c.id::text || CURRENT_DATE::text)",
        200,
    )
    .await?;
    let bornes = [une.len(), veillees.len(), rdv.len(), populaires.len(), proverbes.len()];
    let toutes: Vec<Ligne> = une.into_iter().chain(veillees).chain(rdv).chain(populaires).chain(proverbes).collect();
    let (cartes, membres) = regle::assembler(pool, toutes, lecteur, false).await?;
    let mut it = cartes.into_iter();
    let mut prendre = |n: usize| it.by_ref().take(n).collect::<Vec<Value>>();
    let (une, veillees, rdv, populaires, proverbes) =
        (prendre(bornes[0]), prendre(bornes[1]), prendre(bornes[2]), prendre(bornes[3]), prendre(bornes[4]));
    ok(json!({
        "une": une.first(), "veillees": veillees, "rendezvous": rdv.first(), "populaires": populaires,
        "proverbes": proverbes, "membres": membres,
    }))
}

#[derive(Deserialize)]
pub struct FiltreStats {
    rubrique: Option<String>,
    sujet: Option<String>,
}

/// Comptés sur toute la base, et seulement sur ce qui est public.
pub async fn stats(pool: web::Data<PgPool>, f: web::Query<FiltreStats>) -> Reponse {
    let pool = pool.get_ref();
    let publics = "c.etat = 'publie' AND c.deleted_at IS NULL";
    let compter = |sql: String| async move { sqlx::query_as::<_, (String, i64)>(&sql).fetch_all(pool).await };
    let objet = |l: Vec<(String, i64)>| Value::Object(l.into_iter().map(|(k, n)| (k, Value::from(n))).collect());
    let rubriques = compter(format!("SELECT c.rubrique, COUNT(*) FROM culture.codimoi c WHERE {publics} AND c.rubrique IS NOT NULL GROUP BY 1")).await?;
    let formats = compter(format!("SELECT c.format, COUNT(*) FROM culture.codimoi c WHERE {publics} GROUP BY 1")).await?;
    let peuples = compter(format!(
        "SELECT btrim(c.groupe_ethnique), COUNT(*) FROM culture.codimoi c WHERE {publics} AND btrim(COALESCE(c.groupe_ethnique, '')) <> '' GROUP BY 1 ORDER BY 1"
    ))
    .await?;
    let pays: Vec<(String, i64)> = sqlx::query_as(&format!(
        "SELECT x, COUNT(*) FROM (
            SELECT DISTINCT c.id, unnest(c.pays_iso::text[] || CASE WHEN c.rive_iso IS NULL THEN '{{}}'::text[] ELSE ARRAY[c.rive_iso::text] END) AS x
              FROM culture.codimoi c WHERE {publics} AND ($1::text IS NULL OR c.rubrique = $1) AND ($2::text IS NULL OR c.sujet = $2)) s
          GROUP BY 1"
    ))
    .bind(f.rubrique.as_deref().filter(|x| !x.is_empty()))
    .bind(f.sujet.as_deref().filter(|x| !x.is_empty()))
    .fetch_all(pool)
    .await?;
    let (publications, questions): (i64, i64) = sqlx::query_as(&format!(
        "SELECT (SELECT COUNT(*) FROM culture.codimoi c WHERE {publics}),
                (SELECT COUNT(*) FROM jeu.epreuve WHERE etat = 'jouable')"
    ))
    .fetch_one(pool)
    .await?;
    let mut fonds = serde_json::Map::new();
    for f in ["photo", "document", "parole", "conte", "son", "recit"] {
        let l = formats_du_fonds(f).unwrap_or_default();
        fonds.insert(f.into(), Value::from(formats.iter().filter(|(k, _)| l.contains(k)).map(|(_, n)| n).sum::<i64>()));
    }
    ok(json!({
        "publications": publications, "questions": questions, "rubriques": objet(rubriques), "pays": objet(pays),
        "fonds": fonds, "peuples": peuples.into_iter().map(|(p, _)| p).collect::<Vec<_>>(),
    }))
}

async fn une_carte(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>, complet: bool) -> Result<Value, ApiErreur> {
    let sql = format!("SELECT {} FROM culture.codimoi c WHERE c.id = $2 AND {VISIBLE}", regle::colonnes());
    let l: Ligne = sqlx::query_as(&sql).bind(lecteur).bind(id).fetch_optional(pool).await?.ok_or_else(introuvable)?;
    let (mut cartes, membres) = regle::assembler(pool, vec![l], lecteur, complet).await?;
    Ok(json!({ "souvenir": cartes.pop(), "membres": membres }))
}

pub async fn obtenir(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    ok(une_carte(pool.get_ref(), id.into_inner(), extraire_utilisateur_id(&req), true).await?)
}

// ── Publier ─────────────────────────────────────────────────────────────────

pub struct Envoi {
    pub champs: HashMap<String, String>,
    pub photos: Vec<Vec<u8>>,
    voix: Option<Vec<u8>>,
}

pub async fn lire_envoi(mut payload: actix_multipart::Multipart) -> Result<Envoi, ApiErreur> {
    let mut envoi = Envoi { champs: HashMap::new(), photos: Vec::new(), voix: None };
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        let (max, trop) = match nom.as_str() {
            "photo" if envoi.photos.len() >= regle::PHOTOS_MAX => return Err(invalide("Dix photos au plus")),
            "photo" => (publication::PHOTO_POIDS_MAX, "Photo trop lourde : 15 Mo au plus"),
            "voix" if envoi.voix.is_some() => return Err(invalide("Un seul message vocal")),
            "voix" => (regle::VOIX_POIDS_MAX, "Message vocal trop lourd : 12 Mo au plus"),
            _ => (16 * 1024, "Champ trop long"),
        };
        let mut octets = Vec::new();
        while let Some(m) = champ.next().await {
            let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
            if octets.len() + m.len() > max {
                return Err(invalide(trop));
            }
            octets.extend_from_slice(&m);
        }
        match nom.as_str() {
            "photo" => envoi.photos.push(octets),
            "voix" => envoi.voix = Some(octets),
            _ => {
                envoi.champs.insert(nom, String::from_utf8_lossy(&octets).replace('\0', ""));
            }
        }
    }
    Ok(envoi)
}

/// Un souvenir déjà reçu avec cette clé.
async fn deja_recu(pool: &PgPool, moi: Uuid, cle: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM culture.codimoi WHERE cree_par = $1 AND cle_idempotence = $2").bind(moi).bind(cle).fetch_optional(pool).await
}

/// Un souvenir public passe-t-il d'abord par l'équipe ?
async fn a_relire<'e>(exec: impl sqlx::PgExecutor<'e>, moi: Uuid, sauf: Option<Uuid>, rubrique: &str, texte: &str, media: bool) -> Result<bool, sqlx::Error> {
    if regle::RUBRIQUES_SOBRES.contains(&rubrique) || regle::moderer(texte) == Verdict::ARelire {
        return Ok(true);
    }
    if !media {
        return Ok(false);
    }
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM culture.codimoi c
          WHERE c.cree_par = $1 AND c.cle_idempotence IS NOT NULL AND c.etat IN ('publie', 'relecture') AND c.id IS DISTINCT FROM $2
            AND (c.voix IS NOT NULL OR c.lien_externe IS NOT NULL OR EXISTS (SELECT 1 FROM culture.codimoi_media m WHERE m.codimoi_id = c.id))",
    )
    .bind(moi)
    .bind(sauf)
    .fetch_one(exec)
    .await?;
    Ok(deja < regle::RELUS_AU_DEBUT)
}

fn couleur_du_motif(m: &str) -> &'static str {
    match m {
        "indigo" => "#1F2A63",
        "bandes" => "#8A3A0F",
        "soleils" => "#B4530F",
        "foret" => "#0F4A1C",
        _ => "#3A2417",
    }
}

pub async fn publier(req: HttpRequest, pool: web::Data<PgPool>, payload: actix_multipart::Multipart) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let envoi = lire_envoi(payload).await?;
    let champ = |cle: &str| envoi.champs.get(cle).map(|s| s.trim()).filter(|s| !s.is_empty());
    let coche = |cle: &str| champ(cle) == Some("true");

    let cle = champ("cle").and_then(|c| Uuid::parse_str(c).ok()).ok_or_else(|| invalide("Clé d'envoi manquante"))?;
    // L'envoi rejoué après une coupure rend le souvenir déjà enregistré.
    if let Some(id) = deja_recu(pool, moi, cle).await? {
        return ok(une_carte(pool, id, Some(moi), true).await?);
    }

    let acces = champ("acces").unwrap_or("public");
    if !regle::ACCES.contains(&acces) {
        return Err(invalide("Audience inconnue"));
    }
    let texte: String = champ("texte").unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').collect();
    if texte.chars().count() > regle::TEXTE_MAX {
        return Err(invalide("600 caractères au plus"));
    }
    let lien = match champ("lien") {
        Some(l) => Some(regle::lien_reseau(l).ok_or_else(|| invalide("Seuls les liens sécurisés de WhatsApp, TikTok et Instagram sont acceptés."))?),
        None => None,
    };
    let photos_recues = envoi.photos.len();
    if texte.is_empty() && photos_recues == 0 && lien.is_none() && envoi.voix.is_none() {
        return Err(invalide("Écrivez un mot, ajoutez une photo ou un lien."));
    }
    if photos_recues > 0 && !coche("droit") {
        return Err(invalide("Cochez la case d’accord pour publier vos photos."));
    }
    if lien.is_some() && !coche("lien_mien") {
        return Err(invalide("Cochez « C’est mon contenu, ou j’ai l’accord » pour le lien."));
    }
    let provenance = champ("provenance").unwrap_or("moi");
    if !["moi", "famille", "archive", "heritage"].contains(&provenance) {
        return Err(invalide("Provenance inconnue"));
    }
    let dailleurs = matches!(provenance, "archive" | "heritage");
    let rubrique = champ("rubrique").unwrap_or(if dailleurs { "archives" } else { "moments" });
    let Some(rub) = regle::rubrique(rubrique) else { return Err(invalide("Rubrique inconnue")) };
    let sujet = champ("sujet").filter(|s| rub.sujets.iter().any(|x| x == s));
    let borne = |cle: &str, max: usize| -> Result<Option<String>, ApiErreur> { champ(cle).map(|v| texte_propre(v, max, "")).transpose() };
    let lieu = borne("lieu", 80)?;
    let detenteur = if dailleurs { borne("detenteur", 160)? } else { None };
    if provenance == "archive" && detenteur.is_none() {
        return Err(invalide("Indiquez l’institution qui garde ce document (archives, musée…)."));
    }
    let rive = champ("rive").filter(|r| regle::code_pays_connu(r));
    let epoque = champ("epoque").filter(|e| regle::EPOQUES.contains(e));
    let langue = champ("langue").filter(|l| regle::LANGUES.contains(l));
    if regle::moderer(&texte) == Verdict::Refuse {
        return Err(invalide(regle::REFUS_CHARTE));
    }

    // Photos et voix : décodées puis réencodées, donc sans position GPS ni rien
    // de caché. Une par une, pour ne pas charger la mémoire du serveur.
    let mut photos = Vec::new();
    for octets in envoi.photos {
        let propre = web::block(move || publication::photo_propre(&octets))
            .await
            .map_err(|e| ApiErreur::BaseDeDonnees(format!("Photo interrompue : {e}")))?
            .map_err(ApiErreur::Validation)?;
        photos.push(propre);
    }
    let mut ecrits = Fichiers(Vec::new());
    let voix = match envoi.voix {
        Some(o) => {
            let v = web::block(move || messagerie_media::convertir_voix(&o, &regle::dossier(), regle::VOIX_DUREE_MAX_S))
                .await
                .map_err(|e| ApiErreur::BaseDeDonnees(format!("Voix interrompue : {e}")))??;
            ecrits.0.push(v.0.clone());
            Some(v)
        }
        None => None,
    };

    let a_photos = !photos.is_empty();
    let format = if a_photos && coche("mystere") { "mystere" } else if a_photos { "photos" } else { "parole" };
    // Une photo porte un titre court et le texte dessous ; une parole est son titre.
    let long = match (texte.is_empty(), a_photos, voix.is_some()) {
        (false, _, _) => texte.clone(),
        (true, true, _) => "Une photo du quotidien".into(),
        (true, false, true) => "Un message vocal".into(),
        _ => "Un souvenir à voir".into(),
    };
    let (titre, suite) = if a_photos && long.chars().count() > 70 {
        let debut: String = long.chars().take(70).collect();
        let coupe = debut.rfind(char::is_whitespace).map_or(debut.as_str(), |i| &debut[..i]);
        (format!("{}…", coupe.trim_end()), Some(long.clone()))
    } else {
        (long.clone(), None)
    };
    let motif = if a_photos { None } else { Some(champ("motif").filter(|m| regle::MOTIFS.contains(m)).unwrap_or("soleils")) };
    // Le type que lisent le fil et le jeu.
    let genre = match (rubrique, a_photos, rub.site.as_str()) {
        ("proverbes", false, _) => "proverbe_adage",
        ("citations", false, _) => "citation",
        (_, _, "Bonnes pratiques") => "bonne_pratique",
        (_, _, "Histoire") => "ressource_historique",
        _ => "souvenir",
    };
    let pays = lieu.as_deref().map(regle::pays_du_lieu).unwrap_or_default();
    let sobre = regle::RUBRIQUES_SOBRES.contains(&rubrique);
    let media = a_photos || voix.is_some() || lien.is_some();

    std::fs::create_dir_all(regle::dossier()).map_err(|e| ApiErreur::Upload(format!("Dossier des fichiers : {e}")))?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('codimoi:' || $1::text, 0))").bind(moi).execute(&mut *tx).await?;
    // Deux envois simultanés de la même clé : le second attend ici puis relit.
    let deja: Option<Uuid> = sqlx::query_scalar("SELECT id FROM culture.codimoi WHERE cree_par = $1 AND cle_idempotence = $2")
        .bind(moi)
        .bind(cle)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some(id) = deja {
        drop(tx);
        return ok(une_carte(pool, id, Some(moi), true).await?);
    }
    let du_jour: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM culture.codimoi WHERE cree_par = $1 AND cle_idempotence IS NOT NULL AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    if du_jour >= regle::PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vingt souvenirs par jour au plus. Revenez demain.".into()));
    }
    let etat = if acces != "public" {
        "prive"
    } else if a_relire(&mut *tx, moi, None, rubrique, &texte, media).await? {
        "relecture"
    } else {
        "publie"
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO culture.codimoi (type, contenu, explication, couleur_fond, etat, cree_par, acces, format, rubrique, sujet, lieu, pays_iso,
                rive_iso, epoque, langue, motif, provenance, detenteur, rendre, sobre, mystere, lien_externe, lien_reseau, voix, voix_duree_s,
                cle_idempotence, veillee_expire_at, pays_id)
         VALUES ($1::culture.type_codimoi, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::text[]::char(2)[], $13, $14, $15, $16, $17, $18, $19, $20, $21,
                $22, $23, $24, $25, $26, CASE WHEN $27 THEN NOW() + INTERVAL '24 hours' END,
                (SELECT p.id FROM shared.pays p WHERE UPPER(p.code_iso2) = ($12::text[])[1] LIMIT 1))
         RETURNING id",
    )
    .bind(genre)
    .bind(&titre)
    .bind(&suite)
    .bind(motif.map(couleur_du_motif))
    .bind(etat)
    .bind(moi)
    .bind(acces)
    .bind(format)
    .bind(rubrique)
    .bind(sujet)
    .bind(&lieu)
    .bind(&pays)
    .bind(rive)
    .bind(epoque)
    .bind(langue)
    .bind(motif)
    .bind(provenance)
    .bind(&detenteur)
    .bind(dailleurs && coche("rendre"))
    .bind(sobre)
    .bind(format == "mystere")
    .bind(lien.as_ref().map(|l| &l.url))
    .bind(lien.as_ref().map(|l| l.reseau))
    .bind(voix.as_ref().map(|v| &v.0))
    .bind(voix.as_ref().map(|v| v.1))
    .bind(cle)
    .bind(coche("veillee"))
    .fetch_one(&mut *tx)
    .await?;
    for (rang, p) in photos.iter().enumerate() {
        let nom = format!("{}.jpg", Uuid::new_v4());
        ecrits.0.push(nom.clone());
        std::fs::write(regle::dossier().join(&nom), &p.octets).map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la photo : {e}")))?;
        sqlx::query("INSERT INTO culture.codimoi_media (codimoi_id, rang, fichier, largeur, hauteur) VALUES ($1, $2, $3, $4, $5)")
            .bind(id)
            .bind(rang as i16)
            .bind(&nom)
            .bind(p.largeur as i32)
            .bind(p.hauteur as i32)
            .execute(&mut *tx)
            .await?;
        if rang == 0 {
            // Lue par la carte du fil, qui ne montre que les souvenirs publiés.
            sqlx::query("UPDATE culture.codimoi SET image_couverture_url = $2 WHERE id = $1")
                .bind(id)
                .bind(regle::adresse(id, &nom, true, None))
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    ecrits.0.clear();
    let carte = une_carte(pool, id, Some(moi), true).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(carte), error: None }))
}

/// Efface les fichiers écrits si l'envoi n'aboutit pas.
pub struct Fichiers(pub Vec<String>);
impl Drop for Fichiers {
    fn drop(&mut self) {
        for nom in &self.0 {
            let _ = std::fs::remove_file(regle::dossier().join(nom));
        }
    }
}

// ── Modifier, retirer ───────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Modification {
    acces: Option<String>,
    rendu: Option<bool>,
}

pub async fn modifier(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<Modification>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let mut tx = pool.begin().await?;
    let l: Option<(String, String, Option<String>, String, bool, bool)> = sqlx::query_as(
        "SELECT c.etat, COALESCE(c.rubrique, 'moments'), c.explication, c.contenu, c.rendre,
                c.voix IS NOT NULL OR c.lien_externe IS NOT NULL OR EXISTS (SELECT 1 FROM culture.codimoi_media m WHERE m.codimoi_id = c.id)
           FROM culture.codimoi c WHERE c.id = $1 AND c.cree_par = $2 AND c.cle_idempotence IS NOT NULL AND c.deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(&mut *tx)
    .await?;
    let (etat, rubrique, texte, titre, rendre, media) = l.ok_or_else(introuvable)?;
    if let Some(acces) = corps.acces.as_deref() {
        if !regle::ACCES.contains(&acces) {
            return Err(invalide("Audience inconnue"));
        }
        if etat == "suspendu" {
            return Err(ApiErreur::Conflit("L’équipe examine ce souvenir : il reste masqué en attendant.".into()));
        }
        let nouveau = if acces != "public" {
            "prive"
        } else if etat == "publie" {
            "publie"
        } else if etat == "refuse"
            || etat == "relecture"
            || a_relire(&mut *tx, moi, Some(id), &rubrique, &format!("{titre} {}", texte.unwrap_or_default()), media).await?
        {
            // Rendre privé puis public ne contourne pas la relecture.
            "relecture"
        } else {
            "publie"
        };
        sqlx::query("UPDATE culture.codimoi SET acces = $2, etat = $3, updated_at = NOW() WHERE id = $1")
            .bind(id)
            .bind(acces)
            .bind(nouveau)
            .execute(&mut *tx)
            .await?;
    }
    if corps.rendu == Some(true) {
        if !rendre {
            return Err(invalide("Ce souvenir n’est pas marqué « à rendre »."));
        }
        sqlx::query("UPDATE culture.codimoi SET rendu_le = COALESCE(rendu_le, NOW()), updated_at = NOW() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    ok(une_carte(pool, id, Some(moi), true).await?)
}

pub async fn supprimer(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    let pool = pool.get_ref();
    let moi = exiger_utilisateur_id(&req)?;
    let id = id.into_inner();
    let voix: Option<Option<String>> = sqlx::query_scalar(
        "UPDATE culture.codimoi SET deleted_at = NOW(), updated_at = NOW()
          WHERE id = $1 AND cree_par = $2 AND cle_idempotence IS NOT NULL AND deleted_at IS NULL RETURNING voix",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    let voix = voix.ok_or_else(introuvable)?;
    let fichiers: Vec<String> = sqlx::query_scalar("DELETE FROM culture.codimoi_media WHERE codimoi_id = $1 RETURNING fichier").bind(id).fetch_all(pool).await?;
    drop(Fichiers(fichiers.into_iter().chain(voix).collect()));
    sqlx::query("DELETE FROM social.reaction WHERE type_objet = 'codimoi' AND objet_id = $1").bind(id).execute(pool).await?;
    ok(json!({}))
}

// ── Réagir ──────────────────────────────────────────────────────────────────

#[derive(Deserialize, Default)]
pub struct CorpsReaction {
    canal: Option<String>,
}

/// Les réactions du souvenir après le geste.
async fn etat_reactions(pool: &PgPool, id: Uuid, moi: Uuid) -> Reponse {
    let c = une_carte(pool, id, Some(moi), false).await?;
    let s = &c["souvenir"];
    ok(json!({ "r": s["r"], "miennes": s["miennes"], "canaux": s["canaux"] }))
}

/// Un partage compte une personne une fois ; l'auteur n'est pas compté.
async fn noter_partage(pool: &PgPool, id: Uuid, moi: Uuid, c: &Cible, canal: Option<&str>) -> Result<(), ApiErreur> {
    if c.auteur == moi {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO culture.codimoi_apport (codimoi_id, membre_id, cle, canaux) VALUES ($1, $2, 'partage', COALESCE(ARRAY[$3::text], '{}'))
         ON CONFLICT (codimoi_id, membre_id, cle) DO UPDATE
            SET canaux = ARRAY(SELECT DISTINCT x FROM unnest(culture.codimoi_apport.canaux || EXCLUDED.canaux) x WHERE x IS NOT NULL)",
    )
    .bind(id)
    .bind(moi)
    .bind(canal)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn reagir(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, String)>, corps: web::Json<CorpsReaction>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let (id, cle) = chemin.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    if regle::APPORTS.contains(&cle.as_str()) {
        if cle == "partage" {
            let canal = corps.canal.as_deref();
            if canal.is_some_and(|x| !regle::CANAUX.contains(&x)) {
                return Err(invalide("Canal inconnu"));
            }
            // Un souvenir réservé ne sort pas : seuls les envois internes comptent.
            if c.etat != "publie" && !matches!(canal, Some("amis" | "famille")) {
                return Err(ApiErreur::AccesInterdit("Ce souvenir est réservé : il ne sort pas d’AfricanS.".into()));
            }
            noter_partage(pool, id, moi, &c, canal).await?;
        } else {
            sqlx::query("INSERT INTO culture.codimoi_apport (codimoi_id, membre_id, cle) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(moi)
                .bind(&cle)
                .execute(pool)
                .await?;
        }
    } else if regle::EMOTIONS.contains(&cle.as_str()) {
        let permise = if c.sobre { matches!(cle.as_str(), "triste" | "recueil") } else { cle != "recueil" };
        if !permise {
            return Err(invalide("Cette réaction n’est pas proposée pour ce souvenir."));
        }
        sqlx::query(
            "INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal) VALUES ('codimoi', $1, $2, $3)
             ON CONFLICT (type_objet, objet_id, membre_id) DO UPDATE SET animal = EXCLUDED.animal, updated_at = NOW()",
        )
        .bind(id)
        .bind(moi)
        .bind(&cle)
        .execute(pool)
        .await?;
        if c.etat == "publie" && reaction::est_positif(&cle) {
            engagement::crediter_jaime(pool, "codimoi", id, c.auteur, moi).await;
        }
    } else {
        return Err(invalide("Réaction inconnue"));
    }
    etat_reactions(pool, id, moi).await
}

pub async fn retirer_reaction(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, String)>) -> Reponse {
    let pool = pool.get_ref();
    let moi = exiger_utilisateur_id(&req)?;
    let (id, cle) = chemin.into_inner();
    cible(pool, id, Some(moi)).await?;
    if regle::APPORTS.contains(&cle.as_str()) {
        sqlx::query("DELETE FROM culture.codimoi_apport WHERE codimoi_id = $1 AND membre_id = $2 AND cle = $3").bind(id).bind(moi).bind(&cle).execute(pool).await?;
    } else {
        sqlx::query("DELETE FROM social.reaction WHERE type_objet = 'codimoi' AND objet_id = $1 AND membre_id = $2").bind(id).bind(moi).execute(pool).await?;
    }
    etat_reactions(pool, id, moi).await
}

/// `garde`, `reconnu`, `presence` : un geste posé ou retiré.
async fn basculer(req: &HttpRequest, pool: &PgPool, id: Uuid, quoi: &str, poser: bool) -> Reponse {
    let moi = membre_actif(req, pool).await?;
    let c = cible(pool, id, Some(moi)).await?;
    let table = match quoi {
        "garde" => "culture.codimoi_garde",
        "reconnu" if c.auteur != moi => "culture.codimoi_reconnu",
        "presence" if c.format == "rendezvous" => "culture.codimoi_presence",
        _ => return Err(introuvable()),
    };
    let sql = if poser {
        format!("INSERT INTO {table} (codimoi_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
    } else {
        format!("DELETE FROM {table} WHERE codimoi_id = $1 AND membre_id = $2")
    };
    let n = sqlx::query(&sql).bind(id).bind(moi).execute(pool).await?.rows_affected();
    if quoi == "reconnu" && poser && n > 0 {
        let m = format!("{} se reconnaît, ou reconnaît sa famille, dans « {} ». Vous pouvez lui écrire.", prenom(pool, moi).await, court(&c.titre));
        prevenir(pool, c.auteur, moi, "codimoi.reconnu", &m, id).await;
    }
    ok(json!({}))
}

pub async fn poser(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, String)>) -> Reponse {
    let (id, quoi) = chemin.into_inner();
    basculer(&req, pool.get_ref(), id, &quoi, true).await
}
pub async fn oter(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, String)>) -> Reponse {
    let (id, quoi) = chemin.into_inner();
    basculer(&req, pool.get_ref(), id, &quoi, false).await
}

// ── Écrire sous un souvenir ─────────────────────────────────────────────────

/// Paroles, regards, repères et mots des royaumes du jour.
async fn limiter_paroles(pool: &PgPool, moi: Uuid) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM culture.codimoi_commentaire WHERE cree_par = $1 AND created_at > NOW() - INTERVAL '24 hours')
              + (SELECT COUNT(*) FROM culture.codimoi_regard WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours')
              + (SELECT COUNT(*) FROM culture.codimoi_repere WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours')
              + (SELECT COUNT(*) FROM culture.codimoi_royaume_mot WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours')
              + (SELECT COUNT(*) FROM culture.codimoi_correction WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours')",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if n >= regle::PAROLES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup parlé aujourd’hui. Revenez demain.".into()));
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct CorpsParole {
    texte: String,
    parent: Option<Uuid>,
    apport: Option<String>,
}

pub async fn dire(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsParole>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    let texte = texte_propre(&corps.texte, 400, "Écrivez votre parole.")?;
    limiter_paroles(pool, moi).await?;
    let apport = corps.apport.as_deref().filter(|a| matches!(*a, "cheznous" | "reconnais"));
    // Une réponse se range sous la parole de premier rang.
    let parent: Option<(Uuid, Uuid)> = match corps.parent {
        Some(p) => Some(
            sqlx::query_as(
                "SELECT COALESCE(parent_id, id), cree_par FROM culture.codimoi_commentaire
                  WHERE id = $1 AND codimoi_id = $2 AND deleted_at IS NULL AND NOT masque",
            )
            .bind(p)
            .bind(id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Cette parole n’est plus là.".into()))?,
        ),
        None => None,
    };
    let nouvelle: Uuid = sqlx::query_scalar(
        "INSERT INTO culture.codimoi_commentaire (codimoi_id, parent_id, contenu, cree_par, apport) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(id)
    .bind(parent.map(|p| p.0))
    .bind(&texte)
    .bind(moi)
    .bind(apport)
    .fetch_one(pool)
    .await?;
    let qui = prenom(pool, moi).await;
    let suite = match apport {
        Some("cheznous") => "raconte comment c’est chez eux, sous",
        Some(_) => "reconnaît quelque chose dans",
        None => "a laissé une parole sous",
    };
    prevenir(pool, c.auteur, moi, "codimoi.parole", &format!("{qui} {suite} « {} ».", court(&c.titre)), id).await;
    if let Some((_, a)) = parent.filter(|(_, a)| *a != c.auteur) {
        prevenir(pool, a, moi, "codimoi.reponse", &format!("{qui} vous a répondu sous « {} ».", court(&c.titre)), id).await;
    }
    toutes_paroles(pool, id, Some(moi), Some(nouvelle)).await
}

async fn toutes_paroles(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>, nouvelle: Option<Uuid>) -> Reponse {
    let mut cites = HashSet::new();
    let mots: Vec<Value> = regle::paroles(pool, &[id], lecteur, 200).await?.iter().map(|p| p.json(&mut cites)).collect();
    let membres = regle::annuaire(pool, &cites.into_iter().collect::<Vec<_>>()).await?;
    ok(json!({ "nbMots": mots.len(), "mots": mots, "membres": membres, "nouvelle": nouvelle }))
}

pub async fn lire_paroles(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    let lecteur = extraire_utilisateur_id(&req);
    let id = id.into_inner();
    cible(pool.get_ref(), id, lecteur).await?;
    toutes_paroles(pool.get_ref(), id, lecteur, None).await
}

/// Retirer sa parole, ou celle laissée sous son propre souvenir.
pub async fn retirer_parole(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(String, Uuid)>) -> Reponse {
    let moi = exiger_utilisateur_id(&req)?;
    let (quoi, id) = chemin.into_inner();
    let (table, auteur) = match quoi.as_str() {
        "paroles" => ("culture.codimoi_commentaire", "cree_par"),
        "regards" => ("culture.codimoi_regard", "membre_id"),
        "reperes" => ("culture.codimoi_repere", "membre_id"),
        _ => return Err(introuvable()),
    };
    let n = sqlx::query(&format!(
        "UPDATE {table} t SET deleted_at = NOW()
          WHERE t.id = $1 AND t.deleted_at IS NULL
            AND (t.{auteur} = $2 OR EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.id = t.codimoi_id AND c.cree_par = $2 AND c.cle_idempotence IS NOT NULL))"
    ))
    .bind(id)
    .bind(moi)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Parole introuvable".into()));
    }
    ok(json!({}))
}

async fn aimer(req: &HttpRequest, pool: &PgPool, id: Uuid, poser: bool) -> Reponse {
    let moi = membre_actif(req, pool).await?;
    let souvenir: Option<Uuid> =
        sqlx::query_scalar("SELECT codimoi_id FROM culture.codimoi_commentaire WHERE id = $1 AND deleted_at IS NULL AND NOT masque").bind(id).fetch_optional(pool).await?;
    cible(pool, souvenir.ok_or_else(introuvable)?, Some(moi)).await?;
    let sql = if poser {
        "INSERT INTO culture.codimoi_commentaire_aime (commentaire_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM culture.codimoi_commentaire_aime WHERE commentaire_id = $1 AND membre_id = $2"
    };
    sqlx::query(sql).bind(id).bind(moi).execute(pool).await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM culture.codimoi_commentaire_aime WHERE commentaire_id = $1").bind(id).fetch_one(pool).await?;
    ok(json!({ "n": n, "aime": poser }))
}
pub async fn aimer_parole(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    aimer(&req, pool.get_ref(), id.into_inner(), true).await
}
pub async fn ne_plus_aimer_parole(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    aimer(&req, pool.get_ref(), id.into_inner(), false).await
}

#[derive(Deserialize)]
pub struct CorpsRegard {
    texte: String,
}
pub async fn ajouter_regard(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsRegard>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    let texte = texte_propre(&corps.texte, 400, "Écrivez votre regard.")?;
    limiter_paroles(pool, moi).await?;
    sqlx::query("INSERT INTO culture.codimoi_regard (codimoi_id, membre_id, texte) VALUES ($1, $2, $3)").bind(id).bind(moi).bind(&texte).execute(pool).await?;
    prevenir(pool, c.auteur, moi, "codimoi.regard", &format!("{} ajoute son regard sous « {} ».", prenom(pool, moi).await, court(&c.titre)), id).await;
    ok(une_carte(pool, id, Some(moi), true).await?)
}

#[derive(Deserialize)]
pub struct CorpsRepere {
    x: i16,
    y: i16,
    texte: String,
}
pub async fn ajouter_repere(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsRepere>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    if c.format != "mystere" {
        return Err(invalide("Ce souvenir ne demande pas de repère."));
    }
    if !(0..=100).contains(&corps.x) || !(0..=100).contains(&corps.y) {
        return Err(invalide("Touchez un point de la photo."));
    }
    let texte = texte_propre(&corps.texte, 60, "Dites ce que vous reconnaissez.")?;
    limiter_paroles(pool, moi).await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM culture.codimoi_repere WHERE codimoi_id = $1 AND deleted_at IS NULL").bind(id).fetch_one(pool).await?;
    if n >= 40 {
        return Err(ApiErreur::LimiteAtteinte("Cette photo porte déjà 40 repères. Dites le vôtre dessous.".into()));
    }
    sqlx::query("INSERT INTO culture.codimoi_repere (codimoi_id, membre_id, x, y, texte) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(moi)
        .bind(corps.x)
        .bind(corps.y)
        .bind(&texte)
        .execute(pool)
        .await?;
    prevenir(pool, c.auteur, moi, "codimoi.repere", &format!("{} reconnaît quelque chose sur « {} » : {texte}.", prenom(pool, moi).await, court(&c.titre)), id).await;
    ok(une_carte(pool, id, Some(moi), true).await?)
}

#[derive(Deserialize)]
pub struct CorpsCorrection {
    texte: String,
    source: String,
}
pub async fn corriger(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsCorrection>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    cible(pool, id, Some(moi)).await?;
    let texte = texte_propre(&corps.texte, 600, "Dites ce qui est à corriger.")?;
    let source = texte_propre(&corps.source, 500, "Donnez votre source : un livre, un site, une personne.")?;
    limiter_paroles(pool, moi).await?;
    sqlx::query("INSERT INTO culture.codimoi_correction (codimoi_id, membre_id, texte, source) VALUES ($1, $2, $3, $4)")
        .bind(id)
        .bind(moi)
        .bind(texte)
        .bind(source)
        .execute(pool)
        .await?;
    ok(json!({}))
}

#[derive(Deserialize)]
pub struct CorpsVote {
    choix: i16,
}
pub async fn voter(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsVote>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    let n: i32 = sqlx::query_scalar(
        "SELECT CASE WHEN jsonb_typeof(donnees->'choix') = 'array' THEN jsonb_array_length(donnees->'choix') ELSE 0 END FROM culture.codimoi WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if c.format != "vote" || corps.choix < 0 || i32::from(corps.choix) >= n {
        return Err(invalide("Choix inconnu"));
    }
    // Un seul vote, et la réponse n'est servie qu'après lui.
    sqlx::query("INSERT INTO culture.codimoi_vote (codimoi_id, membre_id, choix) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(moi)
        .bind(corps.choix)
        .execute(pool)
        .await?;
    ok(une_carte(pool, id, Some(moi), false).await?)
}

// ── Envoyer à un ami, à sa famille ──────────────────────────────────────────

#[derive(Deserialize)]
pub struct CorpsEnvoi {
    vers: String,
    #[serde(default)]
    membres: Vec<Uuid>,
    #[serde(default)]
    mot: String,
}

pub async fn envoyer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    id: web::Path<Uuid>,
    corps: web::Json<CorpsEnvoi>,
) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let id = id.into_inner();
    let c = cible(pool, id, Some(moi)).await?;
    let mot = if corps.mot.trim().is_empty() { String::new() } else { texte_propre(&corps.mot, 200, "")? };
    let destinataires: Vec<Uuid> = match corps.vers.as_str() {
        "famille" => regle::famille_de(pool, moi).await?,
        "amis" => {
            let mut l = Vec::new();
            for m in corps.membres.iter().take(20) {
                if *m != moi && !l.contains(m) && publication::amis_sans_blocage(pool, moi, *m).await? {
                    l.push(*m);
                }
            }
            l
        }
        _ => return Err(invalide("Destinataire inconnu")),
    };
    if destinataires.is_empty() {
        return Err(invalide(if corps.vers == "famille" {
            "Votre famille est vide : créez un cercle « Famille » avec vos amis, ou partagez un coffre."
        } else {
            "Choisissez au moins un(e) ami(e)."
        }));
    }
    let recents: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.message WHERE expediteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours' AND contenu LIKE '%/codi-moi?s=%'",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if recents + destinataires.len() as i64 > 100 {
        return Err(ApiErreur::LimiteAtteinte("Cent envois par jour au plus. Revenez demain.".into()));
    }
    let texte = [mot.as_str(), &format!("« {} »", court(&c.titre)), &format!("/codi-moi?s={id}")]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let mut envoyes = 0;
    for d in &destinataires {
        // On n'annonce pas à quelqu'un un souvenir qu'il ne pourrait pas ouvrir.
        if regle::visible(pool, id, Some(*d)).await? {
            messagerie_directe::ecrire(pool, sse.get_ref(), moi, *d, &texte).await?;
            envoyes += 1;
        }
    }
    if envoyes == 0 {
        return Err(ApiErreur::AccesInterdit("Ce souvenir leur est fermé : changez d’abord « Qui peut voir ».".into()));
    }
    noter_partage(pool, id, moi, &c, Some(&corps.vers)).await?;
    ok(json!({ "envoyes": envoyes }))
}

// ── Signaler ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct CorpsSignalement {
    cible: String,
    id: Uuid,
    motif: Option<String>,
}

pub async fn signaler(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CorpsSignalement>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let genre = corps.cible.as_str();
    // Ce qu'on signale, le souvenir qui le porte, et l'auteur de la chose signalée.
    let table = match genre {
        "souvenir" | "photo" => None,
        "parole" => Some(("culture.codimoi_commentaire", "cree_par", "codimoi_id")),
        "repere" => Some(("culture.codimoi_repere", "membre_id", "codimoi_id")),
        "regard" => Some(("culture.codimoi_regard", "membre_id", "codimoi_id")),
        "royaume" => Some(("culture.codimoi_royaume_mot", "membre_id", "NULL::uuid")),
        _ => return Err(invalide("Signalement inconnu")),
    };
    let (souvenir, auteur): (Option<Uuid>, Uuid) = match table {
        None => (Some(corps.id), cible(pool, corps.id, Some(moi)).await?.auteur),
        Some((t, a, s)) => {
            let l: Option<(Option<Uuid>, Uuid)> =
                sqlx::query_as(&format!("SELECT {s}, {a} FROM {t} WHERE id = $1 AND deleted_at IS NULL")).bind(corps.id).fetch_optional(pool).await?;
            let l = l.ok_or_else(introuvable)?;
            if let Some(s) = l.0 {
                cible(pool, s, Some(moi)).await?;
            }
            l
        }
    };
    if auteur == moi {
        return Err(invalide("C’est vous qui l’avez publié : retirez-le directement."));
    }
    let (jour, retraits): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE cible = 'photo') FROM culture.codimoi_signalement
          WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if jour >= regle::SIGNALEMENTS_PAR_JOUR || (genre == "photo" && retraits >= regle::RETRAITS_PAR_JOUR) {
        return Err(ApiErreur::LimiteAtteinte("Vous avez déjà beaucoup signalé aujourd’hui. Écrivez à l’équipe si c’est urgent.".into()));
    }
    let motif = corps.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(|m| m.chars().take(300).collect::<String>());
    let mut tx = pool.begin().await?;
    let nouveau = sqlx::query(
        "INSERT INTO culture.codimoi_signalement (cible, cible_id, codimoi_id, membre_id, motif) VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(genre)
    .bind(corps.id)
    .bind(souvenir)
    .bind(moi)
    .bind(motif)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0;
    // Déjà jugé « à sa place » par l'équipe : on note, sans masquer de nouveau.
    let blanchi: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM culture.codimoi_signalement WHERE cible = $1 AND cible_id = $2 AND etat = 'infonde')")
            .bind(genre)
            .bind(corps.id)
            .fetch_one(&mut *tx)
            .await?;
    let mut masque = false;
    if nouveau {
        match table {
            Some((t, _, _)) if !blanchi => {
                sqlx::query(&format!("UPDATE {t} SET masque = TRUE WHERE id = $1")).bind(corps.id).execute(&mut *tx).await?;
                masque = true;
            }
            None if genre == "photo" => {
                // Une personne demande le retrait de son image : masqué tout de suite,
                // même si une autre demande sur ce souvenir a été écartée.
                let n = sqlx::query("UPDATE culture.codimoi SET etat = 'suspendu', updated_at = NOW() WHERE id = $1 AND etat IN ('publie', 'prive', 'relecture')")
                    .bind(corps.id)
                    .execute(&mut *tx)
                    .await?
                    .rows_affected();
                masque = n > 0;
            }
            None => {
                let n: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM culture.codimoi_signalement s WHERE s.cible = 'souvenir' AND s.cible_id = $1 AND s.etat = 'ouvert'",
                )
                .bind(corps.id)
                .fetch_one(&mut *tx)
                .await?;
                if n > regle::SEUIL_SIGNALEMENTS {
                    masque = sqlx::query("UPDATE culture.codimoi SET etat = 'suspendu', updated_at = NOW() WHERE id = $1 AND etat = 'publie'")
                        .bind(corps.id)
                        .execute(&mut *tx)
                        .await?
                        .rows_affected()
                        > 0;
                }
            }
            _ => {}
        }
    }
    tx.commit().await?;
    if masque && genre == "photo" {
        notification::creer_notification(
            pool,
            auteur,
            "codimoi.suspendu",
            "Une personne dit être sur l’une de vos photos. Votre souvenir est masqué le temps que l’équipe regarde.",
            Some(&format!("/codi-moi?s={}", corps.id)),
        )
        .await;
    }
    ok(json!({ "masque": masque }))
}

// ── Fichiers ────────────────────────────────────────────────────────────────

async fn peut_moderer(pool: &PgPool, uid: Uuid) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur_role ur
             JOIN iam.role_permission rp ON rp.role_id = ur.role_id
             JOIN iam.permission p ON p.id = rp.permission_id
            WHERE ur.utilisateur_id = $1 AND p.type_ressource IN ('*', 'codimoi') AND p.action IN ('*', 'moderer'))",
    )
    .bind(uid)
    .fetch_one(pool)
    .await
    .unwrap_or(false)
}

fn nom_sur(nom: &str) -> bool {
    nom.rsplit_once('.').is_some_and(|(base, ext)| Uuid::parse_str(base).is_ok() && matches!(ext, "jpg" | "mp3"))
}

pub async fn media(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, String)>, q: web::Query<SignatureParams>) -> Reponse {
    let pool = pool.get_ref();
    let (id, nom) = chemin.into_inner();
    let refus = || ApiErreur::NonTrouve("Fichier introuvable".into());
    if !nom_sur(&nom) {
        return Err(refus());
    }
    let etat: Option<String> = sqlx::query_scalar(
        "SELECT c.etat FROM culture.codimoi c WHERE c.id = $1 AND c.deleted_at IS NULL
            AND (c.voix = $2 OR EXISTS (SELECT 1 FROM culture.codimoi_media m WHERE m.codimoi_id = c.id AND m.fichier = $2))",
    )
    .bind(id)
    .bind(&nom)
    .fetch_optional(pool)
    .await?;
    let publique = match etat {
        Some(e) => e == "publie",
        None => return Err(refus()),
    };
    let autorise = publique
        || match (q.l, q.exp, q.sig.as_deref()) {
            (Some(l), Some(exp), Some(sig)) => {
                publication::signature_valide("codimoi", id, &nom, l, exp, sig)
                    && (regle::visible(pool, id, Some(l)).await? || peut_moderer(pool, l).await)
            }
            _ => false,
        };
    if !autorise {
        return Err(refus());
    }
    let fichier = actix_files::NamedFile::open_async(regle::dossier().join(&nom)).await.map_err(|_| refus())?;
    let mut reponse = fichier.use_etag(true).use_last_modified(true).into_response(&req);
    // Toujours redemander au serveur : un souvenir rendu privé disparaît aussitôt,
    // et une photo inchangée ne coûte qu'une réponse 304.
    reponse.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static(if publique { "public, no-cache" } else { "private, no-cache" }));
    reponse.headers_mut().insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(reponse)
}

// ── Moi : apports, préférences ──────────────────────────────────────────────

/// Souvenir 5, parole 1 (3 si elle apporte), geste de mémoire 1, regard ou
/// repère 3 : compté sur ce qui est là, jamais tenu par la page.
const APPORTS_SQL: &str = "
   5 * (SELECT COUNT(*) FROM culture.codimoi WHERE cree_par = $1 AND cle_idempotence IS NOT NULL AND deleted_at IS NULL AND etat IN ('publie', 'prive'))
   + (SELECT COALESCE(SUM(CASE WHEN apport IS NULL THEN 1 ELSE 3 END), 0) FROM culture.codimoi_commentaire WHERE cree_par = $1 AND deleted_at IS NULL AND NOT masque)
   + (SELECT COUNT(*) FROM culture.codimoi_apport WHERE membre_id = $1)
   + 3 * (SELECT COUNT(*) FROM culture.codimoi_regard WHERE membre_id = $1 AND deleted_at IS NULL AND NOT masque)
   + 3 * (SELECT COUNT(*) FROM culture.codimoi_repere WHERE membre_id = $1 AND deleted_at IS NULL AND NOT masque)";

pub async fn moi(req: HttpRequest, pool: web::Data<PgPool>) -> Reponse {
    let pool = pool.get_ref();
    let moi = exiger_utilisateur_id(&req)?;
    let (apports, gardes, miens, meilleur): (i64, i64, i64, Option<i16>) = sqlx::query_as(&format!(
        "SELECT ({APPORTS_SQL})::bigint, (SELECT COUNT(*) FROM culture.codimoi_garde WHERE membre_id = $1),
                (SELECT COUNT(*) FROM culture.codimoi WHERE cree_par = $1 AND cle_idempotence IS NOT NULL AND deleted_at IS NULL),
                (SELECT MAX(score) FROM culture.codimoi_defi WHERE membre_id = $1)"
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?;
    let famille = regle::famille_de(pool, moi).await?.len();
    ok(json!({
        "id": moi, "apports": apports, "gardes": gardes, "miens": miens, "meilleur": meilleur, "famille": famille,
        "preferences": preferences_de(pool, moi).await?, "membres": regle::annuaire(pool, &[moi]).await?,
    }))
}

async fn preferences_de(pool: &PgPool, moi: Uuid) -> Result<Option<Value>, sqlx::Error> {
    let l: Option<(bool, String, Vec<String>, Vec<String>, Value)> =
        sqlx::query_as("SELECT traduire, theme, pays, rubriques, gouts FROM culture.codimoi_preference WHERE membre_id = $1").bind(moi).fetch_optional(pool).await?;
    Ok(l.map(|(traduire, theme, pays, rubriques, gouts)| json!({ "traduire": traduire, "theme": theme, "pays": pays, "rubriques": rubriques, "gouts": gouts })))
}

#[derive(Deserialize)]
pub struct Preferences {
    traduire: bool,
    theme: String,
    pays: Vec<String>,
    rubriques: Vec<String>,
    /// Points appris : `{ r: { rubrique: n }, p: { CODE: n } }`. Vide = oublié.
    gouts: Gouts,
}
#[derive(Deserialize, Default)]
pub struct Gouts {
    #[serde(default)]
    r: HashMap<String, i32>,
    #[serde(default)]
    p: HashMap<String, i32>,
}

pub async fn enregistrer_preferences(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<Preferences>) -> Reponse {
    let moi = exiger_utilisateur_id(&req)?;
    let p = corps.into_inner();
    if !["jour", "nuit", "savane", "foret", "indigo"].contains(&p.theme.as_str()) {
        return Err(invalide("Thème inconnu"));
    }
    let pays: Vec<String> = p.pays.into_iter().filter(|x| regle::code_pays_connu(x)).take(110).collect();
    let rubriques: Vec<String> = p.rubriques.into_iter().filter(|x| regle::rubrique(x).is_some()).collect();
    let borner = |m: HashMap<String, i32>, connu: fn(&str) -> bool| -> Value {
        m.into_iter().filter(|(k, n)| connu(k) && *n > 0).map(|(k, n)| (k, Value::from(n.min(9999)))).collect::<serde_json::Map<_, _>>().into()
    };
    let gouts = json!({ "r": borner(p.gouts.r, |k| regle::rubrique(k).is_some()), "p": borner(p.gouts.p, regle::code_pays_connu) });
    sqlx::query(
        "INSERT INTO culture.codimoi_preference (membre_id, traduire, theme, pays, rubriques, gouts) VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (membre_id) DO UPDATE SET traduire = EXCLUDED.traduire, theme = EXCLUDED.theme, pays = EXCLUDED.pays,
             rubriques = EXCLUDED.rubriques, gouts = EXCLUDED.gouts, updated_at = NOW()",
    )
    .bind(moi)
    .bind(p.traduire)
    .bind(p.theme)
    .bind(pays)
    .bind(rubriques)
    .bind(gouts)
    .execute(pool.get_ref())
    .await?;
    ok(json!({}))
}

// ── Royaumes ────────────────────────────────────────────────────────────────

/// Les avis et les mots des fiches de « Temps et lieux ».
pub async fn royaumes(req: HttpRequest, pool: web::Data<PgPool>) -> Reponse {
    let pool = pool.get_ref();
    let moi = extraire_utilisateur_id(&req);
    // « Je n'aime pas » n'est jamais compté : le lecteur ne relit que le sien.
    let avis: Vec<(String, i64, Option<String>)> = sqlx::query_as(
        "SELECT royaume, COUNT(*) FILTER (WHERE avis = 'jaime'), MAX(avis) FILTER (WHERE membre_id = $1) FROM culture.codimoi_royaume_avis GROUP BY 1",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?;
    let mots: Vec<(Uuid, String, Uuid, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, royaume, membre_id, texte, created_at FROM (
            SELECT m.*, ROW_NUMBER() OVER (PARTITION BY royaume ORDER BY created_at DESC) AS rang FROM culture.codimoi_royaume_mot m
             WHERE deleted_at IS NULL AND NOT masque
               AND NOT EXISTS (SELECT 1 FROM social.blocage b
                                WHERE (b.bloqueur_id = m.membre_id AND b.bloque_id = $1) OR (b.bloqueur_id = $1 AND b.bloque_id = m.membre_id))
          ) x WHERE rang <= 30 ORDER BY created_at",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?;
    let qui: HashSet<Uuid> = mots.iter().map(|m| m.2).collect();
    ok(json!({
        "avis": avis.into_iter().map(|(r, n, a)| (r, json!({ "jaime": n, "moi": a }))).collect::<serde_json::Map<_, _>>(),
        "mots": mots.iter().map(|m| json!({ "id": m.0, "royaume": m.1, "qui": m.2, "t": m.3, "date": m.4 })).collect::<Vec<_>>(),
        "membres": regle::annuaire(pool, &qui.into_iter().collect::<Vec<_>>()).await?,
    }))
}

#[derive(Deserialize)]
pub struct CorpsAvis {
    avis: Option<String>,
}
pub async fn noter_royaume(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<String>, corps: web::Json<CorpsAvis>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let r = regle::royaume(&id).ok_or_else(introuvable)?;
    match corps.avis.as_deref() {
        Some(a @ ("jaime" | "pasaime")) => {
            sqlx::query(
                "INSERT INTO culture.codimoi_royaume_avis (royaume, membre_id, avis) VALUES ($1, $2, $3)
                 ON CONFLICT (royaume, membre_id) DO UPDATE SET avis = EXCLUDED.avis",
            )
            .bind(&r.id)
            .bind(moi)
            .bind(a)
            .execute(pool)
            .await?;
        }
        None => {
            sqlx::query("DELETE FROM culture.codimoi_royaume_avis WHERE royaume = $1 AND membre_id = $2").bind(&r.id).bind(moi).execute(pool).await?;
        }
        _ => return Err(invalide("Avis inconnu")),
    }
    ok(json!({}))
}

pub async fn dire_royaume(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<String>, corps: web::Json<CorpsRegard>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let r = regle::royaume(&id).ok_or_else(introuvable)?;
    let texte = texte_propre(&corps.texte, 400, "Écrivez ce que vous savez.")?;
    limiter_paroles(pool, moi).await?;
    let (mot, date): (Uuid, DateTime<Utc>) =
        sqlx::query_as("INSERT INTO culture.codimoi_royaume_mot (royaume, membre_id, texte) VALUES ($1, $2, $3) RETURNING id, created_at")
            .bind(&r.id)
            .bind(moi)
            .bind(&texte)
            .fetch_one(pool)
            .await?;
    ok(json!({ "id": mot, "royaume": r.id, "qui": moi, "t": texte, "date": date }))
}

pub async fn retirer_mot_royaume(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Reponse {
    let moi = exiger_utilisateur_id(&req)?;
    let n = sqlx::query("UPDATE culture.codimoi_royaume_mot SET deleted_at = NOW() WHERE id = $1 AND membre_id = $2 AND deleted_at IS NULL")
        .bind(id.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 { Err(introuvable()) } else { ok(json!({})) }
}

// ── « Où et quand ? » ───────────────────────────────────────────────────────

fn aujourdhui() -> chrono::NaiveDate {
    Utc::now().date_naive()
}
fn rang_du_jour(j: chrono::NaiveDate) -> i64 {
    (j - chrono::NaiveDate::default()).num_days()
}

pub async fn defi(req: HttpRequest, pool: web::Data<PgPool>) -> Reponse {
    let jour = aujourdhui();
    let fait: Option<i16> = match extraire_utilisateur_id(&req) {
        Some(moi) => sqlx::query_scalar("SELECT score FROM culture.codimoi_defi WHERE membre_id = $1 AND jour = $2").bind(moi).bind(jour).fetch_optional(pool.get_ref()).await?,
        None => None,
    };
    let royaumes: Vec<&str> = regle::royaumes_du_jour(rang_du_jour(jour)).iter().map(|r| r.id.as_str()).collect();
    ok(json!({ "jour": jour, "royaumes": royaumes, "fait": fait }))
}

#[derive(Deserialize)]
pub struct Manche {
    lon: f64,
    lat: f64,
    an: i64,
}
#[derive(Deserialize)]
pub struct CorpsDefi {
    manches: Vec<Manche>,
}

/// Le serveur note lui-même ; la première partie du jour est la seule qui compte.
pub async fn jouer_defi(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CorpsDefi>) -> Reponse {
    let pool = pool.get_ref();
    let moi = membre_actif(&req, pool).await?;
    let jour = aujourdhui();
    let l = regle::royaumes_du_jour(rang_du_jour(jour));
    let m = &corps.manches;
    if m.len() != l.len() || m.iter().any(|x| !x.lon.is_finite() || !x.lat.is_finite() || x.lon.abs() > 180.0 || x.lat.abs() > 90.0 || !(-10_000..=3000).contains(&x.an)) {
        return Err(invalide("Cinq réponses attendues"));
    }
    let notes: Vec<i64> = l.iter().zip(m).map(|(r, x)| regle::noter_manche(r, x.lon, x.lat, x.an)).collect();
    let score = notes.iter().sum::<i64>() as i16;
    let compte = sqlx::query("INSERT INTO culture.codimoi_defi (membre_id, jour, reponses, score) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
        .bind(moi)
        .bind(jour)
        .bind(json!(m.iter().map(|x| json!([x.lon, x.lat, x.an])).collect::<Vec<_>>()))
        .bind(score)
        .execute(pool)
        .await?
        .rows_affected()
        > 0;
    let meilleur: Option<i16> = sqlx::query_scalar("SELECT MAX(score) FROM culture.codimoi_defi WHERE membre_id = $1").bind(moi).fetch_one(pool).await?;
    ok(json!({ "score": score, "notes": notes, "compte": compte, "meilleur": meilleur }))
}
