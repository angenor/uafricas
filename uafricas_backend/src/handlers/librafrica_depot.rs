//! Librafrica, étape 4 (migration 106) : l'auteur dépose, signe, ouvre et
//! ferme ; ses co-auteurs signent par le lien reçu ; le texte sort d'ici, et
//! seulement d'ici, quand l'accès est ouvert à celui qui le demande.
//!
//! L'auteur du dépôt, l'état, les dates, l'empreinte et le texte de l'accord
//! sont fixés par le serveur. Un dépôt sans accord complet est refusé.

use actix_multipart::Multipart;
use actix_web::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use futures_util::StreamExt;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::handlers::livres::{enregistrer, generer_slug, lire_octets, lire_texte};
use crate::models::notification::creer_notification;
use crate::services::coffre::empreinte;
use crate::services::librafrica_depot::{self as regle, Choix, Signataire, Texte};
use crate::services::publication;
use crate::ApiResponse;

/// Espace des adresses signées : une signature d'une autre page n'ouvre rien ici.
const ESPACE: &str = "librafrica";
pub(crate) const PAGE: &str = "/bibliotheque/numerique";
const DEPOTS_PAR_JOUR: i64 = 10;
const COAUTEURS_MAX: usize = 10;
pub(crate) const ENVOIS_MAX: i16 = 3;
const CODES_PAR_JOUR: i64 = 5;
pub(crate) const CODE_ESSAIS: i16 = 5;
pub(crate) const CODE_MINUTES: i32 = 30;
const INVITATIONS_PAR_JOUR: i64 = 5;
const COUVERTURE_MAX: usize = 10 * 1024 * 1024;

pub(crate) fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}
pub(crate) fn invalide(m: &str) -> ApiErreur {
    ApiErreur::Validation(m.into())
}
pub(crate) fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
pub(crate) fn borne(valeur: &str, max: usize, message: &str) -> Result<Option<String>, ApiErreur> {
    let v = ligne(valeur);
    if v.chars().count() > max { Err(invalide(message)) } else { Ok((!v.is_empty()).then_some(v)) }
}
fn aleatoire() -> String {
    let octets: [u8; 32] = rand::thread_rng().r#gen();
    octets.iter().map(|b| format!("{b:02x}")).collect()
}

// ── L'accord ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct AccordDemande {
    langue: Option<String>,
    ensemble: Option<bool>,
    commandee: Option<bool>,
}

/// `GET /api/librafrica/accord` : le texte à lire avant de signer.
pub async fn accord(q: web::Query<AccordDemande>) -> HttpResponse {
    let qui = if q.ensemble == Some(true) { Signataire::Ensemble } else { Signataire::Seul };
    ok(regle::texte(q.langue.as_deref().unwrap_or("fr"), qui, q.commandee == Some(true)))
}

/// Ce qui est gardé et montré : le texte lu, le travail et les choix, en lettres.
fn accord_garde(t: Texte, auteurs: &str, titre: &str, annee: Option<i16>, choix: &Choix) -> Value {
    let en = t.langue == "en";
    let mut tableau = vec![
        (if en { "Author" } else { "Auteur" }, auteurs.to_string()),
        (if en { "Work" } else { "Travail" }, [Some(titre.to_string()), annee.map(|a| a.to_string())].into_iter().flatten().collect::<Vec<_>>().join(", ")),
    ];
    tableau.extend(choix.en_lettres(t.langue));
    json!({ "texte": t, "tableau": tableau, "choix": { "ouvert_a": choix.ouvert_a, "ouvert_le": choix.ouvert_le, "telechargement": choix.telechargement, "usages": choix.usages } })
}

fn accord_html(accord: &Value, nom: &str, le: DateTime<Utc>, pied: &str) -> String {
    let en = accord["texte"]["langue"] == "en";
    let d = |fr: &'static str, a: &'static str| if en { a } else { fr };
    let liste = |cle: &str| {
        accord["texte"][cle].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|x| format!("<li>{}</li>", echapper(x))).collect::<String>()
    };
    let tableau: String = accord["tableau"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| format!("<p><strong>{}</strong> : {}</p>", echapper(x[0].as_str().unwrap_or("")), echapper(x[1].as_str().unwrap_or(""))))
        .collect();
    format!(
        "<h1>{}</h1><p>{}</p>{tableau}<h2>{}</h2><ol>{}</ol><h2>{}</h2><ul>{}</ul><p>{} <strong>{}</strong>, {} UTC</p>{pied}",
        echapper(accord["texte"]["titre"].as_str().unwrap_or("")),
        echapper(accord["texte"]["sous_titre"].as_str().unwrap_or("")),
        d("Ce que je déclare", "What I declare"),
        liste("clauses"),
        d("Ce qui me protège", "What protects me"),
        liste("protections"),
        d("Signé par", "Signed by"),
        echapper(nom),
        le.format("%d/%m/%Y %H:%M"),
    )
}

pub(crate) fn page(smtp: &SmtpConfig, requete: &str) -> String {
    format!("{}{PAGE}?{requete}", smtp.frontend_url.trim_end_matches('/'))
}

/// Un courriel qui part après la réponse ; un échec est journalisé, sans adresse.
pub(crate) fn envoyer_plus_tard(smtp: &SmtpConfig, vers: String, sujet: String, html: String) {
    let smtp = smtp.clone();
    actix_web::rt::spawn(async move {
        if let Err(e) = crate::email::envoyer_html(&smtp, &vers, &sujet, html).await {
            log::error!("Librafrica : courriel non envoyé ({sujet}) : {e}");
        }
    });
}

// ── Déposer ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct Signature {
    nom: String,
    courriel: String,
    accord: bool,
    /// Le texte que l'auteur a lu ; une version dépassée est refusée.
    version: String,
    langue: String,
    #[serde(default)]
    coauteurs: Vec<String>,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Resume {
    probleme: String,
    trouve: String,
    en_faire: String,
    limite: String,
    metiers: Vec<MetierRecu>,
}
#[derive(Deserialize)]
struct MetierRecu {
    metier: String,
    texte: String,
}

#[derive(Deserialize)]
struct Donnees {
    /// La fiche reprise par son auteur (« C'est mon travail ») ; vide pour un dépôt neuf.
    #[serde(default)]
    livre: Option<Uuid>,
    /// « seul » ou « ensemble » : personne d'autre que l'auteur ne dépose.
    qui: String,
    sorte: String,
    #[serde(default)]
    lien: String,
    #[serde(default)]
    ou_consulter: String,
    titre: String,
    auteurs: String,
    annee: Option<i16>,
    r#type: String,
    #[serde(default)]
    commandee_par: String,
    pays: String,
    #[serde(default)]
    lieu: String,
    domaine: String,
    #[serde(default)]
    domaine_libre: String,
    #[serde(default)]
    echelle: String,
    #[serde(default)]
    garde_a: String,
    #[serde(default)]
    a_propos: String,
    #[serde(flatten)]
    resume: Resume,
    #[serde(flatten)]
    choix: Choix,
    #[serde(flatten)]
    signature: Signature,
}

