//! Réagir avec les douze animaux (note « Le fil AfricanS v2 », partie 7).
//!
//! `PUT    /api/reactions/{type}/{id}`  `{ "animal": "jaime" }` : pose ou change
//! `DELETE /api/reactions/{type}/{id}`                          : retire
//! `GET    /api/reactions?cibles=type:id,type:id`              : résumés
//! `POST   /api/animaux/propositions`  `{ sentiment, animal }`  : proposer
//!
//! Le membre, l'animal permis, le contenu publié et le crédit sont décidés ici.
//! Toucher deux fois le même animal le retire : c'est l'écran qui appelle alors
//! `DELETE` (un `PUT` reste idempotent).

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::media_detention::exiger_utilisateur_id;
use crate::handlers::media_social::extraire_utilisateur_id;
use crate::models::notification;
use crate::services::{africanite, engagement, publication, reaction};
use crate::ApiResponse;

/// Résumés lus d'un coup, au plus.
const CIBLES_MAX: usize = 50;
/// Propositions d'animal par membre et par jour (note, partie 17).
const PROPOSITIONS_PAR_JOUR: i64 = 5;

#[derive(Debug, Deserialize)]
pub struct ReactionRequete {
    pub animal: String,
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Le type reconnu et le contenu publié, ou 404 sans dire pourquoi.
async fn cible(pool: &PgPool, type_objet: &str, objet_id: Uuid) -> Result<(&'static str, Option<reaction::Sobre>), ApiErreur> {
    let introuvable = || ApiErreur::NonTrouve("Contenu introuvable".into());
    let t = reaction::type_connu(type_objet).ok_or_else(introuvable)?;
    match reaction::verifier_cible(pool, t, objet_id).await? {
        // Un souvenir douloureux : la rubrique ou l'équipe en décide, pas le type.
        Some(None) if t == "codimoi" => {
            let sobre: bool = sqlx::query_scalar("SELECT sobre FROM culture.codimoi WHERE id = $1").bind(objet_id).fetch_one(pool).await?;
            Ok((t, sobre.then_some(reaction::Sobre::Memoire)))
        }
        Some(sobre) => Ok((t, sobre)),
        None => Err(introuvable()),
    }
}

/// Une publication libre ne se réagit que si on peut la lire (étape 3) :
/// sinon, 200 ou 404 révélerait qu'elle existe.
async fn lisible(pool: &PgPool, t: &str, objet_id: Uuid, moi: Option<Uuid>) -> Result<bool, ApiErreur> {
    Ok(match t {
        "publication" => publication::visible(pool, objet_id, moi).await?,
        // Un statut d'Africanité : amis seulement, jamais un visiteur.
        "africanite" => match moi {
            Some(m) => africanite::visible(pool, objet_id, m).await?,
            None => false,
        },
        _ => true,
    })
}

async fn resume_de(pool: &PgPool, t: &str, objet_id: Uuid, moi: Uuid) -> Result<reaction::Resume, ApiErreur> {
    let cle = (t.to_string(), objet_id);
    let mut r = reaction::resumes(pool, std::slice::from_ref(&cle), Some(moi)).await?;
    Ok(r.remove(&cle).unwrap_or_default())
}

pub async fn reagir(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(String, Uuid)>,
    corps: web::Json<ReactionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let (type_objet, objet_id) = chemin.into_inner();
    let animal = corps.animal.trim();
    if !reaction::animal_connu(animal) {
        return Err(ApiErreur::Validation("Animal inconnu".into()));
    }
    let (t, sobre) = cible(pool.get_ref(), &type_objet, objet_id).await?;
    if !lisible(pool.get_ref(), t, objet_id, Some(moi)).await? {
        return Err(ApiErreur::NonTrouve("Contenu introuvable".into()));
    }
    if !reaction::permis(sobre, animal) {
        return Err(ApiErreur::Validation("Cet animal n'est pas proposé pour ce contenu".into()));
    }

    let avant: Option<String> =
        sqlx::query_scalar("SELECT animal FROM social.reaction WHERE type_objet = $1 AND objet_id = $2 AND membre_id = $3")
            .bind(t)
            .bind(objet_id)
            .bind(moi)
            .fetch_optional(pool.get_ref())
            .await?;
    sqlx::query(
        "INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (type_objet, objet_id, membre_id)
         DO UPDATE SET animal = EXCLUDED.animal, updated_at = NOW()",
    )
    .bind(t)
    .bind(objet_id)
    .bind(moi)
    .bind(animal)
    .execute(pool.get_ref())
    .await?;

    // Un statut : l'ami reçoit la réaction dans sa cloche (« X envoyé à Y »).
    // Jamais « J'aime pas », qui ne quitte pas son auteur.
    if t == "africanite" && animal != reaction::SECRET && avant.as_deref() != Some(animal) {
        notifier_reaction_statut(pool.get_ref(), objet_id, moi, animal).await;
    }

    // Décision n° 2 : les sept positifs créditent l'auteur, une fois par membre
    // et par contenu (clé d'idempotence de `crediter_jaime`, partagée avec les
    // « j'aime » des pages des modules : jamais deux fois). Un retrait ne reprend
    // rien. Un contenu sans auteur connu ne crédite personne.
    if reaction::est_positif(animal) {
        if let Some(auteur) = engagement::resoudre_beneficiaire(pool.get_ref(), t, objet_id).await {
            engagement::crediter_jaime(pool.get_ref(), t, objet_id, auteur, moi).await;
        }
    }

    Ok(ok(resume_de(pool.get_ref(), t, objet_id, moi).await?))
}

pub async fn retirer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(String, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let (type_objet, objet_id) = chemin.into_inner();
    let t = reaction::type_connu(&type_objet).ok_or_else(|| ApiErreur::NonTrouve("Contenu introuvable".into()))?;
    sqlx::query("DELETE FROM social.reaction WHERE type_objet = $1 AND objet_id = $2 AND membre_id = $3")
        .bind(t)
        .bind(objet_id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(resume_de(pool.get_ref(), t, objet_id, moi).await?))
}

#[derive(Debug, Deserialize)]
pub struct ResumesParams {
    /// `type:id` séparés par des virgules.
    pub cibles: String,
}

/// Résumés de plusieurs contenus, avec la réaction du lecteur s'il est connecté.
pub async fn resumes(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    params: web::Query<ResumesParams>,
) -> Result<HttpResponse, ApiErreur> {
    let lecteur = extraire_utilisateur_id(&req);
    let mut cibles: Vec<(String, Uuid)> = Vec::new();
    for morceau in params.cibles.split(',').map(str::trim).filter(|m| !m.is_empty()) {
        let (t, id) = morceau.split_once(':').ok_or_else(|| ApiErreur::Validation("Cible mal formée".into()))?;
        let t = reaction::type_connu(t).ok_or_else(|| ApiErreur::Validation("Type de contenu inconnu".into()))?;
        let id = Uuid::parse_str(id).map_err(|_| ApiErreur::Validation("Identifiant mal formé".into()))?;
        if !cibles.iter().any(|(a, b)| a == t && *b == id) {
            cibles.push((t.to_string(), id));
        }
    }
    if cibles.len() > CIBLES_MAX {
        return Err(ApiErreur::Validation(format!("{CIBLES_MAX} contenus au plus")));
    }
    // Les publications qu'on ne peut pas lire sont tues, comme si elles n'existaient pas.
    let a_verifier: Vec<Uuid> = cibles.iter().filter(|(t, _)| t == "publication").map(|(_, id)| *id).collect();
    if !a_verifier.is_empty() {
        let lisibles = publication::visibles(pool.get_ref(), &a_verifier, lecteur).await?;
        cibles.retain(|(t, id)| t != "publication" || lisibles.contains(id));
    }
    let r = reaction::resumes(pool.get_ref(), &cibles, lecteur).await?;
    let liste: Vec<serde_json::Value> = cibles
        .iter()
        .map(|c| {
            let resume = r.get(c).cloned().unwrap_or_default();
            serde_json::json!({ "type": c.0, "id": c.1, "reactions": resume })
        })
        .collect();
    Ok(ok(liste))
}

#[derive(Debug, Deserialize)]
pub struct PropositionRequete {
    pub sentiment: String,
    #[serde(default)]
    pub animal: Option<String>,
}

/// « Proposer un animal » : la proposition va à l'équipe.
pub async fn proposer_animal(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    corps: web::Json<PropositionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let sentiment = corps.sentiment.trim();
    let animal = corps.animal.as_deref().map(str::trim).filter(|a| !a.is_empty());
    if sentiment.is_empty() || sentiment.chars().count() > 40 {
        return Err(ApiErreur::Validation("Le sentiment tient en 1 à 40 caractères".into()));
    }
    if animal.is_some_and(|a| a.chars().count() > 40) {
        return Err(ApiErreur::Validation("L'animal tient en 40 caractères au plus".into()));
    }
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.proposition_animal
          WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if deja >= PROPOSITIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Cinq propositions par jour au plus. Revenez demain.".into()));
    }
    sqlx::query("INSERT INTO social.proposition_animal (membre_id, sentiment, animal) VALUES ($1, $2, $3)")
        .bind(moi)
        .bind(sentiment)
        .bind(animal)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({})))
}

