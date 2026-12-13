//! En cuisine (feature 029) : page des plats, un plat (marché, étapes,
//! histoire), épreuve jouée sur le moteur commun (cadre `cuisine`).

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel, reponse_partie};
use crate::handlers::jeu_tour::{assurer_joueur, clore_ouvertes};
use crate::models::jeu::{PartieRow, PARTIE_COLONNES};
use crate::models::jeu_cuisine::{
    IngredientEtal, IngredientFiche, IngredientResume, IngredientRow, PaysPlat, PlatDeLIngredient, PlatDetail,
    PlatResume, PlatRow,
};
use crate::services::jeu::{self as moteur, SERVABLE_SQL};
use crate::ApiResponse;

const EPREUVES_MIN: usize = 2;

/// Plats publiés dont la recette est encore visible (`jeu.v_source`, la même
/// vue qui décide si une épreuve est servie).
const PLAT_SELECT: &str = "
    SELECT p.id, p.slug, p.recette_id, r.fiche_pays_id, r.titre, p.accroche, r.histoire,
           r.etapes_preparation AS etapes, r.images[1] AS photo, r.credit_photo,
           r.source_photo_url AS source_photo, LOWER(pa.code_iso2) AS pays_iso, pa.nom AS pays_nom
      FROM jeu.plat p
      JOIN country_profile.recette_culinaire r ON r.id = p.recette_id
      JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id
      JOIN shared.pays pa ON pa.id = f.pays_id
      JOIN jeu.v_source s ON s.type_source = 'recette_culinaire' AND s.source_id = r.id AND s.visible
     WHERE p.etat = 'publie'";

/// Les épreuves d'un plat : celles du module, dont la source est sa recette.
fn filtre_epreuves() -> String {
    format!("{SERVABLE_SQL} AND e.module_code = 'cuisine' AND e.type_source = 'recette_culinaire'")
}

async fn jouables(pool: &PgPool, recette_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT e.id {} AND e.source_id = $1", filtre_epreuves()))
        .bind(recette_id)
        .fetch_all(pool)
        .await
}

/// GET /api/jeu/cuisine : les plats. Public ; avec un jeton, chacun dit s'il
/// est maîtrisé (toutes ses épreuves réussies au moins une fois).
pub async fn lister(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let membre = joueur_optionnel(&req);
    let plats = sqlx::query_as::<_, PlatRow>(&format!("{PLAT_SELECT} ORDER BY pa.nom"))
        .fetch_all(pool.get_ref())
        .await?;

    let mut liste = Vec::with_capacity(plats.len());
    for p in plats {
        let ids = jouables(pool.get_ref(), p.recette_id).await?;
        let maitrise = match membre {
            None => None,
            Some(uid) if !ids.is_empty() => Some(
                sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(DISTINCT epreuve_id) FROM jeu.reponse
                      WHERE utilisateur_id = $1 AND issue = 'bonne' AND epreuve_id = ANY($2)",
                )
                .bind(uid)
                .bind(&ids)
                .fetch_one(pool.get_ref())
                .await? as usize
                    == ids.len(),
            ),
            Some(_) => Some(false),
        };
        liste.push(PlatResume {
            slug: p.slug,
            titre: p.titre,
            pays: PaysPlat { iso: p.pays_iso.unwrap_or_default(), nom: p.pays_nom },
            photo: p.photo,
            accroche: p.accroche,
            epreuves_jouables: ids.len() as i64,
            maitrise,
        });
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(liste), error: None }))
}

async fn charger(pool: &PgPool, slug: &str) -> Result<PlatRow, ApiErreur> {
    sqlx::query_as::<_, PlatRow>(&format!("{PLAT_SELECT} AND p.slug = $1"))
        .bind(slug)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Plat introuvable".into()))
}