/// Trois phrases ou aucune.
struct ResumePropre {
    phrases: Option<[String; 3]>,
    limite: Option<String>,
    metiers: Vec<(String, String)>,
}
fn resume_propre(r: &Resume) -> Result<ResumePropre, ApiErreur> {
    let long = "Chaque réponse tient en 260 caractères.";
    let p = [borne(&r.probleme, 260, long)?, borne(&r.trouve, 260, long)?, borne(&r.en_faire, 260, long)?];
    let remplies = p.iter().flatten().count();
    if remplies != 0 && (remplies != 3 || p.iter().flatten().any(|x| x.chars().count() < 10)) {
        return Err(invalide("Le résumé demande trois phrases. Vous pouvez aussi le laisser vide."));
    }
    let mut metiers: Vec<(String, String)> = Vec::new();
    for m in r.metiers.iter().take(20) {
        if let Some(texte) = borne(&m.texte, 260, long)? {
            if !metiers.iter().any(|(k, _)| *k == m.metier) {
                metiers.push((m.metier.clone(), texte));
            }
        }
    }
    let [a, b, c] = p;
    Ok(ResumePropre { phrases: a.zip(b).zip(c).map(|((a, b), c)| [a, b, c]), limite: borne(&r.limite, 260, long)?, metiers })
}

/// Le métier inconnu est refusé par la clé étrangère : on le dit avant.
async fn poser_metiers(cx: &mut PgConnection, livre: Uuid, metiers: &[(String, String)]) -> Result<(), ApiErreur> {
    sqlx::query("DELETE FROM media_content.livre_ligne_metier WHERE livre_id = $1 AND ecrite_par IS NULL").bind(livre).execute(&mut *cx).await?;
    for (metier, texte) in metiers {
        sqlx::query(
            "INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte)
             SELECT $1, cle, $3 FROM media_content.librafrica_metier WHERE cle = $2 ON CONFLICT DO NOTHING",
        )
        .bind(livre)
        .bind(metier)
        .bind(texte)
        .execute(&mut *cx)
        .await?;
    }
    Ok(())
}

struct Signe {
    nom: String,
    courriel: String,
    coauteurs: Vec<String>,
}

/// Sans accord complet, rien n'est accepté.
fn signature_propre(s: &Signature, ensemble: bool) -> Result<Signe, ApiErreur> {
    if !s.accord {
        return Err(invalide("Cochez votre accord."));
    }
    if s.version != regle::VERSION_ACCORD {
        return Err(ApiErreur::Conflit("Le texte de l’accord a changé. Rechargez la page pour lire le nouveau.".into()));
    }
    let nom = borne(&s.nom, 160, "Ce nom est trop long.")?.filter(|n| n.chars().count() >= 3).ok_or_else(|| invalide("Écrivez votre nom complet."))?;
    let courriel = s.courriel.trim().to_lowercase();
    if !regle::courriel_plausible(&courriel) {
        return Err(invalide("Donnez votre courriel."));
    }
    let coauteurs = if ensemble { regle::courriels(&s.coauteurs, COAUTEURS_MAX).map_err(invalide)? } else { vec![] };
    let coauteurs: Vec<String> = coauteurs.into_iter().filter(|c| *c != courriel).collect();
    if ensemble && coauteurs.is_empty() {
        return Err(invalide("Donnez le courriel de vos co-auteurs."));
    }
    Ok(Signe { nom, courriel, coauteurs })
}

struct Pose {
    depot: Uuid,
    numero: String,
    /// Courriel et jeton de chaque co-auteur à inviter.
    invites: Vec<(String, String)>,
    confirme: bool,
}

/// Écrit l'accord signé et prépare les invitations. Le courriel du compte est
/// déjà vérifié ; un courriel confirmé pour ce même titre le reste.
async fn poser_accord(
    cx: &mut PgConnection, livre: Uuid, membre: Uuid, s: &Signe, ensemble: bool, empreinte_texte: &str, langue: &str, garde: &Value,
) -> Result<Pose, ApiErreur> {
    let confirme: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM iam.utilisateur WHERE id = $1 AND email_verifie AND LOWER(email) = $2)
             OR EXISTS (SELECT 1 FROM media_content.librafrica_depot
                         WHERE livre_id = $3 AND membre_id = $1 AND courriel = $2 AND courriel_confirme_le IS NOT NULL)",
    )
    .bind(membre)
    .bind(&s.courriel)
    .bind(livre)
    .fetch_one(&mut *cx)
    .await?;
    sqlx::query("UPDATE media_content.librafrica_depot SET remplace_le = NOW() WHERE livre_id = $1 AND remplace_le IS NULL")
        .bind(livre)
        .execute(&mut *cx)
        .await?;
    // Un numéro ne dit ni combien il y a de dépôts, ni quand les autres ont signé.
    let mut pose = None;
    for _ in 0..8 {
        let numero = format!("LBR-{}-{:06}", Utc::now().year(), rand::thread_rng().gen_range(0..1_000_000));
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO media_content.librafrica_depot
                    (livre_id, membre_id, numero, qui, nom_signe, courriel, courriel_confirme_le, empreinte, version, accord)
             VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $7 THEN NOW() END, $8, $9, $10)
             ON CONFLICT (numero) DO NOTHING RETURNING id",
        )
        .bind(livre)
        .bind(membre)
        .bind(&numero)
        .bind(if ensemble { "ensemble" } else { "seul" })
        .bind(&s.nom)
        .bind(&s.courriel)
        .bind(confirme)
        .bind(empreinte_texte)
        .bind(regle::VERSION_ACCORD)
        .bind(garde)
        .fetch_optional(&mut *cx)
        .await?;
        if let Some(id) = id {
            pose = Some((id, numero));
            break;
        }
    }
    let (depot, numero) = pose.ok_or_else(|| ApiErreur::BaseDeDonnees("Aucun numéro de dépôt libre".into()))?;
    let mut invites = Vec::new();
    for c in &s.coauteurs {
        let jeton = aleatoire();
        sqlx::query("INSERT INTO media_content.librafrica_coauteur (depot_id, courriel, jeton_hash) VALUES ($1, $2, $3)")
            .bind(depot)
            .bind(c)
            .bind(empreinte(jeton.as_bytes()))
            .execute(&mut *cx)
            .await?;
        invites.push((c.clone(), jeton));
    }
    log::info!("Librafrica : accord {numero} signé pour {livre} ({langue})");
    Ok(Pose { depot, numero, invites, confirme })
}

/// Après la validation en base : la copie de l'auteur, les invitations, le code.
async fn courriels_du_depot(pool: &PgPool, smtp: &SmtpConfig, p: &Pose, s: &Signe, titre: &str, garde: &Value, empreinte_texte: &str) -> bool {
    let en = garde["texte"]["langue"] == "en";
    let pied = format!(
        "<p>{} {} · {} {empreinte_texte}</p>",
        if en { "Deposit" } else { "Dépôt" }, p.numero, if en { "Fingerprint" } else { "Empreinte" },
    );
    envoyer_plus_tard(
        smtp, s.courriel.clone(),
        format!("{} {}", if en { "Your Librafrica agreement," } else { "Votre accord Librafrica," }, p.numero),
        accord_html(garde, &s.nom, Utc::now(), &pied),
    );
    for (c, jeton) in &p.invites {
        inviter_coauteur(smtp, c, jeton, &s.nom, titre, en);
    }
    p.confirme || envoyer_code(pool, smtp, p.depot, &s.courriel, en).await.is_ok()
}

