//! Routes publiques et membres des concours (feature 014, famille B).
//!
//! Chaque handler commence par `resoudre_concours` (PC1) : lire un concours
//! fait avancer son cycle. Pendant l'appel et le vote, rien de ce qui sort
//! d'ici ne dit qui a déposé quoi (FR-039).

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel};
use crate::models::jeu_concours::{
    AuteurParticipation, ConcoursPublic, ConcoursRow, MaParticipation, MoiConcours,
    ParticipationAnonyme, Phase, MA_PARTICIPATION, PARTICIPATION_ANONYME,
};
use crate::services::{image_validation, video};
use crate::services::jeu_concours::{self as cycle};
use crate::ApiResponse;

/// Poids et longueur bornés d'un dépôt.
const TAILLE_MAX_LECTURE: usize = 15 * 1024 * 1024;
const LEGENDE_MAX: usize = 200;
const RECIT_MIN: usize = 40;
const RECIT_MAX: usize = 2000;

async fn compter(pool: &PgPool, sql: &str, a: Uuid, b: Option<Uuid>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(sql).bind(a).bind(b).fetch_one(pool).await
}

/// Le concours tel que le public le voit, avec le bloc `moi` si un membre lit.
async fn vue_publique(
    pool: &PgPool,
    concours: ConcoursRow,
    membre: Option<Uuid>,
) -> Result<ConcoursPublic, ApiErreur> {
    let phase = concours.phase(Utc::now());
    let publiees = cycle::compter_publiees(pool, concours.id).await?;

    let moi = match membre {
        None => None,
        Some(m) => {
            let participations = sqlx::query_as::<_, MaParticipation>(&format!(
                "SELECT {MA_PARTICIPATION} FROM jeu.participation
                  WHERE concours_id = $1 AND auteur_id = $2 AND etat <> 'retiree'
                  ORDER BY created_at"
            ))
            .bind(concours.id)
            .bind(m)
            .fetch_all(pool)
            .await?;
            let actives = participations.iter().filter(|p| matches!(p.etat.as_str(), "en_attente" | "publiee")).count();
            let votes = compter(
                pool,
                "SELECT COUNT(*) FROM jeu.confrontation WHERE concours_id = $1 AND votant_id = $2 AND choix_id IS NOT NULL",
                concours.id,
                Some(m),
            )
            .await?;
            Some(MoiConcours {
                peut_participer: phase == Phase::Appel && (actives as i16) < concours.participations_max,
                peut_voter: phase == Phase::Vote && concours.votes_max.is_none_or(|max| votes < i64::from(max)),
                participations,
                votes_exprimes: votes,
                votes_max: concours.votes_max,
            })
        }
    };

    Ok(ConcoursPublic {
        id: concours.id,
        format: concours.format,
        titre: concours.titre,
        theme: concours.theme,
        reglement: concours.reglement,
        rattachement: concours.rattachement,
        image_url: concours.image_url,
        phase,
        appel_debut: concours.appel_debut,
        vote_debut: concours.vote_debut,
        vote_fin: concours.vote_fin,
        participations_max: concours.participations_max,
        jury: concours.jury,
        motif_annulation: concours.motif_annulation,
        participations_publiees: publiees,
        mode: concours.mode,
        taille_tableau: concours.taille_tableau,
        duree_tour_heures: concours.duree_tour_heures,
        qualification: concours.qualification,
        collection: concours.collection.clone(),
        recit_requis: concours.recit_requis,
        moi,
    })
}

#[derive(Debug, Deserialize)]
pub struct ConcoursPublicsQuery {
    /// `appel`, `vote`, `resultats`, `en_cours` (appel ou vote), `termines`.
    pub phase: Option<String>,
    pub rattachement: Option<String>,
    pub page: Option<i64>,
    pub taille: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PageConcours {
    pub elements: Vec<ConcoursPublic>,
    pub total: usize,
}

/// GET /api/jeu/concours — public. Les concours à venir ne sont pas listés :
/// on n'annonce pas un appel qui n'est pas encore ouvert.
pub async fn lister_concours(
    pool: web::Data<PgPool>,
    params: web::Query<ConcoursPublicsQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let rattachement = params.rattachement.as_deref().map(str::trim).filter(|r| !r.is_empty());
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.concours
          WHERE ($1::text IS NULL OR rattachement = $1) AND appel_debut <= NOW()
          ORDER BY vote_fin DESC",
    )
    .bind(rattachement)
    .fetch_all(pool.get_ref())
    .await?;

