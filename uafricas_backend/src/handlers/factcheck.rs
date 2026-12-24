//! Afrofactcheck (`Bouillons/afrofactcheck-v1`, migration 97). Routes `/api/factcheck` :
//!
//!   GET  /accueil?graine=                 première question, rangées, duels ouverts
//!   GET  /reperes?theme=&portee=          nombres de sujets (carte, thèmes, portées)
//!   GET  /sujets?pays=&theme=&portee=&origine=&q=&page=
//!   GET  /sujets/{id}                     la fiche, sans la réponse
//!   GET  /sujets/{id}/reponse             « voir la réponse », sur demande explicite
//!   GET|POST /sujets/{id}/arguments
//!   PUT  /sujets/{id}/vote                voter (compte exigé)
//!   GET  /vote?sujet=&sauf=               le prochain sujet du grand vote
//!   GET  /proche?phrase=                  un sujet déjà vérifié qui ressemble
//!   POST /sujets, PUT /sujets/{id}, POST /sujets/{id}/relecture
//!   POST /parties, POST /parties/{id}/reponses, POST /parties/{id}/garder
//!   GET  /moi, GET /amis?q=
//!   GET|POST /duels, GET /duels/{id},
//!   POST /duels/{id}/{accepter|decliner|annuler|reponses}
//!   GET  /invitations/{jeton}, POST /invitations/{jeton}/accepter
//!
//! Ni le verdict, ni le mot faux, ni la source ne partent avant la réponse du
//! joueur. `Sujet` (public) et `Verite` sont deux structures : aucune route ne
//! peut servir la seconde en croyant servir la première. L'auteur, les sujets
//! tirés, le score, l'état et les dates viennent toujours du serveur.

use std::collections::HashMap;

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::jwt::{generer_refresh_token, hasher_refresh_token};
use crate::models::notification;
use crate::services::controle_sujet::{self, Controle, Controleur, Propose};
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::factcheck::{
    self as regles, composer_rangees, decouper, juger, niveau, seuil_victoire, verdict_public, victoire, Candidat,
    DANS_MON_DUEL, JOUABLE, PAGE, THEMES, VISIBLE, VOTE_OUVERT,
};
use crate::services::messagerie_directe::bloques;
use crate::ApiResponse;

const PAR_PAGE: i64 = 24;
const DEFIS_PAR_JOUR: i64 = 20;
const DUELS_OUVERTS_PAR_JOUR: i64 = 5;
const SUJETS_PAR_JOUR: i64 = 10;
const ARGUMENTS_PAR_JOUR: i64 = 30;
/// Question d'accueil de la maquette : « Les pyramides… ».
const PREMIERE: &str = "afc-6f03cfb5cb";

fn ok<T: Serialize>(data: T) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

fn choix_valide(c: &str) -> Result<(), ApiErreur> {
    if matches!(c, "vrai" | "faux") { Ok(()) } else { Err(invalide("Répondez « vrai » ou « faux ».")) }
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Ce sujet n’est pas disponible.".into())
}

// ── Le sujet, sans sa réponse ───────────────────────────────────────────────

#[derive(FromRow, Serialize, Clone)]
pub struct Sujet {
    id: Uuid,
    /// africans | membre (les anciennes publications du fil comptent comme membres).
    origine: String,
    phrase: String,
    portee: Option<String>,
    theme: Option<String>,
    pays: Vec<String>,
    photo: Option<String>,
    facon: Option<String>,
    /// publie | verification | corriger | refuse | suspendu
    etat: String,
    motif: Option<String>,
    vote_ouvert: bool,
    vote_ferme_le: Option<DateTime<Utc>>,
    auteur_id: Option<Uuid>,
    auteur: Option<String>,
    a_moi: bool,
    arguments: i64,
    cree_le: DateTime<Utc>,
}

/// Colonnes de `Sujet` : jamais le verdict, la source ni le mot faux.
const SUJET: &str = "f.id, CASE WHEN f.origine = 'africans' THEN 'africans' ELSE 'membre' END AS origine,
    COALESCE(NULLIF(btrim(f.prejuge_titre), ''), f.contenu) AS phrase, f.portee, f.theme,
    CASE WHEN f.origine = 'fil' THEN ARRAY(SELECT LOWER(p.code_iso2)::TEXT FROM shared.pays p WHERE p.id = f.pays_id AND p.code_iso2 IS NOT NULL)
         ELSE f.pays_iso END AS pays,
    f.photo, CASE WHEN f.origine = 'fil' THEN 'arguments' ELSE f.facon END AS facon,
    CASE WHEN f.etat = 'publie' THEN 'publie' WHEN f.etat = 'suspendu' THEN 'suspendu'
         WHEN f.relecture = 'refusee' THEN 'refuse' WHEN f.relecture = 'a_corriger' THEN 'corriger' ELSE 'verification' END AS etat,
    CASE WHEN f.cree_par = $1 THEN f.motif_refus END AS motif,
    COALESCE(f.vote_ferme_le > NOW(), FALSE) AS vote_ouvert, f.vote_ferme_le,
    CASE WHEN f.origine <> 'africans' THEN u.id END AS auteur_id,
    CASE WHEN f.origine <> 'africans' THEN u.prenom::TEXT END AS auteur,
    COALESCE(f.origine <> 'africans' AND f.cree_par = $1, FALSE) AS a_moi,
    (SELECT COUNT(*) FROM governance.factcheck_commentaire c
      WHERE c.factcheck_id = f.id AND c.type_commentaire = 'argument' AND c.deleted_at IS NULL) AS arguments,
    f.created_at AS cree_le";
const JOINTURE: &str = "governance.factcheck f LEFT JOIN iam.utilisateur u ON u.id = f.cree_par AND u.deleted_at IS NULL";

async fn sujets_par_id(pool: &PgPool, membre: Option<Uuid>, ids: &[Uuid]) -> Result<HashMap<Uuid, Sujet>, ApiErreur> {
    let l: Vec<Sujet> = sqlx::query_as(&format!("SELECT {SUJET} FROM {JOINTURE} WHERE f.id = ANY($2)"))
        .bind(membre)
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(l.into_iter().map(|s| (s.id, s)).collect())
}

/// Dans l'ordre de `ids`.
async fn sujets_ordonnes(pool: &PgPool, membre: Option<Uuid>, ids: &[Uuid]) -> Result<Vec<Sujet>, ApiErreur> {
    let mut m = sujets_par_id(pool, membre, ids).await?;
    Ok(ids.iter().filter_map(|i| m.remove(i)).collect())
}

// ── La vérité, après la réponse ─────────────────────────────────────────────

#[derive(FromRow)]
struct LigneVerite {
    verdict: Option<String>,
    reponse: Option<String>,
    detail: Option<String>,
    source_nom: Option<String>,
    source_lien: Option<String>,
    photo: Option<String>,
    morceaux: Option<Vec<String>>,
    morceau_faux: Option<i16>,
    mot_juste: Option<String>,
}

#[derive(Serialize)]
struct Verite {
    verdict: Option<&'static str>,
    reponse: String,
    detail: Option<String>,
    source_nom: Option<String>,
    source_lien: Option<String>,
    photo: Option<String>,
    /// « Le mot qui ment », réparé.
    mot: Option<Value>,
}

const VERITE: &str = "f.verdict::TEXT AS verdict,
    CASE WHEN f.origine = 'fil' THEN NULLIF(concat_ws(' ', NULLIF(btrim(f.realite_titre), ''), NULLIF(btrim(f.realite_description), '')), '')
         ELSE f.reponse END AS reponse,
    f.detail, f.source_nom, COALESCE(f.source_lien, CASE WHEN f.source_originale LIKE 'https://%' THEN f.source_originale END) AS source_lien,
    f.photo_reponse AS photo, f.morceaux, f.morceau_faux, f.mot_juste";

impl From<LigneVerite> for Verite {
    fn from(l: LigneVerite) -> Self {
        let mot = match (l.morceaux, l.morceau_faux, l.mot_juste) {
            (Some(m), Some(f), Some(j)) => Some(json!({ "morceaux": m, "faux": f, "juste": j })),
            _ => None,
        };
        Verite {
            verdict: verdict_public(l.verdict.as_deref()),
            reponse: l.reponse.unwrap_or_default(),
            detail: l.detail,
            source_nom: l.source_nom,
            source_lien: l.source_lien,
            photo: l.photo,
            mot,
        }
    }
}

