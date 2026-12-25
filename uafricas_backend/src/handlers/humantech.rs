//! Humantech, les bibliothèques vivantes (maquette de l'équipe design,
//! `Bouillons/humantech-a-envoyer.zip`, migration 96). Routes `/api/humantech`,
//! lues par `app/humantech/services.js` :
//!
//!   GET  /demandes                       les questions des abonnés
//!   POST /demandes                       poser une question (connexion)
//!   POST /demandes/{id}/reponses         répondre (fiche validée seulement)
//!   POST /demandes/{id}/signalements     signaler vers la modération
//!   POST /rencontres                     demander une rencontre (gratuite)
//!   POST /recits                         envoyer un récit (fiche validée)
//!   GET  /recits/moi                     mes récits et leur état
//!   GET  /recits                         les récits validés (Librafrica)
//!   GET  /recits/{id}/fichier            le fichier d'un récit
//!   DELETE /recits/{id}                  l'auteur retire son récit
//!   GET  /rencontres/moi                 mes rencontres (reçues, demandées)
//!   POST /rencontres/{id}/{accepter|decliner|annuler}
//!
//! La fiche d'une bibliothèque vivante reste `iam.demande_biblio_humaine`
//! (`handlers/bibliotheques_humaines.rs`) ; son identifiant public est celui du
//! compte qui l'a inscrite. Les contrôles de la page aident ; ceux-ci décident.

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::models::notification;
use crate::services::messagerie_directe::{bloques, ecrire};
use crate::services::messagerie_sse::RegistreSse;
use crate::models::amitie::obtenir_membre_light;
use crate::models::rendez_vous::peer_id;
use crate::services::humantech_rappels::{FORMATS_EN_LIGNE, SALLE_APRES_MINUTES, SALLE_AVANT_MINUTES};
use crate::services::{humantech_recit, publication};
use crate::ApiResponse;

pub const CATEGORIES: &[&str] =
    &["histoire", "traditions", "religions", "sagesse", "societe", "sciences", "metiers", "diasporas", "autre"];
pub const DUREES: &[&str] = &["30 min", "1 h", "1 h 30", "2 h"];
pub const FORMATS: &[&str] = &["En personne", "En visio", "Récit enregistré", "Veillée en direct"];
const FORMATS_DEMANDE: &[&str] = &["En visio", "En personne", "Les deux"];
const MOTIFS: &[&str] =
    &["Propos blessants ou haineux", "Publicité ou arnaque", "Données personnelles", "Hors sujet", "Autre"];

/// Au-delà, la demande est suspendue jusqu'à la décision de la modération.
const SEUIL_SIGNALEMENTS: i64 = 10;
const DEMANDES_PAR_JOUR: i64 = 5;
const REPONSES_PAR_JOUR: i64 = 30;
const RENCONTRES_PAR_JOUR: i64 = 10;
const SIGNALEMENTS_PAR_JOUR: i64 = 20;
const RECITS_PAR_JOUR: i64 = 5;
const TEXTE_MAX: usize = 16 * 1024;

