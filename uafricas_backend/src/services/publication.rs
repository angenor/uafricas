//! La publication libre du fil (fil v2, étape 3, migration 83).
//!
//! Ce fichier porte les règles : qui peut lire (`VISIBLE`), ce qu'est un lien
//! vidéo reconnu, les mots-clés d'un texte, les adresses signées des fichiers
//! et la carte telle que le fil la sert. Les routes sont dans
//! `handlers/publications.rs`.
//!
//! Qui lit une publication :
//! - son auteur, toujours (même en relecture) ;
//! - sinon, seulement si elle est parue, que la vidéo est prête, qu'aucun des
//!   deux n'a bloqué l'autre, et selon l'audience : tout le monde (public),
//!   ses amis À CET INSTANT (amis), les lecteurs copiés à la publication
//!   (choix), personne d'autre (moi).

use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use ring::hmac;
use serde_json::{json, Value};
use sqlx::PgPool;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

pub const TEXTE_MAX: usize = 600;
pub const PHOTOS_MAX: usize = 4;
pub const PHOTO_POIDS_MAX: usize = 15 * 1024 * 1024;
pub const TEXTE_ALT_MAX: usize = 140;
/// Trois minutes, plus une seconde de tolérance (note, partie 5).
pub const VIDEO_DUREE_MAX_MS: i64 = 181_000;
pub const VIDEO_POIDS_MAX: u64 = 200 * 1024 * 1024;
/// Publications par membre et par 24 heures (note, partie 17).
pub const PAR_JOUR: i64 = 20;
/// Les premières publications d'un membre passent par la relecture (décision n° 6).
pub const RELUES_AU_DEBUT: i64 = 3;
/// Au-delà, une publication est suspendue en attendant l'équipe.
pub const SEUIL_SIGNALEMENTS: i32 = 10;
pub const MENTIONS_MAX: usize = 20;
pub const TAGS_MAX: usize = 10;
pub const LIEN_MAX: usize = 500;
/// Durée de validité d'une adresse de fichier signée.
const SIGNATURE_DUREE_S: i64 = 12 * 3600;

pub const AUDIENCES: [&str; 4] = ["public", "amis", "moi", "choix"];

/// Le dossier des fichiers, HORS de `/uploads` (que Nginx sert à tous) : sous
/// `COFFRE_DIR`, dont le volume n'est monté que par le serveur.
pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("fil")
}

/// Condition de lecture, pour l'alias `p` de `social.publication` et le
/// lecteur en paramètre `$1` (NULL pour un visiteur).
pub const VISIBLE: &str = "p.deleted_at IS NULL
  AND EXISTS (SELECT 1 FROM iam.utilisateur ua WHERE ua.id = p.auteur_id AND ua.deleted_at IS NULL)
  AND (
    p.auteur_id = $1::uuid
    OR (
      p.etat = 'publiee'
      AND NOT EXISTS (SELECT 1 FROM social.publication_media mv
                       WHERE mv.publication_id = p.id AND mv.traitement = 'conversion')
      AND NOT EXISTS (SELECT 1 FROM social.blocage b
                       WHERE (b.bloqueur_id = p.auteur_id AND b.bloque_id = $1::uuid)
                          OR (b.bloqueur_id = $1::uuid AND b.bloque_id = p.auteur_id))
      AND (
        p.audience = 'public'
        OR ($1::uuid IS NOT NULL AND p.audience = 'amis' AND EXISTS (
              SELECT 1 FROM social.amitie a
               WHERE a.utilisateur_a_id = LEAST(p.auteur_id, $1::uuid)
                 AND a.utilisateur_b_id = GREATEST(p.auteur_id, $1::uuid)))
        OR ($1::uuid IS NOT NULL AND p.audience = 'choix' AND EXISTS (
              SELECT 1 FROM social.publication_lecteur l
               WHERE l.publication_id = p.id AND l.membre_id = $1::uuid))
      )
    )
  )";

