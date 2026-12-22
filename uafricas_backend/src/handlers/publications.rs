//! Publication libre du fil (fil v2, étape 3, migration 83).
//!
//! `POST   /api/fil/publications`              publier (multipart)
//! `GET    /api/fil/publications/{id}`         lire une publication (404 si on ne peut pas)
//! `DELETE /api/fil/publications/{id}`         l'auteur la retire
//! `POST   /api/fil/publications/{id}/signaler`
//! `GET    /api/fil/medias/{id}/{nom}`         un fichier, audience vérifiée
//! `GET    /api/fil/suggestions?sorte=amis|tags&q=`
//! `GET|POST /api/moi/cercles`, `PUT|DELETE /api/moi/cercles/{id}`
//!
//! L'auteur, l'état, la date, l'audience et les lecteurs sont fixés ici. Une
//! publication qu'on ne peut pas lire répond 404, comme une qui n'existe pas.

use std::collections::HashMap;
use std::io::Write;

use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::media_detention::exiger_utilisateur_id;
use crate::handlers::media_social::extraire_utilisateur_id;
use crate::models::notification;
use crate::services::publication::{self as regle, LienVideo};
use crate::services::{publication_video, video};
use crate::ApiResponse;

/// Applications qu'on peut identifier par « @ » (celles que présente le fil).
pub use crate::handlers::fil::APPLICATIONS_PRESENTEES;

const CERCLES_MAX: i64 = 50;
const MEMBRES_PAR_CERCLE_MAX: usize = 200;
const LECTEURS_MAX: usize = 500;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Publication introuvable".into())
}

