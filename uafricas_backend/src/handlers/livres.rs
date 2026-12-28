use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::NaiveDate;
use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::middleware::admin::charger_permissions;
use crate::models::livre::{Livre, LivreListeResponse, LivreQueryParams, LivreResponse, LIVRE_COLONNES};

/// Reponse API generique
#[derive(serde::Serialize)]
struct ApiResponse<T: serde::Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

// ──────────────────────────────────────────────────────────────
// GET /api/livres : Lister les livres avec recherche, filtre et pagination
// ──────────────────────────────────────────────────────────────
pub async fn lister_livres(
    pool: web::Data<PgPool>,
    params: web::Query<LivreQueryParams>,
) -> Result<HttpResponse, ApiErreur> {
    let page = params.page.unwrap_or(1).max(1);
    let par_page = params.par_page.unwrap_or(12).clamp(1, 50);
    let offset = (page - 1) * par_page;

    let (livres, total): (Vec<Livre>, i64) = if let Some(ref recherche) = params.recherche {
        let terme = format!("%{}%", recherche.to_lowercase());

        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM media_content.livre
             WHERE deleted_at IS NULL
               AND etat = 'publie'
               AND (LOWER(titre) LIKE $1 OR LOWER(description) LIKE $1)
               AND ($2::VARCHAR IS NULL OR type_document = $2)",
        )
        .bind(&terme)
        .bind(&params.type_document)
        .fetch_one(pool.get_ref())
        .await?;

        let query = format!(
            "SELECT {} FROM media_content.livre
             WHERE deleted_at IS NULL
               AND etat = 'publie'
               AND (LOWER(titre) LIKE $1 OR LOWER(description) LIKE $1)
               AND ($2::VARCHAR IS NULL OR type_document = $2)
             ORDER BY created_at DESC
             LIMIT $3 OFFSET $4",
            LIVRE_COLONNES
        );

        let livres = sqlx::query_as::<_, Livre>(&query)
            .bind(&terme)
            .bind(&params.type_document)
            .bind(par_page)
            .bind(offset)
            .fetch_all(pool.get_ref())
            .await?;

        (livres, total.0)
    } else {
        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM media_content.livre
             WHERE deleted_at IS NULL
               AND etat = 'publie'
               AND ($1::VARCHAR IS NULL OR type_document = $1)",
        )
        .bind(&params.type_document)
        .fetch_one(pool.get_ref())
        .await?;

        let query = format!(
            "SELECT {} FROM media_content.livre
             WHERE deleted_at IS NULL
               AND etat = 'publie'
               AND ($1::VARCHAR IS NULL OR type_document = $1)
             ORDER BY created_at DESC
             LIMIT $2 OFFSET $3",
            LIVRE_COLONNES
        );

        let livres = sqlx::query_as::<_, Livre>(&query)
            .bind(&params.type_document)
            .bind(par_page)
            .bind(offset)
            .fetch_all(pool.get_ref())
            .await?;

        (livres, total.0)
    };

    let total_pages = if total == 0 {
        1
    } else {
        (total as f64 / par_page as f64).ceil() as i64
    };

    let reponse = LivreListeResponse {
        livres: livres.into_iter().map(LivreResponse::from).collect(),
        total,
        page,
        par_page,
        total_pages,
    };

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(reponse),
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// GET /api/livres/{id} : Obtenir un livre par son ID
// ──────────────────────────────────────────────────────────────
pub async fn obtenir_livre(
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();

    let query = format!(
        "SELECT {} FROM media_content.livre WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL",
        LIVRE_COLONNES
    );

    let livre = sqlx::query_as::<_, Livre>(&query)
        .bind(id)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve(format!("Livre avec id {} non trouve", id)))?;

    // Incrementer le nombre de vues
    let _ = sqlx::query("UPDATE media_content.livre SET nombre_vues = nombre_vues + 1 WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(LivreResponse::from(livre)),
        error: None,
    }))
}

/// Un PDF au plus. Le corps d'un envoi Nginx est borné à 50 Mo.
const PDF_MAX: usize = 45 * 1024 * 1024;
const COUVERTURE_MAX: usize = 10 * 1024 * 1024;
const TEXTE_MAX: usize = 40_000;
const DEPOTS_PAR_JOUR: i64 = 20;
/// Types que propose le formulaire (`ProposerDocumentModale.vue`), et l'article
/// de revue, présent dans les filtres.
const TYPES_DOCUMENT: &[&str] = &["Livre", "Article de revue", "Rapport", "Roman", "Thèse", "Mémoire", "Autre"];
/// Seul l'auteur met son travail en ligne : « Aucun » n'est plus accepté.
const QUALITES_AUTEUR: &[&str] = &["Auteur", "Co-auteur"];