    let filtre = params.phase.as_deref().unwrap_or("");
    let mut elements = Vec::new();
    for id in ids {
        let concours = cycle::resoudre_concours(pool.get_ref(), id).await?; // PC1
        let phase = concours.phase(Utc::now());
        let retenu = match filtre {
            "" => true,
            "en_cours" => matches!(phase, Phase::Appel | Phase::Vote | Phase::Tableau),
            "termines" => matches!(phase, Phase::Resultats | Phase::Deliberation),
            autre => phase.code() == autre,
        };
        // Un concours annulé ne s'affiche que si on le demande.
        if retenu && (phase != Phase::Annule || filtre == "annule") {
            elements.push(vue_publique(pool.get_ref(), concours, None).await?);
        }
    }

    let taille = params.taille.unwrap_or(12).clamp(1, 50) as usize;
    let page = params.page.unwrap_or(1).max(1) as usize;
    let total = elements.len();
    let elements = elements.into_iter().skip((page - 1) * taille).take(taille).collect();
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(PageConcours { elements, total }), error: None }))
}

/// GET /api/jeu/concours/{id} — public, jeton facultatif.
pub async fn obtenir_concours(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let concours = cycle::resoudre_concours(pool.get_ref(), path.into_inner()).await?;
    if concours.phase(Utc::now()) == Phase::AVenir {
        return Err(ApiErreur::NonTrouve("Concours introuvable".into()));
    }
    let vue = vue_publique(pool.get_ref(), concours, joueur_optionnel(&req)).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(vue), error: None }))
}

/// Une participation de la galerie une fois les résultats établis : l'auteur
/// est révélé, avec le rang et la proportion de confrontations gagnées.
#[derive(Debug, Serialize, FromRow)]
pub struct ParticipationClassee {
    pub id: Uuid,
    pub media_type: String,
    pub media_url: String,
    pub legende: Option<String>,
    pub recit: Option<String>,
    pub annee: Option<i16>,
    pub vignette_url: Option<String>,
    pub duree_ms: Option<i32>,
    pub auteur_id: Uuid,
    pub auteur_nom: String,
    pub auteur_prenom: String,
    pub auteur_photo_url: Option<String>,
    pub rang: Option<i16>,
    pub taux: Option<f64>,
    pub duels: Option<i32>,
    pub sous_seuil: Option<bool>,
    pub place_jury: Option<i16>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Galerie {
    Anonyme(Vec<ParticipationAnonyme>),
    Classee(Vec<serde_json::Value>),
}

/// GET /api/jeu/concours/{id}/participations — public.
///
/// Appel et vote : les participations publiées, SANS auteur, dans un ordre
/// tiré à chaque lecture (un ordre fixe trahirait l'ordre de dépôt ou un
/// classement). Résultats : classées, auteurs révélés. Annulé : auteurs
/// révélés, sans classement.
pub async fn galerie(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let concours = cycle::resoudre_concours(pool.get_ref(), path.into_inner()).await?;
    let phase = concours.phase(Utc::now());

    let data = match phase {
        Phase::AVenir => return Err(ApiErreur::NonTrouve("Concours introuvable".into())),
        Phase::Appel | Phase::Vote | Phase::Tableau | Phase::Deliberation => Galerie::Anonyme(
            sqlx::query_as::<_, ParticipationAnonyme>(&format!(
                "SELECT {PARTICIPATION_ANONYME} FROM jeu.participation
                  WHERE concours_id = $1 AND etat = 'publiee' ORDER BY random() LIMIT 300"
            ))
            .bind(concours.id)
            .fetch_all(pool.get_ref())
            .await?,
        ),
        Phase::Resultats | Phase::Annule => Galerie::Classee(participations_classees(pool.get_ref(), concours.id).await?),
    };
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

/// Les participations publiées d'un concours clos, classées, auteurs révélés.
pub async fn participations_classees(pool: &PgPool, concours_id: Uuid) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let lignes = sqlx::query_as::<_, ParticipationClassee>(
        "SELECT p.id, p.media_type, p.media_url, p.legende, p.recit, p.annee, p.vignette_url, p.duree_ms,
                u.id AS auteur_id, u.nom AS auteur_nom, u.prenom AS auteur_prenom, u.photo_url AS auteur_photo_url,
                r.rang, (r.taux * 100)::float8 AS taux, r.duels, r.sous_seuil, r.place_jury
           FROM jeu.participation p
           JOIN iam.utilisateur u ON u.id = p.auteur_id
           LEFT JOIN jeu.resultat_concours r ON r.participation_id = p.id
          WHERE p.concours_id = $1 AND p.etat = 'publiee'
          ORDER BY r.rang NULLS LAST, p.created_at",
    )
    .bind(concours_id)
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|l| {
            serde_json::json!({
                "id": l.id, "media_type": l.media_type, "media_url": l.media_url,
                "legende": l.legende, "recit": l.recit, "annee": l.annee,
                "vignette_url": l.vignette_url, "duree_ms": l.duree_ms,
                "auteur": AuteurParticipation {
                    id: l.auteur_id, nom: l.auteur_nom, prenom: l.auteur_prenom,
                    photo_url: l.auteur_photo_url,
                },
                "rang": l.rang, "taux": l.taux.map(|t| (t * 10.0).round() / 10.0),
                "duels": l.duels, "sous_seuil": l.sous_seuil, "place_jury": l.place_jury,
            })
        })
        .collect())
}