fn inviter_coauteur(smtp: &SmtpConfig, vers: &str, jeton: &str, auteur: &str, titre: &str, en: bool) {
    let lien = page(smtp, &format!("signer={jeton}"));
    let (auteur, titre) = (echapper(auteur), echapper(titre));
    let (sujet, html) = if en {
        (
            "Your consent for a shared work",
            format!("<p>Hello,</p><p>{auteur} wants to share on Librafrica, the AfricanS digital library, a work you wrote together: <strong>{titre}</strong>.</p><p>The text stays closed until you have said yes.</p><p><a href=\"{lien}\">Read the agreement and answer</a></p><p>This link is yours alone: do not forward it. If you are not an author of this work, answer no.</p><p>The AfricanS team</p>"),
        )
    } else {
        (
            "Votre accord pour un travail commun",
            format!("<p>Bonjour,</p><p>{auteur} veut partager sur Librafrica, la bibliothèque numérique d’AfricanS, un travail que vous avez écrit ensemble : <strong>{titre}</strong>.</p><p>Le texte reste fermé tant que vous n’avez pas dit oui.</p><p><a href=\"{lien}\">Lire l’accord et répondre</a></p><p>Ce lien est pour vous seul : ne le transmettez pas. Si vous n’êtes pas auteur de ce travail, répondez non.</p><p>L’équipe AfricanS</p>"),
        )
    };
    envoyer_plus_tard(smtp, vers.to_string(), sujet.into(), html);
}

