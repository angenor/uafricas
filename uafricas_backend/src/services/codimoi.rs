//! Codimoi, la bibliothèque mémorielle (migration 103) : les règles.
//!
//! Qui lit un souvenir (`VISIBLE`), ce qu'est un lien accepté, quels mots sont
//! refusés, comment la carte est assemblée. Les routes sont dans
//! `handlers/codimoi_memoire.rs`.
//!
//! Deux verrous pour un souvenir privé :
//! - la base interdit l'état « publie » à une ligne qui n'est pas publique
//!   (`ck_codimoi_publie_est_public`), donc le fil, le jeu et la recherche, qui
//!   lisent `etat = 'publie'`, ne peuvent pas le montrer ;
//! - ici, `VISIBLE` se vérifie À CHAQUE LECTURE, fichiers compris : un ami retiré
//!   cesse de voir le souvenir tout de suite.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::services::publication::signature_pour;

pub const TEXTE_MAX: usize = 600;
pub const PHOTOS_MAX: usize = 10;
pub const VOIX_POIDS_MAX: usize = 12 * 1024 * 1024;
pub const VOIX_DUREE_MAX_S: i16 = 90;
/// Souvenirs par membre et par 24 heures.
pub const PAR_JOUR: i64 = 20;
/// Paroles, regards et repères par membre et par 24 heures.
pub const PAROLES_PAR_JOUR: i64 = 100;
/// Les premiers souvenirs publics avec photo, voix ou lien d'un membre sont relus.
pub const RELUS_AU_DEBUT: i64 = 3;
pub const SIGNALEMENTS_PAR_JOUR: i64 = 10;
/// « Je suis sur cette photo » masque le souvenir sur-le-champ : peu par jour.
pub const RETRAITS_PAR_JOUR: i64 = 3;
/// Au-delà, le souvenir est suspendu en attendant l'équipe.
pub const SEUIL_SIGNALEMENTS: i64 = 10;
/// Rubriques où la Ronde est sobre et où chaque souvenir public est relu.
pub const RUBRIQUES_SOBRES: [&str; 1] = ["traites"];

pub const ACCES: [&str; 4] = ["moi", "famille", "communaute", "public"];
pub const MOTIFS: [&str; 5] = ["bogolan", "indigo", "bandes", "soleils", "foret"];
pub const LANGUES: [&str; 15] = ["fr", "en", "es", "pt", "ar", "ha", "am", "zu", "yo", "mg", "ig", "wo", "ln", "ff", "autre"];
pub const EPOQUES: [&str; 6] = [
    "Aujourd’hui", "Années 2000 ou après", "Années 1980-1990", "Années 1960-1970", "Années 1940-1950", "Avant 1940",
];
/// Les émotions de Codimoi : une seule par membre, dans `social.reaction`.
pub const EMOTIONS: [&str; 7] = ["jaime", "fierte", "rire", "bizarre", "triste", "pasaime", "recueil"];
/// Ce qu'un membre apporte : ces gestes se cumulent, dans `culture.codimoi_apport`.
pub const APPORTS: [&str; 4] = ["partage", "appris", "cheznous", "reconnais"];
pub const CANAUX: [&str; 7] = ["amis", "famille", "afrique", "lien", "whatsapp", "instagram", "tiktok"];

/// Hors de `/uploads` (que Nginx sert à tous).
pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("codimoi")
}

// ── Référentiel ─────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Rubrique {
    pub id: String,
    pub nom: String,
    pub site: String,
    pub sujets: Vec<String>,
}
#[derive(Deserialize)]
pub struct Pays {
    pub code: String,
    pub nom: String,
}
#[derive(Deserialize)]
pub struct Royaume {
    pub id: String,
    pub de: i64,
    pub a: i64,
    pub lon: f64,
    pub lat: f64,
    pub rx: f64,
    pub ry: f64,
}
#[derive(Deserialize)]
pub struct Referentiel {
    pub rubriques: Vec<Rubrique>,
    pub pays: Vec<Pays>,
    pub royaumes: Vec<Royaume>,
}

/// Écrit par `uafricas_frontend/scripts/codimoi-constantes.mjs`.
pub static REFERENTIEL: LazyLock<Referentiel> =
    LazyLock::new(|| serde_json::from_str(include_str!("../constants/codimoi.json")).expect("constants/codimoi.json illisible"));

