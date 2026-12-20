// ════════════════════════════════════════════════════════════════════════════
// Vidéos courtes d'Africalive (migration 76)
//
// Une à cinq minutes, fichier du téléphone ou lien YouTube, seules ou rattachées
// à une initiative de leur auteur. Rien ne paraît avant la décision de l'équipe
// (`handlers/admin/africalive_videos.rs`).
//
//   GET    /api/africalive/videos        public, vidéos publiées
//   GET    /api/africalive/videos/moi    membre, les siennes, tous états
//   GET    /api/africalive/videos/{id}   public ; l'auteur voit aussi les siennes
//   POST   /api/africalive/videos        membre au compte actif (multipart)
//   DELETE /api/africalive/videos/{id}   auteur
// ════════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::io::Write;

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::constants::themes_africalive::{theme_connu, THEME_AUTRE};
use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::models::pagination::{PaginatedResponse, PaginationParams};
use crate::services::{audit, video, videos_africalive as videos, youtube_url::extraire_id_youtube};
use crate::ApiResponse;

const TITRE_MIN: usize = 5;
const TITRE_MAX: usize = 350;
const DESCRIPTION_MIN: usize = 20;
const DESCRIPTION_MAX: usize = 5000;
/// Envois par membre sur 24 heures glissantes, retraits compris.
const VIDEOS_PAR_JOUR: i64 = 5;
/// Un champ de texte du formulaire, en octets.
const TEXTE_MAX: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
pub struct VideosQuery {
    pub page: Option<i64>,
    pub par_page: Option<i64>,
    pub recherche: Option<String>,
    pub theme: Option<String>,
    /// Nom du territoire
    pub pays: Option<String>,
    /// Vidéos d'une initiative
    pub africantive: Option<Uuid>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct VideoAfricalive {
    pub id: Uuid,
    pub titre: String,
    pub description: String,
    pub theme: String,
    pub theme_autre: Option<String>,
    pub pays: Option<String>,
    pub ville: Option<String>,
    /// Fichier de la plateforme ou adresse YouTube ; absent tant que la
    /// conversion n'est pas finie
    pub video_url: Option<String>,
    pub vignette_url: Option<String>,
    pub duree_ms: Option<i32>,
    pub traitement: String,
    pub etat: String,
    pub motif_refus: Option<String>,
    pub auteur_id: Option<Uuid>,
    pub auteur_nom: Option<String>,
    pub auteur_photo_url: Option<String>,
    pub africantive_id: Option<Uuid>,
    pub africantive_titre: Option<String>,
    pub created_at: DateTime<Utc>,
    pub decide_at: Option<DateTime<Utc>>,
}

/// Partagé avec le back-office. Une initiative dépubliée n'est plus nommée.
pub const COLONNES: &str =
    "v.id, v.titre, v.description, v.theme, v.theme_autre, p.nom AS pays, v.ville,
     COALESCE(v.fichier_url, 'https://www.youtube.com/watch?v=' || v.youtube_id) AS video_url,
     COALESCE(v.vignette_url, 'https://i.ytimg.com/vi/' || v.youtube_id || '/hqdefault.jpg') AS vignette_url,
     v.duree_ms, v.traitement, v.etat, v.motif_refus, v.auteur_id,
     u.prenom || ' ' || u.nom AS auteur_nom, u.photo_url AS auteur_photo_url,
     a.id AS africantive_id, a.titre AS africantive_titre, v.created_at, v.decide_at";

pub const JOINTURES: &str =
    "FROM media_content.video_africalive v
     LEFT JOIN shared.pays p ON p.id = v.pays_id
     LEFT JOIN iam.utilisateur u ON u.id = v.auteur_id AND u.deleted_at IS NULL
     LEFT JOIN innovation.africantive a
            ON a.id = v.africantive_id AND a.deleted_at IS NULL AND a.etat = 'publie'";

fn exiger_membre(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req).ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".into()))
}

fn rempli(texte: &Option<String>) -> Option<&str> {
    texte.as_deref().map(str::trim).filter(|t| !t.is_empty())
}

pub async fn lister_videos(
    pool: web::Data<PgPool>,
    query: web::Query<VideosQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let pagination = PaginationParams { page: query.page, par_page: query.par_page, tri_par: None, tri_dir: None };
    let filtre = format!(
        "{JOINTURES}
         WHERE v.etat = 'publie' AND v.deleted_at IS NULL
           AND ($1::text IS NULL OR v.theme = $1)
           AND ($2::text IS NULL OR p.nom = $2)
           AND ($3::uuid IS NULL OR v.africantive_id = $3)
           AND ($4::text IS NULL
                OR POSITION(unaccent(LOWER($4)) IN unaccent(LOWER(
                     v.titre || ' ' || v.description || ' ' || COALESCE(v.ville, '')))) > 0)"
    );
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filtre}"))
        .bind(rempli(&query.theme))
        .bind(rempli(&query.pays))
        .bind(query.africantive)
        .bind(rempli(&query.recherche))
        .fetch_one(pool.get_ref())
        .await?;
    let lignes = sqlx::query_as::<_, VideoAfricalive>(&format!(
        "SELECT {COLONNES} {filtre} ORDER BY v.decide_at DESC, v.id LIMIT $5 OFFSET $6"
    ))
    .bind(rempli(&query.theme))
    .bind(rempli(&query.pays))
    .bind(query.africantive)
    .bind(rempli(&query.recherche))
    .bind(pagination.par_page())
    .bind(pagination.offset())
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(PaginatedResponse::from_params(lignes, total, &pagination)),
        error: None,
    }))
}