/// À n'appeler qu'une fois la réponse du joueur enregistrée, ou la révélation permise.
async fn verite(pool: &PgPool, sujet: Uuid) -> Result<Verite, ApiErreur> {
    let l: LigneVerite = sqlx::query_as(&format!("SELECT {VERITE} FROM governance.factcheck f WHERE f.id = $1"))
        .bind(sujet)
        .fetch_optional(pool)
        .await?
        .ok_or_else(introuvable)?;
    Ok(l.into())
}

async fn verites(pool: &PgPool, ids: &[Uuid]) -> Result<HashMap<Uuid, Verite>, ApiErreur> {
    let mut m = HashMap::new();
    for id in ids {
        m.insert(*id, verite(pool, *id).await?);
    }
    Ok(m)
}

// ── Accueil, repères, liste ─────────────────────────────────────────────────

pub async fn accueil(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let membre = extraire_utilisateur_id(&req);
    // Mélangés par la base : les rangées changent à chaque visite.
    let candidats: Vec<(Uuid, String, String, Vec<String>, Option<String>)> = sqlx::query_as(&format!(
        "SELECT f.id, f.portee::TEXT, f.theme::TEXT, f.pays_iso, f.code::TEXT FROM governance.factcheck f
          WHERE {JOUABLE} AND NOT {VOTE_OUVERT} AND f.verdict IN ('vrai', 'faux') AND NOT {DANS_MON_DUEL}
          ORDER BY random()"
    ))
    .bind(membre)
    .fetch_all(pool)
    .await?;
    let premier = candidats.iter().find(|c| c.4.as_deref() == Some(PREMIERE)).or(candidats.first()).map(|c| c.0);
    let candidats: Vec<Candidat> = candidats
        .into_iter()
        .filter(|c| Some(c.0) != premier)
        .map(|(id, portee, theme, pays, _)| Candidat { id, portee, theme, pays })
        .collect();
    let rangees = composer_rangees(&candidats, 4, 8);
    let mut ids: Vec<Uuid> = rangees.iter().flat_map(|r| r.sujets.clone()).collect();
    ids.extend(premier);
    let mut sujets = sujets_par_id(pool, membre, &ids).await?;
    let rangees: Vec<Value> = rangees
        .iter()
        .map(|r| json!({ "genre": r.genre, "cle": r.cle, "sujets": r.sujets.iter().filter_map(|i| sujets.get(i)).collect::<Vec<_>>() }))
        .collect();
    let ouverts = duels_ouverts(pool, membre, 6).await?;
    ok(json!({ "premier": premier.and_then(|p| sujets.remove(&p)), "rangees": rangees, "duels": ouverts }))
}

#[derive(Deserialize)]
pub struct FiltreReperes {
    theme: Option<String>,
}

pub async fn reperes(pool: web::Data<PgPool>, q: web::Query<FiltreReperes>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(&format!(
        "WITH j AS (SELECT f.portee, f.theme, f.pays_iso FROM governance.factcheck f WHERE {JOUABLE}),
              t AS (SELECT * FROM j WHERE $1::TEXT IS NULL OR theme = $1)
         SELECT jsonb_build_object(
            'total', (SELECT COUNT(*) FROM j),
            'portees', jsonb_build_object(
                'afrique', (SELECT COUNT(*) FROM t WHERE portee <> 'afrodescendants'),
                'continent', (SELECT COUNT(*) FROM t WHERE portee = 'continent'),
                'afrodescendants', (SELECT COUNT(*) FROM t WHERE portee = 'afrodescendants')),
            'themes', COALESCE((SELECT jsonb_object_agg(theme, n) FROM (SELECT theme, COUNT(*) n FROM j GROUP BY 1) x), '{{}}'),
            'pays', COALESCE((SELECT jsonb_object_agg(iso, n) FROM (
                SELECT iso, COUNT(*) n FROM t, unnest(pays_iso) iso WHERE portee = 'pays' GROUP BY 1) x), '{{}}'),
            'diaspora', COALESCE((SELECT jsonb_object_agg(iso, n) FROM (
                SELECT iso, COUNT(*) n FROM t, unnest(pays_iso) iso WHERE portee = 'afrodescendants' GROUP BY 1) x), '{{}}'))"
    ))
    .bind(q.theme.as_deref())
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct FiltreSujets {
    pays: Option<String>,
    theme: Option<String>,
    /// afrique | continent | afrodescendants
    portee: Option<String>,
    /// africans | membres | moi
    origine: Option<String>,
    q: Option<String>,
    page: Option<i64>,
}

fn vide(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|t| !t.is_empty())
}

pub async fn lister_sujets(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<FiltreSujets>) -> Result<HttpResponse, ApiErreur> {
    let membre = extraire_utilisateur_id(&req);
    let page = q.page.unwrap_or(1).clamp(1, 500);
    let origine = vide(&q.origine).unwrap_or("africans");
    let source = match origine {
        "membres" => "f.origine IN ('membre', 'fil')",
        "moi" => "f.origine = 'membre' AND f.cree_par = $1",
        _ => "f.origine = 'africans'",
    };
    // % et _ tapés par le membre ne sont pas des jokers.
    let cherche = vide(&q.q)
        .filter(|t| t.chars().count() >= 2)
        .map(|t| format!("%{}%", t.chars().take(80).collect::<String>().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")));
    let filtre = format!(
        "{source} AND {VISIBLE}
         AND ($2::TEXT IS NULL OR $2 = ANY(f.pays_iso) OR (f.origine = 'fil' AND EXISTS (
              SELECT 1 FROM shared.pays p WHERE p.id = f.pays_id AND LOWER(p.code_iso2) = $2)))
         AND ($3::TEXT IS NULL OR f.theme = $3)
         AND ($4::TEXT IS NULL OR f.portee = $4 OR ($4 = 'afrique' AND f.portee IN ('continent', 'pays')))
         AND ($5::TEXT IS NULL OR public.unaccent(LOWER(COALESCE(NULLIF(f.prejuge_titre, ''), f.contenu))) LIKE public.unaccent(LOWER($5)))"
    );
    let (iso, theme, portee) = (vide(&q.pays).map(str::to_lowercase), vide(&q.theme), vide(&q.portee));
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {JOINTURE} WHERE {filtre}"))
        .bind(membre)
        .bind(&iso)
        .bind(theme)
        .bind(portee)
        .bind(&cherche)
        .fetch_one(pool.get_ref())
        .await?;
    let sujets: Vec<Sujet> = sqlx::query_as(&format!(
        "SELECT {SUJET} FROM {JOINTURE} WHERE {filtre}
          ORDER BY (f.origine = 'africans') DESC, CASE WHEN f.origine = 'africans' THEN f.code END, f.created_at DESC, f.id
          LIMIT {PAR_PAGE} OFFSET $6"
    ))
    .bind(membre)
    .bind(&iso)
    .bind(theme)
    .bind(portee)
    .bind(&cherche)
    .bind((page - 1) * PAR_PAGE)
    .fetch_all(pool.get_ref())
    .await?;
    ok(json!({ "sujets": sujets, "total": total, "page": page, "par_page": PAR_PAGE }))
}

async fn lire_visible(pool: &PgPool, membre: Option<Uuid>, id: Uuid) -> Result<Sujet, ApiErreur> {
    sqlx::query_as(&format!("SELECT {SUJET} FROM {JOINTURE} WHERE f.id = $2 AND {VISIBLE}"))
        .bind(membre)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(introuvable)
}

pub async fn lire_sujet(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    ok(lire_visible(pool.get_ref(), extraire_utilisateur_id(&req), id.into_inner()).await?)
}

/// « Voir la réponse » : un geste du membre. Refusé tant qu'un vote est ouvert
/// ou que le sujet l'attend dans un duel.
pub async fn lire_reponse(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let (pool, membre, id) = (pool.get_ref(), extraire_utilisateur_id(&req), id.into_inner());
    let s = lire_visible(pool, membre, id).await?;
    if s.vote_ouvert && !s.a_moi {
        return Err(ApiErreur::Conflit("La vérité reste cachée jusqu’à la fin du vote.".into()));
    }
    let duel: bool = sqlx::query_scalar(&format!("SELECT {DANS_MON_DUEL} FROM governance.factcheck f WHERE f.id = $2"))
        .bind(membre)
        .bind(id)
        .fetch_one(pool)
        .await?;
    if duel {
        return Err(ApiErreur::Conflit("Ce sujet vous attend dans un duel. La réponse s’affichera ensuite.".into()));
    }
    ok(verite(pool, id).await?)
}

// ── Arguments ───────────────────────────────────────────────────────────────

pub async fn lister_arguments(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let (pool, membre) = (pool.get_ref(), extraire_utilisateur_id(&req));
    let s = lire_visible(pool, membre, id.into_inner()).await?;
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', c.id, 'texte', c.contenu, 'auteur', u.prenom,
                    'auteur_id', u.id, 'cree_le', c.created_at) ORDER BY c.created_at), '[]')
           FROM (SELECT * FROM governance.factcheck_commentaire
                  WHERE factcheck_id = $1 AND type_commentaire = 'argument' AND deleted_at IS NULL
                  ORDER BY created_at DESC LIMIT 100) c
           JOIN iam.utilisateur u ON u.id = c.cree_par AND u.deleted_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM social.blocage b
                 WHERE (b.bloqueur_id = $2 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $2))",
    )
    .bind(s.id)
    .bind(membre)
    .fetch_one(pool)
    .await?;
    ok(l)
}