fn liste_uuid(brut: Option<&str>) -> Result<Vec<Uuid>, ApiErreur> {
    let mut ids = Vec::new();
    for m in brut.unwrap_or("").split(',').map(str::trim).filter(|m| !m.is_empty()) {
        let id = Uuid::parse_str(m).map_err(|_| ApiErreur::Validation("Identifiant mal formé".into()))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

// ── Publier ─────────────────────────────────────────────────────────────────

struct Envoi {
    champs: HashMap<String, String>,
    photos: Vec<Vec<u8>>,
    /// Vidéo écrite au fil de l'eau sous le dossier des fichiers.
    video: Option<String>,
}

impl Drop for Envoi {
    fn drop(&mut self) {
        // Un envoi refusé ne laisse rien ; une vidéo acceptée a été reprise (`take`).
        if let Some(nom) = self.video.take() {
            let _ = std::fs::remove_file(regle::dossier().join(nom));
        }
    }
}

async fn lire_envoi(mut payload: actix_multipart::Multipart) -> Result<Envoi, ApiErreur> {
    let mut envoi = Envoi { champs: HashMap::new(), photos: Vec::new(), video: None };
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        match nom.as_str() {
            "video" => {
                if envoi.video.is_some() {
                    return Err(ApiErreur::Validation("Une seule vidéo par publication".into()));
                }
                let ecriture = |e: std::io::Error| ApiErreur::Upload(format!("Impossible d'écrire la vidéo : {e}"));
                std::fs::create_dir_all(regle::dossier()).map_err(ecriture)?;
                let source = format!("{}.source", Uuid::new_v4());
                envoi.video = Some(source.clone());
                let mut fichier = std::fs::File::create(regle::dossier().join(&source)).map_err(ecriture)?;
                let mut poids: u64 = 0;
                while let Some(morceau) = champ.next().await {
                    let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                    poids += morceau.len() as u64;
                    if poids > regle::VIDEO_POIDS_MAX {
                        return Err(ApiErreur::Validation("Cette vidéo dépasse 200 Mo.".into()));
                    }
                    fichier.write_all(&morceau).map_err(ecriture)?;
                }
            }
            "photo" => {
                if envoi.photos.len() >= regle::PHOTOS_MAX {
                    return Err(ApiErreur::Validation("Quatre photos au plus".into()));
                }
                let mut octets = Vec::new();
                while let Some(morceau) = champ.next().await {
                    let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                    if octets.len() + morceau.len() > regle::PHOTO_POIDS_MAX {
                        return Err(ApiErreur::Validation("Photo trop lourde : 15 Mo au plus".into()));
                    }
                    octets.extend_from_slice(&morceau);
                }
                envoi.photos.push(octets);
            }
            _ => {
                let mut contenu = Vec::new();
                while let Some(morceau) = champ.next().await {
                    let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
                    if contenu.len() + morceau.len() > 64 * 1024 {
                        return Err(ApiErreur::Validation("Champ trop long".into()));
                    }
                    contenu.extend_from_slice(&morceau);
                }
                let texte = String::from_utf8_lossy(&contenu).replace('\0', "");
                envoi.champs.insert(nom, texte);
            }
        }
    }
    Ok(envoi)
}

#[derive(Deserialize)]
struct MentionRecue {
    jeton: String,
    #[serde(default)]
    membre: Option<Uuid>,
    #[serde(default)]
    application: Option<String>,
}

pub async fn publier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail".into()));
    }
    // Avant de recevoir 200 Mo pour rien ; recompté dans la transaction.
    publications_du_jour(pool.get_ref(), moi).await?;

    let mut envoi = lire_envoi(payload).await?;
    let champ = |cle: &str| envoi.champs.get(cle).map(|s| s.trim()).filter(|s| !s.is_empty());

    // Texte, humeur, pays
    let texte = champ("texte").unwrap_or("").to_string();
    if texte.chars().count() > regle::TEXTE_MAX {
        return Err(ApiErreur::Validation("600 caractères au plus".into()));
    }
    let humeur = champ("humeur").map(str::to_string);
    if humeur.as_deref().is_some_and(|h| !crate::services::reaction::animal_connu(h)) {
        return Err(ApiErreur::Validation("Humeur inconnue".into()));
    }
    let pays_id: Option<Uuid> = match champ("pays") {
        Some(iso) => Some(
            sqlx::query_scalar("SELECT id FROM shared.pays WHERE LOWER(code_iso2) = LOWER($1)")
                .bind(iso)
                .fetch_optional(pool.get_ref())
                .await?
                .ok_or_else(|| ApiErreur::Validation("Pays inconnu".into()))?,
        ),
        None => None,
    };

    // Médias : 4 photos, OU une vidéo, OU un lien vidéo.
    let lien: Option<(String, LienVideo)> = match champ("lien") {
        Some(l) => Some((
            l.to_string(),
            regle::reconnaitre_lien(l).ok_or_else(|| ApiErreur::Validation("Ce lien n'est pas une vidéo que nous savons lire.".into()))?,
        )),
        None => None,
    };
    let sortes = [!envoi.photos.is_empty(), envoi.video.is_some(), lien.is_some()].iter().filter(|x| **x).count();
    if sortes > 1 {
        return Err(ApiErreur::Validation("Une vidéo seule, ou jusqu'à quatre photos.".into()));
    }
    if texte.is_empty() && sortes == 0 {
        return Err(ApiErreur::Validation("Écrivez un mot ou ajoutez une photo".into()));
    }
    let mut photos = Vec::new();
    for (i, octets) in envoi.photos.iter().enumerate() {
        let alt = champ(&format!("alt_{i}")).map(str::to_string);
        if alt.as_deref().is_some_and(|a| a.chars().count() > regle::TEXTE_ALT_MAX) {
            return Err(ApiErreur::Validation("Description de photo : 140 caractères au plus".into()));
        }
        let propre = web::block({
            let o = octets.clone();
            move || regle::photo_propre(&o)
        })
        .await
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("Photo interrompue : {e}")))?
        .map_err(ApiErreur::Validation)?;
        photos.push((propre, alt));
    }
    let duree_video = match envoi.video.as_deref() {
        Some(source) => Some(video::controler_duree(regle::dossier().join(source), regle::VIDEO_DUREE_MAX_MS).await?),
        None => None,
    };

    // Audience
    let audience = champ("audience").unwrap_or("public");
    if !regle::AUDIENCES.contains(&audience) {
        return Err(ApiErreur::Validation("Audience inconnue".into()));
    }
    let lecteurs: Vec<Uuid> = if audience == "choix" {
        let cercles = liste_uuid(champ("cercles"))?;
        let personnes = liste_uuid(champ("personnes"))?;
        // Les cercles du membre seulement ; les personnes, parmi ses amis non bloqués.
        let mut ids: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT m.membre_id FROM social.cercle c JOIN social.cercle_membre m ON m.cercle_id = c.id
              WHERE c.createur_id = $1 AND c.id = ANY($2)
             UNION
             SELECT unnest($3::uuid[])",
        )
        .bind(moi)
        .bind(&cercles)
        .bind(&personnes)
        .fetch_all(pool.get_ref())
        .await?;
        let amis: Vec<Uuid> = sqlx::query_scalar(
            "SELECT u FROM unnest($2::uuid[]) AS u
              WHERE EXISTS (SELECT 1 FROM social.amitie a
                             WHERE a.utilisateur_a_id = LEAST($1::uuid, u) AND a.utilisateur_b_id = GREATEST($1::uuid, u))
                AND NOT EXISTS (SELECT 1 FROM social.blocage b
                                 WHERE (b.bloqueur_id = $1 AND b.bloque_id = u) OR (b.bloqueur_id = u AND b.bloque_id = $1))",
        )
        .bind(moi)
        .bind(&ids)
        .fetch_all(pool.get_ref())
        .await?;
        ids.retain(|id| amis.contains(id));
        if ids.is_empty() {
            return Err(ApiErreur::Validation("Choisissez au moins une personne.".into()));
        }
        if ids.len() > LECTEURS_MAX {
            return Err(ApiErreur::Validation(format!("{LECTEURS_MAX} personnes au plus")));
        }
        ids
    } else {
        Vec::new()
    };

    // Identifications : un ami non bloqué, ou une application du site, et
    // présentes dans le texte. Les autres sont ignorées sans bruit.
    let recues: Vec<MentionRecue> = match champ("mentions") {
        Some(j) => serde_json::from_str(j).map_err(|_| ApiErreur::Validation("Identifications mal formées".into()))?,
        None => Vec::new(),
    };
    let mut mentions: Vec<(Option<Uuid>, Option<String>, String)> = Vec::new();
    for m in recues.into_iter().take(regle::MENTIONS_MAX) {
        let jeton = m.jeton.trim().to_string();
        if jeton.chars().count() > 80 || !regle::jeton_present(&texte, &jeton) {
            continue;
        }
        match (m.membre, m.application) {
            (Some(membre), None) => {
                if membre != moi
                    && !mentions.iter().any(|(x, _, _)| *x == Some(membre))
                    && regle::amis_sans_blocage(pool.get_ref(), moi, membre).await?
                {
                    mentions.push((Some(membre), None, jeton));
                }
            }
            (None, Some(app)) => {
                if APPLICATIONS_PRESENTEES.contains(&app.as_str())
                    && !mentions.iter().any(|(_, a, _)| a.as_deref() == Some(app.as_str()))
                {
                    mentions.push((None, Some(app), jeton));
                }
            }
            _ => {}
        }
    }
    let tags = regle::extraire_tags(&texte);

    // Écriture
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('publication:' || $1::text, 0))")
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    publications_du_jour(&mut *tx, moi).await?;
    // Décision n° 6 : les 3 premières publications d'un membre sont relues.
    // « Moi seul » ne se montre à personne : elle paraît et ne compte pas.
    let deja: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM social.publication WHERE auteur_id = $1 AND audience <> 'moi'")
        .bind(moi)
        .fetch_one(&mut *tx)
        .await?;
    let etat = if audience != "moi" && deja < regle::RELUES_AU_DEBUT { "relecture" } else { "publiee" };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO social.publication (auteur_id, texte, humeur, pays_id, audience, etat)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(moi)
    .bind(&texte)
    .bind(&humeur)
    .bind(pays_id)
    .bind(audience)
    .bind(etat)
    .fetch_one(&mut *tx)
    .await?;

    // Photos : écrites après l'insertion, effacées si la transaction échoue.
    let mut ecrits: Vec<String> = Vec::new();
    let resultat: Result<(), ApiErreur> = async {
        std::fs::create_dir_all(regle::dossier()).map_err(|e| ApiErreur::Upload(format!("Dossier des fichiers : {e}")))?;
        for (rang, (photo, alt)) in photos.iter().enumerate() {
            let nom = format!("{}.jpg", Uuid::new_v4());
            std::fs::write(regle::dossier().join(&nom), &photo.octets)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la photo : {e}")))?;
            ecrits.push(nom.clone());
            sqlx::query(
                "INSERT INTO social.publication_media (publication_id, rang, sorte, fichier, texte_alt, largeur, hauteur)
                 VALUES ($1, $2, 'photo', $3, $4, $5, $6)",
            )
            .bind(id)
            .bind(rang as i16)
            .bind(&nom)
            .bind(alt)
            .bind(photo.largeur as i32)
            .bind(photo.hauteur as i32)
            .execute(&mut *tx)
            .await?;
        }
        if let (Some(source), Some(duree)) = (envoi.video.as_deref(), duree_video) {
            sqlx::query(
                "INSERT INTO social.publication_media (publication_id, rang, sorte, fichier, duree_ms, traitement)
                 VALUES ($1, 0, 'video', $2, $3, 'conversion')",
            )
            .bind(id)
            .bind(source)
            .bind(duree)
            .execute(&mut *tx)
            .await?;
        }
        if let Some((url, l)) = &lien {
            sqlx::query(
                "INSERT INTO social.publication_media (publication_id, rang, sorte, lien_url, lien_reseau, lien_id, lien_vertical)
                 VALUES ($1, 0, 'lien', $2, $3, $4, $5)",
            )
            .bind(id)
            .bind(url)
            .bind(l.reseau)
            .bind(&l.id)
            .bind(l.vertical)
            .execute(&mut *tx)
            .await?;
        }
        if !lecteurs.is_empty() {
            sqlx::query("INSERT INTO social.publication_lecteur (publication_id, membre_id) SELECT $1, unnest($2::uuid[])")
                .bind(id)
                .bind(&lecteurs)
                .execute(&mut *tx)
                .await?;
        }
        for (membre, application, jeton) in &mentions {
            sqlx::query("INSERT INTO social.mention (publication_id, membre_id, application, jeton) VALUES ($1, $2, $3, $4)")
                .bind(id)
                .bind(membre)
                .bind(application)
                .bind(jeton)
                .execute(&mut *tx)
                .await?;
        }
        for (tag, libelle) in &tags {
            sqlx::query("INSERT INTO social.publication_tag (publication_id, tag, libelle) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(tag)
                .bind(libelle)
                .execute(&mut *tx)
                .await?;
        }
        Ok(())
    }
    .await;
    if let Err(e) = resultat {
        for nom in ecrits {
            let _ = std::fs::remove_file(regle::dossier().join(nom));
        }
        return Err(e);
    }
    tx.commit().await?;

    // La vidéo appartient désormais à la file de conversion.
    if let Some(source) = envoi.video.take() {
        publication_video::lancer(pool.get_ref().clone(), id, source);
    }
    if etat == "publiee" {
        notifier_mentions(pool.get_ref(), id).await;
    }

    let carte = regle::cartes(pool.get_ref(), Some(moi), Some(id), 1)
        .await?
        .pop()
        .map(|(_, d)| d)
        .ok_or_else(introuvable)?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(carte), error: None }))
}