/// Le lecteur peut-il lire cette publication ? Faux aussi si elle n'existe pas :
/// les routes répondent 404 dans les deux cas.
pub async fn visible(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<bool, sqlx::Error> {
    let sql = format!("SELECT EXISTS(SELECT 1 FROM social.publication p WHERE p.id = $2 AND {VISIBLE})");
    sqlx::query_scalar(&sql).bind(lecteur).bind(id).fetch_one(pool).await
}

/// Parmi ces publications, celles que le lecteur peut lire.
pub async fn visibles(pool: &PgPool, ids: &[Uuid], lecteur: Option<Uuid>) -> Result<Vec<Uuid>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!("SELECT p.id FROM social.publication p WHERE p.id = ANY($2) AND {VISIBLE}");
    sqlx::query_scalar(&sql).bind(lecteur).bind(ids).fetch_all(pool).await
}

/// Sont-ils amis, sans blocage dans un sens ni dans l'autre ?
pub async fn amis_sans_blocage(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.amitie
                        WHERE utilisateur_a_id = LEAST($1::uuid, $2::uuid) AND utilisateur_b_id = GREATEST($1::uuid, $2::uuid))
            AND NOT EXISTS(SELECT 1 FROM social.blocage
                            WHERE (bloqueur_id = $1 AND bloque_id = $2) OR (bloqueur_id = $2 AND bloque_id = $1))",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await
}

// ── Liens vidéo ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LienVideo {
    pub reseau: &'static str,
    /// Identifiant de la vidéo chez le réseau, quand on peut l'intégrer.
    pub id: Option<String>,
    /// Format en hauteur : shorts, TikTok, reels.
    pub vertical: bool,
}

fn id_sur(c: &str, ok: impl Fn(char) -> bool, min: usize, max: usize) -> Option<String> {
    let n = c.chars().count();
    ((min..=max).contains(&n) && c.chars().all(ok)).then(|| c.to_string())
}
fn alnum_tiret(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// YouTube, Vimeo, Dailymotion, TikTok, Instagram, Facebook et X (note,
/// partie 5 ; maquette, `VideoLien`). Toute autre adresse est refusée.
pub fn reconnaitre_lien(url: &str) -> Option<LienVideo> {
    let url = url.trim();
    if url.len() > LIEN_MAX || url.chars().any(char::is_whitespace) {
        return None;
    }
    let reste = url.strip_prefix("https://")?;
    let (hote, chemin) = reste.split_once('/').unwrap_or((reste, ""));
    let hote = hote.to_ascii_lowercase();
    let hote = hote.trim_start_matches("www.").trim_start_matches("m.");
    let (chemin, requete) = chemin.split_once('?').unwrap_or((chemin, ""));
    let chemin = chemin.split('#').next().unwrap_or("");
    let morceaux: Vec<&str> = chemin.split('/').filter(|m| !m.is_empty()).collect();
    let param = |nom: &str| {
        requete.split('&').find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == nom).map(|(_, v)| v.to_string()))
    };
    let youtube = |c: &str| id_sur(c, alnum_tiret, 11, 11);
    let lien = |reseau, id, vertical| Some(LienVideo { reseau, id, vertical });

    match hote {
        "youtube.com" | "music.youtube.com" => match morceaux.as_slice() {
            ["watch"] => lien("youtube", Some(youtube(&param("v")?)?), false),
            ["shorts", id, ..] => lien("youtube", Some(youtube(id)?), true),
            ["live" | "embed", id, ..] => lien("youtube", Some(youtube(id)?), false),
            _ => None,
        },
        "youtu.be" => lien("youtube", Some(youtube(morceaux.first()?)?), false),
        "vimeo.com" => {
            let id = morceaux.iter().rev().find(|m| m.chars().all(|c| c.is_ascii_digit()))?;
            lien("vimeo", Some(id_sur(id, |c| c.is_ascii_digit(), 3, 15)?), false)
        }
        "dailymotion.com" => match morceaux.as_slice() {
            ["video", id, ..] => lien("dailymotion", Some(id_sur(id.split('_').next()?, alnum_tiret, 3, 20)?), false),
            _ => None,
        },
        "dai.ly" => lien("dailymotion", Some(id_sur(morceaux.first()?, alnum_tiret, 3, 20)?), false),
        "tiktok.com" => match morceaux.as_slice() {
            [compte, "video", id, ..] if compte.starts_with('@') => {
                lien("tiktok", Some(id_sur(id, |c| c.is_ascii_digit(), 8, 25)?), true)
            }
            _ => None,
        },
        // Lien court : il ne s'intègre pas, il s'ouvre sur TikTok.
        "vm.tiktok.com" | "vt.tiktok.com" => {
            id_sur(morceaux.first()?, alnum_tiret, 4, 20)?;
            lien("tiktok", None, true)
        }
        "instagram.com" => match morceaux.as_slice() {
            [sorte @ ("p" | "reel" | "reels" | "tv"), id, ..] => {
                lien("instagram", Some(id_sur(id, alnum_tiret, 5, 40)?), *sorte != "p")
            }
            _ => None,
        },
        "facebook.com" | "fb.com" => match morceaux.as_slice() {
            ["watch"] => lien("facebook", Some(id_sur(&param("v")?, |c| c.is_ascii_digit(), 5, 25)?), false),
            ["reel", id, ..] => lien("facebook", Some(id_sur(id, |c| c.is_ascii_digit(), 5, 25)?), true),
            [.., "videos", id] | [.., "videos", id, _] => {
                lien("facebook", Some(id_sur(id, |c| c.is_ascii_digit(), 5, 25)?), false)
            }
            _ => None,
        },
        "fb.watch" => {
            id_sur(morceaux.first()?, alnum_tiret, 4, 20)?;
            lien("facebook", None, false)
        }
        "x.com" | "twitter.com" => match morceaux.as_slice() {
            [_, "status", id, ..] => lien("x", Some(id_sur(id, |c| c.is_ascii_digit(), 5, 25)?), false),
            _ => None,
        },
        _ => None,
    }
}