// ── Aides ───────────────────────────────────────────────────────────────────

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn cree(data: Value) -> HttpResponse {
    HttpResponse::Created().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn invalide(texte: &str) -> ApiErreur {
    ApiErreur::Validation(texte.to_string())
}

/// Une ligne propre : espaces resserrés, caractères de contrôle retirés.
pub fn ligne(valeur: &str) -> String {
    valeur.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Un paragraphe : retours à la ligne gardés (trois au plus d'affilée), le reste nettoyé.
pub fn paragraphe(valeur: &str) -> String {
    let lignes: Vec<String> = valeur.replace("\r\n", "\n").split('\n').map(ligne).collect();
    let mut texte = lignes.join("\n");
    while texte.contains("\n\n\n\n") {
        texte = texte.replace("\n\n\n\n", "\n\n\n");
    }
    texte.trim().to_string()
}

/// Ligne obligatoire bornée.
fn borne(valeur: &str, min: usize, max: usize, message: &str) -> Result<String, ApiErreur> {
    let t = ligne(valeur);
    if (min..=max).contains(&t.chars().count()) { Ok(t) } else { Err(invalide(message)) }
}

/// Liste de mots courts, sans doublon (comparaison sans casse), bornée.
pub fn liste(valeurs: &[String], max: usize, long: usize) -> Vec<String> {
    let mut sortie: Vec<String> = Vec::new();
    for v in valeurs {
        let t = ligne(v);
        if t.is_empty() || t.chars().count() > long || sortie.iter().any(|x| x.to_lowercase() == t.to_lowercase()) {
            continue;
        }
        sortie.push(t);
        if sortie.len() == max {
            break;
        }
    }
    sortie
}

pub async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = extraire_utilisateur_id(req).ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail.".into()));
    }
    Ok(uid)
}

async fn compter_du_jour(pool: &PgPool, table: &str, colonne: &str, uid: Uuid) -> Result<i64, ApiErreur> {
    // `table` et `colonne` sont des constantes de ce fichier.
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE {colonne} = $1 AND created_at > NOW() - INTERVAL '24 hours'");
    Ok(sqlx::query_scalar(&sql).bind(uid).fetch_one(pool).await?)
}

async fn limite(pool: &PgPool, table: &str, colonne: &str, uid: Uuid, max: i64) -> Result<(), ApiErreur> {
    if compter_du_jour(pool, table, colonne, uid).await? >= max {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup envoyé aujourd’hui. Réessayez demain.".into()));
    }
    Ok(())
}

/// La fiche validée d'un compte : sujets, durées, formats, vérification, nom affiché.
#[derive(sqlx::FromRow)]
pub struct FicheValidee {
    pub sujets: Vec<String>,
    pub durees: Vec<String>,
    pub formats: Vec<String>,
    pub verifiee: bool,
    pub nom: String,
}

pub const NOM_FICHE: &str = "CASE WHEN d.inscrit_pour = 'proche' THEN d.nom_personne
                                  ELSE btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')) END";

pub async fn fiche_validee(pool: &PgPool, uid: Uuid) -> Result<Option<FicheValidee>, ApiErreur> {
    Ok(sqlx::query_as::<_, FicheValidee>(&format!(
        "SELECT d.sujets, d.durees, d.formats, d.verifiee_le IS NOT NULL AS verifiee, {NOM_FICHE} AS nom
           FROM iam.demande_biblio_humaine d
           JOIN iam.utilisateur u ON u.id = d.utilisateur_id
          WHERE d.utilisateur_id = $1 AND d.statut = 'valide' AND d.deleted_at IS NULL
            AND u.deleted_at IS NULL AND u.etat::text = 'actif'
          ORDER BY d.traite_le DESC NULLS LAST LIMIT 1"
    ))
    .bind(uid)
    .fetch_optional(pool)
    .await?)
}

fn reserve() -> ApiErreur {
    ApiErreur::AccesInterdit(
        "Réservé aux bibliothèques vivantes dont la fiche est validée par un modérateur ou un administrateur.".into(),
    )
}

// ── Les demandes ────────────────────────────────────────────────────────────

/// Prénom et initiale : une demande est publique, son auteur n'a pas de fiche.
const AUTEUR_DEMANDE: &str = "btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(left(u.nom, 1) || '.', ''))";

pub async fn lister_demandes(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let lignes: Vec<Value> = sqlx::query_scalar(&format!(
        "SELECT json_build_object(
                'id', d.id, 'categorie', d.categorie, 'sujet', d.sujet, 'question', d.question,
                'duree', d.duree, 'format', d.format, 'auteur', {AUTEUR_DEMANDE},
                'pays', COALESCE(d.pays, ''), 'langues', d.langues, 'date', d.created_at,
                'reponses', (SELECT COUNT(*) FROM iam.humantech_reponse r WHERE r.demande_id = d.id))
           FROM iam.humantech_demande d
           JOIN iam.utilisateur u ON u.id = d.auteur_id AND u.deleted_at IS NULL
          WHERE d.etat = 'publiee' AND d.deleted_at IS NULL
          ORDER BY d.created_at DESC
          LIMIT 1000"
    ))
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(Value::Array(lignes)))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct NouvelleDemande {
    pub categorie: String,
    pub sujet: String,
    pub question: String,
    pub duree: String,
    pub format: String,
    pub langues: Vec<String>,
    pub pays: String,
}

pub async fn publier_demande(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<NouvelleDemande>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let d = corps.into_inner();
    if !CATEGORIES.contains(&d.categorie.as_str()) {
        return Err(invalide("Choisissez une thématique."));
    }
    let sujet = borne(&d.sujet, 2, 200, "Indiquez le sujet précis (200 caractères au plus).")?;
    let question = paragraphe(&d.question);
    if !(5..=500).contains(&question.chars().count()) {
        return Err(invalide("Votre question : entre 5 et 500 caractères."));
    }
    if !DUREES.contains(&d.duree.as_str()) {
        return Err(invalide("Choisissez une durée."));
    }
    if !FORMATS_DEMANDE.contains(&d.format.as_str()) {
        return Err(invalide("Choisissez un format."));
    }
    let langues = liste(&d.langues, 10, 60);
    if langues.is_empty() {
        return Err(invalide("Indiquez au moins une langue."));
    }
    let pays = ligne(&d.pays);
    if pays.chars().count() > 120 {
        return Err(invalide("Le pays : 120 caractères au plus."));
    }
    limite(pool, "iam.humantech_demande", "auteur_id", uid, DEMANDES_PAR_JOUR).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.humantech_demande (auteur_id, categorie, sujet, question, duree, format, langues, pays)
         VALUES ($1, $2, $3, $4, $5, $6, $7, NULLIF($8, '')) RETURNING id",
    )
    .bind(uid)
    .bind(&d.categorie)
    .bind(&sujet)
    .bind(&question)
    .bind(&d.duree)
    .bind(&d.format)
    .bind(&langues)
    .bind(&pays)
    .fetch_one(pool)
    .await?;
    Ok(cree(json!({ "id": id })))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct NouvelleReponse {
    pub message: String,
}