#[derive(Deserialize)]
pub struct CorpsArgument {
    texte: String,
}

pub async fn ajouter_argument(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<CorpsArgument>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let s = lire_visible(pool, Some(moi), id.into_inner()).await?;
    if s.etat != "publie" {
        return Err(invalide("Ce sujet n’est pas encore publié."));
    }
    let texte = paragraphe(&corps.texte);
    if !(10..=600).contains(&texte.chars().count()) {
        return Err(invalide("Votre argument doit faire entre 10 et 600 caractères."));
    }
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM governance.factcheck_commentaire WHERE cree_par = $1 AND type_commentaire = 'argument'
            AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if n >= ARGUMENTS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup écrit aujourd’hui. Réessayez demain.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.factcheck_commentaire (factcheck_id, contenu, type_commentaire, cree_par)
         VALUES ($1, $2, 'argument', $3) RETURNING id",
    )
    .bind(s.id)
    .bind(&texte)
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if let Some(auteur) = s.auteur_id.filter(|a| *a != moi) {
        let lien = format!("{PAGE}?sujet={}", s.id);
        notification::creer_notification_de(pool, auteur, moi, "jeu.factcheck_argument", "Un nouvel argument sur votre sujet Afrofactcheck.", Some(&lien)).await;
    }
    ok(json!({ "id": id }))
}

// ── Parties ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct NouvellePartie {
    jeu: String,
    portee: Option<String>,
    pays: Option<String>,
    theme: Option<String>,
    premier: Option<Uuid>,
}

pub async fn creer_partie(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<NouvellePartie>) -> Result<HttpResponse, ApiErreur> {
    let (pool, membre) = (pool.get_ref(), extraire_utilisateur_id(&req));
    if !matches!(corps.jeu.as_str(), "pagne" | "mot" | "perles") {
        return Err(invalide("Jeu inconnu."));
    }
    let pays = vide(&corps.pays).map(str::to_lowercase);
    let (portee, theme) = (vide(&corps.portee), vide(&corps.theme));
    let sujets = regles::tirer_partie(pool, membre, &corps.jeu, portee, pays.as_deref(), theme, corps.premier).await?;
    if sujets.is_empty() {
        return ok(json!({ "partie": null }));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.factcheck_partie (membre_id, jeu, choix, sujets) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(membre)
    .bind(&corps.jeu)
    .bind(json!({ "portee": portee, "pays": pays, "theme": theme }))
    .bind(&sujets)
    .fetch_one(pool)
    .await?;
    let questions = sujets_ordonnes(pool, membre, &sujets).await?;
    // « Le mot qui ment » : la phrase en morceaux, sans dire lequel est faux.
    let mots: HashMap<Uuid, Vec<String>> = if corps.jeu == "mot" {
        let l: Vec<(Uuid, Vec<String>)> =
            sqlx::query_as("SELECT id, morceaux FROM governance.factcheck WHERE id = ANY($1) AND morceaux IS NOT NULL").bind(&sujets).fetch_all(pool).await?;
        l.into_iter().collect()
    } else {
        HashMap::new()
    };
    ok(json!({ "partie": { "id": id, "jeu": corps.jeu, "questions": questions, "mots": mots, "a_moi": membre.is_some() } }))
}

#[derive(FromRow)]
struct Partie {
    membre_id: Option<Uuid>,
    jeu: String,
    sujets: Vec<Uuid>,
}

#[derive(Deserialize)]
pub struct Reponse {
    sujet: Uuid,
    choix: Option<String>,
    /// Rang du mot touché, dès 0.
    mot: Option<i16>,
}

pub async fn repondre_partie(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Reponse>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, membre, id) = (pool.get_ref(), extraire_utilisateur_id(&req), id.into_inner());
    let mut tx = pool.begin().await?;
    // Le verrou de la partie sérialise deux réponses envoyées en même temps.
    let p: Partie = sqlx::query_as("SELECT membre_id, jeu, sujets FROM governance.factcheck_partie WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .filter(|p: &Partie| p.membre_id.is_none() || p.membre_id == membre)
        .ok_or_else(|| ApiErreur::NonTrouve("Cette partie n’existe plus.".into()))?;
    if !p.sujets.contains(&corps.sujet) {
        return Err(invalide("Ce sujet n’est pas dans la partie."));
    }
    let deja: Option<(bool, Vec<i16>, Option<bool>)> =
        sqlx::query_as("SELECT trouve, rates, juste FROM governance.factcheck_partie_reponse WHERE partie_id = $1 AND sujet_id = $2")
            .bind(id)
            .bind(corps.sujet)
            .fetch_optional(&mut *tx)
            .await?;
    let (verdict, faux): (Option<String>, Option<i16>) =
        sqlx::query_as("SELECT verdict::TEXT, morceau_faux FROM governance.factcheck WHERE id = $1").bind(corps.sujet).fetch_one(&mut *tx).await?;

    let (juste, trouve) = match deja {
        // La première réponse compte : un second envoi rend le même résultat.
        Some((true, _, juste)) => (juste, true),
        _ if p.jeu == "mot" => {
            let rang = corps.mot.ok_or_else(|| invalide("Touchez un mot."))?;
            let mut rates = deja.map(|d| d.1).unwrap_or_default();
            let trouve = faux == Some(rang);
            if !trouve && !rates.contains(&rang) && rates.len() < 12 {
                rates.push(rang);
            }
            let juste = trouve && rates.is_empty();
            sqlx::query(
                "INSERT INTO governance.factcheck_partie_reponse (partie_id, sujet_id, rates, juste, trouve) VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (partie_id, sujet_id) DO UPDATE SET rates = EXCLUDED.rates, juste = EXCLUDED.juste, trouve = EXCLUDED.trouve",
            )
            .bind(id)
            .bind(corps.sujet)
            .bind(&rates)
            .bind(juste)
            .bind(trouve)
            .execute(&mut *tx)
            .await?;
            (Some(juste), trouve)
        }
        _ => {
            let choix = corps.choix.as_deref().unwrap_or_default();
            choix_valide(choix)?;
            let juste = juger(verdict.as_deref(), choix);
            sqlx::query("INSERT INTO governance.factcheck_partie_reponse (partie_id, sujet_id, choix, juste) VALUES ($1, $2, $3, $4)")
                .bind(id)
                .bind(corps.sujet)
                .bind(choix)
                .bind(juste)
                .execute(&mut *tx)
                .await?;
            (juste, true)
        }
    };
    let (jouees, comptees, bonnes): (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE trouve), COUNT(*) FILTER (WHERE trouve AND juste IS NOT NULL), COUNT(*) FILTER (WHERE trouve AND juste)
           FROM governance.factcheck_partie_reponse WHERE partie_id = $1",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let finie = jouees as usize == p.sujets.len();
    sqlx::query(
        "UPDATE governance.factcheck_partie SET comptees = $2, bonnes = $3,
                terminee_le = CASE WHEN $4 THEN COALESCE(terminee_le, NOW()) END WHERE id = $1",
    )
    .bind(id)
    .bind(comptees as i16)
    .bind(bonnes as i16)
    .bind(finie)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    // Un mot raté ne dévoile rien : on cherche encore.
    let verite = if trouve { Some(verite(pool, corps.sujet).await?) } else { None };
    let fin = finie.then(|| {
        let v = victoire(bonnes, comptees);
        json!({ "bonnes": bonnes, "comptees": comptees, "victoire": v, "niveau": niveau(bonnes, comptees),
                "seuil": seuil_victoire(comptees), "manque": (seuil_victoire(comptees) - bonnes).max(0) })
    });
    ok(json!({ "juste": juste, "trouve": trouve, "verite": verite, "fin": fin }))
}

/// Une partie jouée sans compte rejoint le compte ouvert ensuite.
pub async fn garder_partie(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE governance.factcheck_partie SET membre_id = $2 WHERE id = $1 AND membre_id IS NULL")
        .bind(id.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    ok(json!({ "gardee": n == 1 }))
}

pub async fn moi(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let (parties, victoires, a_voir, a_corriger): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM governance.factcheck_partie WHERE membre_id = $1 AND terminee_le IS NOT NULL),
                (SELECT COUNT(*) FROM governance.factcheck_partie WHERE membre_id = $1 AND terminee_le IS NOT NULL
                    AND comptees > 0 AND bonnes >= (comptees * 8 + 9) / 10),
                (SELECT COUNT(*) FROM governance.factcheck_vote v JOIN governance.factcheck f ON f.id = v.sujet_id AND f.vote_tour = v.tour
                  WHERE v.membre_id = $1 AND v.vu_le IS NULL AND f.vote_ferme_le <= NOW() AND f.etat = 'publie' AND f.deleted_at IS NULL),
                (SELECT COUNT(*) FROM governance.factcheck WHERE cree_par = $1 AND origine = 'membre' AND relecture = 'a_corriger' AND deleted_at IS NULL)",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    let duels: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(x ORDER BY x.depuis DESC), '[]') FROM (
            SELECT d.id, d.facon, d.choix, d.etat, d.created_at AS depuis, d.expire_le, d.auteur_id = $1 AS a_moi,
                   COALESCE(u.prenom, d.nom_invite) AS autre, LOWER(p.code_iso2) AS pays,
                   (SELECT COUNT(*) FROM governance.factcheck_duel_reponse r WHERE r.duel_id = d.id
                      AND r.cote = CASE WHEN d.auteur_id = $1 THEN 1 ELSE 2 END) AS repondu, cardinality(d.sujets) AS total
              FROM governance.factcheck_duel d
              LEFT JOIN iam.utilisateur u ON u.id = CASE WHEN d.auteur_id = $1 THEN d.adversaire_id ELSE d.auteur_id END
              LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
             WHERE (d.auteur_id = $1 OR d.adversaire_id = $1) AND d.facon <> 'ici'
               AND ((d.etat IN ('attente', 'en_cours') AND d.expire_le > NOW()) OR (d.etat = 'termine' AND d.termine_le > NOW() - INTERVAL '7 days'))
             ORDER BY d.created_at DESC LIMIT 20) x",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    ok(json!({ "parties": parties, "victoires": victoires, "votes_a_voir": a_voir, "sujets_a_corriger": a_corriger, "duels": duels }))
}