// ── Mots-clés et identifications ────────────────────────────────────────────

/// Minuscules, sans accents : « Éducation » et « education » sont le même mot.
pub fn normaliser(mot: &str) -> String {
    mot.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

fn caractere_de_mot(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Les mots-clés d'un texte : « # » en début de mot, suivi de lettres,
/// chiffres ou « _ » (une adresse `page#ancre` n'en est pas un).
pub fn extraire_tags(texte: &str) -> Vec<(String, String)> {
    let mut vus: Vec<(String, String)> = Vec::new();
    let car: Vec<char> = texte.chars().collect();
    let mut i = 0;
    while i < car.len() {
        let debut_de_mot = i == 0 || !(caractere_de_mot(car[i - 1]) || car[i - 1] == '/' || car[i - 1] == '#');
        if car[i] == '#' && debut_de_mot {
            let mot: String = car[i + 1..].iter().take_while(|c| caractere_de_mot(**c)).collect();
            let n = mot.chars().count();
            if (1..=60).contains(&n) && !mot.chars().all(|c| c.is_ascii_digit() || c == '_') {
                let cle = normaliser(&mot);
                if !vus.iter().any(|(t, _)| *t == cle) && vus.len() < TAGS_MAX {
                    vus.push((cle, mot.clone()));
                }
            }
            i += 1 + n;
            continue;
        }
        i += 1;
    }
    vus
}

/// « @jeton » figure-t-il dans le texte, comme un mot entier ?
pub fn jeton_present(texte: &str, jeton: &str) -> bool {
    if jeton.is_empty() || !jeton.chars().all(caractere_de_mot) {
        return false;
    }
    let cherche = format!("@{jeton}");
    texte.match_indices(&cherche).any(|(i, _)| {
        let avant = texte[..i].chars().next_back();
        let apres = texte[i + cherche.len()..].chars().next();
        avant.is_none_or(|c| !caractere_de_mot(c)) && apres.is_none_or(|c| !caractere_de_mot(c))
    })
}

// ── Photos ──────────────────────────────────────────────────────────────────

pub struct PhotoPropre {
    pub octets: Vec<u8>,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Décode, redresse selon l'orientation du téléphone, ramène à 1 600 px et
/// réencode en JPEG : aucune métadonnée ni position ne survit. Le WebP du
/// navigateur n'est jamais repris tel quel.
pub fn photo_propre(octets: &[u8]) -> Result<PhotoPropre, String> {
    use image::codecs::jpeg::JpegEncoder;
    use image::{DynamicImage, GenericImageView, ImageDecoder, ImageReader};

    if octets.len() > PHOTO_POIDS_MAX {
        return Err("Photo trop lourde : 15 Mo au plus".into());
    }
    match image::guess_format(octets) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        _ => return Err("Choisissez une image JPEG, PNG ou WebP".into()),
    }
    let illisible = |_| "Cette image ne s'ouvre pas".to_string();
    let mut decodeur = ImageReader::new(Cursor::new(octets))
        .with_guessed_format()
        .map_err(|_| "Cette image ne s'ouvre pas".to_string())?
        .into_decoder()
        .map_err(illisible)?;
    let orientation = decodeur.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decodeur).map_err(illisible)?;
    img.apply_orientation(orientation);
    let (l, h) = img.dimensions();
    if l < 2 || h < 2 {
        return Err("Cette image est trop petite".into());
    }
    let img = if l.max(h) > 1600 { img.resize(1600, 1600, image::imageops::FilterType::Lanczos3) } else { img };
    let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), 82)
        .encode_image(&rgb)
        .map_err(|_| "Cette image ne s'ouvre pas".to_string())?;
    let (largeur, hauteur) = rgb.dimensions();
    Ok(PhotoPropre { octets: out, largeur, hauteur })
}