pub async fn repondre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<NouvelleReponse>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let demande = chemin.into_inner();
    let fiche = fiche_validee(pool, uid).await?.ok_or_else(reserve)?;
    let message = paragraphe(&corps.message);
    if !(2..=1000).contains(&message.chars().count()) {
        return Err(invalide("Votre réponse : entre 2 et 1 000 caractères."));
    }
    let (auteur, sujet): (Uuid, String) = sqlx::query_as(
        "SELECT auteur_id, sujet FROM iam.humantech_demande WHERE id = $1 AND etat = 'publiee' AND deleted_at IS NULL",
    )
    .bind(demande)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette demande n’est plus ouverte.".into()))?;
    if auteur == uid {
        return Err(invalide("C’est votre propre demande."));
    }
    if bloques(pool, uid, auteur).await? {
        return Err(ApiErreur::NonTrouve("Cette demande n’est plus ouverte.".into()));
    }
    limite(pool, "iam.humantech_reponse", "auteur_id", uid, REPONSES_PAR_JOUR).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.humantech_reponse (demande_id, auteur_id, message) VALUES ($1, $2, $3)
         ON CONFLICT (demande_id, auteur_id) DO NOTHING RETURNING id",
    )
    .bind(demande)
    .bind(uid)
    .bind(&message)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Vous avez déjà répondu à cette demande.".into()))?;

    // La réponse part aussi dans la messagerie : on peut se répondre.
    let texte = format!("Humantech · réponse à votre demande « {sujet} »\n\n{message}");
    let conversation = ecrire(pool, sse.get_ref(), uid, auteur, &texte).await?;
    sqlx::query("UPDATE iam.humantech_reponse SET conversation_id = $2 WHERE id = $1")
        .bind(id)
        .bind(conversation)
        .execute(pool)
        .await?;
    let avis = format!("{} a répondu à votre demande « {sujet} ».", fiche.nom);
    notification::creer_notification_de(pool, auteur, uid, "humantech.reponse", &avis, Some("/messagerie")).await;
    Ok(cree(json!({ "id": id })))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct NouveauSignalement {
    pub motif: String,
}

pub async fn signaler(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<NouveauSignalement>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let demande = chemin.into_inner();
    if !MOTIFS.contains(&corps.motif.as_str()) {
        return Err(invalide("Choisissez un motif."));
    }
    let auteur: Uuid = sqlx::query_scalar(
        "SELECT auteur_id FROM iam.humantech_demande WHERE id = $1 AND etat = 'publiee' AND deleted_at IS NULL",
    )
    .bind(demande)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette demande n’est plus affichée.".into()))?;
    if auteur == uid {
        return Err(invalide("C’est votre propre demande."));
    }
    limite(pool, "iam.humantech_signalement", "auteur_id", uid, SIGNALEMENTS_PAR_JOUR).await?;
    // Un second signalement du même membre ne compte pas, sans le lui dire.
    sqlx::query(
        "INSERT INTO iam.humantech_signalement (demande_id, auteur_id, motif) VALUES ($1, $2, $3)
         ON CONFLICT (demande_id, auteur_id) DO NOTHING",
    )
    .bind(demande)
    .bind(uid)
    .bind(&corps.motif)
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE iam.humantech_demande SET etat = 'suspendue', updated_at = NOW()
          WHERE id = $1 AND etat = 'publiee'
            AND (SELECT COUNT(*) FROM iam.humantech_signalement s WHERE s.demande_id = $1 AND s.traite_le IS NULL) > $2",
    )
    .bind(demande)
    .bind(SEUIL_SIGNALEMENTS)
    .execute(pool)
    .await?;
    Ok(cree(json!({ "enregistre": true })))
}

// ── Les rencontres ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct NouvelleRencontre {
    pub bibliotheque: String,
    pub sujet: String,
    pub duree: String,
    pub format: String,
    pub date: String,
    pub heure: String,
    pub fuseau: String,
    pub mot: String,
    pub accord: bool,
}