/// GET /api/jeu/memoire-des-familles — la galerie permanente (feature 019) :
/// chaque édition terminée de la collection, la plus récente d'abord, avec
/// ses participations classées et ses auteurs.
pub async fn memoire_des_familles(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.concours WHERE collection = 'memoire_familles' AND etat <> 'annule' ORDER BY vote_fin DESC LIMIT 20",
    )
    .fetch_all(pool.get_ref())
    .await?;
    let mut editions = Vec::new();
    for id in ids {
        let c = cycle::resoudre_concours(pool.get_ref(), id).await?; // PC1
        let phase = c.phase(Utc::now());
        let participations = if phase == Phase::Resultats {
            participations_classees(pool.get_ref(), id).await?
        } else {
            Vec::new()
        };
        editions.push(serde_json::json!({
            "id": c.id, "titre": c.titre, "theme": c.theme, "image_url": c.image_url,
            "phase": phase, "vote_fin": c.vote_fin, "resultats_at": c.resultats_at, "jury": c.jury,
            "participations": participations,
        }));
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(editions), error: None }))
}

// ─── Dépôt ───────────────────────────────────────────────────────────────────

/// Ce qu'un formulaire de dépôt a envoyé. La vidéo, lourde, est écrite au fil
/// de l'eau dans un fichier temporaire, jamais tenue en mémoire.
struct Depot {
    photo: Option<Vec<u8>>,
    video: Option<std::path::PathBuf>,
    legende: Option<String>,
    recit: Option<String>,
    annee: Option<i16>,
    apercu_s: f64,
    /// Le champ `recit` a-t-il été envoyé (même vide) ?
    recit_envoye: bool,
}

impl Drop for Depot {
    /// Un dépôt abandonné (refus, coupure) ne laisse pas de fichier temporaire.
    fn drop(&mut self) {
        if let Some(v) = self.video.take() {
            let _ = std::fs::remove_file(v);
        }
    }
}