pub async fn lister_mes_videos(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;
    let lignes = sqlx::query_as::<_, VideoAfricalive>(&format!(
        "SELECT {COLONNES} {JOINTURES}
          WHERE v.auteur_id = $1 AND v.deleted_at IS NULL
          ORDER BY v.created_at DESC LIMIT 200"
    ))
    .bind(auteur_id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(lignes), error: None }))
}

pub async fn obtenir_video(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let video = sqlx::query_as::<_, VideoAfricalive>(&format!(
        "SELECT {COLONNES} {JOINTURES}
          WHERE v.id = $1 AND v.deleted_at IS NULL AND (v.etat = 'publie' OR v.auteur_id = $2)"
    ))
    .bind(path.into_inner())
    .bind(extraire_utilisateur_id(&req))
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Vidéo introuvable".into()))?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(video), error: None }))
}

// ─── Dépôt ───────────────────────────────────────────────────────────────────

/// Fichier reçu, effacé si le dépôt n'aboutit pas.
struct Source {
    dossier: String,
    nom: Option<String>,
}

impl Source {
    fn chemin(&self) -> Option<std::path::PathBuf> {
        self.nom.as_ref().map(|n| std::path::Path::new(&self.dossier).join(n))
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Some(chemin) = self.chemin() {
            let _ = std::fs::remove_file(chemin);
        }
    }
}

/// Lit le formulaire ; la vidéo, lourde, est écrite au fil de l'eau.
async fn lire_formulaire(
    mut payload: actix_multipart::Multipart,
    source: &mut Source,
) -> Result<HashMap<String, String>, ApiErreur> {
    let mut champs = HashMap::new();
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        if nom == "video" {
            if source.nom.is_some() {
                return Err(ApiErreur::Validation("Une seule vidéo par envoi".into()));
            }
            let ecriture = |e: std::io::Error| ApiErreur::Upload(format!("Impossible d'écrire la vidéo : {e}"));
            std::fs::create_dir_all(&source.dossier).map_err(ecriture)?;
            source.nom = Some(format!("{}.source", Uuid::new_v4()));
            let mut fichier = std::fs::File::create(source.chemin().unwrap_or_default()).map_err(ecriture)?;
            let mut poids: u64 = 0;
            while let Some(morceau) = champ.next().await {
                let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                poids += morceau.len() as u64;
                if poids > video::POIDS_LONGUE_MAX {
                    return Err(ApiErreur::Validation(format!(
                        "Vidéo trop lourde : {} Mo au plus. Filmez en 720p ou raccourcissez-la.",
                        video::POIDS_LONGUE_MAX / (1024 * 1024)
                    )));
                }
                fichier.write_all(&morceau).map_err(ecriture)?;
            }
            continue;
        }
        let mut contenu: Vec<u8> = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
            if contenu.len() + morceau.len() > TEXTE_MAX {
                return Err(ApiErreur::Validation("Texte trop long".into()));
            }
            contenu.extend_from_slice(&morceau);
        }
        let texte = String::from_utf8_lossy(&contenu).replace('\0', "").trim().to_string();
        if !texte.is_empty() {
            champs.insert(nom, texte);
        }
    }
    Ok(champs)
}

fn borner(champ: &str, texte: &str, min: usize, max: usize) -> Result<(), ApiErreur> {
    if (min..=max).contains(&texte.chars().count()) {
        return Ok(());
    }
    Err(ApiErreur::Validation(format!("{champ} : entre {min} et {max} caractères")))
}

async fn envois_du_jour<'e>(exec: impl sqlx::PgExecutor<'e>, auteur_id: Uuid) -> Result<(), ApiErreur> {
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.video_africalive
          WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(auteur_id)
    .fetch_one(exec)
    .await?;
    if deja >= VIDEOS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(format!("Vous pouvez envoyer {VIDEOS_PAR_JOUR} vidéos par 24 heures")));
    }
    Ok(())
}