pub async fn demander_rencontre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    corps: web::Json<NouvelleRencontre>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let r = corps.into_inner();
    let introuvable = || ApiErreur::NonTrouve("Cette bibliothèque vivante n’est pas disponible.".into());
    let biblio = Uuid::parse_str(r.bibliotheque.trim()).map_err(|_| introuvable())?;
    if biblio == uid {
        return Err(invalide("C’est votre propre fiche."));
    }
    let fiche = fiche_validee(pool, biblio).await?.ok_or_else(introuvable)?;
    if bloques(pool, uid, biblio).await? {
        return Err(introuvable());
    }

    let sujet = borne(&r.sujet, 1, 200, "Choisissez un sujet.")?;
    if !fiche.sujets.is_empty() && !fiche.sujets.iter().any(|s| s.to_lowercase() == sujet.to_lowercase()) {
        return Err(invalide("Choisissez un sujet de cette bibliothèque vivante."));
    }
    if !DUREES.contains(&r.duree.as_str()) || !fiche.durees.is_empty() && !fiche.durees.contains(&r.duree) {
        return Err(invalide("Choisissez une durée proposée par cette bibliothèque vivante."));
    }
    if !FORMATS.contains(&r.format.as_str()) || !fiche.formats.is_empty() && !fiche.formats.contains(&r.format) {
        return Err(invalide("Choisissez un format proposé par cette bibliothèque vivante."));
    }
    // « En personne » : seulement avec un profil vérifié, même si la page le bloque déjà.
    if r.format == "En personne" && !fiche.verifiee {
        return Err(invalide("Les rencontres en personne s’ouvrent une fois le profil vérifié. Choisissez la visio."));
    }
    if matches!(r.format.as_str(), "En personne" | "Récit enregistré") && !r.accord {
        return Err(invalide("Cochez la case d’accord pour continuer."));
    }
    let jour = NaiveDate::parse_from_str(r.date.trim(), "%Y-%m-%d").map_err(|_| invalide("Choisissez un jour."))?;
    let heure = NaiveTime::parse_from_str(r.heure.trim(), "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(r.heure.trim(), "%H:%M:%S"))
        .map_err(|_| invalide("Choisissez une heure."))?;
    let fuseau = ligne(&r.fuseau);
    let fuseau_connu: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_timezone_names WHERE name = $1)")
        .bind(&fuseau)
        .fetch_one(pool)
        .await?;
    let fuseau = if fuseau_connu { fuseau } else { "UTC".to_string() };
    let debut: DateTime<Utc> = sqlx::query_scalar("SELECT ($1::date + $2::time) AT TIME ZONE $3")
        .bind(jour)
        .bind(heure)
        .bind(&fuseau)
        .fetch_one(pool)
        .await?;
    if debut < Utc::now() {
        return Err(invalide("Ce créneau est déjà passé. Choisissez un autre jour ou une autre heure."));
    }
    let mot = paragraphe(&r.mot);
    if mot.chars().count() > 500 {
        return Err(invalide("Votre mot : 500 caractères au plus."));
    }
    limite(pool, "iam.humantech_rencontre", "demandeur_id", uid, RENCONTRES_PAR_JOUR).await?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.humantech_rencontre
            (bibliotheque_id, demandeur_id, sujet, duree, format, jour, heure, fuseau, debut_at, mot, accord)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NULLIF($10, ''), $11) RETURNING id",
    )
    .bind(biblio)
    .bind(uid)
    .bind(&sujet)
    .bind(&r.duree)
    .bind(&r.format)
    .bind(jour)
    .bind(heure)
    .bind(&fuseau)
    .bind(debut)
    .bind(&mot)
    .bind(r.accord)
    .fetch_one(pool)
    .await?;

    // La demande part dans la messagerie : la bibliothèque vivante répond là.
    let quand = format!("{} à {} ({fuseau})", jour.format("%d/%m/%Y"), heure.format("%H:%M"));
    let mut texte = format!(
        "Humantech · demande de rencontre\n\nSujet : {sujet}\nFormat : {} · {}\nQuand : {quand}\nLa rencontre est gratuite.",
        r.format, r.duree
    );
    if !mot.is_empty() {
        texte.push_str(&format!("\n\n{mot}"));
    }
    texte.push_str(&format!("\n\nAccepter ou décliner : {ESPACE_MEMBRE}"));
    let conversation = ecrire(pool, sse.get_ref(), uid, biblio, &texte).await?;
    sqlx::query("UPDATE iam.humantech_rencontre SET conversation_id = $2 WHERE id = $1")
        .bind(id)
        .bind(conversation)
        .execute(pool)
        .await?;
    let nom: String = sqlx::query_scalar("SELECT btrim(COALESCE(prenom, '') || ' ' || COALESCE(nom, '')) FROM iam.utilisateur WHERE id = $1")
        .bind(uid)
        .fetch_one(pool)
        .await?;
    let avis = format!("{nom} demande une rencontre sur « {sujet} ».");
    notification::creer_notification_de(pool, biblio, uid, "humantech.rencontre", &avis, Some(ESPACE_MEMBRE)).await;
    Ok(cree(json!({ "id": id })))
}

// ── Les récits ──────────────────────────────────────────────────────────────

/// Source déposée : effacée si l'envoi s'arrête en route.
struct Source(Option<PathBuf>);

impl Drop for Source {
    fn drop(&mut self) {
        if let Some(chemin) = self.0.take() {
            let _ = std::fs::remove_file(chemin);
        }
    }
}

