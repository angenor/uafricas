//! Le fil gagne des contenus « à découvrir » (demande d'Issa du 2026-12-03 :
//! « pas une suite de proverbes » — des photos, des plats, des personnes).
//!
//! Tirés au hasard parmi ce qui est déjà publié et illustré : un site, une
//! recette, une personnalité des fiches pays, et une Découverte de l'atelier.
//! Lecture ouverte aux visiteurs ; aucune écriture, aucune table nouvelle.

use actix_web::{web, HttpResponse};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::ApiResponse;

/// Une carte de contenu du fil. `lien` est une route du site public.
#[derive(Debug, Serialize, FromRow)]
pub struct ContenuFil {
    /// `site`, `plat`, `personnalite` ou `decouverte`.
    pub genre: String,
    pub id: Uuid,
    pub titre: String,
    pub resume: Option<String>,
    pub image_url: Option<String>,
    pub credit_photo: Option<String>,
    pub pays_nom: Option<String>,
    pub pays_iso: Option<String>,
    pub lien: String,
}

#[derive(Debug, Serialize)]
pub struct ContenusFilResponse {
    pub contenus: Vec<ContenuFil>,
}

/// Nombre tiré par famille : 2 × 4 familles suffisent pour un fil de 30
/// publications, où une carte de contenu vient toutes les 8.
const PAR_FAMILLE: i64 = 2;

/// Résumé d'un texte long sur une ligne, borné à 180 caractères.
macro_rules! resume {
    ($col:expr) => {
        concat!("NULLIF(LEFT(REGEXP_REPLACE(COALESCE(", $col, ", ''), '\\s+', ' ', 'g'), 180), '')")
    };
}

const SQL: &str = concat!(
    "(SELECT 'site' AS genre, s.id, s.nom AS titre, ", resume!("s.description"), " AS resume,
        COALESCE(NULLIF(s.images[1], ''), NULLIF(s.image_url, '')) AS image_url, s.credit_photo,
        p.nom AS pays_nom, LOWER(p.code_iso2) AS pays_iso,
        '/opportunite-afrique/' || f.id || '/sites/' || s.id AS lien
     FROM country_profile.site_touristique s
     JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id
     JOIN shared.pays p ON p.id = f.pays_id
     WHERE s.deleted_at IS NULL AND NOT s.suspendu
       AND COALESCE(NULLIF(s.images[1], ''), NULLIF(s.image_url, '')) IS NOT NULL
     ORDER BY random() LIMIT $1)
    UNION ALL
    (SELECT 'plat', r.id, r.titre, ", resume!("r.histoire"), ",
        r.images[1], r.credit_photo, p.nom, LOWER(p.code_iso2),
        '/opportunite-afrique/' || f.id || '/recettes/' || r.id
     FROM country_profile.recette_culinaire r
     JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id
     JOIN shared.pays p ON p.id = f.pays_id
     WHERE r.deleted_at IS NULL AND NOT r.suspendu AND NULLIF(r.images[1], '') IS NOT NULL
     ORDER BY random() LIMIT $1)
    UNION ALL
    (SELECT 'personnalite', c.id, c.nom_complet, ", resume!("c.biographie_courte"), ",
        c.portrait_url, c.credit_photo, p.nom, LOWER(p.code_iso2),
        '/opportunite-afrique/' || f.id || '/personnalites/' || c.id
     FROM country_profile.personnalite_connue c
     JOIN country_profile.fiche_pays f ON f.id = c.fiche_pays_id
     JOIN shared.pays p ON p.id = f.pays_id
     WHERE c.deleted_at IS NULL AND NOT c.suspendu AND NULLIF(c.portrait_url, '') IS NOT NULL
     ORDER BY random() LIMIT $1)
    UNION ALL
    -- L'accroche seule : l'auteur n'est révélé qu'à la dernière étape. Pas de
    -- schéma non plus : servi en image, il perdrait ses styles et montrerait
    -- toutes ses étapes d'un coup.
    (SELECT 'decouverte', d.id, d.titre, d.accroche, NULL::text, NULL,
        p.nom, CASE WHEN d.pays_id IS NULL THEN NULL ELSE LOWER(p.code_iso2) END,
        '/activites/decouvertes/' || d.slug
     FROM jeu.decouverte d
     JOIN shared.pays p ON p.id = COALESCE(d.pays_id, d.pays_naissance_id)
     WHERE d.etat = 'publiee'
     ORDER BY random() LIMIT $1)"
);

/// GET /api/fil/contenus : quelques contenus illustrés, dans un ordre mêlé.
pub async fn contenus_du_fil(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let mut contenus: Vec<ContenuFil> = sqlx::query_as(SQL)
        .bind(PAR_FAMILLE)
        .fetch_all(pool.get_ref())
        .await?;
    // Une famille après l'autre (site, plat, personne, découverte, site…),
    // pour que deux cartes voisines ne soient jamais du même genre.
    let mut par_genre: Vec<Vec<ContenuFil>> = Vec::new();
    for c in contenus.drain(..) {
        match par_genre.iter_mut().find(|g| g[0].genre == c.genre) {
            Some(g) => g.push(c),
            None => par_genre.push(vec![c]),
        }
    }
    for g in par_genre.iter_mut() {
        g.reverse();
    }
    loop {
        let mut pris = false;
        for g in par_genre.iter_mut() {
            if let Some(c) = g.pop() {
                contenus.push(c);
                pris = true;
            }
        }
        if !pris {
            break;
        }
    }
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(ContenusFilResponse { contenus }),
        error: None,
    }))
}