// ── Le grand vote ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct FiltreVote {
    sujet: Option<Uuid>,
    /// Sujets déjà vus dans la page, séparés par des virgules.
    sauf: Option<String>,
}

#[derive(FromRow)]
struct LigneVote {
    tour: i16,
    ferme_le: Option<DateTime<Utc>>,
    choix: Option<String>,
}

/// L'état du vote d'un sujet pour ce lecteur, et la vérité s'il est fini.
async fn etat_du_vote(pool: &PgPool, membre: Option<Uuid>, sujet: Sujet) -> Result<Value, ApiErreur> {
    let v: LigneVote = sqlx::query_as(
        "SELECT f.vote_tour AS tour, f.vote_ferme_le AS ferme_le,
                (SELECT v.choix::TEXT FROM governance.factcheck_vote v WHERE v.sujet_id = f.id AND v.membre_id = $1 AND v.tour = f.vote_tour) AS choix
           FROM governance.factcheck f WHERE f.id = $2",
    )
    .bind(membre)
    .bind(sujet.id)
    .fetch_one(pool)
    .await?;
    let ferme = v.ferme_le.is_some_and(|f| f <= Utc::now());
    // Un sujet AfricanS au repos se rouvre au prochain vote : il se montre neuf.
    let repos = v.ferme_le.is_some_and(|f| f > Utc::now() - chrono::Duration::days(regles::REPOS_VOTE_JOURS as i64));
    let fin = ferme && (v.choix.is_some() || sujet.origine == "membre" || repos);
    if !fin {
        let etat = if v.choix.is_some() || sujet.a_moi { "pendant" } else { "avant" };
        return Ok(json!({ "sujet": sujet, "etat": etat, "ferme_le": v.ferme_le.filter(|_| !ferme), "choix": v.choix }));
    }
    let (vrai, faux): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE choix = 'vrai'), COUNT(*) FILTER (WHERE choix = 'faux')
           FROM governance.factcheck_vote WHERE sujet_id = $1 AND tour = $2",
    )
    .bind(sujet.id)
    .bind(v.tour)
    .fetch_one(pool)
    .await?;
    if let Some(m) = membre {
        sqlx::query("UPDATE governance.factcheck_vote SET vu_le = NOW() WHERE sujet_id = $1 AND membre_id = $2 AND tour = $3 AND vu_le IS NULL")
            .bind(sujet.id)
            .bind(m)
            .bind(v.tour)
            .execute(pool)
            .await?;
    }
    let verite = verite(pool, sujet.id).await?;
    let trompes = match verite.verdict {
        Some("vrai") => Some(faux),
        Some("faux") => Some(vrai),
        _ => None,
    };
    Ok(json!({ "sujet": sujet, "etat": "fin", "ferme_le": v.ferme_le, "choix": v.choix,
               "vrai": vrai, "faux": faux, "trompes": trompes, "verite": verite }))
}

pub async fn prochain_vote(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<FiltreVote>) -> Result<HttpResponse, ApiErreur> {
    let (pool, membre) = (pool.get_ref(), extraire_utilisateur_id(&req));
    if let Some(id) = q.sujet {
        let s = lire_visible(pool, membre, id).await?;
        if s.origine == "africans" || (s.facon.as_deref() == Some("vote") && s.etat == "publie") {
            return ok(etat_du_vote(pool, membre, s).await?);
        }
        return Err(introuvable());
    }
    let sauf: Vec<Uuid> = q.sauf.as_deref().unwrap_or("").split(',').filter_map(|t| t.parse().ok()).take(200).collect();
    // D'abord les résultats tombés, puis les votes ouverts, puis un sujet neuf
    // (peu à la fois : dix votes suivis valent mieux que cent votes vides),
    // enfin les votes déjà donnés qui attendent.
    let id: Option<Uuid> = sqlx::query_scalar(&format!(
        "WITH places AS (
            SELECT (SELECT COUNT(*) FROM governance.factcheck f WHERE {JOUABLE} AND {VOTE_OUVERT})
                 < GREATEST(3, (SELECT COUNT(*) FROM governance.factcheck f WHERE {JOUABLE}) / 5) AS libre)
         SELECT f.id FROM governance.factcheck f
           LEFT JOIN governance.factcheck_vote v ON v.sujet_id = f.id AND v.membre_id = $1 AND v.tour = f.vote_tour
           CROSS JOIN places
          WHERE {VISIBLE} AND NOT (f.id = ANY($2)) AND NOT {DANS_MON_DUEL}
            AND ((f.origine = 'membre' AND f.facon = 'vote' AND f.etat = 'publie' AND f.cree_par IS DISTINCT FROM $1) OR {JOUABLE})
            AND ((v.choix IS NOT NULL AND f.vote_ferme_le <= NOW() AND v.vu_le IS NULL)
                 OR {VOTE_OUVERT}
                 OR (places.libre AND {JOUABLE}
                     AND (f.vote_ferme_le IS NULL OR f.vote_ferme_le < NOW() - INTERVAL '{repos} days')))
          ORDER BY CASE WHEN v.choix IS NOT NULL AND f.vote_ferme_le <= NOW() THEN 0
                        WHEN {VOTE_OUVERT} AND v.choix IS NULL THEN 1
                        WHEN {VOTE_OUVERT} THEN 3 ELSE 2 END, random()
          LIMIT 1",
        repos = regles::REPOS_VOTE_JOURS
    ))
    .bind(membre)
    .bind(&sauf)
    .fetch_optional(pool)
    .await?;
    match id {
        Some(id) => ok(etat_du_vote(pool, membre, lire_visible(pool, membre, id).await?).await?),
        None => ok(Value::Null),
    }
}