async fn lire_formulaire(
    mut payload: actix_multipart::Multipart,
    source: &mut Source,
) -> Result<HashMap<String, String>, ApiErreur> {
    let mut champs = HashMap::new();
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        if nom == "fichier" {
            if source.0.is_some() {
                return Err(invalide("Un seul fichier par envoi."));
            }
            let ecriture = |e: std::io::Error| ApiErreur::Upload(format!("Impossible d’écrire le récit : {e}"));
            let dossier = humantech_recit::dossier();
            std::fs::create_dir_all(&dossier).map_err(ecriture)?;
            let chemin = dossier.join(format!("{}.source", Uuid::new_v4()));
            let mut fichier = std::fs::File::create(&chemin).map_err(ecriture)?;
            source.0 = Some(chemin);
            let mut poids: u64 = 0;
            while let Some(morceau) = champ.next().await {
                let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                poids += morceau.len() as u64;
                if poids > humantech_recit::POIDS_MAX {
                    return Err(invalide("Ce fichier dépasse 500 Mo."));
                }
                fichier.write_all(&morceau).map_err(ecriture)?;
            }
            continue;
        }
        let mut contenu: Vec<u8> = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
            if contenu.len() + morceau.len() > TEXTE_MAX {
                return Err(invalide("Texte trop long."));
            }
            contenu.extend_from_slice(&morceau);
        }
        champs.insert(nom, String::from_utf8_lossy(&contenu).replace('\0', "").trim().to_string());
    }
    Ok(champs)
}

pub async fn envoyer_recit(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    // Le compte et la fiche avant de lire un fichier qui peut peser 500 Mo.
    let uid = membre_actif(pool, &req).await?;
    fiche_validee(pool, uid).await?.ok_or_else(reserve)?;
    limite(pool, "iam.humantech_recit", "auteur_id", uid, RECITS_PAR_JOUR).await?;

    let mut source = Source(None);
    let champs = lire_formulaire(payload, &mut source).await?;
    let champ = |nom: &str| champs.get(nom).map(String::as_str).unwrap_or("");
    if champ("accord") != "true" {
        return Err(invalide("Cochez la case d’accord : toutes les personnes que l’on entend ou que l’on voit doivent accepter."));
    }
    let video = match champ("type") {
        "audio" => false,
        "video" => true,
        _ => return Err(invalide("Indiquez s’il s’agit de la voix ou d’une vidéo.")),
    };
    let titre = borne(champ("titre"), 2, 150, "Donnez un titre au récit (150 caractères au plus).")?;
    let sujet = ligne(champ("sujet"));
    let langue = ligne(champ("langue"));
    if sujet.chars().count() > 200 || langue.chars().count() > 60 {
        return Err(invalide("Le sujet ou la langue est trop long."));
    }
    let chemin = source.0.take().ok_or_else(|| invalide("Ajoutez l’enregistrement ou un fichier."))?;
    let traite = humantech_recit::traiter(chemin, video).await?;

    let id: Uuid = match sqlx::query_scalar(
        "INSERT INTO iam.humantech_recit (auteur_id, titre, sujet, langue, type, duree_s, fichier, mime, poids_octets, accord_at)
         VALUES ($1, $2, NULLIF($3, ''), NULLIF($4, ''), $5, $6, $7, $8, $9, NOW()) RETURNING id",
    )
    .bind(uid)
    .bind(&titre)
    .bind(&sujet)
    .bind(&langue)
    .bind(if video { "video" } else { "audio" })
    .bind(traite.duree_s)
    .bind(&traite.nom)
    .bind(traite.mime)
    .bind(traite.poids_octets)
    .fetch_one(pool)
    .await
    {
        Ok(id) => id,
        Err(e) => {
            humantech_recit::effacer(&traite.nom);
            return Err(e.into());
        }
    };
    Ok(cree(json!({ "id": id, "statut": "en_attente", "duree": traite.duree_s })))
}

pub async fn mes_recits(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req).ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let lignes: Vec<Value> = sqlx::query_scalar(
        "SELECT json_build_object('id', id, 'titre', titre, 'type', type, 'duree', duree_s, 'statut', statut,
                                  'motif', motif_refus, 'date', created_at, 'sujet', sujet, 'langue', langue,
                                  'fichier', fichier)
           FROM iam.humantech_recit WHERE auteur_id = $1 AND deleted_at IS NULL
          ORDER BY created_at DESC LIMIT 100",
    )
    .bind(uid)
    .fetch_all(pool.get_ref())
    .await?;
    // Le nom du fichier ne sort pas : il devient l'adresse pour l'écouter.
    let lignes = lignes
        .into_iter()
        .map(|mut l| {
            let nom = l.get("fichier").and_then(Value::as_str).map(str::to_string);
            let id = l.get("id").and_then(Value::as_str).and_then(|s| Uuid::parse_str(s).ok());
            if let Some(o) = l.as_object_mut() {
                o.remove("fichier");
                let adresse = match (nom, id) {
                    (Some(nom), Some(id)) => Value::String(adresse_signee(id, &nom, uid)),
                    _ => Value::Null,
                };
                o.insert("adresse".into(), adresse);
            }
            l
        })
        .collect();
    Ok(ok(Value::Array(lignes)))
}

#[derive(Debug, Deserialize)]
pub struct PageParams {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
}