async fn lire_depot(mut payload: actix_multipart::Multipart, dossier: &str) -> Result<Depot, ApiErreur> {
    use futures_util::StreamExt;
    use std::io::Write;
    let mut depot = Depot { photo: None, video: None, legende: None, recit: None, annee: None, apercu_s: 0.0, recit_envoye: false };
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        if nom == "video" {
            std::fs::create_dir_all(dossier)
                .map_err(|e| ApiErreur::Upload(format!("Impossible de créer le répertoire : {e}")))?;
            let chemin = std::path::PathBuf::from(format!("{dossier}/{}.source", Uuid::new_v4()));
            let mut fichier = std::fs::File::create(&chemin)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la vidéo : {e}")))?;
            depot.video = Some(chemin);
            let mut poids: u64 = 0;
            while let Some(morceau) = champ.next().await {
                let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                poids += morceau.len() as u64;
                if poids > video::POIDS_MAX {
                    return Err(ApiErreur::Validation(format!(
                        "Vidéo trop lourde : {} Mo au plus. Filmez en 1080p plutôt qu'en 4K.",
                        video::POIDS_MAX / (1024 * 1024)
                    )));
                }
                fichier.write_all(&morceau).map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la vidéo : {e}")))?;
            }
            if poids == 0 {
                depot.video = None;
            }
            continue;
        }
        let mut contenu: Vec<u8> = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
            if contenu.len() + morceau.len() > TAILLE_MAX_LECTURE {
                return Err(ApiErreur::Validation("Photo trop lourde : 15 Mo au plus".into()));
            }
            contenu.extend_from_slice(&morceau);
        }
        let texte = || String::from_utf8_lossy(&contenu).trim().to_string();
        match nom.as_str() {
            "photo" if !contenu.is_empty() => depot.photo = Some(contenu),
            "legende" => {
                let t = texte();
                if t.chars().count() > LEGENDE_MAX {
                    return Err(ApiErreur::Validation(format!("Légende : {LEGENDE_MAX} signes au plus")));
                }
                depot.legende = Some(t).filter(|t| !t.is_empty());
            }
            "recit" => {
                depot.recit_envoye = true;
                depot.recit = Some(texte()).filter(|t| !t.is_empty());
            }
            "annee" => {
                let t = texte();
                if !t.is_empty() {
                    let a: i16 = t.parse().map_err(|_| ApiErreur::Validation("Année : un nombre, par exemple 1965".into()))?;
                    let max = Utc::now().format("%Y").to_string().parse::<i16>().unwrap_or(2100);
                    if !(1850..=max).contains(&a) {
                        return Err(ApiErreur::Validation(format!("Année : entre 1850 et {max}")));
                    }
                    depot.annee = Some(a);
                }
            }
            "apercu_s" => depot.apercu_s = texte().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.0),
            _ => {}
        }
    }
    Ok(depot)
}

/// Le récit d'une participation : 40 à 2 000 signes, obligatoire si le
/// concours l'exige (feature 019, Mémoire des familles).
fn controler_recit(concours: &ConcoursRow, recit: &Option<String>) -> Result<(), ApiErreur> {
    match recit {
        None if concours.recit_requis => Err(ApiErreur::Validation(
            "Racontez l'histoire de cette photo : qui, où, quand (40 signes au moins)".into(),
        )),
        Some(r) if !(RECIT_MIN..=RECIT_MAX).contains(&r.chars().count()) => Err(ApiErreur::Validation(format!(
            "Récit : de {RECIT_MIN} à {RECIT_MAX} signes ({} actuellement)",
            r.chars().count()
        ))),
        _ => Ok(()),
    }
}

/// Le média déposé, prêt à enregistrer : URL, type, et pour une vidéo sa
/// vignette, sa durée et son poids.
struct MediaDepose {
    url: String,
    media_type: &'static str,
    vignette_url: Option<String>,
    duree_ms: Option<i32>,
    poids_octets: Option<i64>,
}

/// Contrôle et enregistre le média du dépôt selon le format du concours. Un
/// concours ne mélange jamais photos et vidéos (spec 015, FR-001).
async fn media_du_depot(
    upload_dir: &str,
    concours: &ConcoursRow,
    depot: &mut Depot,
) -> Result<Option<MediaDepose>, ApiErreur> {
    if concours.format == "video" {
        if depot.photo.is_some() {
            return Err(ApiErreur::Validation("Ce défi attend une vidéo, pas une photo".into()));
        }
        let Some(source) = depot.video.take() else { return Ok(None) };
        let v = video::traiter(source, depot.apercu_s).await?;
        let url = |p: &std::path::Path| {
            format!("/uploads/jeu/concours/{}/{}", concours.id, p.file_name().unwrap_or_default().to_string_lossy())
        };
        return Ok(Some(MediaDepose {
            url: url(&v.fichier),
            media_type: "video",
            vignette_url: Some(url(&v.vignette)),
            duree_ms: Some(v.duree_ms),
            poids_octets: Some(v.poids_octets),
        }));
    }
    if depot.video.is_some() {
        return Err(ApiErreur::Validation("Ce concours attend une photo, pas une vidéo".into()));
    }
    let Some(octets) = depot.photo.take() else { return Ok(None) };
    Ok(Some(MediaDepose {
        url: enregistrer_photo(upload_dir, concours.id, &octets)?,
        media_type: "image",
        vignette_url: None,
        duree_ms: None,
        poids_octets: None,
    }))
}

