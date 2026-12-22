//! Les jeux qu'on joue DANS la carte du fil (fil v2, étape 6 ; note, partie 11).
//!
//! Règle du moteur, gardée : la bonne réponse ne part jamais avant la réponse
//! du membre. Une carte reçoit la question et des tuiles mélangées ; le
//! jugement et la correction ne viennent qu'avec `POST`.
//!
//! - « Langue d'Afrique » : une épreuve `pays_multiples` (migration 60) du
//!   module `langues`, jouée comme le « Vrai ou fake » du fil : une partie de
//!   cadre `fil` d'une épreuve, une réponse par membre et par épreuve, le gain
//!   par `crediter` (score de jeu, jamais de points d'engagement).
//! - « En cuisine » : un plat, trois ingrédients clés et trois intrus tirés au
//!   hasard, sans leur rôle. Le marché reste sans score (feature 029).
//! - « Pays mystère » : le moteur existant (`/api/jeu/mystere/*`).

use rand::seq::SliceRandom;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu::{EpreuveRow, ReponseJoueur, EPREUVE_COLONNES};
use crate::services::jeu as moteur;

/// Tuiles d'une question « Langue d'Afrique » : toujours six, pour que leur
/// nombre ne dise pas combien de pays sont justes.
pub const TUILES: usize = 6;
/// Ingrédients choisis dans la marmite.
pub const INGREDIENTS_A_CHOISIR: usize = 3;

const FILTRE_LANGUE: &str = "AND e.module_code = 'langues' AND e.type_reponse = 'pays_multiples'
    AND cardinality(e.pays_requis_ids) + COALESCE(cardinality(e.pays_toleres_ids), 0) BETWEEN 1 AND 5";