/// Les récits validés, pour Librafrica. Le nom est celui de la fiche (l'aîné,
/// quand un proche l'a inscrit).
pub async fn lister_recits(pool: web::Data<PgPool>, q: web::Query<PageParams>) -> Result<HttpResponse, ApiErreur> {
    let par_page = q.par_page.unwrap_or(12).clamp(1, 50);
    let page = q.page.unwrap_or(1).max(1);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM iam.humantech_recit WHERE statut = 'valide' AND deleted_at IS NULL")
        .fetch_one(pool.get_ref())
        .await?;
    let recits: Vec<Value> = sqlx::query_scalar(&format!(
        "SELECT json_build_object(
                'id', r.id, 'titre', r.titre, 'sujet', r.sujet, 'langue', r.langue, 'type', r.type,
                'duree', r.duree_s, 'date', r.decide_le,
                'auteur', COALESCE(f.nom, btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, ''))),
                'bibliotheque', CASE WHEN f.nom IS NULL THEN NULL ELSE r.auteur_id END,
                'adresse', '/api/humantech/recits/' || r.id || '/fichier')
           FROM iam.humantech_recit r
           JOIN iam.utilisateur u ON u.id = r.auteur_id
           LEFT JOIN LATERAL (
                SELECT {NOM_FICHE} AS nom FROM iam.demande_biblio_humaine d
                 WHERE d.utilisateur_id = r.auteur_id AND d.statut = 'valide' AND d.deleted_at IS NULL
                 ORDER BY d.traite_le DESC NULLS LAST LIMIT 1) f ON TRUE
          WHERE r.statut = 'valide' AND r.deleted_at IS NULL
          ORDER BY r.decide_le DESC NULLS LAST
          LIMIT $1 OFFSET $2"
    ))
    .bind(par_page)
    .bind((page - 1) * par_page)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(json!({
        "recits": recits, "total": total, "page": page, "par_page": par_page,
        "total_pages": ((total + par_page - 1) / par_page).max(1),
    })))
}

#[derive(Debug, Deserialize)]
pub struct SignatureParams {
    pub l: Option<Uuid>,
    pub exp: Option<i64>,
    pub sig: Option<String>,
}

/// Espace des signatures de Humantech : une adresse signée du fil n'y vaut pas.
pub const ESPACE: &str = "humantech";

/// Adresse signée d'un récit pour ce lecteur (modération, auteur).
pub fn adresse_signee(id: Uuid, nom: &str, lecteur: Uuid) -> String {
    format!("/api/humantech/recits/{id}/fichier?{}", publication::signature_pour(ESPACE, id, nom, lecteur))
}

/// Validé : à tous. Sinon : adresse signée, pour l'auteur ou la modération.
pub async fn fichier_recit(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    q: web::Query<SignatureParams>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let refus = || ApiErreur::NonTrouve("Fichier introuvable".into());
    let (statut, nom, auteur): (String, Option<String>, Uuid) = sqlx::query_as(
        "SELECT statut, fichier, auteur_id FROM iam.humantech_recit WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(refus)?;
    let nom = nom.filter(|n| humantech_recit::nom_sur(n)).ok_or_else(refus)?;
    let public = statut == "valide";
    let autorise = public
        || match (q.l, q.exp, q.sig.as_deref()) {
            (Some(l), Some(exp), Some(sig)) => {
                publication::signature_valide(ESPACE, id, &nom, l, exp, sig)
                    && (l == auteur || crate::handlers::admin::humantech::peut_moderer(pool.get_ref(), l).await)
            }
            _ => false,
        };
    if !autorise {
        return Err(refus());
    }
    let fichier = actix_files::NamedFile::open_async(humantech_recit::dossier().join(&nom)).await.map_err(|_| refus())?;
    let mut reponse = fichier.use_etag(true).use_last_modified(true).into_response(&req);
    let entetes = reponse.headers_mut();
    let cache = if public { "public, max-age=86400" } else { "private, max-age=3600" };
    entetes.insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static(cache));
    entetes.insert(
        actix_web::http::header::X_CONTENT_TYPE_OPTIONS,
        actix_web::http::header::HeaderValue::from_static("nosniff"),
    );
    Ok(reponse)
}

// ── Mon espace Humantech : répondre aux rencontres, retirer un récit ────────
//
// La maquette ne dessine pas la réponse à une demande de rencontre : elle se
// fait sur `/mon-compte/humantech`. La bibliothèque vivante accepte ou décline
// (avec un mot si elle veut) ; le demandeur annule tant que la rencontre n'a
// pas commencé. Chaque réponse part dans la conversation et dans la cloche.

/// Adresse de l'écran, posée dans les notifications et les messages.
pub const ESPACE_MEMBRE: &str = "/mon-compte/humantech";