#[derive(Deserialize)]
pub struct CorpsVote {
    choix: String,
}

pub async fn voter(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsVote>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    choix_valide(&corps.choix)?;
    let s = lire_visible(pool, Some(moi), id.into_inner()).await?;
    if s.a_moi {
        return Err(ApiErreur::Conflit("C’est votre sujet : laissez voter les autres.".into()));
    }
    if s.etat != "publie" || (s.origine != "africans" && s.facon.as_deref() != Some("vote")) {
        return Err(invalide("Ce sujet n’est pas au vote."));
    }
    let mut tx = pool.begin().await?;
    let (ferme, tour): (Option<DateTime<Utc>>, i16) =
        sqlx::query_as("SELECT vote_ferme_le, vote_tour FROM governance.factcheck WHERE id = $1 FOR UPDATE").bind(s.id).fetch_one(&mut *tx).await?;
    let maintenant = Utc::now();
    let tour = match ferme {
        Some(f) if f > maintenant => tour,
        Some(f) if s.origine != "africans" || f > maintenant - chrono::Duration::days(regles::REPOS_VOTE_JOURS as i64) => {
            return Err(ApiErreur::Conflit("Ce vote est terminé.".into()));
        }
        autre => {
            let tour = if autre.is_some() { tour + 1 } else { tour };
            sqlx::query(
                "UPDATE governance.factcheck SET vote_ouvert_le = NOW(), vote_ferme_le = NOW() + INTERVAL '24 hours', vote_tour = $2 WHERE id = $1",
            )
            .bind(s.id)
            .bind(tour)
            .execute(&mut *tx)
            .await?;
            tour
        }
    };
    sqlx::query(
        "INSERT INTO governance.factcheck_vote (sujet_id, membre_id, tour, choix) VALUES ($1, $2, $3, $4)
         ON CONFLICT (sujet_id, membre_id, tour) DO UPDATE SET choix = EXCLUDED.choix",
    )
    .bind(s.id)
    .bind(moi)
    .bind(tour)
    .bind(&corps.choix)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let s = lire_visible(pool, Some(moi), s.id).await?;
    ok(etat_du_vote(pool, Some(moi), s).await?)
}

// ── Lancer un sujet ─────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct FiltreProche {
    phrase: String,
}

pub async fn sujet_proche(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<FiltreProche>) -> Result<HttpResponse, ApiErreur> {
    let phrase: String = q.phrase.chars().take(200).collect();
    let trouve = controle_sujet::proche(pool.get_ref(), &phrase).await?;
    match trouve {
        Some(j) => ok(lire_visible(pool.get_ref(), extraire_utilisateur_id(&req), j.id).await?),
        None => ok(Value::Null),
    }
}

#[derive(Deserialize)]
pub struct CorpsSujet {
    phrase: String,
    /// continent | pays | afrodescendants
    portee: String,
    pays: Option<String>,
    theme: String,
    facon: String,
    reponse: String,
    mot_faux: Option<String>,
    mot_juste: Option<String>,
    explication: String,
    source: Option<String>,
    /// tous | amis | groupe
    cible: String,
    cercle: Option<Uuid>,
}

struct SujetValide {
    phrase: String,
    pays: Option<String>,
    explication: String,
    source: Option<String>,
    mot: Option<(Vec<String>, i16, String)>,
}

async fn valider_sujet(pool: &PgPool, moi: Uuid, c: &CorpsSujet) -> Result<SujetValide, ApiErreur> {
    let phrase = ligne(&c.phrase);
    if !(10..=200).contains(&phrase.chars().count()) {
        return Err(invalide("La phrase doit faire entre 10 et 200 caractères."));
    }
    if !matches!(c.portee.as_str(), "continent" | "pays" | "afrodescendants") {
        return Err(invalide("Dites de qui parle la phrase."));
    }
    if !THEMES.contains(&c.theme.as_str()) {
        return Err(invalide("Choisissez un thème."));
    }
    if !matches!(c.facon.as_str(), "vote" | "pagne" | "mot" | "perles" | "arguments") {
        return Err(invalide("Choisissez une façon de jouer."));
    }
    choix_valide(&c.reponse)?;
    if !matches!(c.cible.as_str(), "tous" | "amis" | "groupe") {
        return Err(invalide("Choisissez vos invités."));
    }
    let pays = vide(&c.pays).map(str::to_lowercase).filter(|_| c.portee != "continent");
    if c.portee == "pays" && pays.is_none() {
        return Err(invalide("Choisissez un pays."));
    }
    if let Some(iso) = &pays {
        let connu: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM shared.pays WHERE LOWER(code_iso2) = $1)").bind(iso).fetch_one(pool).await?;
        if !connu {
            return Err(invalide("Pays inconnu."));
        }
    }
    let explication = paragraphe(&c.explication);
    if !(10..=400).contains(&explication.chars().count()) {
        return Err(invalide("Expliquez la réponse en une phrase, de 10 à 400 caractères."));
    }
    // Sans source, le sujet part à la relecture ; une source donnée doit être un lien.
    let source = vide(&c.source).map(String::from);
    if source.as_deref().is_some_and(|s| !lien_https_valide(s)) {
        return Err(invalide("Le lien de votre source doit commencer par https://."));
    }
    let mot = if c.facon == "mot" {
        let (faux, juste) = (ligne(c.mot_faux.as_deref().unwrap_or("")), ligne(c.mot_juste.as_deref().unwrap_or("")));
        if c.reponse != "faux" {
            return Err(invalide("« Le mot qui ment » demande une phrase fausse."));
        }
        if juste.is_empty() || juste.chars().count() > 60 || juste.to_lowercase() == faux.to_lowercase() {
            return Err(invalide("Donnez le bon mot, différent du mot faux."));
        }
        let (m, r) = decouper(&phrase, &faux).ok_or_else(|| invalide("Le mot qui ment doit se trouver dans la phrase."))?;
        Some((m, r, juste))
    } else {
        None
    };
    if c.cible == "groupe" {
        let a_moi: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM social.cercle WHERE id = $1 AND createur_id = $2)")
            .bind(c.cercle)
            .bind(moi)
            .fetch_one(pool)
            .await?;
        if !a_moi {
            return Err(invalide("Choisissez l’un de vos groupes."));
        }
    }
    Ok(SujetValide { phrase, pays, explication, source, mot })
}