// ── Adresses des fichiers ───────────────────────────────────────────────────

static CLE: LazyLock<hmac::Key> = LazyLock::new(|| {
    let secret = std::env::var("JWT_SECRET").unwrap_or_default();
    hmac::Key::new(hmac::HMAC_SHA256, format!("fil-medias:{secret}").as_bytes())
});

fn message(espace: &str, objet: Uuid, nom: &str, lecteur: Uuid, exp: i64) -> String {
    // L'espace sépare les fichiers du fil de ceux d'Africanité : une signature
    // de l'un ne vaut jamais pour l'autre.
    if espace == "fil" {
        format!("{objet}|{nom}|{lecteur}|{exp}")
    } else {
        format!("{espace}|{objet}|{nom}|{lecteur}|{exp}")
    }
}

/// Paramètres signés d'une adresse de fichier (`l=&exp=&sig=`) pour ce lecteur.
pub fn signature_pour(espace: &str, objet: Uuid, nom: &str, lecteur: Uuid) -> String {
    let exp = Utc::now().timestamp() + SIGNATURE_DUREE_S;
    let sig = signer(espace, objet, nom, lecteur, exp);
    format!("l={lecteur}&exp={exp}&sig={sig}")
}

pub fn signer(espace: &str, objet: Uuid, nom: &str, lecteur: Uuid, exp: i64) -> String {
    hex(hmac::sign(&CLE, message(espace, objet, nom, lecteur, exp).as_bytes()).as_ref())
}

/// La signature est-elle juste, non échue, et de cet espace ?
pub fn signature_valide(espace: &str, objet: Uuid, nom: &str, lecteur: Uuid, exp: i64, sig: &str) -> bool {
    if exp < Utc::now().timestamp() || sig.len() != 64 || !sig.is_ascii() {
        return false;
    }
    let Some(octets) = (0..32).map(|i| u8::from_str_radix(&sig[2 * i..2 * i + 2], 16).ok()).collect::<Option<Vec<u8>>>() else {
        return false;
    };
    hmac::verify(&CLE, message(espace, objet, nom, lecteur, exp).as_bytes(), &octets).is_ok()
}