async fn publications_du_jour<'e>(exec: impl sqlx::PgExecutor<'e>, moi: Uuid) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.publication WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(exec)
    .await?;
    if n >= regle::PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vingt publications par jour au plus. Revenez demain.".into()));
    }
    Ok(())
}

/// Prévient les amis identifiés qui peuvent lire la publication (jamais ceux
/// qui ne la verraient pas : la notification la révélerait).
pub async fn notifier_mentions(pool: &PgPool, id: Uuid) {
    let lignes: Vec<(Uuid, Option<String>, Uuid)> = sqlx::query_as(
        "SELECT m.membre_id, u.prenom, p.auteur_id FROM social.mention m
           JOIN social.publication p ON p.id = m.publication_id
           JOIN iam.utilisateur u ON u.id = p.auteur_id
          WHERE m.publication_id = $1 AND m.membre_id IS NOT NULL",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    for (membre, prenom, auteur) in lignes {
        if regle::visible(pool, id, Some(membre)).await.unwrap_or(false) {
            let qui = prenom.unwrap_or_else(|| "Un ami".into());
            notification::creer_notification_de(
                pool,
                membre,
                auteur,
                notification::fil::MENTION,
                &format!("{qui} vous a identifié dans une publication."),
                Some("/"),
            )
            .await;
        }
    }
}