/// `POST /api/librafrica/depots` (multipart : `donnees` en JSON, `fichier`, `couverture`).
pub async fn deposer(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, upload_dir: web::Data<String>, req: HttpRequest, mut payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    // Avant de lire le moindre octet de l'envoi.
    let membre = membre_actif(pool.get_ref(), &req).await?;
    let recents: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.librafrica_depot WHERE membre_id = $1 AND signe_le > NOW() - INTERVAL '24 hours'",
    )
    .bind(membre)
    .fetch_one(pool.get_ref())
    .await?;
    if recents >= DEPOTS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup déposé aujourd’hui. Réessayez demain.".into()));
    }

    let (mut donnees, mut fichier, mut couverture): (String, Option<Vec<u8>>, Option<Vec<u8>>) = Default::default();
    while let Some(champ) = payload.next().await {
        let mut champ = champ.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
        let nom = champ.content_disposition().and_then(|c| c.get_name().map(str::to_string)).unwrap_or_default();
        match nom.as_str() {
            "donnees" => donnees = lire_texte(&mut champ).await?,
            "fichier" => fichier = Some(lire_octets(&mut champ, regle::FICHIER_MAX, "Ce fichier dépasse 50 Mo.").await?),
            "couverture" => couverture = Some(lire_octets(&mut champ, COUVERTURE_MAX, "L’image de couverture dépasse 10 Mo.").await?),
            _ => return Err(invalide("Envoi illisible.")),
        }
    }
    let d: Donnees = serde_json::from_str(&donnees).map_err(|_| invalide("Envoi illisible."))?;
    // Reprendre une fiche : seulement celle dont ce membre a donné le code, et une seule fois.
    let ancien_document: Option<String> = match d.livre {
        None => None,
        Some(l) => sqlx::query_scalar::<_, Option<String>>(
            "SELECT document_pdf_url FROM media_content.livre l
              WHERE id = $1 AND cree_par = $2 AND auteur_reconnu_le IS NOT NULL AND deleted_at IS NULL
                AND NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.livre_id = l.id)",
        )
        .bind(l)
        .bind(membre)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette fiche n’est pas à reprendre.".into()))?,
    };

    // 1. Le document
    let ensemble = match d.qui.as_str() {
        "seul" => false,
        "ensemble" => true,
        _ => return Err(invalide("Seul l’auteur peut déposer son travail.")),
    };
    let fichier = fichier.filter(|f: &Vec<u8>| !f.is_empty());
    let long = "Un texte est trop long.";
    let (format, lien, depot_papier) = match d.sorte.as_str() {
        "fichier" => {
            let f = fichier.as_deref().ok_or_else(|| invalide("Ajoutez votre fichier."))?;
            let format = regle::reconnaitre(f).ok_or_else(|| {
                invalide("Ce fichier ne se lit pas ici. Choisissez un PDF, un document Word, un livre EPUB, une photo ou un son.")
            })?;
            (Some(format), None, None)
        }
        "lien" => {
            let l = d.lien.trim();
            // La colonne n'accepte que https ; un lien d'avant ouvre aussi en https le plus souvent.
            let l = l.strip_prefix("http://").map(|r| format!("https://{r}")).unwrap_or_else(|| l.to_string());
            let hote = l.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next()).unwrap_or("");
            if l.len() > 500 || l.contains(char::is_whitespace) || !hote.contains('.') || hote.contains('@') {
                return Err(invalide("Donnez l’adresse du document."));
            }
            (None, Some(l), None)
        }
        "papier" => (None, None, Some(borne(&d.ou_consulter, 200, long)?.ok_or_else(|| invalide("Dites où on peut le consulter."))?)),
        _ => return Err(invalide("Ajoutez votre fichier.")),
    };
    let titre = borne(&d.titre, 500, "Ce titre est trop long.")?.ok_or_else(|| invalide("Il manque le titre."))?;
    let auteurs = borne(&d.auteurs, 300, long)?.ok_or_else(|| invalide("Il manque le nom de l’auteur."))?;
    if d.annee.is_some_and(|a| !(1000..=Utc::now().year() + 1).contains(&i32::from(a))) {
        return Err(invalide("Vérifiez l’année."));
    }
    let famille: String = sqlx::query_scalar("SELECT famille FROM media_content.librafrica_type WHERE cle = $1")
        .bind(&d.r#type)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| invalide("Choisissez le genre du document."))?;
    let commandee = famille == "commande";
    let commandee_par = if commandee {
        Some(borne(&d.commandee_par, 200, long)?.ok_or_else(|| invalide("Dites qui a commandé l’étude."))?)
    } else {
        None
    };

    // 2. Le pays et le sujet
    let pays = d.pays.trim().to_uppercase();
    let (pays_connu, domaine_connu): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM media_content.librafrica_territoire WHERE code = $1),
                EXISTS (SELECT 1 FROM media_content.librafrica_domaine WHERE cle = $2)",
    )
    .bind(&pays)
    .bind(&d.domaine)
    .fetch_one(pool.get_ref())
    .await?;
    if !pays_connu {
        return Err(invalide("Choisissez un pays."));
    }
    if !domaine_connu {
        return Err(invalide("Choisissez un sujet."));
    }
    let domaine_libre = if d.domaine == "autre" {
        Some(borne(&d.domaine_libre, 80, long)?.ok_or_else(|| invalide("Dites quel sujet."))?)
    } else {
        None
    };
    let echelle = match d.echelle.as_str() {
        "" => None,
        e @ ("plusieurs" | "pays" | "region" | "ville") => Some(e),
        _ => return Err(invalide("Envoi illisible.")),
    };
    let lieu = borne(&d.lieu, 120, long)?;
    let garde_a = borne(&d.garde_a, 120, long)?;
    let a_propos = paragraphe(&d.a_propos);
    if a_propos.chars().count() > 1500 {
        return Err(invalide(long));
    }
    let resume = resume_propre(&d.resume)?;

    // 3. L'accord
    let signe = signature_propre(&d.signature, ensemble)?;
    let papier = depot_papier.is_some();
    let choix = d.choix.controler(papier, &signe.courriel).map_err(invalide)?;

    // L'empreinte est celle du fichier que l'auteur garde chez lui ; sans
    // fichier, celle de ce qu'il a déclaré.
    let empreinte_texte = match &fichier {
        Some(f) if format.is_some() => empreinte(f),
        _ => empreinte(format!("{titre}\n{auteurs}\n{:?}\n{}", d.annee, lien.as_deref().or(depot_papier.as_deref()).unwrap_or("")).as_bytes()),
    };
    let langue = regle::langue(&d.signature.langue);
    let qui = if ensemble { Signataire::Ensemble } else { Signataire::Seul };
    let garde = accord_garde(regle::texte(langue, qui, commandee), &auteurs, &titre, d.annee, &choix);

    let couverture = match couverture.filter(|c: &Vec<u8>| !c.is_empty()) {
        Some(octets) => Some(
            web::block(move || crate::services::image_validation::photo_et_vignette(&octets))
                .await
                .map_err(|e| ApiErreur::Upload(format!("Traitement de l'image interrompu : {e}")))?
                .map_err(|e| ApiErreur::Upload(e.message()))?
                .0,
        ),
        None => None,
    };
    let nom_fichier = match (format, fichier) {
        (Some(f), Some(octets)) => Some(
            web::block(move || regle::ranger(&octets, f))
                .await
                .map_err(|e| ApiErreur::Upload(format!("Écriture interrompue : {e}")))?
                .map_err(ApiErreur::Upload)?,
        ),
        _ => None,
    };

    let id = d.livre.unwrap_or_else(Uuid::new_v4);
    let nom_couverture = Uuid::new_v4();
    let ecrit = async {
        let image = match couverture {
            Some(o) => Some(enregistrer(upload_dir.get_ref(), "couvertures", &format!("{nom_couverture}.jpg"), o).await?),
            None => None,
        };
        let base: String = generer_slug(&titre).chars().take(500).collect();
        let slug = format!("{base}-{}", &id.simple().to_string()[..8]);
        let forme = format.map(|f| f.forme).unwrap_or(if papier { "papier" } else { "html" });
        let mut tx = pool.begin().await?;
        let [probleme, trouve, en_faire] = resume.phrases.map(|p| p.map(Some)).unwrap_or_default();
        // Sans année, pas de cote : elle ne s'invente pas.
        let ecrites = sqlx::query(
            "INSERT INTO media_content.livre
                (id, titre, titre_court, slug, description, image_couverture_url, type_document, type_cle, acces, info_auteur,
                 rapport_auteur, acceptation_diffusion, etat, cree_par, origine, auteur_accord_le,
                 auteurs, annee, domaine_cle, domaine_libre, forme, echelle, lieu, garde_a, depot, lien, commandee_par,
                 probleme, trouve, en_faire, limite, fichier, fichier_mime, ouvert_a, ouvert_le, telechargement, usages, cote)
             VALUES ($1, $2, $3, $4, '', $5, $6, $7, 'lecture_seule', $8, $9, TRUE, 'publie', $10, 'auteur', NOW(),
                     $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31,
                     CASE WHEN $12::SMALLINT IS NOT NULL THEN media_content.librafrica_cote($32, $7, $13, $11, $12::INTEGER) END)
             ON CONFLICT (id) DO UPDATE SET
                titre = EXCLUDED.titre, titre_court = COALESCE(livre.titre_court, EXCLUDED.titre_court), slug = COALESCE(livre.slug, EXCLUDED.slug),
                image_couverture_url = COALESCE(EXCLUDED.image_couverture_url, livre.image_couverture_url), document_pdf_url = NULL,
                type_document = EXCLUDED.type_document, type_cle = EXCLUDED.type_cle, info_auteur = EXCLUDED.info_auteur,
                rapport_auteur = EXCLUDED.rapport_auteur, acceptation_diffusion = TRUE, etat = 'publie', origine = 'auteur', auteur_accord_le = NOW(),
                auteurs = EXCLUDED.auteurs, annee = EXCLUDED.annee, domaine_cle = EXCLUDED.domaine_cle, domaine_libre = EXCLUDED.domaine_libre,
                forme = EXCLUDED.forme, echelle = EXCLUDED.echelle, lieu = EXCLUDED.lieu, garde_a = EXCLUDED.garde_a, depot = EXCLUDED.depot,
                lien = EXCLUDED.lien, commandee_par = EXCLUDED.commandee_par, probleme = EXCLUDED.probleme, trouve = EXCLUDED.trouve,
                en_faire = EXCLUDED.en_faire, limite = EXCLUDED.limite, fichier = EXCLUDED.fichier, fichier_mime = EXCLUDED.fichier_mime,
                ouvert_a = EXCLUDED.ouvert_a, ouvert_le = EXCLUDED.ouvert_le, telechargement = EXCLUDED.telechargement, usages = EXCLUDED.usages,
                cote = COALESCE(livre.cote, EXCLUDED.cote), updated_at = NOW()
              WHERE livre.cree_par = EXCLUDED.cree_par AND livre.auteur_reconnu_le IS NOT NULL AND livre.deleted_at IS NULL
                AND NOT EXISTS (SELECT 1 FROM media_content.librafrica_depot x WHERE x.livre_id = livre.id)",
        )
        .bind(id)
        .bind(&titre)
        .bind((titre.chars().count() <= 120).then_some(&titre))
        .bind(&slug)
        .bind(&image)
        .bind(regle::ancien_type(&d.r#type, &famille))
        .bind(&d.r#type)
        .bind(&a_propos)
        .bind(if ensemble { "Co-auteur" } else { "Auteur" })
        .bind(membre)
        .bind(&auteurs)
        .bind(d.annee)
        .bind(&d.domaine)
        .bind(&domaine_libre)
        .bind(forme)
        .bind(echelle)
        .bind(&lieu)
        .bind(&garde_a)
        .bind(&depot_papier)
        .bind(&lien)
        .bind(&commandee_par)
        .bind(probleme)
        .bind(trouve)
        .bind(en_faire)
        .bind(&resume.limite)
        .bind(&nom_fichier)
        .bind(format.map(|f| f.mime))
        .bind(&choix.ouvert_a)
        .bind(choix.ouvert_le)
        .bind(&choix.telechargement)
        .bind(&choix.usages)
        .bind(&pays)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if ecrites == 0 {
            return Err(ApiErreur::NonTrouve("Cette fiche n’est pas à reprendre.".into()));
        }
        // Le pays de l'auteur passe devant ; ceux que la fiche citait déjà restent.
        sqlx::query("UPDATE media_content.livre_territoire SET rang = rang + 1 WHERE livre_id = $1 AND code <> $2").bind(id).bind(&pays).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO media_content.livre_territoire (livre_id, code) VALUES ($1, $2) ON CONFLICT (livre_id, code) DO UPDATE SET rang = 0")
            .bind(id)
            .bind(&pays)
            .execute(&mut *tx)
            .await?;
        poser_metiers(&mut tx, id, &resume.metiers).await?;
        poser_lecteurs(&mut tx, id, &choix.lecteurs).await?;
        let pose = poser_accord(&mut tx, id, membre, &signe, ensemble, &empreinte_texte, langue, &garde).await?;
        tx.commit().await?;
        Ok::<Pose, ApiErreur>(pose)
    }
    .await;
    let pose = match ecrit {
        Ok(p) => p,
        Err(e) => {
            // Rien en base : aucun fichier ne doit rester.
            if let Some(n) = &nom_fichier {
                regle::effacer(n);
            }
            let _ = std::fs::remove_file(std::path::Path::new(upload_dir.get_ref()).join("couvertures").join(format!("{nom_couverture}.jpg")));
            return Err(e);
        }
    };
    crate::handlers::librafrica_usages::effacer_public(pool.get_ref(), upload_dir.get_ref(), ancien_document.as_deref()).await;
    let code_parti = courriels_du_depot(pool.get_ref(), &smtp, &pose, &signe, &titre, &garde, &empreinte_texte).await;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(json!({ "numero": pose.numero, "code_parti": code_parti })),
        error: None,
    }))
}