fn hex(o: &[u8]) -> String {
    o.iter().map(|b| format!("{b:02x}")).collect()
}

/// Adresse d'un fichier pour ce lecteur. Une publication publique n'a pas
/// besoin de signature ; les autres portent le lecteur, une échéance et une
/// signature : le serveur revérifie à chaque demande que CE lecteur peut
/// encore lire, et une adresse copiée cesse de marcher à l'échéance.
pub fn adresse(publication: Uuid, nom: &str, public: bool, lecteur: Option<Uuid>) -> String {
    let base = format!("/api/fil/medias/{publication}/{nom}");
    match (public, lecteur) {
        (true, _) | (false, None) => base,
        (false, Some(l)) => format!("{base}?{}", signature_pour("fil", publication, nom, l)),
    }
}

/// La signature est-elle juste et non échue ?
pub fn verifier_signature(publication: Uuid, nom: &str, lecteur: Uuid, exp: i64, sig: &str) -> bool {
    signature_valide("fil", publication, nom, lecteur, exp, sig)
}

/// Un nom de fichier à nous : UUID et extension connue, rien d'autre.
pub fn nom_sur(nom: &str) -> bool {
    let Some((base, ext)) = nom.rsplit_once('.') else { return false };
    Uuid::parse_str(base).is_ok() && matches!(ext, "jpg" | "mp4")
}

// ── La carte ────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
pub struct Ligne {
    pub id: Uuid,
    pub auteur_id: Uuid,
    pub texte: String,
    pub humeur: Option<String>,
    pub audience: String,
    pub etat: String,
    pub created_at: DateTime<Utc>,
    pub prenom: Option<String>,
    pub nom: Option<String>,
    pub photo_url: Option<String>,
    pub pays_iso: Option<String>,
    pub pays_nom: Option<String>,
}

const COLONNES: &str = "p.id, p.auteur_id, p.texte, p.humeur, p.audience, p.etat, p.created_at,
       u.prenom, u.nom, u.photo_url, LOWER(pa.code_iso2) AS pays_iso, pa.nom AS pays_nom";
const JOINTURES: &str = "FROM social.publication p
  JOIN iam.utilisateur u ON u.id = p.auteur_id
  LEFT JOIN shared.pays pa ON pa.id = p.pays_id";

#[derive(sqlx::FromRow)]
struct LigneMedia {
    publication_id: Uuid,
    sorte: String,
    fichier: Option<String>,
    vignette: Option<String>,
    texte_alt: Option<String>,
    largeur: Option<i32>,
    hauteur: Option<i32>,
    duree_ms: Option<i32>,
    traitement: Option<String>,
    lien_url: Option<String>,
    lien_reseau: Option<String>,
    lien_id: Option<String>,
    lien_vertical: bool,
}

/// Les publications que le lecteur peut lire, les plus récentes d'abord,
/// prêtes à devenir des cartes : `(ligne, donnée de la carte)`.
pub async fn cartes(
    pool: &PgPool,
    lecteur: Option<Uuid>,
    seulement: Option<Uuid>,
    limite: i64,
) -> Result<Vec<(Ligne, Value)>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLONNES} {JOINTURES}
          WHERE {VISIBLE} AND ($2::uuid IS NULL OR p.id = $2)
            AND ($2::uuid IS NOT NULL OR p.created_at > NOW() - INTERVAL '60 days')
          ORDER BY p.created_at DESC LIMIT $3"
    );
    let lignes: Vec<Ligne> = sqlx::query_as(&sql).bind(lecteur).bind(seulement).bind(limite).fetch_all(pool).await?;
    assembler(pool, lignes, lecteur).await
}

