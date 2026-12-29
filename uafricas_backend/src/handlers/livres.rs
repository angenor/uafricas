use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::membre_actif;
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

/// Un champ de texte d'un envoi.
const TEXTE_MAX: usize = 40_000;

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

    let (deposant, fichier): (Uuid, Option<String>) = sqlx::query_as(
        "SELECT cree_par, fichier FROM media_content.livre WHERE id = $1 AND deleted_at IS NULL",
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

    // L'auteur qui retire son travail retire aussi son texte ; la preuve reste.
    if let Some(nom) = fichier.filter(|_| deposant == membre) {
        crate::services::librafrica_depot::effacer(&nom);
    }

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
pub(crate) async fn lire_octets(field: &mut actix_multipart::Field, max: usize, trop: &str) -> Result<Vec<u8>, ApiErreur> {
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

pub(crate) async fn lire_texte(field: &mut actix_multipart::Field) -> Result<String, ApiErreur> {
    String::from_utf8(lire_octets(field, TEXTE_MAX, "Un texte est trop long.").await?)
        .map_err(|_| ApiErreur::Upload("Encodage UTF-8 invalide".into()))
}

/// Écrit un fichier sous un nom choisi par le serveur et rend son adresse.
pub(crate) async fn enregistrer(racine: &str, dossier: &str, nom: &str, octets: Vec<u8>) -> Result<String, ApiErreur> {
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

/// Generer un slug URL-safe a partir du titre
pub(crate) fn generer_slug(titre: &str) -> String {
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