/// Libellé français d'un animal, pour la cloche (les textes de la cloche sont
/// rédigés par le serveur, comme ailleurs sur le site).
fn libelle_animal(animal: &str) -> &'static str {
    match animal {
        "jaime" => "J'aime",
        "jadore" => "J'adore",
        "fierte" => "Fierté",
        "rire" => "Je ris",
        "emerveille" => "Émerveillé",
        "tendresse" => "Tendresse",
        "bravo" => "Bravo !",
        "bizarre" => "Bizarre",
        "triste" => "Triste",
        "force" => "On tient bon",
        "recueil" => "Je me recueille",
        _ => "une réaction",
    }
}

async fn notifier_reaction_statut(pool: &PgPool, statut: Uuid, moi: Uuid, animal: &str) {
    let ligne: Option<(Uuid, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT a.auteur_id, u.prenom, u.nom FROM social.africanite a, iam.utilisateur u WHERE a.id = $1 AND u.id = $2",
    )
    .bind(statut)
    .bind(moi)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    let Some((auteur, prenom, nom)) = ligne else { return };
    if auteur == moi {
        return;
    }
    let qui = format!("{} {}", prenom.unwrap_or_default(), nom.unwrap_or_default()).trim().to_string();
    let message = format!("{qui} a réagi à votre Africanité : {}.", libelle_animal(animal));
    notification::creer_notification_de(pool, auteur, moi, notification::africanite::REACTION, &message, Some("/")).await;
}