// ──────────────────────────────────────────────────────────────
// POST /api/livres : l'auteur dépose son document (multipart/form-data)
//
// Compte actif obligatoire. L'auteur du dépôt, l'état et les noms de fichiers
// sont fixés ici, jamais lus dans la demande. Déposer vaut accord de parution.
// ──────────────────────────────────────────────────────────────
pub async fn creer_livre(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    mut payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    // Avant de lire le moindre octet de l'envoi.
    let membre = membre_actif(pool.get_ref(), &req).await?;
    let depots: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_content.livre WHERE cree_par = $1 AND origine = 'auteur' AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(membre)
    .fetch_one(pool.get_ref())
    .await?;
    if depots >= DEPOTS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup déposé aujourd’hui. Réessayez demain.".into()));
    }

    let mut titre = String::new();
    let mut description = String::new();
    let mut type_document = String::new();
    let mut acces = String::new();
    let mut info_auteur = String::new();
    let mut date_publication = String::new();
    let mut rapport_auteur = String::new();
    let mut acceptation_diffusion = false;
    let mut couverture: Option<Vec<u8>> = None;
    let mut document: Option<Vec<u8>> = None;

    while let Some(item) = payload.next().await {
        let mut field = item.map_err(|e| ApiErreur::Upload(format!("Erreur lecture multipart: {}", e)))?;
        let nom_champ = field
            .content_disposition()
            .and_then(|cd| cd.get_name().map(str::to_string))
            .unwrap_or_default();

        match nom_champ.as_str() {
            "titre" => titre = ligne(&lire_texte(&mut field).await?),
            "description" => description = paragraphe(&lire_texte(&mut field).await?),
            "type" | "type_document" => type_document = ligne(&lire_texte(&mut field).await?),
            "acces" => acces = mapper_acces_vers_db(&ligne(&lire_texte(&mut field).await?)),
            "auteurBiblio" | "info_auteur" => info_auteur = paragraphe(&lire_texte(&mut field).await?),
            "datePublication" | "date_publication" => date_publication = ligne(&lire_texte(&mut field).await?),
            "rapport" | "rapport_auteur" => rapport_auteur = ligne(&lire_texte(&mut field).await?),
            "consent" | "acceptation_diffusion" => {
                let val = lire_texte(&mut field).await?;
                acceptation_diffusion = matches!(val.trim(), "true" | "on" | "1");
            }
            "image" | "couverture" => {
                couverture = Some(lire_octets(&mut field, COUVERTURE_MAX, "L'image de couverture dépasse 10 Mo.").await?);
            }
            "document" | "pdf" => {
                document = Some(lire_octets(&mut field, PDF_MAX, "Le document dépasse 45 Mo.").await?);
            }
            _ => log::warn!("Champ multipart inconnu ignore: {}", nom_champ),
        }
    }

    let refus = |message: &str| ApiErreur::Validation(message.into());
    if titre.is_empty() || titre.chars().count() > 500 {
        return Err(refus("Le titre est obligatoire (500 caractères au plus)"));
    }
    if description.is_empty() {
        return Err(refus("La description est obligatoire"));
    }
    if info_auteur.is_empty() {
        return Err(refus("Les informations sur l'auteur sont obligatoires"));
    }
    if !TYPES_DOCUMENT.contains(&type_document.as_str()) {
        return Err(refus("Choisissez un type de document"));
    }
    if !matches!(acces.as_str(), "lecture_seule" | "lecture_telechargement") {
        return Err(refus("Choisissez un type d'accès"));
    }
    if !QUALITES_AUTEUR.contains(&rapport_auteur.as_str()) {
        return Err(refus("Seul l'auteur ou un co-auteur peut mettre ce document en ligne"));
    }
    if !acceptation_diffusion {
        return Err(refus("Vous devez accepter la diffusion de cette publication"));
    }
    let document = document.ok_or_else(|| refus("Le document PDF est obligatoire"))?;
    // La signature, jamais l'extension : ce dossier est servi tel quel.
    if !document.starts_with(b"%PDF-") {
        return Err(ApiErreur::Upload("Ce fichier n'est pas un PDF".into()));
    }
    // Toujours réencodée en JPEG, sans métadonnée.
    let couverture = match couverture.filter(|c| !c.is_empty()) {
        Some(octets) => Some(
            web::block(move || crate::services::image_validation::photo_et_vignette(&octets))
                .await
                .map_err(|e| ApiErreur::Upload(format!("Traitement de l'image interrompu: {}", e)))?
                .map_err(|e| ApiErreur::Upload(e.message()))?
                .0,
        ),
        None => None,
    };
    let date_pub = NaiveDate::parse_from_str(&date_publication, "%Y-%m-%d").ok();

    let id = Uuid::new_v4();
    let document_pdf_url = enregistrer(upload_dir.get_ref(), "documents", &format!("{id}.pdf"), document).await?;
    let image_couverture_url = match couverture {
        Some(octets) => Some(enregistrer(upload_dir.get_ref(), "couvertures", &format!("{id}.jpg"), octets).await?),
        None => None,
    };

    // Deux documents peuvent porter le même titre : l'adresse, elle, est unique.
    // Coupée à 500 caractères : la colonne en tient 550, suffixe compris.
    let base: String = generer_slug(&titre).chars().take(500).collect();
    let slug = format!("{}-{}", base, &id.simple().to_string()[..8]);

    let query = format!(
        "INSERT INTO media_content.livre
            (id, titre, slug, description, image_couverture_url, document_pdf_url,
             type_document, acces, info_auteur, date_publication,
             rapport_auteur, acceptation_diffusion, etat, cree_par, origine, auteur_accord_le)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8::media_content.acces_livre, $9, $10, $11, TRUE, 'publie', $12,
                 'auteur', NOW())
         RETURNING {}",
        LIVRE_COLONNES
    );

    let resultat = sqlx::query_as::<_, Livre>(&query)
        .bind(id)
        .bind(&titre)
        .bind(&slug)
        .bind(&description)
        .bind(&image_couverture_url)
        .bind(&document_pdf_url)
        .bind(&type_document)
        .bind(&acces)
        .bind(&info_auteur)
        .bind(date_pub)
        .bind(&rapport_auteur)
        .bind(membre)
        .fetch_one(pool.get_ref())
        .await;
    let livre = match resultat {
        Ok(livre) => livre,
        Err(e) => {
            // Rien en base : aucun fichier ne doit rester.
            for url in [Some(&document_pdf_url), image_couverture_url.as_ref()].into_iter().flatten() {
                let _ = std::fs::remove_file(url.replacen("/uploads", upload_dir.get_ref(), 1));
            }
            return Err(e.into());
        }
    };

    log::info!("Livre depose par {}: {}", membre, livre.id);

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(LivreResponse::from(livre)),
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// DELETE /api/livres/{id} : l'auteur du dépôt retire son document (suppression
// douce), ou l'équipe avec la permission « livre.supprimer ».
// ──────────────────────────────────────────────────────────────
pub async fn supprimer_livre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let membre = membre_actif(pool.get_ref(), &req).await?;
    let id = chemin.into_inner();

    let deposant: Uuid = sqlx::query_scalar(
        "SELECT cree_par FROM media_content.livre WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve(format!("Livre avec id {} non trouve", id)))?;

    if deposant != membre {
        let equipe = charger_permissions(pool.get_ref(), membre).await?.iter().any(|p| {
            (p.type_ressource == "*" || p.type_ressource == "livre") && (p.action == "*" || p.action == "supprimer")
        });
        if !equipe {
            return Err(ApiErreur::AccesInterdit("Seul l'auteur du dépôt peut retirer ce document".into()));
        }
    }

    sqlx::query(
        "UPDATE media_content.livre
         SET deleted_at = NOW(), etat = 'supprime', updated_at = NOW()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool.get_ref())
    .await?;

    log::info!("Livre supprime (soft) par {}: {}", membre, id);

    Ok(HttpResponse::Ok().json(ApiResponse::<()> {
        success: true,
        data: None,
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// Fonctions utilitaires
// ──────────────────────────────────────────────────────────────

/// Octets d'un champ, refusés dès que la borne est passée.
async fn lire_octets(field: &mut actix_multipart::Field, max: usize, trop: &str) -> Result<Vec<u8>, ApiErreur> {
    let mut contenu = Vec::new();
    while let Some(chunk) = field.next().await {
        let data = chunk.map_err(|e| ApiErreur::Upload(format!("Erreur lecture champ: {}", e)))?;
        if contenu.len() + data.len() > max {
            return Err(ApiErreur::Upload(trop.into()));
        }
        contenu.extend_from_slice(&data);
    }
    Ok(contenu)
}

async fn lire_texte(field: &mut actix_multipart::Field) -> Result<String, ApiErreur> {
    String::from_utf8(lire_octets(field, TEXTE_MAX, "Un texte est trop long.").await?)
        .map_err(|_| ApiErreur::Upload("Encodage UTF-8 invalide".into()))
}

/// Écrit un fichier sous un nom choisi par le serveur et rend son adresse.
async fn enregistrer(racine: &str, dossier: &str, nom: &str, octets: Vec<u8>) -> Result<String, ApiErreur> {
    let chemin = std::path::Path::new(racine).join(dossier);
    let fichier = chemin.join(nom);
    web::block(move || {
        std::fs::create_dir_all(&chemin)?;
        std::fs::write(&fichier, octets)
    })
    .await
    .map_err(|e| ApiErreur::Upload(format!("Écriture interrompue: {}", e)))?
    .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier: {}", e)))?;
    Ok(format!("/uploads/{dossier}/{nom}"))
}

/// Mapper la valeur d'acces frontend vers la valeur de l'enum PostgreSQL
fn mapper_acces_vers_db(valeur_frontend: &str) -> String {
    match valeur_frontend {
        "Lecture" | "lecture_seule" => "lecture_seule".to_string(),
        "Téléchargeable" | "lecture_telechargement" => "lecture_telechargement".to_string(),
        autre => autre.to_string(),
    }
}

/// Generer un slug URL-safe a partir du titre
fn generer_slug(titre: &str) -> String {
    titre
        .to_lowercase()
        .replace(['é', 'è', 'ê', 'ë'], "e")
        .replace(['à', 'â', 'ä'], "a")
        .replace(['ù', 'û', 'ü'], "u")
        .replace(['î', 'ï'], "i")
        .replace(['ô', 'ö'], "o")
        .replace('ç', "c")
        .replace(|c: char| !c.is_alphanumeric() && c != ' ', "")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join("-")
}