/// Normalise la photo (EXIF retirées) et l'écrit sous `uploads/jeu/concours/{id}/`.
fn enregistrer_photo(upload_dir: &str, concours_id: Uuid, octets: &[u8]) -> Result<String, ApiErreur> {
    let (normalisee, format, _, _) =
        image_validation::normaliser_photo(octets).map_err(|e| ApiErreur::Validation(e.message()))?;
    let nom = format!("{}.{}", Uuid::new_v4(), format.extension());
    let dossier = format!("{upload_dir}/jeu/concours/{concours_id}");
    std::fs::create_dir_all(&dossier)
        .map_err(|e| ApiErreur::Upload(format!("Impossible de créer le répertoire : {e}")))?;
    std::fs::write(format!("{dossier}/{nom}"), normalisee)
        .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la photo : {e}")))?;
    Ok(format!("/uploads/jeu/concours/{concours_id}/{nom}"))
}

/// Refuse si le membre a déjà autant de participations actives que permis.
/// À appeler SOUS le verrou de la ligne du concours.
async fn verifier_plafond(
    conn: &mut sqlx::PgConnection,
    concours: &ConcoursRow,
    membre: Uuid,
) -> Result<(), ApiErreur> {
    let actives: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM jeu.participation
          WHERE concours_id = $1 AND auteur_id = $2 AND etat IN ('en_attente', 'publiee')",
    )
    .bind(concours.id)
    .bind(membre)
    .fetch_one(&mut *conn)
    .await?;
    if actives >= i64::from(concours.participations_max) {
        return Err(ApiErreur::Conflit(if concours.participations_max == 1 {
            "Vous avez déjà une photo dans ce concours".into()
        } else {
            format!("Vous avez déjà {} photos dans ce concours, le maximum", concours.participations_max)
        }));
    }
    Ok(())
}

async fn verrouiller(conn: &mut sqlx::PgConnection, id: Uuid) -> Result<ConcoursRow, ApiErreur> {
    use crate::models::jeu_concours::CONCOURS_COLONNES;
    sqlx::query_as::<_, ConcoursRow>(&format!("SELECT {CONCOURS_COLONNES} FROM jeu.concours c WHERE c.id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Concours introuvable".into()))
}

fn exiger_appel(concours: &ConcoursRow) -> Result<(), ApiErreur> {
    if concours.phase(Utc::now()) != Phase::Appel {
        // Le fuseau du membre n'est pas connu du serveur : la date est en UTC.
        return Err(ApiErreur::Conflit(format!(
            "L'appel à participation est clos depuis le {} (UTC)",
            concours.vote_debut.format("%d/%m/%Y à %H:%M")
        )));
    }
    Ok(())
}

/// POST /api/jeu/concours/{id}/participations — membre (multipart : `photo`
/// ou `video`, `legende`, `recit`, `annee`, `apercu_s`).
pub async fn deposer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    path: web::Path<Uuid>,
    payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let id = path.into_inner();
    let concours = cycle::resoudre_concours(pool.get_ref(), id).await?;
    exiger_appel(&concours)?;

    let dossier = format!("{}/jeu/concours/{id}", upload_dir.get_ref());
    let mut depot = lire_depot(payload, &dossier).await?;
    controler_recit(&concours, &depot.recit)?;
    let media = media_du_depot(upload_dir.get_ref(), &concours, &mut depot)
        .await?
        .ok_or_else(|| ApiErreur::Validation(if concours.format == "video" { "Choisissez une vidéo" } else { "Choisissez une photo" }.into()))?;

    let mut tx = pool.begin().await?;
    let concours = verrouiller(&mut tx, id).await?;
    exiger_appel(&concours)?;
    verifier_plafond(&mut tx, &concours, membre).await?;
    let creee = sqlx::query_as::<_, MaParticipation>(&format!(
        "INSERT INTO jeu.participation (concours_id, auteur_id, media_url, media_type, legende, recit, annee,
                                        vignette_url, duree_ms, poids_octets)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {MA_PARTICIPATION}"
    ))
    .bind(id)
    .bind(membre)
    .bind(&media.url)
    .bind(media.media_type)
    .bind(&depot.legende)
    .bind(&depot.recit)
    .bind(depot.annee)
    .bind(&media.vignette_url)
    .bind(media.duree_ms)
    .bind(media.poids_octets)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(creee), error: None }))
}