/// Le contrôle, puis l'écriture : `id` nul crée, sinon corrige un sujet « à corriger ».
async fn enregistrer(pool: &PgPool, agent: &Controleur, moi: Uuid, id: Option<Uuid>, c: &CorpsSujet) -> Result<HttpResponse, ApiErreur> {
    let v = valider_sujet(pool, moi, c).await?;
    let mut controle = agent
        .controler(pool, &Propose {
            phrase: &v.phrase,
            reponse: &c.reponse,
            explication: &v.explication,
            source: v.source.as_deref().unwrap_or(""),
        })
        .await?;
    // Sans source, jamais de parution directe.
    if v.source.is_none() && controle.couleur == "vert" {
        controle = Controle { couleur: "orange", ..controle };
    }
    let (etat, relecture) = match controle.couleur {
        "vert" => ("publie", None),
        "rouge" => ("brouillon", Some("a_corriger")),
        _ => ("brouillon", Some("en_attente")),
    };
    let (morceaux, rang, juste) = match &v.mot {
        Some((m, r, j)) => (Some(m), Some(*r), Some(j)),
        None => (None, None, None),
    };
    let pays_iso: Vec<String> = v.pays.iter().cloned().collect();
    let colonnes = "contenu = $2, portee = $3, pays_iso = $4, theme = $5, facon = $6, verdict = $7, reponse = $8,
        source_lien = $9, morceaux = $10, morceau_faux = $11, mot_juste = $12, cible = $13, cercle_id = $14,
        controle = $15, controle_detail = $16, etat = $17, relecture = $18, motif_refus = NULL,
        vote_ouvert_le = CASE WHEN $6 = 'vote' AND $17 = 'publie' THEN NOW() END,
        vote_ferme_le = CASE WHEN $6 = 'vote' AND $17 = 'publie' THEN NOW() + INTERVAL '24 hours' END,
        pays_id = (SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = $19),
        search_vector = to_tsvector('french', $2), updated_at = NOW()";
    let sql = if id.is_some() {
        format!(
            "UPDATE governance.factcheck f SET {colonnes}
              WHERE f.id = $20 AND f.cree_par = $1 AND f.origine = 'membre' AND f.relecture = 'a_corriger' AND f.deleted_at IS NULL
              RETURNING f.id"
        )
    } else {
        "INSERT INTO governance.factcheck (id, origine, cree_par, contenu, portee, pays_iso, theme, facon, verdict, reponse, source_lien,
                morceaux, morceau_faux, mot_juste, cible, cercle_id, controle, controle_detail, etat, relecture, vote_ouvert_le,
                vote_ferme_le, pays_id, search_vector)
         VALUES ($20, 'membre', $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18,
                CASE WHEN $6 = 'vote' AND $17 = 'publie' THEN NOW() END,
                CASE WHEN $6 = 'vote' AND $17 = 'publie' THEN NOW() + INTERVAL '24 hours' END,
                (SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = $19), to_tsvector('french', $2))
         RETURNING id"
            .to_string()
    };
    let id: Uuid = sqlx::query_scalar(&sql)
        .bind(moi)
        .bind(&v.phrase)
        .bind(&c.portee)
        .bind(&pays_iso)
        .bind(&c.theme)
        .bind(&c.facon)
        .bind(&c.reponse)
        .bind(&v.explication)
        .bind(&v.source)
        .bind(morceaux)
        .bind(rang)
        .bind(juste)
        .bind(&c.cible)
        .bind(c.cercle.filter(|_| c.cible == "groupe"))
        .bind(controle.couleur)
        .bind(&controle.detail)
        .bind(etat)
        .bind(relecture)
        .bind(&v.pays)
        .bind(id.unwrap_or_else(Uuid::new_v4))
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::Conflit("Ce sujet ne peut plus être corrigé.".into()))?;

    // La preuve n'est montrée que si un jeu vérifié a tranché : le membre a déjà
    // donné sa réponse. Un jeu au vote ou dans son duel garde son secret.
    let preuve = match controle.jumeau {
        Some(j) => {
            let cache: bool = sqlx::query_scalar(&format!("SELECT {VOTE_OUVERT} OR {DANS_MON_DUEL} FROM governance.factcheck f WHERE f.id = $2"))
                .bind(moi)
                .bind(j)
                .fetch_one(pool)
                .await?;
            if cache { None } else { Some(verite(pool, j).await?) }
        }
        None => None,
    };
    ok(json!({ "id": id, "couleur": controle.couleur, "preuve": preuve, "a_source": v.source.is_some() }))
}

pub async fn lancer_sujet(req: HttpRequest, pool: web::Data<PgPool>, agent: web::Data<Controleur>, corps: web::Json<CorpsSujet>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    limite_sujets(pool, moi).await?;
    enregistrer(pool, agent.get_ref(), moi, None, &corps).await
}

/// Chaque contrôle peut appeler l'agent : les corrections comptent aussi.
async fn limite_sujets(pool: &PgPool, moi: Uuid) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM governance.factcheck WHERE cree_par = $1 AND origine = 'membre' AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if n >= SUJETS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez lancé dix sujets aujourd’hui. Revenez demain.".into()));
    }
    Ok(())
}

pub async fn corriger_sujet(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    agent: web::Data<Controleur>,
    id: web::Path<Uuid>,
    corps: web::Json<CorpsSujet>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let id = id.into_inner();
    // Cinq essais au plus par sujet : au-delà, l'équipe tranche.
    let essais: Option<i32> = sqlx::query_scalar(
        "UPDATE governance.factcheck SET corrections = corrections + 1
          WHERE id = $1 AND cree_par = $2 AND origine = 'membre' AND relecture = 'a_corriger' AND deleted_at IS NULL AND corrections < 5
          RETURNING corrections::INT",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    if essais.is_none() {
        return Err(ApiErreur::Conflit("Ce sujet ne peut plus être corrigé. Demandez une relecture.".into()));
    }
    enregistrer(pool, agent.get_ref(), moi, Some(id), &corps).await
}

/// « Demander une relecture » : le membre conteste, l'équipe décidera.
pub async fn demander_relecture(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query(
        "UPDATE governance.factcheck SET relecture = 'en_attente', updated_at = NOW()
          WHERE id = $1 AND cree_par = $2 AND origine = 'membre' AND relecture = 'a_corriger' AND deleted_at IS NULL",
    )
    .bind(id.into_inner())
    .bind(moi)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("La relecture est déjà demandée.".into()));
    }
    ok(json!({ "demandee": true }))
}

// ── Duels ───────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct FiltreAmis {
    q: Option<String>,
}

/// Mes amis seulement, dès la première lettre du prénom ou du nom.
pub async fn amis(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<FiltreAmis>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let motif = vide(&q.q).map(|t| format!("{}%", t.chars().take(24).collect::<String>().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")));
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(x), '[]') FROM (
            SELECT u.id, u.prenom, u.nom, u.photo_url AS photo, LOWER(p.code_iso2) AS pays
              FROM social.amitie a
              JOIN iam.utilisateur u ON u.id = CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END
              LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
             WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1) AND u.deleted_at IS NULL AND u.etat::TEXT = 'actif'
               AND NOT EXISTS (SELECT 1 FROM social.blocage b
                    WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $1))
               AND ($2::TEXT IS NULL OR public.unaccent(LOWER(u.prenom)) LIKE public.unaccent(LOWER($2))
                    OR public.unaccent(LOWER(u.nom)) LIKE public.unaccent(LOWER($2))
                    OR public.unaccent(LOWER(u.prenom || ' ' || u.nom)) LIKE public.unaccent(LOWER($2)))
             ORDER BY u.prenom, u.nom LIMIT 6) x",
    )
    .bind(moi)
    .bind(motif)
    .fetch_one(pool)
    .await?;
    ok(l)
}

/// Prénom, pays du profil, choix de sujets : rien d'autre de l'auteur.
async fn duels_ouverts(pool: &PgPool, membre: Option<Uuid>, max: i64) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(x), '[]') FROM (
            SELECT d.id, d.choix, u.prenom, LOWER(p.code_iso2) AS pays, COALESCE(d.auteur_id = $1, FALSE) AS a_moi, d.expire_le,
                   cardinality(d.sujets) AS total
              FROM governance.factcheck_duel d
              JOIN iam.utilisateur u ON u.id = d.auteur_id AND u.deleted_at IS NULL AND u.etat::TEXT = 'actif'
              LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
             WHERE d.facon = 'ouvert' AND d.etat = 'attente' AND d.expire_le > NOW()
               AND NOT EXISTS (SELECT 1 FROM social.blocage b
                    WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $1))
             ORDER BY (d.auteur_id = $1) DESC NULLS LAST, d.created_at DESC LIMIT $2) x",
    )
    .bind(membre)
    .bind(max)
    .fetch_one(pool)
    .await?)
}

pub async fn lister_duels(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    ok(duels_ouverts(pool.get_ref(), extraire_utilisateur_id(&req), 20).await?)
}

#[derive(Deserialize)]
pub struct NouveauDuel {
    /// ami | lien | ouvert | ici
    facon: String,
    /// deux | afrique | afro
    choix: Option<String>,
    ami: Option<Uuid>,
    /// Prénom de l'invité par lien, ou du second joueur.
    nom: Option<String>,
    revanche_de: Option<Uuid>,
}

async fn prenom(pool: &PgPool, id: Uuid) -> Result<String, ApiErreur> {
    Ok(sqlx::query_scalar::<_, String>("SELECT prenom::TEXT FROM iam.utilisateur WHERE id = $1").bind(id).fetch_optional(pool).await?.unwrap_or_default())
}