/// Les rencontres reçues (comme bibliothèque vivante) et demandées.
pub async fn mes_rencontres(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req).ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let lignes: Vec<Value> = sqlx::query_scalar(
        "SELECT json_build_object(
                'id', r.id, 'sens', CASE WHEN r.bibliotheque_id = $1 THEN 'recue' ELSE 'envoyee' END,
                'personne', btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')),
                'personneId', u.id, 'photo', u.photo_url,
                'sujet', r.sujet, 'format', r.format, 'duree', r.duree,
                'jour', r.jour, 'heure', to_char(r.heure, 'HH24:MI'), 'fuseau', r.fuseau, 'debut', r.debut_at,
                'mot', r.mot, 'reponse', r.reponse, 'statut', r.statut, 'reponduLe', r.repondue_le,
                'passee', r.debut_at < NOW(), 'conversation', r.conversation_id,
                'enLigne', r.format = ANY($2), 'dureeMin', iam.humantech_duree_minutes(r.duree),
                'salleOuverte', r.statut = 'acceptee' AND r.format = ANY($2)
                    AND NOW() BETWEEN r.debut_at - make_interval(mins => $3)
                                  AND r.debut_at + make_interval(mins => iam.humantech_duree_minutes(r.duree) + $4))
           FROM iam.humantech_rencontre r
           JOIN iam.utilisateur u ON u.id = CASE WHEN r.bibliotheque_id = $1 THEN r.demandeur_id ELSE r.bibliotheque_id END
          WHERE $1 IN (r.bibliotheque_id, r.demandeur_id)
          ORDER BY (r.statut IN ('demandee', 'acceptee') AND r.debut_at >= NOW()) DESC, r.debut_at DESC
          LIMIT 200",
    )
    .bind(uid)
    .bind(FORMATS_EN_LIGNE.iter().map(|f| f.to_string()).collect::<Vec<_>>())
    .bind(SALLE_AVANT_MINUTES as i32)
    .bind(SALLE_APRES_MINUTES as i32)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(Value::Array(lignes)))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct ReponseRencontre {
    pub mot: String,
}

/// Une rencontre lue pour y répondre : qui, quoi, quand, où en est-elle.
struct RencontreLue {
    bibliotheque_id: Uuid,
    demandeur_id: Uuid,
    sujet: String,
    format: String,
    statut: String,
    debut_at: DateTime<Utc>,
}

async fn lire_rencontre(pool: &PgPool, id: Uuid, uid: Uuid) -> Result<RencontreLue, ApiErreur> {
    let ligne: Option<(Uuid, Uuid, String, String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT bibliotheque_id, demandeur_id, sujet, format, statut, debut_at
           FROM iam.humantech_rencontre WHERE id = $1 AND $2 IN (bibliotheque_id, demandeur_id)",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    let (bibliotheque_id, demandeur_id, sujet, format, statut, debut_at) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Cette rencontre n’existe pas.".into()))?;
    Ok(RencontreLue { bibliotheque_id, demandeur_id, sujet, format, statut, debut_at })
}

/// Pose la réponse, écrit à l'autre personne et la prévient.
async fn repondre_rencontre(
    pool: &PgPool,
    sse: &RegistreSse,
    id: Uuid,
    uid: Uuid,
    decision: &str,
    mot: &str,
) -> Result<HttpResponse, ApiErreur> {
    let r = lire_rencontre(pool, id, uid).await?;
    let est_biblio = r.bibliotheque_id == uid;
    // accepter / décliner : la bibliothèque vivante, sur une demande en cours ;
    // annuler : le demandeur, sur une demande en cours ou acceptée.
    let (permis, etats): (bool, &[&str]) = match decision {
        "acceptee" | "refusee" => (est_biblio, &["demandee"]),
        _ => (!est_biblio, &["demandee", "acceptee"]),
    };
    if !permis {
        return Err(ApiErreur::AccesInterdit("Cette réponse revient à l’autre personne.".into()));
    }
    if !etats.contains(&r.statut.as_str()) {
        return Err(invalide("Cette rencontre a déjà reçu une réponse."));
    }
    if r.debut_at < Utc::now() {
        return Err(invalide("L’heure de cette rencontre est passée."));
    }
    let mot = paragraphe(mot);
    if mot.chars().count() > 500 {
        return Err(invalide("Votre mot : 500 caractères au plus."));
    }
    // Une seule réponse, même si deux onglets répondent en même temps.
    let pose = sqlx::query(
        "UPDATE iam.humantech_rencontre SET statut = $2, reponse = NULLIF($3, ''), repondue_le = NOW()
          WHERE id = $1 AND statut = ANY($4)",
    )
    .bind(id)
    .bind(decision)
    .bind(&mot)
    .bind(etats.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    .execute(pool)
    .await?;
    if pose.rows_affected() == 0 {
        return Err(invalide("Cette rencontre a déjà reçu une réponse."));
    }

    let autre = if est_biblio { r.demandeur_id } else { r.bibliotheque_id };
    let (titre, avis) = match decision {
        "acceptee" => ("Humantech · rencontre acceptée", "a accepté votre rencontre"),
        "refusee" => ("Humantech · rencontre déclinée", "a décliné votre rencontre"),
        _ => ("Humantech · rencontre annulée", "a annulé la rencontre"),
    };
    let mut texte = format!("{titre}\n\nSujet : {}", r.sujet);
    if !mot.is_empty() {
        texte.push_str(&format!("\n\n{mot}"));
    }
    if decision == "acceptee" && FORMATS_EN_LIGNE.contains(&r.format.as_str()) {
        texte.push_str("\n\nLe jour venu, la salle de visio s'ouvre 10 minutes avant, depuis Mon espace Humantech. Un rappel part la veille et 15 minutes avant.");
    }
    texte.push_str(&format!("\n\nVos rencontres : {ESPACE_MEMBRE}"));
    // Le message est un plus : la réponse est posée même s'il ne part pas
    // (blocage posé entre-temps, par exemple).
    if !bloques(pool, uid, autre).await? {
        if let Err(e) = ecrire(pool, sse, uid, autre, &texte).await {
            log::warn!("humantech : message de réponse à la rencontre {id} non envoyé : {e:?}");
        }
    }
    let nom: String = sqlx::query_scalar("SELECT btrim(COALESCE(prenom, '') || ' ' || COALESCE(nom, '')) FROM iam.utilisateur WHERE id = $1")
        .bind(uid)
        .fetch_one(pool)
        .await?;
    let avis = format!("{nom} {avis} sur « {} ».", r.sujet);
    notification::creer_notification_de(pool, autre, uid, &format!("humantech.rencontre_{decision}"), &avis, Some(ESPACE_MEMBRE)).await;
    Ok(ok(json!({ "id": id, "statut": decision })))
}

pub async fn accepter_rencontre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: Option<web::Json<ReponseRencontre>>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let mot = corps.map(|c| c.into_inner().mot).unwrap_or_default();
    repondre_rencontre(pool.get_ref(), sse.get_ref(), chemin.into_inner(), uid, "acceptee", &mot).await
}