async fn poser_lecteurs(cx: &mut PgConnection, livre: Uuid, lecteurs: &[String]) -> Result<(), ApiErreur> {
    sqlx::query("DELETE FROM media_content.librafrica_lecteur WHERE livre_id = $1").bind(livre).execute(&mut *cx).await?;
    sqlx::query("INSERT INTO media_content.librafrica_lecteur (livre_id, courriel) SELECT $1, UNNEST($2::TEXT[]) ON CONFLICT DO NOTHING")
        .bind(livre)
        .bind(lecteurs)
        .execute(&mut *cx)
        .await?;
    Ok(())
}

// ── Mon dépôt : la preuve, le code, les choix, le résumé ────────────────────

#[derive(FromRow)]
struct Depot {
    id: Uuid,
    livre_id: Uuid,
    numero: String,
    qui: String,
    nom_signe: String,
    courriel: String,
    courriel_confirme_le: Option<DateTime<Utc>>,
    empreinte: String,
    accord: Value,
    signe_le: DateTime<Utc>,
    remplace_le: Option<DateTime<Utc>>,
    slug: Option<String>,
    cote: Option<String>,
    titre: String,
    auteurs: Option<String>,
    annee: Option<i16>,
    forme: Option<String>,
    famille_cle: Option<String>,
    ouvert_a: Option<String>,
    ouvert_le: Option<NaiveDate>,
    telechargement: String,
    usages: Vec<String>,
    probleme: Option<String>,
    trouve: Option<String>,
    en_faire: Option<String>,
    limite: Option<String>,
    etat: String,
    en_regle: bool,
}

/// Le dépôt de ce membre, retiré ou non. Celui d'un autre n'existe pas.
async fn mien(pool: &PgPool, req: &HttpRequest, numero: &str) -> Result<(Uuid, Depot), ApiErreur> {
    let membre = membre_actif(pool, req).await?;
    let d = sqlx::query_as(
        "SELECT d.id, d.livre_id, d.numero, d.qui, d.nom_signe, d.courriel, d.courriel_confirme_le, d.empreinte::TEXT, d.accord,
                d.signe_le, d.remplace_le, l.slug, l.cote, l.titre, l.auteurs, l.annee, l.forme, l.famille_cle, l.ouvert_a, l.ouvert_le,
                l.telechargement, l.usages, l.probleme, l.trouve, l.en_faire, l.limite, l.etat::TEXT AS etat,
                media_content.librafrica_en_regle(l.id) AS en_regle
           FROM media_content.librafrica_depot d JOIN media_content.livre l ON l.id = d.livre_id
          WHERE d.numero = $1 AND d.membre_id = $2",
    )
    .bind(numero.trim().to_uppercase())
    .bind(membre)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ce dépôt n’existe pas.".into()))?;
    Ok((membre, d))
}

/// Agir sur un dépôt : il doit être le dernier signé, et le titre toujours là.
fn vivant(d: &Depot) -> Result<(), ApiErreur> {
    if d.remplace_le.is_some() || d.etat == "supprime" {
        return Err(ApiErreur::Conflit("Cet accord a été remplacé ou retiré.".into()));
    }
    Ok(())
}

/// `GET /api/librafrica/depots/{numero}` : la preuve, pour l'auteur seul.
pub async fn depot(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let (_, d) = mien(pool.get_ref(), &req, &chemin).await?;
    let coauteurs: Vec<(Uuid, String, Option<String>, Option<String>, i16)> = sqlx::query_as(
        "SELECT id, courriel, reponse, nom_signe, envois FROM media_content.librafrica_coauteur WHERE depot_id = $1 ORDER BY courriel",
    )
    .bind(d.id)
    .fetch_all(pool.get_ref())
    .await?;
    let lecteurs: Vec<String> = sqlx::query_scalar("SELECT courriel FROM media_content.librafrica_lecteur WHERE livre_id = $1 ORDER BY courriel")
        .bind(d.livre_id)
        .fetch_all(pool.get_ref())
        .await?;
    let metiers: Vec<(String, String)> =
        sqlx::query_as("SELECT metier, texte FROM media_content.livre_ligne_metier WHERE livre_id = $1 AND ecrite_par IS NULL ORDER BY metier")
            .bind(d.livre_id)
            .fetch_all(pool.get_ref())
            .await?;
    let reference = d.cote.as_ref().map(|c| c.replace(' ', "-")).or(d.slug.clone()).unwrap_or_else(|| d.livre_id.to_string());
    Ok(ok(json!({
        "numero": d.numero, "signe_le": d.signe_le, "empreinte": d.empreinte, "nom": d.nom_signe, "courriel": d.courriel,
        "courriel_confirme": d.courriel_confirme_le.is_some(), "accord": d.accord, "qui": d.qui,
        "remplace": d.remplace_le.is_some(), "retire": d.etat == "supprime", "en_ligne": d.etat == "publie", "en_regle": d.en_regle,
        "livre_id": d.livre_id, "ref": reference, "titre": d.titre, "papier": d.forme.as_deref() == Some("papier"),
        "forme": d.forme, "commandee": d.famille_cle.as_deref() == Some("commande"),
        "coauteurs": coauteurs.into_iter().map(|(id, courriel, reponse, nom, envois)| json!({
            "id": id, "courriel": courriel, "reponse": reponse, "nom": nom, "renvoi": reponse.is_none() && envois < ENVOIS_MAX,
        })).collect::<Vec<_>>(),
        "choix": { "ouvert_a": d.ouvert_a, "ouvert_le": d.ouvert_le, "telechargement": d.telechargement, "usages": d.usages, "lecteurs": lecteurs },
        "resume": {
            "probleme": d.probleme, "trouve": d.trouve, "en_faire": d.en_faire, "limite": d.limite,
            "metiers": metiers.into_iter().map(|(metier, texte)| json!({ "metier": metier, "texte": texte })).collect::<Vec<_>>(),
        },
    })))
}

async fn envoyer_code(pool: &PgPool, smtp: &SmtpConfig, depot: Uuid, courriel: &str, en: bool) -> Result<(), ApiErreur> {
    let id = Uuid::new_v4();
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT 1 FROM media_content.librafrica_depot WHERE id = $1 FOR UPDATE").bind(depot).execute(&mut *tx).await?;
    let envois: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.librafrica_code c JOIN media_content.librafrica_depot d ON d.id = c.depot_id
          WHERE d.membre_id = (SELECT membre_id FROM media_content.librafrica_depot WHERE id = $1)
            AND c.created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(depot)
    .fetch_one(&mut *tx)
    .await?;
    if envois >= CODES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Trop de codes ont été envoyés aujourd’hui. Réessayez demain.".into()));
    }
    sqlx::query(
        "INSERT INTO media_content.librafrica_code (id, depot_id, code_hash, expire_at) VALUES ($1, $2, $3, NOW() + make_interval(mins => $4))",
    )
    .bind(id)
    .bind(depot)
    .bind(empreinte(format!("{id}{code}").as_bytes()))
    .bind(CODE_MINUTES)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let (sujet, html) = if en {
        ("Your Librafrica code", format!("<p>Hello,</p><p>Your code to confirm this address: <strong style=\"font-size:22px\">{code}</strong></p><p>It is valid for {CODE_MINUTES} minutes. If you did not deposit anything on Librafrica, ignore this message.</p><p>The AfricanS team</p>"))
    } else {
        ("Votre code Librafrica", format!("<p>Bonjour,</p><p>Votre code pour confirmer cette adresse : <strong style=\"font-size:22px\">{code}</strong></p><p>Il est valable {CODE_MINUTES} minutes. Si vous n’avez rien déposé sur Librafrica, ignorez ce message.</p><p>L’équipe AfricanS</p>"))
    };
    crate::email::envoyer_html(smtp, courriel, sujet, html).await.map_err(|e| {
        log::error!("Librafrica : code non envoyé : {e}");
        ApiErreur::BaseDeDonnees("Le courriel n’est pas parti. Réessayez.".into())
    })
}