pub async fn creer_duel(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<NouveauDuel>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let mut facon = corps.facon.clone();
    let mut choix = corps.choix.clone().unwrap_or_else(|| "deux".into());
    let mut ami = corps.ami;
    let mut nom = corps.nom.as_deref().map(ligne).filter(|n| !n.is_empty()).map(|n| n.chars().take(24).collect::<String>());
    if let Some(ancien) = corps.revanche_de {
        // La revanche reprend l'adversaire et le choix du duel : rien n'est cru du client.
        let d = lire_duel(pool, ancien, moi).await?;
        if d.etat != "termine" {
            return Err(ApiErreur::Conflit("Ce duel n’est pas terminé.".into()));
        }
        choix = d.choix.clone();
        if d.facon == "ici" {
            facon = "ici".into();
            nom = d.nom_invite.clone();
        } else {
            facon = "ami".into();
            ami = if d.auteur_id == moi { d.adversaire_id } else { Some(d.auteur_id) };
        }
    }
    if !matches!(facon.as_str(), "ami" | "lien" | "ouvert" | "ici") || !matches!(choix.as_str(), "deux" | "afrique" | "afro") {
        return Err(invalide("Duel inconnu."));
    }
    let adversaire = if facon == "ami" { Some(ami.filter(|a| *a != moi).ok_or_else(|| invalide("Choisissez un ami."))?) } else { None };
    if let Some(a) = adversaire {
        let permis: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM iam.utilisateur u WHERE u.id = $2 AND u.deleted_at IS NULL AND u.etat::TEXT = 'actif')
                AND ($3 OR EXISTS(SELECT 1 FROM social.amitie WHERE utilisateur_a_id = LEAST($1, $2) AND utilisateur_b_id = GREATEST($1, $2)))",
        )
        .bind(moi)
        .bind(a)
        .bind(corps.revanche_de.is_some())
        .fetch_one(pool)
        .await?;
        // Même réponse pour un blocage : il ne se devine pas.
        if !permis || bloques(pool, moi, a).await? {
            return Err(ApiErreur::NonTrouve("Vous ne pouvez pas défier ce membre.".into()));
        }
    }
    if facon != "ici" {
        let (defis, ouverts): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE facon IN ('ami', 'lien')), COUNT(*) FILTER (WHERE facon = 'ouvert')
               FROM governance.factcheck_duel WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
        )
        .bind(moi)
        .fetch_one(pool)
        .await?;
        if facon == "ouvert" && ouverts >= DUELS_OUVERTS_PAR_JOUR {
            return Err(ApiErreur::LimiteAtteinte("Vous avez ouvert cinq duels aujourd’hui. Revenez demain.".into()));
        }
        if facon != "ouvert" && defis >= DEFIS_PAR_JOUR {
            return Err(ApiErreur::LimiteAtteinte("Vous avez lancé vingt défis aujourd’hui. Revenez demain.".into()));
        }
    }
    let sujets = regles::tirer_duel(pool, &choix, moi, adversaire, corps.revanche_de).await?;
    if sujets.is_empty() {
        return Err(ApiErreur::Conflit("Aucun sujet vérifié pour ce choix.".into()));
    }
    let jeton = (facon == "lien").then(generer_refresh_token);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.factcheck_duel (facon, choix, auteur_id, adversaire_id, nom_invite, jeton_hash, sujets, revanche_de, etat, accepte_le, expire_le)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $1 = 'ici' THEN 'en_cours' ELSE 'attente' END,
                 CASE WHEN $1 = 'ici' THEN NOW() END, NOW() + INTERVAL '24 hours') RETURNING id",
    )
    .bind(&facon)
    .bind(&choix)
    .bind(moi)
    .bind(adversaire)
    .bind(nom.filter(|_| facon == "lien" || facon == "ici"))
    .bind(jeton.as_deref().map(hasher_refresh_token))
    .bind(&sujets)
    .bind(corps.revanche_de)
    .fetch_one(pool)
    .await?;
    if let Some(a) = adversaire {
        let texte = format!("{} vous défie en duel : {} questions sur Afrofactcheck.", prenom(pool, moi).await?, sujets.len());
        notification::creer_notification_de(pool, a, moi, "jeu.factcheck_defi", &texte, Some(&format!("{PAGE}?vue=duel&duel={id}"))).await;
    }
    // Le jeton n'est donné qu'ici : la base n'en garde que l'empreinte.
    ok(json!({ "id": id, "jeton": jeton }))
}

#[derive(FromRow, Clone)]
struct Duel {
    id: Uuid,
    facon: String,
    choix: String,
    auteur_id: Uuid,
    adversaire_id: Option<Uuid>,
    nom_invite: Option<String>,
    sujets: Vec<Uuid>,
    etat: String,
    expire_le: DateTime<Utc>,
}

/// L'état tient compte de l'heure : la tournée ne fait que l'écrire.
const DUEL: &str = "id, facon, choix, auteur_id, adversaire_id, nom_invite, sujets,
    CASE WHEN etat IN ('attente', 'en_cours') AND expire_le <= NOW() THEN 'expire' ELSE etat END AS etat, expire_le";

/// Un duel n'existe que pour ses deux joueurs.
async fn lire_duel(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<Duel, ApiErreur> {
    sqlx::query_as(&format!("SELECT {DUEL} FROM governance.factcheck_duel WHERE id = $1 AND (auteur_id = $2 OR adversaire_id = $2)"))
        .bind(id)
        .bind(moi)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Ce duel n’est pas disponible.".into()))
}

pub async fn obtenir_duel(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    ok(vue_du_duel(pool, moi, id.into_inner()).await?)
}

async fn vue_du_duel(pool: &PgPool, moi: Uuid, id: Uuid) -> Result<Value, ApiErreur> {
    let d = lire_duel(pool, id, moi).await?;
    let ici = d.facon == "ici";
    let mon_cote: i16 = if d.auteur_id == moi { 1 } else { 2 };
    let reponses: Vec<(i16, Uuid, String, bool)> =
        sqlx::query_as("SELECT cote, sujet_id, choix::TEXT, juste FROM governance.factcheck_duel_reponse WHERE duel_id = $1 ORDER BY created_at")
            .bind(id)
            .fetch_all(pool)
            .await?;
    let autre_id = if mon_cote == 1 { d.adversaire_id } else { Some(d.auteur_id) };
    let profil = |uid: Uuid| async move {
        sqlx::query_scalar::<_, Value>(
            "SELECT jsonb_build_object('prenom', u.prenom, 'photo', u.photo_url, 'pays', LOWER(p.code_iso2))
               FROM iam.utilisateur u LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_origine_id, u.pays_residence_id) WHERE u.id = $1",
        )
        .bind(uid)
        .fetch_optional(pool)
        .await
    };
    let autre = match autre_id {
        Some(a) => profil(a).await?.unwrap_or(Value::Null),
        None => json!({ "prenom": d.nom_invite, "photo": null, "pays": null }),
    };
    let total = d.sujets.len();
    let compte = |c: i16| reponses.iter().filter(|r| r.0 == c).count();
    let fini = d.etat == "termine";
    let jouable = d.etat == "en_cours";
    // Les questions n'arrivent qu'une fois le duel accepté.
    let questions = if jouable || fini { sujets_ordonnes(pool, Some(moi), &d.sujets).await? } else { Vec::new() };
    // Mes réponses et leur vérité ; celles de l'autre seulement à la fin.
    let visibles: Vec<&(i16, Uuid, String, bool)> = reponses.iter().filter(|r| fini || ici || r.0 == mon_cote).collect();
    let mut ids: Vec<Uuid> = visibles.iter().map(|r| r.1).collect();
    ids.sort();
    ids.dedup();
    let verites = verites(pool, &ids).await?;
    let lignes: Vec<Value> = visibles.iter().map(|(c, s, choix, juste)| json!({ "cote": c, "sujet": s, "choix": choix, "juste": juste })).collect();
    let resultat = if fini {
        let portees: HashMap<Uuid, bool> = questions.iter().map(|q| (q.id, q.portee.as_deref() == Some("afrodescendants"))).collect();
        let score = |c: i16| {
            let bonnes: Vec<bool> = reponses.iter().filter(|r| r.0 == c && r.3).map(|r| portees.get(&r.1).copied().unwrap_or(false)).collect();
            let afro = bonnes.iter().filter(|x| **x).count();
            json!({ "total": bonnes.len(), "afrique": bonnes.len() - afro, "afro": afro, "niveau": niveau(bonnes.len() as i64, total as i64) })
        };
        let afro = portees.values().filter(|x| **x).count();
        Some(json!({ "moi": score(mon_cote), "autre": score(3 - mon_cote), "sur_afrique": total - afro, "sur_afro": afro }))
    } else {
        None
    };
    Ok(json!({
        "id": d.id, "facon": d.facon, "choix": d.choix, "etat": d.etat, "expire_le": d.expire_le, "mon_cote": mon_cote,
        "a_moi": d.auteur_id == moi, "autre": autre, "total": total, "j_ai_fini": compte(mon_cote) == total,
        "autre_a_fini": autre_id.is_some() && compte(3 - mon_cote) == total, "questions": questions,
        "reponses": lignes, "verites": verites, "resultat": resultat,
    }))
}