pub fn rubrique(id: &str) -> Option<&'static Rubrique> {
    REFERENTIEL.rubriques.iter().find(|r| r.id == id)
}
pub fn royaume(id: &str) -> Option<&'static Royaume> {
    REFERENTIEL.royaumes.iter().find(|r| r.id == id)
}
pub fn code_pays_connu(code: &str) -> bool {
    REFERENTIEL.pays.iter().any(|p| p.code == code)
}

/// Minuscules, sans accents.
pub fn simplifier(t: &str) -> String {
    t.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).flat_map(char::to_lowercase).collect::<String>().replace('’', "'")
}

/// Les pays nommés dans « Ville, Pays » (ou « Photo : Mali »).
pub fn pays_du_lieu(lieu: &str) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for m in lieu.replace(" : ", ", ").split(", ") {
        let m = simplifier(m.trim());
        if let Some(p) = REFERENTIEL.pays.iter().find(|p| simplifier(&p.nom) == m) {
            if !codes.contains(&p.code) {
                codes.push(p.code.clone());
            }
        }
    }
    codes.truncate(6);
    codes
}

// ── Charte ──────────────────────────────────────────────────────────────────

/// Mots refusés partout (liste de la maquette, à tenir par l'équipe).
const MOTS_INTERDITS: [&str; 30] = [
    "connard", "connasse", "salope", "salaud", "pute", "putain", "encule", "enculer", "batard", "nique", "niquer", "ntm", "fdp",
    "pede", "porno", "porn", "nude", "nudes", "bite", "chatte", "couille", "couilles", "branler", "sucer", "bougnoul", "fuck",
    "shit", "bitch", "dick", "pussy",
];
/// Insulte ailleurs, mot d'archive ici (« Code noir », registres, citations) :
/// l'équipe lit avant de publier.
const MOTS_A_RELIRE: [&str; 4] = ["negre", "negres", "negro", "negros"];

fn mots(t: &str) -> HashSet<String> {
    simplifier(t).split(|c: char| !c.is_ascii_alphanumeric()).filter(|m| !m.is_empty()).map(str::to_string).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Bon,
    ARelire,
    Refuse,
}

pub fn moderer(t: &str) -> Verdict {
    let m = mots(t);
    if MOTS_INTERDITS.iter().any(|x| m.contains(*x)) {
        Verdict::Refuse
    } else if MOTS_A_RELIRE.iter().any(|x| m.contains(*x)) {
        Verdict::ARelire
    } else {
        Verdict::Bon
    }
}

pub const REFUS_CHARTE: &str =
    "Ce message ne respecte pas la charte de Codimoi : insultes et contenus sexuels sont refusés. Il n’a pas été publié.";

// ── Liens WhatsApp, TikTok, Instagram ───────────────────────────────────────

#[derive(Debug, PartialEq, Eq)]
pub struct LienReseau {
    pub reseau: &'static str,
    pub url: String,
}