/// `POST /api/librafrica/depots/{numero}/code` : un nouveau code.
pub async fn renvoyer_code(pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let (_, d) = mien(pool.get_ref(), &req, &chemin).await?;
    vivant(&d)?;
    if d.courriel_confirme_le.is_none() {
        envoyer_code(pool.get_ref(), &smtp, d.id, &d.courriel, d.accord["texte"]["langue"] == "en").await?;
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct Code {
    code: String,
}

/// `POST /api/librafrica/depots/{numero}/confirmer`
pub async fn confirmer(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<String>, corps: web::Json<Code>) -> Result<HttpResponse, ApiErreur> {
    let (_, d) = mien(pool.get_ref(), &req, &chemin).await?;
    vivant(&d)?;
    // L'essai est compté avant de comparer : des envois simultanés n'en gagnent aucun.
    let (id, attendu): (Uuid, String) = sqlx::query_as(
        "UPDATE media_content.librafrica_code SET essais = essais + 1
          WHERE id = (SELECT id FROM media_content.librafrica_code WHERE depot_id = $1 ORDER BY created_at DESC LIMIT 1)
            AND expire_at > NOW() AND essais < $2
         RETURNING id, code_hash::TEXT",
    )
    .bind(d.id)
    .bind(CODE_ESSAIS)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| invalide("Ce code n’est plus valable. Demandez-en un autre."))?;
    if empreinte(format!("{id}{}", corps.code.trim()).as_bytes()) != attendu {
        return Err(invalide("Ce code n’est pas le bon."));
    }
    sqlx::query("UPDATE media_content.librafrica_depot SET courriel_confirme_le = COALESCE(courriel_confirme_le, NOW()) WHERE id = $1")
        .bind(d.id)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct NouveauxChoix {
    #[serde(flatten)]
    choix: Choix,
    #[serde(flatten)]
    signature: Signature,
}

/// `PUT /api/librafrica/depots/{numero}/choix` : changer ses choix, c'est signer
/// un nouvel accord. Les co-auteurs signent de nouveau : ils avaient dit oui à autre chose.
pub async fn changer_choix(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<String>, corps: web::Json<NouveauxChoix>,
) -> Result<HttpResponse, ApiErreur> {
    let (membre, d) = mien(pool.get_ref(), &req, &chemin).await?;
    vivant(&d)?;
    let ensemble = d.qui == "ensemble";
    let NouveauxChoix { choix, mut signature } = corps.into_inner();
    if ensemble {
        // Les co-auteurs ne changent pas ici : en ôter un ouvrirait le texte sans lui.
        signature.coauteurs = sqlx::query_scalar("SELECT courriel FROM media_content.librafrica_coauteur WHERE depot_id = $1")
            .bind(d.id)
            .fetch_all(pool.get_ref())
            .await?;
        signature.courriel = d.courriel.clone();
    }
    let signe = signature_propre(&signature, ensemble)?;
    let choix = choix.controler(d.forme.as_deref() == Some("papier"), &signe.courriel).map_err(invalide)?;
    let langue = regle::langue(&signature.langue);
    let qui = if ensemble { Signataire::Ensemble } else { Signataire::Seul };
    let commandee = d.famille_cle.as_deref() == Some("commande");
    let garde = accord_garde(regle::texte(langue, qui, commandee), d.auteurs.as_deref().unwrap_or(""), &d.titre, d.annee, &choix);

    let mut tx = pool.begin().await?;
    // Deux envois à la fois : le second trouve l'accord déjà remplacé.
    let courant: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM media_content.librafrica_depot WHERE id = $1 AND remplace_le IS NULL FOR UPDATE").bind(d.id).fetch_optional(&mut *tx).await?;
    if courant.is_none() {
        return Err(ApiErreur::Conflit("Cet accord a été remplacé ou retiré.".into()));
    }
    let signes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.librafrica_depot WHERE membre_id = $1 AND signe_le > NOW() - INTERVAL '24 hours'",
    )
    .bind(membre)
    .fetch_one(&mut *tx)
    .await?;
    // Fermer reste toujours possible.
    if signes >= DEPOTS_PAR_JOUR * 2 && choix.ouvert_a != "fiche" {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup changé vos choix aujourd’hui. Réessayez demain.".into()));
    }
    sqlx::query(
        "UPDATE media_content.livre SET ouvert_a = $2, ouvert_le = $3, telechargement = $4, usages = $5, auteur_accord_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(d.livre_id)
    .bind(&choix.ouvert_a)
    .bind(choix.ouvert_le)
    .bind(&choix.telechargement)
    .bind(&choix.usages)
    .execute(&mut *tx)
    .await?;
    poser_lecteurs(&mut tx, d.livre_id, &choix.lecteurs).await?;
    let pose = poser_accord(&mut tx, d.livre_id, membre, &signe, ensemble, &d.empreinte, langue, &garde).await?;
    tx.commit().await?;
    let code_parti = courriels_du_depot(pool.get_ref(), &smtp, &pose, &signe, &d.titre, &garde, &d.empreinte).await;
    Ok(ok(json!({ "numero": pose.numero, "code_parti": code_parti })))
}

#[derive(Deserialize)]
pub struct ResumeRequete(Resume);

/// `PUT /api/librafrica/depots/{numero}/resume` : « vous pourrez le faire plus tard ».
pub async fn ecrire_resume(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<String>, corps: web::Json<ResumeRequete>) -> Result<HttpResponse, ApiErreur> {
    let (_, d) = mien(pool.get_ref(), &req, &chemin).await?;
    vivant(&d)?;
    let r = resume_propre(&corps.0 .0)?;
    let [probleme, trouve, en_faire] = r.phrases.map(|p| p.map(Some)).unwrap_or_default();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE media_content.livre SET probleme = $2, trouve = $3, en_faire = $4, limite = $5, minute_relue = FALSE, updated_at = NOW() WHERE id = $1",
    )
    .bind(d.livre_id)
    .bind(probleme)
    .bind(trouve)
    .bind(en_faire)
    .bind(&r.limite)
    .execute(&mut *tx)
    .await?;
    poser_metiers(&mut tx, d.livre_id, &r.metiers).await?;
    tx.commit().await?;
    Ok(ok(json!({})))
}

/// `POST /api/librafrica/depots/{numero}/coauteurs/{id}/renvoyer` : un nouveau lien, l'ancien meurt.
pub async fn renvoyer_invitation(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<(String, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let (numero, coauteur) = chemin.into_inner();
    let (_, d) = mien(pool.get_ref(), &req, &numero).await?;
    vivant(&d)?;
    let jeton = aleatoire();
    let courriel: String = sqlx::query_scalar(
        "UPDATE media_content.librafrica_coauteur SET jeton_hash = $3, envois = envois + 1, envoye_le = NOW()
          WHERE id = $1 AND depot_id = $2 AND reponse IS NULL AND envois < $4 RETURNING courriel",
    )
    .bind(coauteur)
    .bind(d.id)
    .bind(empreinte(jeton.as_bytes()))
    .bind(ENVOIS_MAX)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::LimiteAtteinte("Cette personne a déjà répondu, ou reçu trois messages.".into()))?;
    inviter_coauteur(&smtp, &courriel, &jeton, &d.nom_signe, &d.titre, d.accord["texte"]["langue"] == "en");
    Ok(ok(json!({})))
}

// ── Le co-auteur signe ──────────────────────────────────────────────────────

#[derive(FromRow)]
struct Invitation {
    id: Uuid,
    reponse: Option<String>,
    nom_signe: Option<String>,
    accord: Value,
    auteur: String,
    membre_id: Uuid,
    numero: String,
    titre: String,
    auteurs: Option<String>,
    famille_cle: Option<String>,
    courriel: String,
}

async fn invitation(pool: &PgPool, jeton: &str) -> Result<Invitation, ApiErreur> {
    sqlx::query_as(
        "SELECT c.id, c.reponse, c.nom_signe, d.accord, d.nom_signe AS auteur, d.membre_id, d.numero, l.titre, l.auteurs, l.famille_cle, c.courriel
           FROM media_content.librafrica_coauteur c
           JOIN media_content.librafrica_depot d ON d.id = c.depot_id AND d.remplace_le IS NULL
           JOIN media_content.livre l ON l.id = d.livre_id AND l.deleted_at IS NULL
          WHERE c.jeton_hash = $1",
    )
    .bind(empreinte(jeton.as_bytes()))
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ce lien n’est plus valable. Demandez-en un autre à l’auteur.".into()))
}

/// L'accord que signe le co-auteur : ses clauses à lui, les mêmes choix.
fn accord_coauteur(i: &Invitation, langue: &str) -> Value {
    let mut a = i.accord.clone();
    // Le tableau des choix est écrit dans la langue de l'auteur : on le garde avec elle.
    let langue = if a["texte"]["langue"] == regle::langue(langue) { regle::langue(langue) } else if a["texte"]["langue"] == "en" { "en" } else { "fr" };
    a["texte"] = json!(regle::texte(langue, Signataire::Coauteur, i.famille_cle.as_deref() == Some("commande")));
    a
}

/// `GET /api/librafrica/signatures/{jeton}` : sans compte, le lien vient du courriel.
pub async fn lire_invitation(pool: web::Data<PgPool>, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let i = invitation(pool.get_ref(), &chemin).await?;
    Ok(ok(json!({
        "titre": i.titre, "auteurs": i.auteurs, "auteur": i.auteur, "reponse": i.reponse, "nom": i.nom_signe, "accord": accord_coauteur(&i, "fr"),
    })))
}

#[derive(Deserialize)]
pub struct Reponse {
    oui: bool,
    #[serde(default)]
    nom: String,
    #[serde(default)]
    accord: bool,
    #[serde(default)]
    version: String,
}

/// `POST /api/librafrica/signatures/{jeton}` : dire oui, ou non. Un oui se reprend
/// par le même lien : le texte se referme aussitôt.
pub async fn signer(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, chemin: web::Path<String>, corps: web::Json<Reponse>,
) -> Result<HttpResponse, ApiErreur> {
    let i = invitation(pool.get_ref(), &chemin).await?;
    let garde = accord_coauteur(&i, "fr");
    let nom = if corps.oui {
        if !corps.accord {
            return Err(invalide("Cochez votre accord."));
        }
        if corps.version != regle::VERSION_ACCORD {
            return Err(ApiErreur::Conflit("Le texte de l’accord a changé. Rechargez la page pour lire le nouveau.".into()));
        }
        Some(borne(&corps.nom, 160, "Ce nom est trop long.")?.filter(|n| n.chars().count() >= 3).ok_or_else(|| invalide("Écrivez votre nom complet."))?)
    } else {
        None
    };
    let reponse = if corps.oui { "oui" } else { "non" };
    let change = sqlx::query(
        "UPDATE media_content.librafrica_coauteur SET reponse = $2, nom_signe = $3, accord = $4, repondu_le = NOW()
          WHERE id = $1 AND reponse IS DISTINCT FROM $2
            AND EXISTS (SELECT 1 FROM media_content.librafrica_depot d WHERE d.id = depot_id AND d.remplace_le IS NULL)",
    )
    .bind(i.id)
    .bind(reponse)
    .bind(&nom)
    .bind(corps.oui.then_some(&garde))
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if change > 0 {
        let message = match &nom {
            Some(n) => format!("{n} a signé pour « {} ».", i.titre),
            None => format!("Un co-auteur n’est pas d’accord pour « {} ». Le texte reste fermé.", i.titre),
        };
        creer_notification(pool.get_ref(), i.membre_id, "librafrica.coauteur", &message, Some(&format!("{PAGE}?depot={}", i.numero))).await;
        if let Some(n) = &nom {
            let en = garde["texte"]["langue"] == "en";
            let sujet = if en { "Your Librafrica agreement," } else { "Votre accord Librafrica," };
            let pied = format!("<p>{} {}</p>", if en { "Deposit" } else { "Dépôt" }, i.numero);
            envoyer_plus_tard(&smtp, i.courriel.clone(), format!("{sujet} {}", i.numero), accord_html(&garde, n, Utc::now(), &pied));
        }
    }
    Ok(ok(json!({ "reponse": reponse, "nom": nom })))
}

// ── Inviter l'auteur ────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct InvitationAuteur {
    titre: String,
    nom: String,
    courriel: String,
}