pub async fn deposer_video(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;
    let compte_actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur
                        WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(auteur_id)
    .fetch_one(pool.get_ref())
    .await?;
    if !compte_actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail".into()));
    }
    // Avant de recevoir 300 Mo pour rien ; recompté sous verrou à l'écriture.
    envois_du_jour(pool.get_ref(), auteur_id).await?;

    let mut source = Source { dossier: format!("{}/{}", upload_dir.get_ref(), videos::DOSSIER), nom: None };
    let champs = lire_formulaire(payload, &mut source).await?;
    let champ = |cle: &str| champs.get(cle).map(String::as_str);

    let titre = champ("titre").unwrap_or_default();
    borner("Titre", titre, TITRE_MIN, TITRE_MAX)?;
    let description = champ("description").unwrap_or_default();
    borner("Description", description, DESCRIPTION_MIN, DESCRIPTION_MAX)?;
    let theme = champ("theme").filter(|t| theme_connu(t)).ok_or_else(|| ApiErreur::Validation("Choisissez un thème".into()))?;
    let theme_autre = champ("theme_autre").filter(|_| theme == THEME_AUTRE);
    if theme == THEME_AUTRE && theme_autre.is_none() {
        return Err(ApiErreur::Validation("Précisez le thème".into()));
    }
    if let Some(t) = theme_autre {
        borner("Thème", t, 1, 200)?;
    }
    if let Some(v) = champ("ville") {
        borner("Ville", v, 1, 200)?;
    }

    let youtube_id = match champ("youtube_url") {
        Some(lien) => Some(extraire_id_youtube(lien)
            .ok_or_else(|| ApiErreur::Validation("Ce lien n'est pas celui d'une vidéo YouTube".into()))?),
        None => None,
    };
    let duree_ms = match (&youtube_id, source.chemin()) {
        (Some(_), Some(_)) => return Err(ApiErreur::Validation("Choisissez un fichier ou un lien YouTube, pas les deux".into())),
        (None, None) => return Err(ApiErreur::Validation("Ajoutez une vidéo ou un lien YouTube".into())),
        (None, Some(chemin)) => Some(video::controler_longue(chemin).await?),
        (Some(_), None) => None,
    };

    let africantive_id = match champ("africantive_id") {
        Some(brut) => {
            let id = Uuid::parse_str(brut).map_err(|_| ApiErreur::Validation("Initiative inconnue".into()))?;
            let sienne: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM innovation.africantive
                                WHERE id = $1 AND cree_par = $2 AND deleted_at IS NULL)",
            )
            .bind(id)
            .bind(auteur_id)
            .fetch_one(pool.get_ref())
            .await?;
            if !sienne {
                return Err(ApiErreur::AccesInterdit("Cette initiative n'est pas la vôtre".into()));
            }
            Some(id)
        }
        None => None,
    };

    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('video_africalive:' || $1::text))")
        .bind(auteur_id)
        .execute(&mut *tx)
        .await?;
    envois_du_jour(&mut *tx, auteur_id).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.video_africalive
            (auteur_id, africantive_id, titre, description, theme, theme_autre, pays_id, ville,
             youtube_id, source, duree_ms, traitement)
         VALUES ($1, $2, $3, $4, $5, $6, (SELECT id FROM shared.pays WHERE nom = $7 LIMIT 1), $8,
                 $9, $10, $11, CASE WHEN $10::text IS NULL THEN 'pret' ELSE 'en_cours' END)
         RETURNING id",
    )
    .bind(auteur_id)
    .bind(africantive_id)
    .bind(titre)
    .bind(description)
    .bind(theme)
    .bind(theme_autre)
    .bind(champ("pays"))
    .bind(champ("ville"))
    .bind(&youtube_id)
    .bind(&source.nom)
    .bind(duree_ms)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    // Enregistrée : la conversion devient responsable du fichier.
    if let Some(nom) = source.nom.take() {
        videos::lancer(pool.get_ref().clone(), upload_dir.get_ref().clone(), id, nom);
    }

    audit::log_action(
        pool.get_ref(),
        Some(auteur_id),
        "CREATE",
        "media_content",
        "video_africalive",
        Some(id),
        None,
        Some(serde_json::json!({ "titre": titre, "theme": theme })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}

pub async fn supprimer_ma_video(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_membre(&req)?;
    let id = path.into_inner();
    let (fichier, vignette): (Option<String>, Option<String>) = sqlx::query_as(
        "WITH avant AS (
            SELECT id, fichier_url, vignette_url FROM media_content.video_africalive
             WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL FOR UPDATE
         )
         UPDATE media_content.video_africalive v
            SET deleted_at = NOW(), fichier_url = NULL, vignette_url = NULL
           FROM avant WHERE v.id = avant.id
         RETURNING avant.fichier_url, avant.vignette_url",
    )
    .bind(id)
    .bind(auteur_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Vidéo introuvable".into()))?;
    videos::effacer(upload_dir.get_ref(), fichier.as_deref());
    videos::effacer(upload_dir.get_ref(), vignette.as_deref());

    audit::log_action(
        pool.get_ref(),
        Some(auteur_id),
        "DELETE",
        "media_content",
        "video_africalive",
        Some(id),
        None,
        None,
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}