/// `https` seulement, trois sites seulement, sans port, sans identifiants. Tout
/// ce qui suit « ? » ou « # » est retiré : c'est là que vivent les pisteurs, et
/// aucune de ces adresses n'en a besoin (sauf `wa.me`, qu'on n'accepte pas avec
/// un message prérempli).
pub fn lien_reseau(brut: &str) -> Option<LienReseau> {
    let url = brut.trim();
    if url.len() > 300 || url.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\' | '`')) {
        return None;
    }
    let reste = url.strip_prefix("https://")?;
    let reste = reste.split(['?', '#']).next()?;
    let (hote, chemin) = reste.split_once('/')?;
    let hote = hote.to_ascii_lowercase();
    let reseau = match hote.as_str() {
        "wa.me" | "whatsapp.com" | "www.whatsapp.com" | "chat.whatsapp.com" => "whatsapp",
        "tiktok.com" | "www.tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com" | "m.tiktok.com" => "tiktok",
        "instagram.com" | "www.instagram.com" => "instagram",
        _ => return None,
    };
    if chemin.trim_matches('/').is_empty() || !chemin.is_ascii() {
        return None;
    }
    Some(LienReseau { reseau, url: format!("https://{hote}/{chemin}") })
}

fn nom_reseau(id: &str) -> &'static str {
    match id {
        "whatsapp" => "WhatsApp",
        "tiktok" => "TikTok",
        _ => "Instagram",
    }
}

// ── Qui lit ─────────────────────────────────────────────────────────────────

/// `$1` (lecteur) est-il de la famille de l'auteur `{a}` ? Sa famille : les amis
/// de ses cercles nommés « Famille », et les membres des coffres qu'il possède.
macro_rules! famille_sql {
    ($auteur:literal, $lecteur:literal) => {
        concat!(
            "(EXISTS (SELECT 1 FROM social.cercle fc JOIN social.cercle_membre fm ON fm.cercle_id = fc.id
                       JOIN social.amitie fa ON fa.utilisateur_a_id = LEAST(", $auteur, ", ", $lecteur, ")
                                            AND fa.utilisateur_b_id = GREATEST(", $auteur, ", ", $lecteur, ")
                      WHERE fc.createur_id = ", $auteur, " AND fm.membre_id = ", $lecteur, "
                        AND LOWER(btrim(fc.nom)) IN ('famille', 'ma famille', 'la famille', 'family'))
              OR EXISTS (SELECT 1 FROM coffre.coffre co JOIN coffre.membre cm ON cm.coffre_id = co.id
                          WHERE co.proprietaire_id = ", $auteur, " AND cm.utilisateur_id = ", $lecteur, "))"
        )
    };
}

/// Condition de lecture pour l'alias `c` de `culture.codimoi`, lecteur en `$1`
/// (NULL pour un visiteur).
pub const VISIBLE: &str = concat!(
    "c.deleted_at IS NULL AND c.etat <> 'supprime'
  AND EXISTS (SELECT 1 FROM iam.utilisateur ua WHERE ua.id = c.cree_par AND ua.deleted_at IS NULL)
  AND (
    c.cree_par = $1::uuid
    OR (
      NOT EXISTS (SELECT 1 FROM social.blocage b
                   WHERE (b.bloqueur_id = c.cree_par AND b.bloque_id = $1::uuid)
                      OR (b.bloqueur_id = $1::uuid AND b.bloque_id = c.cree_par))
      AND (
        c.etat = 'publie'
        OR ($1::uuid IS NOT NULL AND c.etat = 'prive' AND c.acces = 'communaute' AND EXISTS (
              SELECT 1 FROM social.amitie a
               WHERE a.utilisateur_a_id = LEAST(c.cree_par, $1::uuid)
                 AND a.utilisateur_b_id = GREATEST(c.cree_par, $1::uuid)))
        OR ($1::uuid IS NOT NULL AND c.etat = 'prive' AND c.acces = 'famille' AND ",
    famille_sql!("c.cree_par", "$1::uuid"),
    ")
      )
    )
  )"
);

/// Les membres de la famille d'un auteur (envoi « Ma famille »).
pub async fn famille_de(pool: &PgPool, auteur: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    let sql = concat!(
        "SELECT u.id FROM iam.utilisateur u
          WHERE u.id <> $1::uuid AND u.deleted_at IS NULL
            AND NOT EXISTS (SELECT 1 FROM social.blocage b
                             WHERE (b.bloqueur_id = u.id AND b.bloque_id = $1::uuid) OR (b.bloqueur_id = $1::uuid AND b.bloque_id = u.id))
            AND ",
        famille_sql!("$1::uuid", "u.id"),
        " LIMIT 50"
    );
    sqlx::query_scalar(sql).bind(auteur).fetch_all(pool).await
}

pub async fn visible(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<bool, sqlx::Error> {
    let sql = format!("SELECT EXISTS(SELECT 1 FROM culture.codimoi c WHERE c.id = $2 AND {VISIBLE})");
    sqlx::query_scalar(&sql).bind(lecteur).bind(id).fetch_one(pool).await
}

/// Le niveau de preuve, calculé : il suit ce que le souvenir contient.
pub const NIVEAU: &str = "CASE
    WHEN c.verifie_le IS NOT NULL AND (c.source_url IS NOT NULL OR c.source_libelle IS NOT NULL) THEN 'verifiee'
    WHEN c.cle_idempotence IS NULL AND c.source_url IS NULL AND c.source_libelle IS NULL THEN 'source'
    WHEN c.mystere OR (c.cle_idempotence IS NOT NULL AND COALESCE(c.lieu, '') = '' AND c.pays_iso = '{}') THEN 'identifier'
    WHEN COALESCE(c.lieu, '') <> '' AND c.epoque IS NOT NULL THEN 'documentee'
    ELSE 'publiee' END";

/// Adresse d'un fichier : signée pour ce lecteur quand le souvenir n'est pas public.
pub fn adresse(id: Uuid, nom: &str, publique: bool, lecteur: Option<Uuid>) -> String {
    let base = format!("/api/codimoi/medias/{id}/{nom}");
    match (publique, lecteur) {
        (true, _) | (_, None) => base,
        (false, Some(l)) => format!("{base}?{}", signature_pour("codimoi", id, nom, l)),
    }
}

// ── La carte ────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow, Clone)]
pub struct Ligne {
    pub id: Uuid,
    pub auteur: Uuid,
    genre: String,
    format: String,
    titre: String,
    texte: Option<String>,
    auteur_originel: Option<String>,
    peuple: Option<String>,
    pays_nom: Option<String>,
    pub acces: String,
    pub etat: String,
    rubrique: Option<String>,
    sujet: Option<String>,
    lieu: Option<String>,
    pays: Vec<String>,
    rive_iso: Option<String>,
    epoque: Option<String>,
    langue: Option<String>,
    motif: Option<String>,
    provenance: Option<String>,
    detenteur: Option<String>,
    rendre: bool,
    rendu: bool,
    sobre: bool,
    niveau: String,
    source_libelle: Option<String>,
    source_url: Option<String>,
    lien_externe: Option<String>,
    lien_reseau: Option<String>,
    voix: Option<String>,
    voix_duree_s: Option<i16>,
    image_couverture_url: Option<String>,
    donnees: Value,
    motif_refus: Option<String>,
    fonds: bool,
    veillee: bool,
    created_at: DateTime<Utc>,
}

pub fn colonnes() -> String {
    format!(
        "c.id, c.cree_par AS auteur, c.type::text AS genre, c.format, c.contenu AS titre, c.explication AS texte,
         c.nom_auteur_originel AS auteur_originel, c.groupe_ethnique AS peuple,
         (SELECT p.nom FROM shared.pays p WHERE p.id = c.pays_id) AS pays_nom,
         c.acces, c.etat, c.rubrique, c.sujet, c.lieu, c.pays_iso::text[] AS pays, c.rive_iso::text AS rive_iso,
         c.epoque, c.langue, c.motif, c.provenance, c.detenteur, c.rendre, c.rendu_le IS NOT NULL AS rendu, c.sobre,
         {NIVEAU} AS niveau, c.source_libelle, c.source_url, c.lien_externe, c.lien_reseau, c.voix, c.voix_duree_s,
         c.image_couverture_url, c.donnees, c.motif_refus, c.cle_idempotence IS NULL AS fonds,
         COALESCE(c.veillee_expire_at > NOW(), FALSE) AS veillee, c.created_at"
    )
}

/// L'animal du fil, ramené à ceux de Codimoi.
pub fn emotion_de(animal: &str) -> &str {
    match animal {
        "jadore" | "emerveille" | "tendresse" => "jaime",
        "bravo" => "fierte",
        "force" => "recueil",
        autre => autre,
    }
}

/// Assemble des souvenirs pour ce lecteur, dans l'ordre reçu, avec l'annuaire
/// des membres cités. `complet` ajoute toutes les paroles et tous les regards.
pub async fn assembler(pool: &PgPool, lignes: Vec<Ligne>, lecteur: Option<Uuid>, complet: bool) -> Result<(Vec<Value>, Value), sqlx::Error> {
    let ids: Vec<Uuid> = lignes.iter().map(|l| l.id).collect();
    if ids.is_empty() {
        return Ok((Vec::new(), json!({})));
    }
    let mut cites: HashSet<Uuid> = lignes.iter().map(|l| l.auteur).collect();
    let nul = Uuid::nil();
    let moi = lecteur.unwrap_or(nul);

    let medias: Vec<(Uuid, String, i32, i32, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT codimoi_id, fichier, largeur, hauteur, legende, credit FROM culture.codimoi_media WHERE codimoi_id = ANY($1) ORDER BY codimoi_id, rang",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    // « J'aime pas » est écarté dans la requête : seul son auteur le relit.
    let emotions: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT objet_id, animal, COUNT(*) FROM social.reaction
          WHERE type_objet = 'codimoi' AND objet_id = ANY($1) AND animal <> 'pasaime' GROUP BY 1, 2",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let apports: Vec<(Uuid, String, i64)> =
        sqlx::query_as("SELECT codimoi_id, cle, COUNT(*) FROM culture.codimoi_apport WHERE codimoi_id = ANY($1) GROUP BY 1, 2")
            .bind(&ids)
            .fetch_all(pool)
            .await?;
    // Tout ce que le lecteur a posé lui-même, en une requête.
    let miennes: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT objet_id, 'reaction', animal FROM social.reaction WHERE type_objet = 'codimoi' AND objet_id = ANY($1) AND membre_id = $2
         UNION ALL SELECT codimoi_id, 'reaction', cle FROM culture.codimoi_apport WHERE codimoi_id = ANY($1) AND membre_id = $2
         UNION ALL SELECT codimoi_id, 'canal', unnest(canaux) FROM culture.codimoi_apport WHERE codimoi_id = ANY($1) AND membre_id = $2 AND cle = 'partage'
         UNION ALL SELECT codimoi_id, 'garde', '' FROM culture.codimoi_garde WHERE codimoi_id = ANY($1) AND membre_id = $2
         UNION ALL SELECT codimoi_id, 'reconnu', '' FROM culture.codimoi_reconnu WHERE codimoi_id = ANY($1) AND membre_id = $2
         UNION ALL SELECT codimoi_id, 'vient', '' FROM culture.codimoi_presence WHERE codimoi_id = ANY($1) AND membre_id = $2
         UNION ALL SELECT codimoi_id, 'vote', choix::text FROM culture.codimoi_vote WHERE codimoi_id = ANY($1) AND membre_id = $2",
    )
    .bind(&ids)
    .bind(moi)
    .fetch_all(pool)
    .await?;
    let comptes: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT codimoi_id, 'mots', COUNT(*) FROM culture.codimoi_commentaire WHERE codimoi_id = ANY($1) AND deleted_at IS NULL AND NOT masque GROUP BY 1
         UNION ALL SELECT codimoi_id, 'reconnus', COUNT(*) FROM culture.codimoi_reconnu WHERE codimoi_id = ANY($1) GROUP BY 1
         UNION ALL SELECT codimoi_id, 'viennent', COUNT(*) FROM culture.codimoi_presence WHERE codimoi_id = ANY($1) GROUP BY 1
         UNION ALL SELECT codimoi_id, 'vote' || choix, COUNT(*) FROM culture.codimoi_vote WHERE codimoi_id = ANY($1) GROUP BY 1, choix",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let points: Vec<(Uuid, Uuid, i16, i16, String, Uuid)> = sqlx::query_as(
        "SELECT codimoi_id, id, x, y, texte, membre_id FROM culture.codimoi_repere
          WHERE codimoi_id = ANY($1) AND deleted_at IS NULL AND NOT masque ORDER BY created_at",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let regards: Vec<(Uuid, Uuid, String, Uuid)> = sqlx::query_as(
        "SELECT codimoi_id, id, texte, membre_id FROM culture.codimoi_regard
          WHERE codimoi_id = ANY($1) AND deleted_at IS NULL AND NOT masque ORDER BY created_at",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let traductions: Vec<(Uuid, String, String, Option<String>, String)> =
        sqlx::query_as("SELECT codimoi_id, langue, titre, texte, origine FROM culture.codimoi_traduction WHERE codimoi_id = ANY($1)")
            .bind(&ids)
            .fetch_all(pool)
            .await?;
    // En liste, la première parole seulement ; en grand, toutes (200 au plus).
    let paroles = paroles(pool, &ids, lecteur, if complet { 200 } else { 1 }).await?;

    let mut reactions: HashMap<Uuid, HashMap<String, i64>> = HashMap::new();
    for (id, a, n) in emotions {
        *reactions.entry(id).or_default().entry(emotion_de(&a).to_string()).or_default() += n;
    }
    for (id, a, n) in apports {
        *reactions.entry(id).or_default().entry(a).or_default() += n;
    }
    let mut a_moi: HashMap<Uuid, HashMap<String, Vec<String>>> = HashMap::new();
    for (id, quoi, v) in miennes {
        a_moi.entry(id).or_default().entry(quoi).or_default().push(emotion_de(&v).to_string());
    }
    let mut nb: HashMap<(Uuid, String), i64> = HashMap::new();
    for (id, quoi, n) in comptes {
        nb.insert((id, quoi), n);
    }

    let mut cartes = Vec::with_capacity(lignes.len());
    for l in &lignes {
        let publique = l.etat == "publie";
        let est_auteur = lecteur == Some(l.auteur);
        let url = |nom: &str| adresse(l.id, nom, publique, lecteur);
        let mut photos: Vec<Value> = medias
            .iter()
            .filter(|m| m.0 == l.id)
            .map(|m| json!({ "url": url(&m.1), "largeur": m.2, "hauteur": m.3, "legende": m.4, "credit": m.5 }))
            .collect();
        // Une image déposée par l'équipe avant la migration 103.
        if photos.is_empty() && l.fonds {
            if let Some(u) = &l.image_couverture_url {
                photos.push(json!({ "url": u }));
            }
        }
        let compte = |quoi: &str| nb.get(&(l.id, quoi.to_string())).copied().unwrap_or(0);
        let vide = HashMap::new();
        let m = a_moi.get(&l.id).unwrap_or(&vide);
        let a_pose = |quoi: &str| m.contains_key(quoi);
        let vote: Option<i64> = m.get("vote").and_then(|v| v.first()).and_then(|v| v.parse().ok());

        // Un vote ne dit ni la bonne réponse ni les parts avant qu'on ait répondu.
        let mut donnees = l.donnees.clone();
        let mut choix = Value::Null;
        if l.format == "vote" {
            let a_vote = vote.is_some() || est_auteur;
            if let Some(c) = donnees.get("choix").and_then(Value::as_array) {
                choix = c
                    .iter()
                    .enumerate()
                    .map(|(i, t)| json!([t, if a_vote { compte(&format!("vote{i}")) } else { 0 }]))
                    .collect();
            }
            if !a_vote {
                if let Some(o) = donnees.as_object_mut() {
                    o.remove("bon");
                    o.remove("explication");
                }
            }
        }
        let mes_points: Vec<Value> = points
            .iter()
            .filter(|p| p.0 == l.id)
            .map(|p| {
                cites.insert(p.5);
                json!({ "id": p.1, "x": p.2, "y": p.3, "t": p.4, "qui": p.5 })
            })
            .collect();
        let mes_regards: Vec<Value> = regards
            .iter()
            .filter(|r| r.0 == l.id)
            .map(|r| {
                cites.insert(r.3);
                json!({ "id": r.1, "texte": r.2, "qui": r.3 })
            })
            .collect();
        let mut trad = Map::new();
        for t in traductions.iter().filter(|t| t.0 == l.id) {
            trad.insert(t.1.clone(), json!({ "titre": t.2, "texte": t.3, "origine": t.4 }));
        }
        let mots: Vec<Value> = paroles.iter().filter(|p| p.souvenir == l.id).map(|p| p.json(&mut cites)).collect();
        let lieu = l.lieu.clone().filter(|x| !x.is_empty()).or_else(|| {
            let v: Vec<&str> = [l.pays_nom.as_deref(), l.peuple.as_deref()].into_iter().flatten().filter(|x| !x.is_empty()).collect();
            (!v.is_empty()).then(|| v.join(", "))
        });

        cartes.push(json!({
            "id": l.id,
            "genre": l.genre,
            "type": l.format,
            "qui": l.auteur,
            "fonds": l.fonds,
            "titre": l.titre,
            "texte": l.texte,
            "auteurOriginel": l.auteur_originel,
            "date": l.created_at,
            "lieu": lieu,
            "peuple": l.peuple,
            "pays": l.pays,
            "rive": l.rive_iso,
            "epoque": l.epoque,
            "langue": l.langue,
            "rubrique": l.rubrique,
            "sujet": l.sujet,
            "motif": l.motif,
            "niveau": l.niveau,
            "source": l.source_libelle.as_ref().or(l.source_url.as_ref()).map(|n| json!([n, l.source_url])),
            "acces": l.acces,
            // L'état n'est dit qu'à l'auteur : les autres ne voient que du paru.
            "etat": est_auteur.then_some(&l.etat),
            "motifRefus": if est_auteur { l.motif_refus.as_deref() } else { None },
            "provenance": l.provenance,
            "detenteur": l.detenteur,
            "rendre": l.rendre,
            "rendu": l.rendu,
            "sobre": l.sobre,
            "veillee": l.veillee,
            "photos": photos,
            "voix": l.voix.as_deref().map(url),
            "voixDuree": l.voix_duree_s,
            "lienExterne": l.lien_externe.as_ref().zip(l.lien_reseau.as_ref()).map(|(u, r)| json!({
                "id": r, "nom": nom_reseau(r), "url": u,
                "hote": u.trim_start_matches("https://").split('/').next().unwrap_or("").trim_start_matches("www."),
            })),
            "donnees": donnees,
            "choix": choix,
            "vote": vote,
            "points": mes_points,
            "regards": mes_regards,
            "reconnus": compte("reconnus"),
            "jeMeReconnais": a_pose("reconnu"),
            "viennent": compte("viennent"),
            "vient": a_pose("vient"),
            "r": reactions.get(&l.id).cloned().unwrap_or_default(),
            "miennes": m.get("reaction").cloned().unwrap_or_default(),
            "canaux": m.get("canal").cloned().unwrap_or_default(),
            "garde": a_pose("garde"),
            "mots": mots,
            "nbMots": compte("mots"),
            "complet": complet,
            "trad": trad,
        }));
    }
    let cites: Vec<Uuid> = cites.into_iter().collect();
    Ok((cartes, annuaire(pool, &cites).await?))
}

#[derive(sqlx::FromRow)]
pub struct Parole {
    id: Uuid,
    souvenir: Uuid,
    parent_id: Option<Uuid>,
    qui: Uuid,
    texte: String,
    apport: Option<String>,
    date: DateTime<Utc>,
    aimes: i64,
    aime: bool,
}

impl Parole {
    pub fn json(&self, cites: &mut HashSet<Uuid>) -> Value {
        cites.insert(self.qui);
        json!({
            "id": self.id, "parent": self.parent_id, "qui": self.qui, "t": self.texte,
            "r": self.apport, "date": self.date, "n": self.aimes, "aime": self.aime,
        })
    }
}

/// Les paroles non masquées, sans celles d'un membre bloqué. `par_souvenir`
/// limite chaque souvenir ; avec 1, on ne prend que des paroles de premier rang.
pub async fn paroles(pool: &PgPool, ids: &[Uuid], lecteur: Option<Uuid>, par_souvenir: i64) -> Result<Vec<Parole>, sqlx::Error> {
    sqlx::query_as(
        "SELECT * FROM (
           SELECT m.id, m.codimoi_id AS souvenir, m.parent_id, m.cree_par AS qui, m.contenu AS texte, m.apport, m.created_at AS date,
                  (SELECT COUNT(*) FROM culture.codimoi_commentaire_aime a WHERE a.commentaire_id = m.id) AS aimes,
                  EXISTS(SELECT 1 FROM culture.codimoi_commentaire_aime a WHERE a.commentaire_id = m.id AND a.membre_id = $2) AS aime,
                  ROW_NUMBER() OVER (PARTITION BY m.codimoi_id ORDER BY m.created_at) AS rang
             FROM culture.codimoi_commentaire m
            WHERE m.codimoi_id = ANY($1) AND m.deleted_at IS NULL AND NOT m.masque
              AND ($3 > 1 OR m.parent_id IS NULL)
              AND NOT EXISTS (SELECT 1 FROM social.blocage b
                               WHERE (b.bloqueur_id = m.cree_par AND b.bloque_id = $2) OR (b.bloqueur_id = $2 AND b.bloque_id = m.cree_par))
         ) x WHERE x.rang <= $3 ORDER BY x.date",
    )
    .bind(ids)
    .bind(lecteur)
    .bind(par_souvenir)
    .fetch_all(pool)
    .await
}

/// `{ id: { nom, photo, ville } }`. Jamais l'e-mail.
pub async fn annuaire(pool: &PgPool, ids: &[Uuid]) -> Result<Value, sqlx::Error> {
    let l: Vec<(Uuid, Option<String>, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, prenom, nom, photo_url, ville FROM iam.utilisateur WHERE id = ANY($1) AND deleted_at IS NULL")
            .bind(ids)
            .fetch_all(pool)
            .await?;
    let mut m = Map::new();
    for (id, prenom, nom, photo, ville) in l {
        let nom = format!("{} {}", prenom.unwrap_or_default(), nom.unwrap_or_default()).trim().to_string();
        m.insert(id.to_string(), json!({ "nom": nom, "photo": photo, "ville": ville }));
    }
    Ok(Value::Object(m))
}

// ── « Où et quand ? » ───────────────────────────────────────────────────────

/// Les cinq royaumes du jour, les mêmes pour tous. La page les reçoit : elle ne
/// refait pas le tirage (générateur congruentiel, mélange de Fisher-Yates).
pub fn royaumes_du_jour(jour: i64) -> Vec<&'static Royaume> {
    let mut l: Vec<&Royaume> = REFERENTIEL.royaumes.iter().collect();
    let mut g: i64 = jour;
    let mut h = || {
        g = (g.wrapping_mul(1_103_515_245).wrapping_add(12_345)) & 0x7fff_ffff;
        g as f64 / 0x7fff_ffff as f64
    };
    h();
    for i in (1..l.len()).rev() {
        let j = ((h() * (i as f64 + 1.0)).floor() as usize).min(i);
        l.swap(i, j);
    }
    l.truncate(5);
    l
}

fn distance_km(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let r = std::f64::consts::PI / 180.0;
    let h = ((d - b) * r / 2.0).sin().powi(2) + (b * r).cos() * (d * r).cos() * ((c - a) * r / 2.0).sin().powi(2);
    12742.0 * h.sqrt().asin()
}

/// 100 points pour le lieu, 100 pour l'époque.
pub fn noter_manche(r: &Royaume, lon: f64, lat: f64, an: i64) -> i64 {
    let km = distance_km(lon, lat, r.lon, r.lat);
    let bord = r.rx.max(r.ry) * 60.0;
    let lieu = (100.0 - (km - bord).max(0.0) / 25.0).max(0.0).round() as i64;
    let ecart = if an < r.de { r.de - an } else if an > r.a { an - r.a } else { 0 };
    let temps = (100.0 - ecart as f64 / 6.0).max(0.0).round() as i64;
    lieu + temps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liens_acceptes_et_nettoyes() {
        let l = lien_reseau("https://www.tiktok.com/@awa/video/7234?_r=1&utm_source=x#y").unwrap();
        assert_eq!((l.reseau, l.url.as_str()), ("tiktok", "https://www.tiktok.com/@awa/video/7234"));
        assert_eq!(lien_reseau("https://Instagram.com/p/Abc/").unwrap().reseau, "instagram");
        for refuse in [
            "http://www.tiktok.com/@awa/video/1", "https://tiktok.com.exemple.org/a", "https://exemple.org/tiktok.com/a",
            "https://awa@tiktok.com/a", "https://tiktok.com:8080/a", "https://www.tiktok.com/", "javascript:alert(1)",
            "https://www.tiktok.com/\"onmouseover=x",
        ] {
            assert_eq!(lien_reseau(refuse), None, "{refuse}");
        }
    }

    #[test]
    fn charte() {
        assert_eq!(moderer("Quel CONNARD !"), Verdict::Refuse);
        assert_eq!(moderer("Enculé"), Verdict::Refuse);
        assert_eq!(moderer("Le registre dit « nègre de case »"), Verdict::ARelire);
        // Un mot entier, jamais un morceau de mot.
        assert_eq!(moderer("La négritude, l’habitude, un député"), Verdict::Bon);
    }

    #[test]
    fn pays_reconnus_dans_le_lieu() {
        assert_eq!(pays_du_lieu("Djenné, Mali"), ["ML"]);
        assert_eq!(pays_du_lieu("Niger, Mali, Burkina Faso"), ["NE", "ML", "BF"]);
        assert_eq!(pays_du_lieu("abidjan, cote d'ivoire"), ["CI"]);
        assert!(pays_du_lieu("Lieu à trouver").is_empty());
    }

    #[test]
    fn defi_du_jour_stable_et_note() {
        let l = royaumes_du_jour(20_814);
        assert_eq!(l.len(), 5);
        assert_eq!(l.iter().map(|r| &r.id).collect::<Vec<_>>(), royaumes_du_jour(20_814).iter().map(|r| &r.id).collect::<Vec<_>>());
        let r = l[0];
        assert_eq!(noter_manche(r, r.lon, r.lat, (r.de + r.a) / 2), 200);
        assert_eq!(noter_manche(r, -170.0, -80.0, r.a + 5000), 0);
    }

    #[test]
    fn rubriques_sobres_connues() {
        for r in RUBRIQUES_SOBRES {
            assert!(rubrique(r).is_some());
        }
    }
}