/// GET /api/jeu/cuisine/{slug} : le marché (étal mélangé), les étapes,
/// l'histoire et la photo de la recette. Public.
pub async fn obtenir(pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let p = charger(pool.get_ref(), &path.into_inner()).await?;
    let etal = sqlx::query_as::<_, IngredientEtal>(
        "SELECT i.slug, i.nom, i.region, i.origine, i.photo_url, (pi.role = 'cle') AS dans_le_plat
           FROM jeu.plat_ingredient pi
           JOIN jeu.ingredient i ON i.id = pi.ingredient_id
          WHERE pi.plat_id = $1
          ORDER BY random()",
    )
    .bind(p.id)
    .fetch_all(pool.get_ref())
    .await?;
    let n = jouables(pool.get_ref(), p.recette_id).await?.len() as i64;

    let detail = PlatDetail {
        slug: p.slug,
        titre: p.titre,
        pays: PaysPlat { iso: p.pays_iso.unwrap_or_default(), nom: p.pays_nom },
        accroche: p.accroche,
        photo: p.photo,
        credit_photo: p.credit_photo,
        source_photo: p.source_photo,
        histoire: p.histoire,
        etapes: p.etapes,
        lien_recette: format!("/opportunite-afrique/{}/recettes/{}", p.fiche_pays_id, p.recette_id),
        etal,
        epreuves_jouables: n,
    };
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(detail), error: None }))
}

/// POST /api/jeu/cuisine/{slug}/epreuve : une partie des épreuves du plat,
/// rejouable ; seule la première bonne réponse rapporte (cadre `cuisine`).
pub async fn jouer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let regles = moteur::charger_regles(pool.get_ref()).await?;
    let p = charger(pool.get_ref(), &path.into_inner()).await?;

    let mut serie = jouables(pool.get_ref(), p.recette_id).await?;
    if serie.len() < EPREUVES_MIN {
        return Err(ApiErreur::Conflit("Ce plat n'a pas encore d'épreuve".into()));
    }
    {
        use rand::seq::SliceRandom;
        serie.shuffle(&mut rand::thread_rng());
    }

    let mut tx = pool.begin().await?;
    clore_ouvertes(&mut tx, utilisateur_id, "cuisine", &regles).await?;
    assurer_joueur(&mut tx, utilisateur_id).await?;
    let partie = sqlx::query_as::<_, PartieRow>(&format!(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, epreuve_ids)
         VALUES ($1, 'cuisine', 'cuisine', $2)
         RETURNING {PARTIE_COLONNES}"
    ))
    .bind(utilisateur_id)
    .bind(&serie)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(reponse_partie(&partie, &regles)),
        error: None,
    }))
}

/// GET /api/jeu/cuisine/ingredients : les ingrédients qui ont une fiche
/// (photo posée par le seed 025). Public.
pub async fn lister_ingredients(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let liste = sqlx::query_as::<_, IngredientResume>(
        "SELECT slug, nom, region, photo_url FROM jeu.ingredient
          WHERE photo_url IS NOT NULL
          ORDER BY nom",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(liste), error: None }))
}

/// GET /api/jeu/cuisine/ingredients/{slug} : la fiche d'un ingrédient et les
/// plats publiés dont il est un ingrédient clé (jamais un intrus). Public.
pub async fn obtenir_ingredient(
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let i = sqlx::query_as::<_, IngredientRow>(
        "SELECT id, slug, nom, region, origine, photo_url, credit_photo, source_photo_url, nom_scientifique,
                noms_locaux, climat, producteurs, proprietes, usages, sources
           FROM jeu.ingredient WHERE slug = $1",
    )
    .bind(path.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ingrédient introuvable".into()))?;

    let plats = sqlx::query_as::<_, PlatDeLIngredient>(&format!(
        "SELECT q.slug, q.titre, q.pays_iso, q.pays_nom
           FROM ({PLAT_SELECT}) q
           JOIN jeu.plat_ingredient pi ON pi.plat_id = q.id AND pi.role = 'cle'
          WHERE pi.ingredient_id = $1
          ORDER BY q.titre"
    ))
    .bind(i.id)
    .fetch_all(pool.get_ref())
    .await?;

    let fiche = IngredientFiche {
        slug: i.slug,
        nom: i.nom,
        region: i.region,
        origine: i.origine,
        photo_url: i.photo_url,
        credit_photo: i.credit_photo,
        source_photo_url: i.source_photo_url,
        nom_scientifique: i.nom_scientifique,
        noms_locaux: i.noms_locaux,
        climat: i.climat,
        producteurs: i.producteurs,
        proprietes: i.proprietes,
        usages: i.usages,
        sources: i.sources,
        plats,
    };
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(fiche), error: None }))
}