async fn participation_du_membre(
    pool: &PgPool,
    concours_id: Uuid,
    pid: Uuid,
    membre: Uuid,
) -> Result<MaParticipation, ApiErreur> {
    sqlx::query_as::<_, MaParticipation>(&format!(
        "SELECT {MA_PARTICIPATION} FROM jeu.participation WHERE id = $1 AND concours_id = $2 AND auteur_id = $3"
    ))
    .bind(pid)
    .bind(concours_id)
    .bind(membre)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Participation introuvable".into()))
}

/// PUT /api/jeu/concours/{id}/participations/{pid} — membre, auteur (multipart).
///
/// Remplace la photo et/ou la légende tant que la participation n'est pas
/// publiée. Une participation refusée qu'on remplace repasse en attente.
pub async fn remplacer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    path: web::Path<(Uuid, Uuid)>,
    payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let (id, pid) = path.into_inner();
    let concours = cycle::resoudre_concours(pool.get_ref(), id).await?;
    exiger_appel(&concours)?;
    let avant = participation_du_membre(pool.get_ref(), id, pid, membre).await?;
    if !matches!(avant.etat.as_str(), "en_attente" | "rejetee") {
        return Err(ApiErreur::Conflit(
            "Une photo publiée ne se remplace plus : retirez-la si vous le souhaitez".into(),
        ));
    }

    let dossier = format!("{}/jeu/concours/{id}", upload_dir.get_ref());
    let mut depot = lire_depot(payload, &dossier).await?;
    // Un récit non renvoyé garde l'ancien ; renvoyé vide, il est retiré.
    let recit = if depot.recit_envoye { depot.recit.clone() } else { avant.recit.clone() };
    controler_recit(&concours, &recit)?;
    let annee = depot.annee.or(avant.annee);
    let media = media_du_depot(upload_dir.get_ref(), &concours, &mut depot).await?;

    let mut tx = pool.begin().await?;
    let concours = verrouiller(&mut tx, id).await?;
    exiger_appel(&concours)?;
    if avant.etat == "rejetee" {
        // Repasser en attente rend la participation active : le plafond compte.
        verifier_plafond(&mut tx, &concours, membre).await?;
    }
    let (media_url, vignette_url, duree_ms, poids) = match &media {
        Some(m) => (m.url.clone(), m.vignette_url.clone(), m.duree_ms, m.poids_octets),
        None => (avant.media_url.clone(), avant.vignette_url.clone(), avant.duree_ms, None),
    };
    let legende = if media.is_some() || depot.legende.is_some() { depot.legende.clone() } else { avant.legende.clone() };
    let apres = sqlx::query_as::<_, MaParticipation>(&format!(
        "UPDATE jeu.participation
            SET media_url = $2, legende = $3, recit = $4, annee = $5, vignette_url = $6, duree_ms = $7,
                poids_octets = COALESCE($8, poids_octets),
                etat = 'en_attente', motif_rejet = NULL, modere_par = NULL, modere_at = NULL, updated_at = NOW()
          WHERE id = $1
          RETURNING {MA_PARTICIPATION}"
    ))
    .bind(pid)
    .bind(&media_url)
    .bind(&legende)
    .bind(&recit)
    .bind(annee)
    .bind(&vignette_url)
    .bind(duree_ms)
    .bind(poids)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(apres), error: None }))
}

/// DELETE /api/jeu/concours/{id}/participations/{pid} — membre, auteur.
/// Retirée, elle sort du vote ; ses confrontations ne compteront plus.
pub async fn retirer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let (id, pid) = path.into_inner();
    let concours = cycle::resoudre_concours(pool.get_ref(), id).await?;
    if matches!(concours.phase(Utc::now()), Phase::Resultats | Phase::Annule) {
        return Err(ApiErreur::Conflit("Ce concours est terminé : sa galerie est figée".into()));
    }
    participation_du_membre(pool.get_ref(), id, pid, membre).await?;
    sqlx::query(
        "UPDATE jeu.participation SET etat = 'retiree', updated_at = NOW()
          WHERE id = $1 AND etat IN ('en_attente', 'publiee', 'rejetee')",
    )
    .bind(pid)
    .execute(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "retiree": true })), error: None }))
}

/// Une participation dans « Mes activités », avec son concours et, une fois les
/// résultats établis, son rang et ce qu'elle a rapporté.
#[derive(Debug, Serialize, FromRow)]
pub struct ParticipationHistorique {
    pub id: Uuid,
    pub concours_id: Uuid,
    pub concours_titre: String,
    pub etat: String,
    pub media_type: String,
    pub media_url: String,
    pub vignette_url: Option<String>,
    pub legende: Option<String>,
    pub motif_rejet: Option<String>,
    pub created_at: DateTime<Utc>,
    pub rang: Option<i16>,
    pub taux: Option<f64>,
    pub gain: i64,
    #[sqlx(skip)]
    pub phase: Option<Phase>,
}

