//! Les Découvertes (feature 028) : atelier public, détail d'une découverte,
//! épreuve jouée sur le moteur commun (cadre `decouverte`).

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel, reponse_partie};
use crate::handlers::jeu_tour::{assurer_joueur, clore_ouvertes};
use crate::models::jeu::{PartieRow, PARTIE_COLONNES};
use crate::models::jeu_decouverte::{
    DecouverteDetail, DecouverteResume, DecouverteRow, EtapeDecouverte, PaysDecouverte, Revelation,
    SourceDecouverte,
};
use crate::services::jeu::{self as moteur, SERVABLE_SQL};
use crate::ApiResponse;

/// En dessous, une « épreuve » de découverte n'aurait pas de sens (FR, US2-5).
const EPREUVES_MIN: i64 = 2;

/// GET /api/jeu/decouvertes : l'atelier, de la plus ancienne à la plus récente.
/// Public ; avec un jeton, chaque découverte dit si elle est comprise.
pub async fn lister(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let membre = joueur_optionnel(&req);
    let liste = sqlx::query_as::<_, DecouverteResume>(&format!(
        "WITH jouables AS (
             SELECT e.decouverte_id, e.id {SERVABLE_SQL} AND e.decouverte_id IS NOT NULL
         )
         SELECT d.slug, d.titre, d.objet, d.domaine, d.epoque, d.annee_tri, d.schema_url, d.schema_alt,
                (SELECT COUNT(*) FROM jeu.etape_decouverte t WHERE t.decouverte_id = d.id) AS nb_etapes,
                (SELECT COUNT(*) FROM jouables j WHERE j.decouverte_id = d.id) AS epreuves_jouables,
                CASE WHEN $1::uuid IS NULL THEN NULL
                     ELSE (SELECT COUNT(*) > 0
                                  AND bool_and(EXISTS (SELECT 1 FROM jeu.reponse r
                                                        WHERE r.utilisateur_id = $1
                                                          AND r.epreuve_id = j.id
                                                          AND r.issue = 'bonne'))
                             FROM jouables j WHERE j.decouverte_id = d.id)
                END AS comprise
           FROM jeu.decouverte d
          WHERE d.etat = 'publiee'
          ORDER BY d.annee_tri, d.titre"
    ))
    .bind(membre)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(liste), error: None }))
}

async fn charger(pool: &PgPool, slug: &str) -> Result<DecouverteRow, ApiErreur> {
    sqlx::query_as::<_, DecouverteRow>(
        "SELECT d.id, d.slug, d.titre, d.objet, d.accroche, d.domaine, d.epoque, d.schema_url,
                d.schema_alt, d.auteur, d.revelation, d.sources_titres, d.sources_urls,
                CASE WHEN d.pays_id IS NULL THEN NULL ELSE LOWER(p.code_iso2) END AS pays_iso,
                p.nom AS pays_nom, d.pays_id IS NULL AS afro_descendant,
                (SELECT f.id FROM country_profile.fiche_pays f WHERE f.pays_id = d.pays_id LIMIT 1) AS fiche_origine_id,
                pc.id AS personnalite_id, pc.fiche_pays_id
           FROM jeu.decouverte d
           JOIN shared.pays p ON p.id = COALESCE(d.pays_id, d.pays_naissance_id)
           LEFT JOIN country_profile.personnalite_connue pc
                  ON pc.id = d.personnalite_id AND pc.deleted_at IS NULL
          WHERE d.slug = $1 AND d.etat = 'publiee'",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Découverte introuvable".into()))
}

async fn epreuves_jouables(pool: &PgPool, decouverte_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT e.id {SERVABLE_SQL} AND e.decouverte_id = $1"))
        .bind(decouverte_id)
        .fetch_all(pool)
        .await
}

/// GET /api/jeu/decouvertes/{slug} : étapes, révélation et sources. Public.
pub async fn obtenir(pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let d = charger(pool.get_ref(), &path.into_inner()).await?;
    let etapes = sqlx::query_as::<_, EtapeDecouverte>(
        "SELECT ordre, titre, texte, description_schema FROM jeu.etape_decouverte
          WHERE decouverte_id = $1 ORDER BY ordre",
    )
    .bind(d.id)
    .fetch_all(pool.get_ref())
    .await?;
    let jouables = epreuves_jouables(pool.get_ref(), d.id).await?.len() as i64;

    let lien_personnalite = match (d.fiche_pays_id, d.personnalite_id) {
        (Some(fiche), Some(id)) => Some(format!("/opportunite-afrique/{fiche}/personnalites/{id}")),
        _ => None,
    };
    let sources = d
        .sources_titres
        .into_iter()
        .zip(d.sources_urls)
        .map(|(titre, url)| SourceDecouverte { titre, url })
        .collect();

    let detail = DecouverteDetail {
        slug: d.slug,
        titre: d.titre,
        objet: d.objet,
        accroche: d.accroche,
        domaine: d.domaine,
        epoque: d.epoque,
        schema_url: d.schema_url,
        schema_alt: d.schema_alt,
        etapes,
        revelation: Revelation {
            auteur: d.auteur,
            pays: PaysDecouverte { iso: d.pays_iso.unwrap_or_default(), nom: d.pays_nom },
            texte: d.revelation,
            lien_personnalite,
            lien_pays: d.fiche_origine_id.map(|f| format!("/opportunite-afrique/{f}")),
            afro_descendant: d.afro_descendant,
        },
        sources,
        epreuves_jouables: jouables,
    };
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(detail), error: None }))
}

/// POST /api/jeu/decouvertes/{slug}/epreuve : une partie de toutes les
/// épreuves jouables de la découverte, sur l'écran de partie habituel. Elle se
/// rejoue ; seule la première bonne réponse à chaque épreuve rapporte (cadre
/// `decouverte`, règle « à la découverte » du moteur).
pub async fn jouer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let regles = moteur::charger_regles(pool.get_ref()).await?;
    let d = charger(pool.get_ref(), &path.into_inner()).await?;

    let mut serie = epreuves_jouables(pool.get_ref(), d.id).await?;
    if (serie.len() as i64) < EPREUVES_MIN {
        return Err(ApiErreur::Conflit("Cette découverte n'a pas encore d'épreuve".into()));
    }
    {
        use rand::seq::SliceRandom;
        serie.shuffle(&mut rand::thread_rng());
    }

    let mut tx = pool.begin().await?;
    clore_ouvertes(&mut tx, utilisateur_id, "decouverte", &regles).await?;
    assurer_joueur(&mut tx, utilisateur_id).await?;
    let partie = sqlx::query_as::<_, PartieRow>(&format!(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, epreuve_ids)
         VALUES ($1, 'decouvertes', 'decouverte', $2)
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