// ── Lire, retirer, signaler ─────────────────────────────────────────────────

pub async fn lire(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let lecteur = extraire_utilisateur_id(&req);
    let carte = regle::cartes(pool.get_ref(), lecteur, Some(id.into_inner()), 1)
        .await?
        .pop()
        .map(|(_, d)| d)
        .ok_or_else(introuvable)?;
    Ok(ok(carte))
}

pub async fn retirer(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = id.into_inner();
    let fichiers: Vec<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT m.fichier, m.vignette FROM social.publication_media m
           JOIN social.publication p ON p.id = m.publication_id
          WHERE p.id = $1 AND p.auteur_id = $2 AND p.deleted_at IS NULL",
    )
    .bind(id)
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    let n = sqlx::query("UPDATE social.publication SET deleted_at = NOW(), updated_at = NOW() WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL")
        .bind(id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(introuvable());
    }
    // Les fichiers partent avec la publication ; les réactions aussi.
    for nom in fichiers.into_iter().flat_map(|(a, b)| [a, b]).flatten() {
        let _ = std::fs::remove_file(regle::dossier().join(nom));
    }
    sqlx::query("DELETE FROM social.reaction WHERE type_objet = 'publication' AND objet_id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct SignalementRequete {
    #[serde(default)]
    pub motif: Option<String>,
}