/// GET /api/jeu/concours/mes-participations — membre.
pub async fn mes_participations(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let concours_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT concours_id FROM jeu.participation WHERE auteur_id = $1",
    )
    .bind(membre)
    .fetch_all(pool.get_ref())
    .await?;
    let mut phases = std::collections::HashMap::new();
    for id in concours_ids {
        let c = cycle::resoudre_concours(pool.get_ref(), id).await?; // PC1
        phases.insert(id, c.phase(Utc::now()));
    }

    let mut lignes = sqlx::query_as::<_, ParticipationHistorique>(
        "SELECT p.id, p.concours_id, c.titre AS concours_titre, p.etat, p.media_type, p.media_url, p.vignette_url, p.legende,
                p.motif_rejet, p.created_at, r.rang, (r.taux * 100)::float8 AS taux,
                COALESCE((SELECT SUM(g.montant) FROM jeu.gain g
                           WHERE g.annule_at IS NULL AND g.utilisateur_id = p.auteur_id
                             AND g.cle_idempotence IN ('concours:' || c.id || ':participation:' || p.id,
                                                       'concours:' || c.id || ':podium:' || p.id)), 0) AS gain
           FROM jeu.participation p
           JOIN jeu.concours c ON c.id = p.concours_id
           LEFT JOIN jeu.resultat_concours r ON r.participation_id = p.id
          WHERE p.auteur_id = $1 AND p.etat <> 'retiree'
          ORDER BY p.created_at DESC",
    )
    .bind(membre)
    .fetch_all(pool.get_ref())
    .await?;
    for l in &mut lignes {
        l.phase = phases.get(&l.concours_id).copied();
        l.taux = l.taux.map(|t| (t * 10.0).round() / 10.0);
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(lignes), error: None }))
}

// ─── Vote ────────────────────────────────────────────────────────────────────

async fn concours_en_vote(pool: &PgPool, id: Uuid) -> Result<ConcoursRow, ApiErreur> {
    let concours = cycle::resoudre_concours(pool, id).await?; // PC1
    if concours.phase(Utc::now()) != Phase::Vote {
        return Err(ApiErreur::Conflit("Le vote de ce concours n'est pas ouvert".into()));
    }
    Ok(concours)
}

/// POST /api/jeu/concours/{id}/confrontations — membre.
/// Rend la paire ouverte du votant, ou en tire une nouvelle.
pub async fn confrontation_courante(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let votant = garde_joueur(pool.get_ref(), &req).await?;
    let concours = concours_en_vote(pool.get_ref(), path.into_inner()).await?;
    let tirage = cycle::tirer_confrontation(pool.get_ref(), &concours, votant).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(tirage), error: None }))
}

#[derive(Debug, Deserialize)]
pub struct VoteRequest {
    /// `gauche` ou `droite`.
    pub choix: String,
}

/// POST /api/jeu/concours/{id}/confrontations/{cid}/voter — membre.
/// Renvoie directement la paire suivante, pour enchaîner sans aller-retour.
pub async fn voter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<VoteRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let votant = garde_joueur(pool.get_ref(), &req).await?;
    let (id, confrontation) = path.into_inner();
    let gauche = match body.choix.as_str() {
        "gauche" => true,
        "droite" => false,
        _ => return Err(ApiErreur::Validation("Choix attendu : gauche ou droite".into())),
    };
    let concours = concours_en_vote(pool.get_ref(), id).await?;
    let suivante = cycle::voter(pool.get_ref(), &concours, votant, confrontation, gauche).await?;
    crate::services::jeu::noter_activite(pool.get_ref(), votant).await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(suivante), error: None }))
}

#[derive(Debug, Deserialize)]
pub struct IllisibleRequest {
    pub participation_id: Uuid,
}

/// POST /api/jeu/concours/{id}/confrontations/{cid}/illisible — « ne se lit
/// pas » (spec 015, FR-018) : la paire est écartée sans vote, la suivante tirée.
pub async fn declarer_illisible(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<IllisibleRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let votant = garde_joueur(pool.get_ref(), &req).await?;
    let (id, confrontation) = path.into_inner();
    let concours = concours_en_vote(pool.get_ref(), id).await?;
    let suivante = cycle::declarer_illisible(pool.get_ref(), &concours, votant, confrontation, body.participation_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(suivante), error: None }))
}