/// Une seule requête décide : deux membres qui acceptent ensemble, un seul entre.
async fn entrer(pool: &PgPool, moi: Uuid, condition: &str, id: Option<Uuid>, jeton: Option<&str>) -> Result<Value, ApiErreur> {
    let pris: Option<(Uuid, Uuid)> = sqlx::query_as(&format!(
        "UPDATE governance.factcheck_duel d SET adversaire_id = $1, etat = 'en_cours', accepte_le = NOW(), expire_le = NOW() + INTERVAL '24 hours'
          WHERE ({condition}) AND ($2::UUID IS NULL OR d.id = $2) AND ($3::TEXT IS NULL OR d.jeton_hash = $3)
            AND d.etat = 'attente' AND d.expire_le > NOW() AND d.auteur_id <> $1
            AND NOT EXISTS (SELECT 1 FROM social.blocage b
                 WHERE (b.bloqueur_id = $1 AND b.bloque_id = d.auteur_id) OR (b.bloqueur_id = d.auteur_id AND b.bloque_id = $1))
          RETURNING d.id, d.auteur_id"
    ))
    .bind(moi)
    .bind(id)
    .bind(jeton)
    .fetch_optional(pool)
    .await?;
    let Some((id, auteur)) = pris else {
        return Err(ApiErreur::Conflit("Ce duel n’est plus disponible.".into()));
    };
    let texte = format!("{} accepte votre duel. À vous de jouer : 24 heures.", prenom(pool, moi).await?);
    notification::creer_notification_de(pool, auteur, moi, "jeu.factcheck_duel", &texte, Some(&format!("{PAGE}?vue=duel&duel={id}"))).await;
    vue_du_duel(pool, moi, id).await
}

pub async fn accepter_duel(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let condition = "(d.facon = 'ouvert' AND d.adversaire_id IS NULL) OR (d.facon = 'ami' AND d.adversaire_id = $1)";
    ok(entrer(pool.get_ref(), moi, condition, Some(id.into_inner()), None).await?)
}

pub async fn lire_invitation(pool: web::Data<PgPool>, jeton: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let v: Option<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object('prenom', u.prenom, 'pays', LOWER(p.code_iso2), 'invite', d.nom_invite, 'choix', d.choix,
                    'total', cardinality(d.sujets), 'ouverte', d.etat = 'attente' AND d.expire_le > NOW())
           FROM governance.factcheck_duel d JOIN iam.utilisateur u ON u.id = d.auteur_id AND u.deleted_at IS NULL
           LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_origine_id, u.pays_residence_id)
          WHERE d.jeton_hash = $1",
    )
    .bind(hasher_refresh_token(&jeton))
    .fetch_optional(pool.get_ref())
    .await?;
    ok(v.ok_or_else(|| ApiErreur::NonTrouve("Cette invitation n’existe plus.".into()))?)
}

pub async fn accepter_invitation(req: HttpRequest, pool: web::Data<PgPool>, jeton: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let h = hasher_refresh_token(&jeton);
    ok(entrer(pool.get_ref(), moi, "d.facon = 'lien' AND d.adversaire_id IS NULL", None, Some(&h)).await?)
}

pub async fn decliner_duel(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let moi = membre_actif(pool, &req).await?;
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE governance.factcheck_duel SET etat = 'decline', termine_le = NOW()
          WHERE id = $1 AND adversaire_id = $2 AND facon = 'ami' AND etat = 'attente' RETURNING auteur_id",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    let auteur = auteur.ok_or_else(|| ApiErreur::Conflit("Ce duel n’est plus disponible.".into()))?;
    let texte = format!("{} ne peut pas relever votre duel cette fois.", prenom(pool, moi).await?);
    notification::creer_notification_de(pool, auteur, moi, "jeu.factcheck_duel", &texte, Some(&format!("{PAGE}?vue=duel"))).await;
    ok(json!({ "decline": true }))
}

pub async fn annuler_duel(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE governance.factcheck_duel SET etat = 'annule', termine_le = NOW() WHERE id = $1 AND auteur_id = $2 AND etat = 'attente'")
        .bind(id.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("Ce duel a déjà commencé.".into()));
    }
    ok(json!({ "annule": true }))
}

#[derive(Deserialize)]
pub struct ReponseDuel {
    sujet: Uuid,
    choix: String,
    /// « Ici, à deux » : la réponse du second joueur, envoyée avec la première.
    choix_deux: Option<String>,
}

pub async fn repondre_duel(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<ReponseDuel>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let moi = membre_actif(pool, &req).await?;
    choix_valide(&corps.choix)?;
    let mut tx = pool.begin().await?;
    let d: Duel = sqlx::query_as(&format!("SELECT {DUEL} FROM governance.factcheck_duel WHERE id = $1 AND (auteur_id = $2 OR adversaire_id = $2) FOR UPDATE"))
        .bind(id)
        .bind(moi)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Ce duel n’est pas disponible.".into()))?;
    if d.etat != "en_cours" {
        return Err(ApiErreur::Conflit("Ce duel est terminé.".into()));
    }
    if !d.sujets.contains(&corps.sujet) {
        return Err(invalide("Ce sujet n’est pas dans le duel."));
    }
    let verdict: Option<String> = sqlx::query_scalar("SELECT verdict::TEXT FROM governance.factcheck WHERE id = $1").bind(corps.sujet).fetch_one(&mut *tx).await?;
    let ici = d.facon == "ici";
    let mon_cote: i16 = if d.auteur_id == moi { 1 } else { 2 };
    let mut a_ecrire = vec![(mon_cote, corps.choix.as_str())];
    if ici {
        let deux = corps.choix_deux.as_deref().unwrap_or_default();
        choix_valide(deux)?;
        a_ecrire.push((2, deux));
    }
    for (cote, choix) in a_ecrire {
        // La première réponse compte.
        sqlx::query(
            "INSERT INTO governance.factcheck_duel_reponse (duel_id, cote, sujet_id, choix, juste) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(cote)
        .bind(corps.sujet)
        .bind(choix)
        .bind(juger(verdict.as_deref(), choix).unwrap_or(false))
        .execute(&mut *tx)
        .await?;
    }
    let (un, deux): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE cote = 1), COUNT(*) FILTER (WHERE cote = 2) FROM governance.factcheck_duel_reponse WHERE duel_id = $1",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let total = d.sujets.len() as i64;
    let fini = un == total && deux == total;
    let vient_de_finir = fini
        && sqlx::query("UPDATE governance.factcheck_duel SET etat = 'termine', termine_le = NOW() WHERE id = $1 AND etat = 'en_cours'")
            .bind(id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            == 1;
    tx.commit().await?;
    if vient_de_finir && !ici {
        let autre = if mon_cote == 1 { d.adversaire_id } else { Some(d.auteur_id) };
        if let Some(a) = autre {
            let texte = format!("Votre duel contre {} est joué. Voyez qui gagne.", prenom(pool, moi).await?);
            notification::creer_notification_de(pool, a, moi, "jeu.factcheck_duel", &texte, Some(&format!("{PAGE}?vue=duel&duel={id}"))).await;
        }
    }
    ok(vue_du_duel(pool, moi, id).await?)
}