/// `POST /api/librafrica/invitations` : on n'écrit qu'une fois à une adresse, et
/// la réponse ne dit pas si c'était déjà fait.
pub async fn inviter_auteur(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, corps: web::Json<InvitationAuteur>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = membre_actif(pool.get_ref(), &req).await?;
    let titre = borne(&corps.titre, 300, "Ce titre est trop long.")?.ok_or_else(|| invalide("Il manque le titre."))?;
    let nom = borne(&corps.nom, 160, "Ce nom est trop long.")?.ok_or_else(|| invalide("Il manque le nom de l’auteur."))?;
    let courriel = corps.courriel.trim().to_lowercase();
    if !regle::courriel_plausible(&courriel) {
        return Err(invalide("Donnez le courriel de l’auteur."));
    }
    let envois: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.librafrica_invitation WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(membre)
    .fetch_one(pool.get_ref())
    .await?;
    if envois >= INVITATIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez invité cinq auteurs aujourd’hui. Réessayez demain.".into()));
    }
    let neuf = sqlx::query("INSERT INTO media_content.librafrica_invitation (courriel_hash, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(empreinte(format!("librafrica:{courriel}").as_bytes()))
        .bind(membre)
        .execute(pool.get_ref())
        .await?
        .rows_affected()
        > 0;
    if neuf {
        let html = format!(
            "<p>Bonjour {},</p><p>Une personne membre d’AfricanS aimerait lire votre travail : <strong>{}</strong>.</p>\
             <p>Librafrica est une bibliothèque numérique gratuite. Seul l’auteur y met son travail en ligne : rien ne paraît sans vous, et vous choisissez qui peut lire.</p>\
             <p><a href=\"{}\">Partager mon travail</a></p>\
             <p>Si vous n’êtes pas intéressé, vous n’avez rien à faire : nous ne vous écrirons plus.</p><p>L’équipe AfricanS</p>",
            echapper(&nom), echapper(&titre), page(&smtp, "vue=partager"),
        );
        envoyer_plus_tard(&smtp, courriel, "Une personne aimerait lire votre travail".into(), html);
    }
    Ok(ok(json!({})))
}

// ── Lire le texte ───────────────────────────────────────────────────────────