#[derive(Debug, Serialize)]
pub struct QuestionLangue {
    pub epreuve_id: Uuid,
    pub enonce: String,
    /// Codes ISO2 en minuscules, mélangés : justes, tolérés et leurres.
    pub tuiles: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CorrectionLangue {
    pub juste: bool,
    pub requis: Vec<String>,
    pub toleres: Vec<String>,
    pub explication: Option<String>,
    /// Déjà répondue : la même correction, rien de nouveau n'est écrit.
    pub deja: bool,
}

/// Une question que le lecteur n'a pas encore jouée (visiteur : au hasard).
pub async fn question_langue(pool: &PgPool, lecteur: Option<Uuid>, sauf: Option<Uuid>) -> Result<Option<QuestionLangue>, ApiErreur> {
    let ligne: Option<(Uuid, String, Vec<Uuid>, Option<Vec<Uuid>>)> = sqlx::query_as(&format!(
        "SELECT e.id, e.enonce, e.pays_requis_ids, e.pays_toleres_ids {servable} {FILTRE_LANGUE}
           AND ($2::uuid IS NULL OR e.id <> $2)
           AND ($1::uuid IS NULL OR NOT EXISTS (
                SELECT 1 FROM jeu.reponse r WHERE r.utilisateur_id = $1 AND r.epreuve_id = e.id))
         ORDER BY random() LIMIT 1",
        servable = moteur::SERVABLE_SQL,
    ))
    .bind(lecteur)
    .bind(sauf)
    .fetch_optional(pool)
    .await?;
    let Some((id, enonce, requis, toleres)) = ligne else { return Ok(None) };

    let mut connus: Vec<Uuid> = requis;
    connus.extend(toleres.unwrap_or_default());
    let afrique: Vec<String> = crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2
        .iter()
        .map(|c| c.to_lowercase())
        .collect();
    let mut tuiles: Vec<String> = sqlx::query_scalar(
        "SELECT LOWER(code_iso2) FROM shared.pays WHERE id = ANY($1) AND code_iso2 IS NOT NULL",
    )
    .bind(&connus)
    .fetch_all(pool)
    .await?;
    let leurres: Vec<String> = sqlx::query_scalar(
        "SELECT LOWER(code_iso2) FROM shared.pays
          WHERE LOWER(code_iso2) = ANY($1) AND NOT (id = ANY($2))
          ORDER BY random() LIMIT $3",
    )
    .bind(&afrique)
    .bind(&connus)
    .bind(TUILES.saturating_sub(tuiles.len()) as i64)
    .fetch_all(pool)
    .await?;
    tuiles.extend(leurres);
    tuiles.shuffle(&mut rand::thread_rng());
    Ok(Some(QuestionLangue { epreuve_id: id, enonce, tuiles }))
}

/// Juge une réponse « Langue d'Afrique » : une partie de cadre `fil` d'une
/// épreuve. Rejouer renvoie la même correction (`deja`), sans gain.
pub async fn repondre_langue(pool: &PgPool, uid: Uuid, epreuve_id: Uuid, pays: Vec<String>) -> Result<CorrectionLangue, ApiErreur> {
    let epreuve = sqlx::query_as::<_, EpreuveRow>(&format!(
        "SELECT {EPREUVE_COLONNES} {servable} {FILTRE_LANGUE} AND e.id = $1",
        servable = moteur::SERVABLE_SQL,
    ))
    .bind(epreuve_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Question indisponible".into()))?;

    let deja: Option<String> = sqlx::query_scalar(
        "SELECT issue FROM jeu.reponse WHERE utilisateur_id = $1 AND epreuve_id = $2 ORDER BY created_at LIMIT 1",
    )
    .bind(uid)
    .bind(epreuve_id)
    .fetch_optional(pool)
    .await?;
    if let Some(issue) = deja {
        return correction_langue(pool, &epreuve, issue == "bonne", true).await;
    }

    let reponse = ReponseJoueur { pays_multiples: Some(pays), ..Default::default() };
    let mut conn = pool.acquire().await?;
    let coches = moteur::resoudre_pays_coches(&mut conn, &reponse).await?.unwrap_or_default();
    drop(conn);
    let bonne = moteur::evaluer(&epreuve, &reponse, None, Some(&coches))?.unwrap_or(false);
    let issue = if bonne { "bonne" } else { "mauvaise" };

    let mut tx = pool.begin().await?;
    let partie_id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.partie
            (utilisateur_id, module_code, cadre, epreuve_ids, rang_courant, etat, bonnes, terminee_at)
         VALUES ($1, 'langues', 'fil', ARRAY[$2::uuid], 1, 'terminee', $3, NOW())
         RETURNING id",
    )
    .bind(uid)
    .bind(epreuve_id)
    .bind(i16::from(bonne))
    .fetch_one(&mut *tx)
    .await?;
    // `uq_reponse_fil` est le verrou : deux envois simultanés, une réponse.
    let reponse_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO jeu.reponse (partie_id, utilisateur_id, epreuve_id, cadre, rang, issue, pays_choisis_ids)
         VALUES ($1, $2, $3, 'fil', 1, $4, $5)
         ON CONFLICT (utilisateur_id, epreuve_id) WHERE cadre = 'fil' DO NOTHING
         RETURNING id",
    )
    .bind(partie_id)
    .bind(uid)
    .bind(epreuve_id)
    .bind(issue)
    .bind(&coches)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(reponse_id) = reponse_id else {
        tx.rollback().await?;
        return correction_langue(pool, &epreuve, bonne, true).await;
    };
    if bonne {
        let regles = moteur::charger_regles(&mut *tx).await?;
        let montant = regles.score_pour(epreuve.difficulte)
            * crate::services::jeu_journee::multiplicateur_epreuve(&mut tx, epreuve.id).await?;
        moteur::crediter(&mut tx, uid, montant, "partie", reponse_id, Some("langues"), &format!("reponse:{reponse_id}")).await?;
        sqlx::query("UPDATE jeu.partie SET score_gagne = $2 WHERE id = $1")
            .bind(partie_id)
            .bind(montant)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    crate::services::jeu_journee::apres_partie(pool, uid, partie_id).await;
    correction_langue(pool, &epreuve, bonne, false).await
}

async fn correction_langue(pool: &PgPool, e: &EpreuveRow, juste: bool, deja: bool) -> Result<CorrectionLangue, ApiErreur> {
    let isos = |ids: Option<Vec<Uuid>>| async move {
        sqlx::query_scalar::<_, String>(
            "SELECT LOWER(code_iso2) FROM shared.pays WHERE id = ANY($1) AND code_iso2 IS NOT NULL ORDER BY nom",
        )
        .bind(ids.unwrap_or_default())
        .fetch_all(pool)
        .await
    };
    Ok(CorrectionLangue {
        juste,
        requis: isos(e.pays_requis_ids.clone()).await?,
        toleres: isos(e.pays_toleres_ids.clone()).await?,
        explication: sqlx::query_scalar("SELECT explication FROM jeu.epreuve WHERE id = $1")
            .bind(e.id)
            .fetch_one(pool)
            .await?,
        deja,
    })
}

// ─── En cuisine ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct IngredientMarche {
    pub slug: String,
    pub nom: String,
    pub photo_url: Option<String>,
    pub credit_photo: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MarcheCuisine {
    pub slug: String,
    pub titre: String,
    pub pays_iso: Option<String>,
    /// Trois clés et trois intrus, mélangés, SANS leur rôle.
    pub etal: Vec<IngredientMarche>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct IngredientCorrige {
    pub slug: String,
    pub nom: String,
    pub origine: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CorrectionCuisine {
    pub pret: bool,
    /// Les ingrédients clés de la recette (tous, pas seulement ceux de l'étal).
    pub cles: Vec<IngredientCorrige>,
    /// Les intrus choisis, avec leur origine : la phrase d'explication.
    pub intrus_choisis: Vec<IngredientCorrige>,
}

const PLAT_PUBLIE: &str = "
      FROM jeu.plat p
      JOIN country_profile.recette_culinaire r ON r.id = p.recette_id
      JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id
      JOIN shared.pays pa ON pa.id = f.pays_id
      JOIN jeu.v_source s ON s.type_source = 'recette_culinaire' AND s.source_id = r.id AND s.visible
     WHERE p.etat = 'publie'";

pub async fn marche_cuisine(pool: &PgPool, sauf: Option<&str>) -> Result<Option<MarcheCuisine>, ApiErreur> {
    let plat: Option<(Uuid, String, String, Option<String>)> = sqlx::query_as(&format!(
        "SELECT p.id, p.slug, r.titre, LOWER(pa.code_iso2) {PLAT_PUBLIE}
           AND ($1::text IS NULL OR p.slug <> $1)
           AND (SELECT count(*) FROM jeu.plat_ingredient x WHERE x.plat_id = p.id AND x.role = 'cle') >= 3
           AND (SELECT count(*) FROM jeu.plat_ingredient x WHERE x.plat_id = p.id AND x.role = 'intrus') >= 3
         ORDER BY random() LIMIT 1"
    ))
    .bind(sauf)
    .fetch_optional(pool)
    .await?;
    let Some((id, slug, titre, pays_iso)) = plat else { return Ok(None) };
    let mut etal: Vec<IngredientMarche> = sqlx::query_as(
        "(SELECT i.slug, i.nom, i.photo_url, i.credit_photo FROM jeu.plat_ingredient pi JOIN jeu.ingredient i ON i.id = pi.ingredient_id
           WHERE pi.plat_id = $1 AND pi.role = 'cle' ORDER BY random() LIMIT 3)
         UNION ALL
         (SELECT i.slug, i.nom, i.photo_url, i.credit_photo FROM jeu.plat_ingredient pi JOIN jeu.ingredient i ON i.id = pi.ingredient_id
           WHERE pi.plat_id = $1 AND pi.role = 'intrus' ORDER BY random() LIMIT 3)",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    etal.shuffle(&mut rand::thread_rng());
    Ok(Some(MarcheCuisine { slug, titre, pays_iso, etal }))
}

/// Juge le panier : trois ingrédients distincts, tous clés du plat.
pub async fn verifier_panier(pool: &PgPool, slug: &str, choisis: Vec<String>) -> Result<CorrectionCuisine, ApiErreur> {
    let mut vus = std::collections::BTreeSet::new();
    let choisis: Vec<String> = choisis.into_iter().map(|s| s.trim().to_string()).collect();
    if choisis.len() != INGREDIENTS_A_CHOISIR || !choisis.iter().all(|s| vus.insert(s.clone())) {
        return Err(ApiErreur::Validation("Choisissez trois ingrédients différents.".into()));
    }
    let id: Uuid = sqlx::query_scalar(&format!("SELECT p.id {PLAT_PUBLIE} AND p.slug = $1"))
        .bind(slug)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Plat introuvable".into()))?;
    let roles: Vec<(String, String)> = sqlx::query_as(
        "SELECT i.slug, pi.role FROM jeu.plat_ingredient pi JOIN jeu.ingredient i ON i.id = pi.ingredient_id
          WHERE pi.plat_id = $1 AND i.slug = ANY($2)",
    )
    .bind(id)
    .bind(&choisis)
    .fetch_all(pool)
    .await?;
    if roles.len() != choisis.len() {
        return Err(ApiErreur::Validation("Ces ingrédients ne sont pas sur l'étal.".into()));
    }
    let pret = roles.iter().all(|(_, r)| r == "cle");
    let cles: Vec<IngredientCorrige> = sqlx::query_as(
        "SELECT i.slug, i.nom, i.origine FROM jeu.plat_ingredient pi JOIN jeu.ingredient i ON i.id = pi.ingredient_id
          WHERE pi.plat_id = $1 AND pi.role = 'cle' ORDER BY i.nom",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let intrus: Vec<String> = roles.into_iter().filter(|(_, r)| r != "cle").map(|(s, _)| s).collect();
    let intrus_choisis: Vec<IngredientCorrige> = sqlx::query_as(
        "SELECT slug, nom, origine FROM jeu.ingredient WHERE slug = ANY($1) ORDER BY nom",
    )
    .bind(&intrus)
    .fetch_all(pool)
    .await?;
    Ok(CorrectionCuisine { pret, cles, intrus_choisis })
}