pub async fn signaler(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<SignalementRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = id.into_inner();
    if !regle::visible(pool.get_ref(), id, Some(moi)).await? {
        return Err(introuvable());
    }
    let motif = corps.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(|m| m.chars().take(300).collect::<String>());
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO social.signalement_publication (publication_id, membre_id, motif)
         SELECT $1, $2, $3 FROM social.publication WHERE id = $1 AND auteur_id <> $2
         ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(moi)
    .bind(motif)
    .execute(&mut *tx)
    .await?;
    // Au-delà du seuil, suspendue jusqu'à la décision de l'équipe.
    sqlx::query(
        "UPDATE social.publication p
            SET nombre_signalements = s.n,
                etat = CASE WHEN s.n > $2 AND p.etat = 'publiee' THEN 'suspendue' ELSE p.etat END,
                updated_at = NOW()
           -- Depuis la dernière décision de l'équipe : une publication rétablie
           -- repart de zéro, sans effacer l'historique des signalements.
           FROM (SELECT COUNT(*)::int AS n FROM social.signalement_publication sp
                  WHERE sp.publication_id = $1
                    AND sp.created_at > COALESCE((SELECT decide_at FROM social.publication WHERE id = $1), '-infinity')) s
          WHERE p.id = $1",
    )
    .bind(id)
    .bind(regle::SEUIL_SIGNALEMENTS)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "message": "L'équipe regarde cette publication sous 48 heures." })))
}

// ── Fichiers ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SignatureParams {
    pub l: Option<Uuid>,
    pub exp: Option<i64>,
    pub sig: Option<String>,
}

/// Peut-il relire les publications (pour voir celles qui ne sont pas parues) ?
async fn peut_moderer(pool: &PgPool, uid: Uuid) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS(
           SELECT 1 FROM iam.utilisateur_role ur
             JOIN iam.role_permission rp ON rp.role_id = ur.role_id
             JOIN iam.permission p ON p.id = rp.permission_id
            WHERE ur.utilisateur_id = $1
              AND p.type_ressource IN ('*', 'publication') AND p.action IN ('*', 'moderer'))",
    )
    .bind(uid)
    .fetch_one(pool)
    .await
    .unwrap_or(false)
}