#[derive(FromRow)]
pub(crate) struct Porte {
    pub cree_par: Uuid,
    pub fichier: Option<String>,
    pub fichier_mime: Option<String>,
    pub forme: Option<String>,
    lien: Option<String>,
    pub ouvert_a: String,
    pub telechargement: String,
    pub usages: Vec<String>,
    /// La date choisie est arrivée (ou il n'y en a pas).
    date_passee: bool,
    /// L'accord est complet, et aucun signalement de droits ne ferme le texte.
    pub en_regle: bool,
    pub en_ligne: bool,
    pub titre: String,
    pub auteurs: Option<String>,
    pub annee: Option<i16>,
}

pub(crate) async fn porte(pool: &PgPool, id: Uuid) -> Result<Porte, ApiErreur> {
    sqlx::query_as(
        "SELECT cree_par, fichier, fichier_mime, forme, lien, ouvert_a, telechargement, usages, titre, auteurs, annee,
                COALESCE(ouvert_le <= CURRENT_DATE, TRUE) AS date_passee,
                media_content.librafrica_en_regle(id) AND NOT media_content.librafrica_bloque(id) AS en_regle, etat::TEXT = 'publie' AS en_ligne
           FROM media_content.livre WHERE id = $1 AND deleted_at IS NULL AND ouvert_a IS NOT NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ce titre n’est pas dans la bibliothèque".into()))
}

impl Porte {
    fn pour_tous(&self) -> bool {
        self.en_ligne && self.en_regle && (self.ouvert_a == "lire" || self.ouvert_a == "date" && self.date_passee)
    }

    /// CE lecteur peut-il lire, maintenant ? L'auteur relit toujours le sien.
    pub async fn ouverte(&self, pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<bool, ApiErreur> {
        if self.pour_tous() {
            return Ok(true);
        }
        let Some(l) = lecteur else { return Ok(false) };
        if l == self.cree_par {
            return Ok(true);
        }
        if !self.en_ligne || !self.en_regle || !matches!(self.ouvert_a.as_str(), "membres" | "personnes" | "demande") {
            return Ok(false);
        }
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM iam.utilisateur u WHERE u.id = $1 AND u.etat::TEXT = 'actif' AND u.deleted_at IS NULL
                AND CASE $3
                    WHEN 'membres' THEN TRUE
                    WHEN 'personnes' THEN u.email_verifie AND EXISTS (SELECT 1 FROM media_content.librafrica_lecteur r WHERE r.livre_id = $2 AND r.courriel = LOWER(u.email))
                    ELSE EXISTS (SELECT 1 FROM media_content.librafrica_acces a WHERE a.livre_id = $2 AND a.membre_id = u.id AND a.ferme_le IS NULL AND a.jusqu_au > NOW())
                    END)",
        )
        .bind(l)
        .bind(id)
        .bind(&self.ouvert_a)
        .fetch_one(pool)
        .await?)
    }

    /// Un Word ou un EPUB ne s'affiche pas dans la page : le lire, c'est le garder.
    fn a_telecharger(&self) -> bool {
        matches!(self.forme.as_deref(), Some("word" | "epub"))
    }
}

/// `GET /api/librafrica/titres/{id}/acces` : ce que CE lecteur peut ouvrir.
pub async fn acces(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let lecteur = extraire_utilisateur_id(&req);
    let p = porte(pool.get_ref(), id).await?;
    let auteur = lecteur == Some(p.cree_par);
    if !p.en_ligne && !auteur {
        return Err(ApiErreur::NonTrouve("Ce titre n’est pas dans la bibliothèque".into()));
    }
    let ouvert = p.ouverte(pool.get_ref(), id, lecteur).await?;
    let garder = auteur || p.telechargement == "fichier";
    let adresse = p.fichier.as_ref().filter(|_| ouvert && (garder || !p.a_telecharger())).map(|nom| {
        let base = format!("/api/librafrica/titres/{id}/texte");
        match lecteur {
            Some(l) if !p.pour_tous() || auteur => format!("{base}?{}", publication::signature_pour(ESPACE, id, nom, l)),
            _ => base,
        }
    });
    let personnel = super::librafrica_acces::pour_ce_lecteur(pool.get_ref(), &p, id, lecteur).await?;
    let numero: Option<String> = if auteur {
        sqlx::query_scalar("SELECT numero FROM media_content.librafrica_depot WHERE livre_id = $1 AND remplace_le IS NULL").bind(id).fetch_optional(pool.get_ref()).await?
    } else {
        None
    };
    Ok(ok(json!({
        "ouvert": ouvert, "texte": adresse, "telechargeable": adresse.is_some() && garder,
        "lien": p.lien.filter(|_| ouvert), "depot": numero, "personnel": personnel,
    })))
}

#[derive(Deserialize)]
pub struct LireRequete {
    l: Option<Uuid>,
    exp: Option<i64>,
    sig: Option<String>,
    garder: Option<String>,
}

/// `GET /api/librafrica/titres/{id}/texte` : le fichier. L'accès est revérifié à
/// chaque demande : une adresse copiée se ferme avec le texte.
pub async fn texte(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, q: web::Query<LireRequete>) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let p = porte(pool.get_ref(), id).await?;
    let ferme = || ApiErreur::AccesInterdit("Ce texte est fermé.".into());
    let nom = p.fichier.clone().filter(|n| regle::nom_sur(n)).ok_or_else(|| ApiErreur::NonTrouve("Ce titre n’a pas de fichier.".into()))?;
    let lecteur = match (q.l, q.exp, q.sig.as_deref()) {
        (Some(l), Some(exp), Some(sig)) if publication::signature_valide(ESPACE, id, &nom, l, exp, sig) => Some(l),
        _ => None,
    };
    if !p.ouverte(pool.get_ref(), id, lecteur).await? {
        return Err(ferme());
    }
    let garder = q.garder.is_some();
    let permis = lecteur == Some(p.cree_par) || p.telechargement == "fichier";
    // Sans permission de garder, le texte se lit dans la page de lecture, pas
    // dans un onglet qui l'enregistrerait d'un geste.
    let onglet = req.headers().get("sec-fetch-dest").is_some_and(|d| ["document", "iframe", "frame", "embed", "object"].iter().any(|x| d == x));
    if (garder || onglet || p.a_telecharger()) && !permis {
        return Err(ferme());
    }
    let fichier = actix_files::NamedFile::open_async(regle::dossier().join(&nom))
        .await
        .map_err(|_| ApiErreur::NonTrouve("Ce fichier est introuvable.".into()))?;
    use actix_web::http::header::{ContentDisposition, DispositionParam, DispositionType};
    let disposition = if garder || p.a_telecharger() {
        let base: String = generer_slug(&p.titre).chars().filter(char::is_ascii).take(80).collect();
        let ext = nom.rsplit_once('.').map(|(_, e)| e).unwrap_or("pdf");
        ContentDisposition {
            disposition: DispositionType::Attachment,
            parameters: vec![DispositionParam::Filename(format!("{}.{ext}", if base.is_empty() { "librafrica" } else { &base }))],
        }
    } else {
        ContentDisposition { disposition: DispositionType::Inline, parameters: vec![] }
    };
    let mut reponse = fichier.set_content_disposition(disposition).into_response(&req);
    let entetes = reponse.headers_mut();
    let mime = p.fichier_mime.as_deref().and_then(|m| HeaderValue::from_str(m).ok());
    entetes.insert(CONTENT_TYPE, mime.unwrap_or(HeaderValue::from_static("application/octet-stream")));
    // Jamais en cache : l'auteur ferme quand il veut.
    entetes.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    entetes.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    entetes.insert(actix_web::http::header::HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    Ok(reponse)
}