// ─── Signalement (US9, research D12) ─────────────────────────────────────────

/// Au-delà de ce nombre de signalements distincts, la photo est suspendue :
/// même seuil et même comparateur que les médias (`> 10`).
const SEUIL_SIGNALEMENTS_PARTICIPATION: i64 = 10;

#[derive(Debug, Deserialize)]
pub struct SignalementRequest {
    pub motif: String,
}

/// POST /api/jeu/concours/{id}/participations/{pid}/signaler — membre.
/// Une fois par membre ; un second envoi ne fait rien. Au 11ᵉ signalement
/// distinct, la photo sort du vote et de la galerie.
pub async fn signaler(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<SignalementRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = garde_joueur(pool.get_ref(), &req).await?;
    let (id, pid) = path.into_inner();
    let motif = body.motif.trim();
    if motif.is_empty() {
        return Err(ApiErreur::Validation("Dites-nous ce qui ne va pas".into()));
    }
    cycle::resoudre_concours(pool.get_ref(), id).await?;
    let (auteur, etat): (Uuid, String) = sqlx::query_as(
        "SELECT auteur_id, etat FROM jeu.participation WHERE id = $1 AND concours_id = $2",
    )
    .bind(pid)
    .bind(id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Photo introuvable".into()))?;
    if auteur == membre {
        return Err(ApiErreur::Validation("On ne signale pas sa propre photo".into()));
    }

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO jeu.signalement_participation (participation_id, utilisateur_id, motif)
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(pid)
    .bind(membre)
    .bind(motif)
    .execute(&mut *tx)
    .await?;
    let nombre: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.signalement_participation WHERE participation_id = $1")
        .bind(pid)
        .fetch_one(&mut *tx)
        .await?;
    let suspendue = sqlx::query(
        "UPDATE jeu.participation
            SET nombre_signalements = $2,
                etat = CASE WHEN $2 > $3 AND etat = 'publiee' THEN 'suspendue' ELSE etat END,
                updated_at = NOW()
          WHERE id = $1
         RETURNING etat",
    )
    .bind(pid)
    .bind(nombre as i32)
    .bind(SEUIL_SIGNALEMENTS_PARTICIPATION as i32)
    .fetch_one(&mut *tx)
    .await
    .map(|ligne: sqlx::postgres::PgRow| {
        use sqlx::Row;
        ligne.get::<String, _>("etat") == "suspendue"
    })?;
    tx.commit().await?;

    if suspendue && etat == "publiee" {
        crate::models::notification::creer_notification(
            pool.get_ref(),
            auteur,
            crate::services::jeu_concours::notif::PARTICIPATION_SUSPENDUE,
            "Votre photo de concours a été suspendue après plusieurs signalements. L'équipe va la relire.",
            Some(&crate::services::jeu_concours::lien_concours(id)),
        )
        .await;
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "signale": true })), error: None }))
}

// ─── Tournoi (feature 017) ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct VoteMatchRequest {
    pub choix_id: Uuid,
}

/// GET /api/jeu/concours/{id}/tableau — le tableau d'un concours tournoi.
pub async fn tableau(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let concours = cycle::resoudre_concours(pool.get_ref(), path.into_inner()).await?; // PC1
    if concours.mode != "tournoi" || concours.phase(Utc::now()) == Phase::AVenir {
        return Err(ApiErreur::NonTrouve("Ce concours n'a pas de tableau".into()));
    }
    let lecteur = crate::handlers::jeu::joueur_optionnel(&req);
    let tableau = crate::services::jeu_tournoi::tableau_public(pool.get_ref(), &concours, lecteur).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(tableau), error: None }))
}

/// POST /api/jeu/concours/{id}/matchs/{match_id}/voter — membre.
pub async fn voter_match(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
    body: web::Json<VoteMatchRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let votant = garde_joueur(pool.get_ref(), &req).await?;
    let (id, match_id) = path.into_inner();
    let m = crate::services::jeu_tournoi::voter(pool.get_ref(), votant, id, match_id, body.choix_id).await?;
    crate::services::jeu::noter_activite(pool.get_ref(), votant).await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(m), error: None }))
}