pub async fn media(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, String)>,
    q: web::Query<SignatureParams>,
) -> Result<HttpResponse, ApiErreur> {
    let (id, nom) = chemin.into_inner();
    let refus = || ApiErreur::NonTrouve("Fichier introuvable".into());
    if !regle::nom_sur(&nom) {
        return Err(refus());
    }
    let ligne: Option<(String, String)> = sqlx::query_as(
        "SELECT p.audience, p.etat FROM social.publication p
           JOIN social.publication_media m ON m.publication_id = p.id
          WHERE p.id = $1 AND (m.fichier = $2 OR m.vignette = $2) AND p.deleted_at IS NULL",
    )
    .bind(id)
    .bind(&nom)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some((audience, etat)) = ligne else { return Err(refus()) };
    let autorise = if audience == "public" && etat == "publiee" {
        true
    } else if let (Some(l), Some(exp), Some(sig)) = (q.l, q.exp, q.sig.as_deref()) {
        regle::verifier_signature(id, &nom, l, exp, sig)
            && (regle::visible(pool.get_ref(), id, Some(l)).await? || peut_moderer(pool.get_ref(), l).await)
    } else {
        false
    };
    if !autorise {
        return Err(refus());
    }
    let fichier = actix_files::NamedFile::open_async(regle::dossier().join(&nom)).await.map_err(|_| refus())?;
    let mut reponse = fichier.use_etag(true).use_last_modified(true).into_response(&req);
    let entetes = reponse.headers_mut();
    let cache = if audience == "public" { "public, max-age=86400" } else { "private, max-age=3600" };
    entetes.insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static(cache));
    entetes.insert(
        actix_web::http::header::X_CONTENT_TYPE_OPTIONS,
        actix_web::http::header::HeaderValue::from_static("nosniff"),
    );
    Ok(reponse)
}

// ── Suggestions @ et # ──────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SuggestionsParams {
    pub sorte: String,
    #[serde(default)]
    pub q: String,
}

pub async fn suggestions(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    p: web::Query<SuggestionsParams>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let q = regle::normaliser(p.q.trim());
    if q.chars().count() > 40 {
        return Ok(ok(Vec::<Value>::new()));
    }
    match p.sorte.as_str() {
        // On n'identifie que ses amis non bloqués (note, partie 17).
        "amis" => {
            let lignes: Vec<(Uuid, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
                "SELECT u.id, u.prenom, u.nom, u.photo_url
                   FROM social.amitie a
                   JOIN iam.utilisateur u ON u.id = CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END
                  WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1)
                    AND u.deleted_at IS NULL
                    AND NOT EXISTS (SELECT 1 FROM social.blocage b
                                     WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $1))
                  ORDER BY u.prenom, u.nom",
            )
            .bind(moi)
            .fetch_all(pool.get_ref())
            .await?;
            let commence = |s: &Option<String>| {
                s.as_deref().is_some_and(|s| regle::normaliser(s).split([' ', '-', '_']).any(|m| m.starts_with(&q)))
            };
            let amis: Vec<Value> = lignes
                .into_iter()
                .filter(|(_, prenom, nom, _)| q.is_empty() || commence(prenom) || commence(nom))
                // Rien de tapé : tous les amis (choix de l'audience, cercles).
                .take(if q.is_empty() { 500 } else { 8 })
                .map(|(id, prenom, nom, photo)| json!({ "id": id, "prenom": prenom, "nom": nom, "photo_url": photo }))
                .collect();
            Ok(ok(amis))
        }
        // Les mots-clés déjà employés, les plus fréquents d'abord.
        "tags" => {
            let lignes: Vec<(String, String)> = sqlx::query_as(
                "SELECT tag, MIN(libelle) FROM social.publication_tag
                  WHERE tag LIKE $1 || '%' GROUP BY tag ORDER BY COUNT(*) DESC, tag LIMIT 24",
            )
            .bind(q.replace(['%', '_', '\\'], ""))
            .fetch_all(pool.get_ref())
            .await?;
            Ok(ok(lignes.into_iter().map(|(tag, libelle)| json!({ "tag": tag, "libelle": libelle })).collect::<Vec<_>>()))
        }
        _ => Err(ApiErreur::Validation("Sorte de suggestion inconnue".into())),
    }
}

// ── Cercles ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct CercleRequete {
    pub nom: String,
    pub membres: Vec<Uuid>,
}