/// File de relecture : les publications dans cet état, les plus anciennes
/// d'abord. Les fichiers sont signés pour le modérateur.
pub async fn cartes_a_relire(pool: &PgPool, moderateur: Uuid, etat: &str, limite: i64) -> Result<Vec<(Ligne, Value)>, sqlx::Error> {
    let sql = format!("SELECT {COLONNES} {JOINTURES} WHERE p.deleted_at IS NULL AND p.etat = $1 ORDER BY p.created_at LIMIT $2");
    let lignes: Vec<Ligne> = sqlx::query_as(&sql).bind(etat).bind(limite).fetch_all(pool).await?;
    assembler(pool, lignes, Some(moderateur)).await
}

async fn assembler(pool: &PgPool, lignes: Vec<Ligne>, lecteur: Option<Uuid>) -> Result<Vec<(Ligne, Value)>, sqlx::Error> {
    if lignes.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = lignes.iter().map(|l| l.id).collect();

    let medias: Vec<LigneMedia> = sqlx::query_as(
        "SELECT publication_id, sorte, fichier, vignette, texte_alt, largeur, hauteur, duree_ms, traitement,
                lien_url, lien_reseau, lien_id, lien_vertical
           FROM social.publication_media WHERE publication_id = ANY($1) ORDER BY rang",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let mentions: Vec<(Uuid, String, Option<Uuid>, Option<String>)> = sqlx::query_as(
        "SELECT publication_id, jeton, membre_id, application FROM social.mention WHERE publication_id = ANY($1)",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let tags: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT publication_id, tag, libelle FROM social.publication_tag WHERE publication_id = ANY($1)")
            .bind(&ids)
            .fetch_all(pool)
            .await?;

    let mut par_pub: HashMap<Uuid, (Vec<Value>, Vec<Value>, Vec<Value>)> = HashMap::new();
    let publiques: HashMap<Uuid, bool> =
        lignes.iter().map(|l| (l.id, l.audience == "public" && l.etat == "publiee")).collect();
    for m in medias {
        let public = publiques.get(&m.publication_id).copied().unwrap_or(false);
        let url = |nom: &Option<String>| nom.as_deref().map(|n| adresse(m.publication_id, n, public, lecteur));
        let v = match m.sorte.as_str() {
            "photo" => json!({ "sorte": "photo", "url": url(&m.fichier), "alt": m.texte_alt, "largeur": m.largeur, "hauteur": m.hauteur }),
            "video" => {
                let prete = m.traitement.as_deref() == Some("prete");
                json!({
                    "sorte": "video", "prete": prete, "duree_ms": m.duree_ms,
                    "url": if prete { url(&m.fichier) } else { None },
                    "affiche": if prete { url(&m.vignette) } else { None },
                })
            }
            _ => json!({
                "sorte": "lien", "url": m.lien_url, "reseau": m.lien_reseau, "id": m.lien_id, "vertical": m.lien_vertical,
            }),
        };
        par_pub.entry(m.publication_id).or_default().0.push(v);
    }
    for (pid, jeton, membre, application) in mentions {
        par_pub.entry(pid).or_default().1.push(json!({ "jeton": jeton, "membre": membre, "application": application }));
    }
    for (pid, tag, libelle) in tags {
        par_pub.entry(pid).or_default().2.push(json!({ "tag": tag, "libelle": libelle }));
    }

    Ok(lignes
        .into_iter()
        .map(|l| {
            let (medias, mentions, tags) = par_pub.remove(&l.id).unwrap_or_default();
            let donnee = json!({
                "id": l.id,
                "texte": l.texte,
                "humeur": l.humeur,
                "pays": l.pays_iso.as_ref().map(|iso| json!({ "iso2": iso, "nom": l.pays_nom })),
                "audience": l.audience,
                "etat": l.etat,
                "created_at": l.created_at,
                "auteur": { "id": l.auteur_id, "prenom": l.prenom, "nom": l.nom, "photo_url": l.photo_url },
                "medias": medias,
                "mentions": mentions,
                "tags": tags,
                "mienne": lecteur == Some(l.auteur_id),
            });
            (l, donnee)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liens_reconnus() {
        let yt = reconnaitre_lien("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=3").unwrap();
        assert_eq!((yt.reseau, yt.id.as_deref(), yt.vertical), ("youtube", Some("dQw4w9WgXcQ"), false));
        assert!(reconnaitre_lien("https://youtube.com/shorts/dQw4w9WgXcQ").unwrap().vertical);
        assert_eq!(reconnaitre_lien("https://youtu.be/dQw4w9WgXcQ").unwrap().id.as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(reconnaitre_lien("https://vimeo.com/76979871").unwrap().reseau, "vimeo");
        assert_eq!(reconnaitre_lien("https://www.dailymotion.com/video/x8abcd1_titre").unwrap().id.as_deref(), Some("x8abcd1"));
        assert!(reconnaitre_lien("https://www.tiktok.com/@awa/video/7234567890123456789").unwrap().vertical);
        assert_eq!(reconnaitre_lien("https://vm.tiktok.com/ZMabc123/").unwrap().id, None);
        assert!(reconnaitre_lien("https://www.instagram.com/reel/Cx1Abc_-9/").unwrap().vertical);
        assert!(!reconnaitre_lien("https://www.instagram.com/p/Cx1Abc_-9/").unwrap().vertical);
        assert_eq!(reconnaitre_lien("https://www.facebook.com/page/videos/1234567890/").unwrap().reseau, "facebook");
        assert_eq!(reconnaitre_lien("https://x.com/awa/status/1234567890123").unwrap().reseau, "x");
    }

    #[test]
    fn liens_refuses() {
        for l in [
            "http://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/watch?v=court",
            "https://exemple.com/video.mp4",
            "https://youtube.com.exemple.org/watch?v=dQw4w9WgXcQ",
            "javascript:alert(1)",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ\"><script>",
            "https://vimeo.com/abc",
        ] {
            assert_eq!(reconnaitre_lien(l), None, "{l}");
        }
    }

    #[test]
    fn mots_cles() {
        let t = extraire_tags("Fierté #Ubuntu et #éducation, #Éducation encore. Voir https://x.org/page#ancre #123 ##double");
        assert_eq!(t, vec![("ubuntu".into(), "Ubuntu".into()), ("education".into(), "éducation".into())]);
        assert_eq!(extraire_tags(&"#a ".repeat(20)).len(), 1);
    }

    #[test]
    fn identifications() {
        assert!(jeton_present("Merci @Awa_Diallo !", "Awa_Diallo"));
        assert!(jeton_present("@Awa_Diallo", "Awa_Diallo"));
        assert!(!jeton_present("Merci @Awa_Diallo2", "Awa_Diallo"));
        assert!(!jeton_present("courriel awa@Awa_Diallo", "Awa_Diallo"));
        assert!(!jeton_present("@Awa Diallo", "Awa Diallo"));
    }

    #[test]
    fn signature() {
        let (p, l) = (Uuid::new_v4(), Uuid::new_v4());
        let nom = format!("{}.jpg", Uuid::new_v4());
        let a = adresse(p, &nom, false, Some(l));
        let requete = a.split_once('?').unwrap().1;
        let v: HashMap<&str, &str> = requete.split('&').filter_map(|kv| kv.split_once('=')).collect();
        let exp: i64 = v["exp"].parse().unwrap();
        assert!(verifier_signature(p, &nom, l, exp, v["sig"]));
        assert!(!verifier_signature(p, &nom, Uuid::new_v4(), exp, v["sig"]), "un autre lecteur");
        assert!(!verifier_signature(Uuid::new_v4(), &nom, l, exp, v["sig"]), "une autre publication");
        assert!(!verifier_signature(p, &nom, l, exp + 1, v["sig"]), "échéance changée");
        assert!(!verifier_signature(p, &nom, l, 1, v["sig"]), "échue");
        assert_eq!(adresse(p, &nom, true, Some(l)), format!("/api/fil/medias/{p}/{nom}"));
        assert!(nom_sur(&nom) && !nom_sur("../etc/passwd") && !nom_sur(&format!("{}.source", Uuid::new_v4())));
    }
}