pub async fn decliner_rencontre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: Option<web::Json<ReponseRencontre>>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let mot = corps.map(|c| c.into_inner().mot).unwrap_or_default();
    repondre_rencontre(pool.get_ref(), sse.get_ref(), chemin.into_inner(), uid, "refusee", &mot).await
}

pub async fn annuler_rencontre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: Option<web::Json<ReponseRencontre>>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let mot = corps.map(|c| c.into_inner().mot).unwrap_or_default();
    repondre_rencontre(pool.get_ref(), sse.get_ref(), chemin.into_inner(), uid, "annulee", &mot).await
}

/// La salle de visio d'une rencontre « En visio » ou « Veillée en direct »
/// acceptée : la configuration de l'appel à deux (PeerJS, comme les
/// rendez-vous). Seulement pour les deux personnes, sans blocage entre
/// elles, de 10 minutes avant le début à 30 minutes après la fin prévue.
pub async fn salle_rencontre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let id = chemin.into_inner();
    let r = lire_rencontre(pool.get_ref(), id, uid).await?;
    if r.statut != "acceptee" || !FORMATS_EN_LIGNE.contains(&r.format.as_str()) {
        return Err(ApiErreur::Conflit("Cette rencontre n’a pas de salle de visio.".into()));
    }
    let autre = if r.bibliotheque_id == uid { r.demandeur_id } else { r.bibliotheque_id };
    if bloques(pool.get_ref(), uid, autre).await? {
        return Err(ApiErreur::NonTrouve("Cette rencontre n’existe pas.".into()));
    }
    let ouverte: bool = sqlx::query_scalar(
        "SELECT NOW() BETWEEN debut_at - make_interval(mins => $2)
                          AND debut_at + make_interval(mins => iam.humantech_duree_minutes(duree) + $3)
           FROM iam.humantech_rencontre WHERE id = $1",
    )
    .bind(id)
    .bind(SALLE_AVANT_MINUTES as i32)
    .bind(SALLE_APRES_MINUTES as i32)
    .fetch_one(pool.get_ref())
    .await?;
    if !ouverte {
        return Err(ApiErreur::Conflit("La salle ouvre 10 minutes avant la rencontre et ferme 30 minutes après la fin.".into()));
    }
    let personne = obtenir_membre_light(pool.get_ref(), autre)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette rencontre n’existe pas.".into()))?;
    Ok(ok(json!({
        "rendez_vous_id": id,
        "mon_peer_id": peer_id(id, uid),
        "pair_peer_id": peer_id(id, autre),
        // Anti-collision : le plus petit identifiant appelle (comme les rendez-vous).
        "suis_appelant": uid < autre,
        "autre": personne,
    })))
}

/// L'auteur retire son récit, à tout moment : il quitte Librafrica et son
/// fichier est effacé. La ligne reste (retirée) pour l'historique de la
/// modération.
pub async fn retirer_recit(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req).ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let id = chemin.into_inner();
    let fichier: Option<Option<String>> = sqlx::query_scalar(
        "UPDATE iam.humantech_recit r SET deleted_at = NOW(), fichier = NULL
           FROM iam.humantech_recit avant
          WHERE r.id = $1 AND avant.id = r.id AND r.auteur_id = $2 AND r.deleted_at IS NULL
          RETURNING avant.fichier",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(pool.get_ref())
    .await?;
    let fichier = fichier.ok_or_else(|| ApiErreur::NonTrouve("Ce récit n’existe pas.".into()))?;
    if let Some(nom) = fichier {
        humantech_recit::effacer(&nom);
    }
    Ok(ok(json!({ "id": id, "retire": true })))
}