pub async fn mes_cercles(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let lignes: Vec<(Uuid, String, Value)> = sqlx::query_as(
        "SELECT c.id, c.nom,
                COALESCE(jsonb_agg(jsonb_build_object('id', u.id, 'prenom', u.prenom, 'nom', u.nom, 'photo_url', u.photo_url)
                                   ORDER BY u.prenom) FILTER (WHERE u.id IS NOT NULL), '[]'::jsonb)
           FROM social.cercle c
           LEFT JOIN social.cercle_membre m ON m.cercle_id = c.id
           LEFT JOIN iam.utilisateur u ON u.id = m.membre_id AND u.deleted_at IS NULL
          WHERE c.createur_id = $1
          GROUP BY c.id ORDER BY c.created_at",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().map(|(id, nom, membres)| json!({ "id": id, "nom": nom, "membres": membres })).collect::<Vec<_>>()))
}

async fn verifier_cercle(pool: &PgPool, moi: Uuid, c: &CercleRequete) -> Result<(String, Vec<Uuid>), ApiErreur> {
    let nom = c.nom.trim().to_string();
    if nom.is_empty() {
        return Err(ApiErreur::Validation("Donnez un nom à ce cercle.".into()));
    }
    if nom.chars().count() > 30 {
        return Err(ApiErreur::Validation("30 caractères au plus".into()));
    }
    let mut membres = c.membres.clone();
    membres.sort();
    membres.dedup();
    if membres.len() > MEMBRES_PAR_CERCLE_MAX {
        return Err(ApiErreur::Validation(format!("{MEMBRES_PAR_CERCLE_MAX} personnes au plus")));
    }
    let amis: Vec<Uuid> = sqlx::query_scalar(
        "SELECT u FROM unnest($2::uuid[]) AS u
          WHERE EXISTS (SELECT 1 FROM social.amitie a
                         WHERE a.utilisateur_a_id = LEAST($1::uuid, u) AND a.utilisateur_b_id = GREATEST($1::uuid, u))",
    )
    .bind(moi)
    .bind(&membres)
    .fetch_all(pool)
    .await?;
    membres.retain(|m| amis.contains(m));
    if membres.is_empty() {
        return Err(ApiErreur::Validation("Choisissez au moins une personne.".into()));
    }
    Ok((nom, membres))
}

async fn ecrire_membres(tx: &mut sqlx::PgConnection, cercle: Uuid, membres: &[Uuid]) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM social.cercle_membre WHERE cercle_id = $1").bind(cercle).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO social.cercle_membre (cercle_id, membre_id) SELECT $1, unnest($2::uuid[])")
        .bind(cercle)
        .bind(membres)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

pub async fn creer_cercle(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CercleRequete>) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let (nom, membres) = verifier_cercle(pool.get_ref(), moi, &corps).await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM social.cercle WHERE createur_id = $1").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= CERCLES_MAX {
        return Err(ApiErreur::LimiteAtteinte(format!("{CERCLES_MAX} cercles au plus")));
    }
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO social.cercle (createur_id, nom) VALUES ($1, $2) RETURNING id")
        .bind(moi)
        .bind(&nom)
        .fetch_one(&mut *tx)
        .await?;
    ecrire_membres(&mut tx, id, &membres).await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": id })))
}

pub async fn modifier_cercle(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<CercleRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = id.into_inner();
    let (nom, membres) = verifier_cercle(pool.get_ref(), moi, &corps).await?;
    let mut tx = pool.begin().await?;
    let n = sqlx::query("UPDATE social.cercle SET nom = $3, updated_at = NOW() WHERE id = $1 AND createur_id = $2")
        .bind(id)
        .bind(moi)
        .bind(&nom)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Cercle introuvable".into()));
    }
    // Les publications déjà faites gardent leurs lecteurs (copiés).
    ecrire_membres(&mut tx, id, &membres).await?;
    tx.commit().await?;
    Ok(ok(json!({ "id": id })))
}

pub async fn supprimer_cercle(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let n = sqlx::query("DELETE FROM social.cercle WHERE id = $1 AND createur_id = $2")
        .bind(id.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Cercle introuvable".into()));
    }
    Ok(ok(json!({})))
}
