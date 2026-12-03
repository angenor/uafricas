//! « Pose le pays » et « Le Tour d'Afrique » (feature 020).
//! - `GET  /api/jeu/pose/combinaisons` (public ; records si membre)
//! - `POST /api/jeu/pose/parties` (membre)
//! - `GET  /api/jeu/tour` (membre)
//! - `GET  /api/jeu/tour/apercu` (membre, lecture seule)
//! - `POST /api/jeu/tour/etapes` (membre)
//! - `GET  /api/jeu/tour/decors/{iso}` (public) : l'arrivée dans un pays (feature 025)
//!
//! Une partie créée ici se joue ensuite par les routes de partie existantes
//! (`/api/jeu/parties/{id}/…`). Contrat : `specs/020-pose-le-pays-tour-afrique/contracts/api.md`.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::jeu::{garde_joueur, joueur_optionnel, reponse_partie};
use crate::models::jeu::{PartieRow, PARTIE_COLONNES};
use crate::models::jeu_tour::{
    BilanEtape, BilanPose, CombinaisonPose, CompteursTour, CombinaisonsPose, CreerPoseRequest, LancerEtapeRequest,
    RecordPose, ZonePose,
};
use crate::services::jeu::{self as moteur};
use crate::services::{jeu_pose, jeu_tour, jeu_tour_decor};
use crate::ApiResponse;

/// Clôt la partie ouverte du membre dans ce cadre (R1) : l'épreuve affichée
/// compte sans réponse. Sans cela, on pourrait lire une question, abandonner,
/// et la retrouver dans la série suivante.
pub(crate) async fn clore_ouvertes(
    conn: &mut PgConnection,
    utilisateur_id: Uuid,
    cadre: &str,
    regles: &crate::models::jeu::ReglesJeu,
) -> Result<(), ApiErreur> {
    let ouvertes = sqlx::query_as::<_, PartieRow>(&format!(
        "SELECT {PARTIE_COLONNES} FROM jeu.partie
          WHERE utilisateur_id = $1 AND etat = 'en_cours' AND cadre = $2
          FOR UPDATE"
    ))
    .bind(utilisateur_id)
    .bind(cadre)
    .fetch_all(&mut *conn)
    .await?;
    for mut ouverte in ouvertes {
        moteur::clore(&mut *conn, &mut ouverte, regles).await?;
    }
    Ok(())
}

pub(crate) async fn assurer_joueur(conn: &mut PgConnection, utilisateur_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO jeu.joueur (utilisateur_id) VALUES ($1) ON CONFLICT (utilisateur_id) DO NOTHING")
        .bind(utilisateur_id)
        .execute(conn)
        .await?;
    Ok(())
}

// ─── Pose le pays ────────────────────────────────────────────────────────────

/// GET /api/jeu/pose/combinaisons : zones, disponibilité de chaque zone ×
/// indice, et les records du membre s'il est connecté.
pub async fn combinaisons(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let disponibles = jeu_pose::disponibles_par_combinaison(pool.get_ref()).await?;

    let records: Vec<(String, String, RecordPose)> = match joueur_optionnel(&req) {
        None => Vec::new(),
        Some(uid) => sqlx::query_as::<_, (String, String, i16, i16, i32, chrono::DateTime<chrono::Utc>)>(
            "SELECT zone, indice, bonnes, total, temps_ms, atteint_at FROM jeu.record_pose
              WHERE utilisateur_id = $1",
        )
        .bind(uid)
        .fetch_all(pool.get_ref())
        .await?
        .into_iter()
        .map(|(z, i, bonnes, total, temps_ms, atteint_at)| {
            (z, i, RecordPose { bonnes, total, temps_ms, atteint_at })
        })
        .collect(),
    };

    let zones = jeu_pose::ZONES
        .iter()
        .map(|(code, libelle)| ZonePose { code, libelle, pays: jeu_pose::iso_de_zone(code) })
        .collect();

    let combinaisons = disponibles
        .into_iter()
        .filter_map(|(zone, indice, n)| {
            let zone_s = jeu_pose::ZONES.iter().find(|(c, _)| *c == zone)?.0;
            let indice_s = *jeu_pose::INDICES.iter().find(|i| **i == indice)?;
            let record = records
                .iter()
                .find(|(z, i, _)| *z == zone && *i == indice)
                .map(|(_, _, r)| r.clone());
            Some(CombinaisonPose {
                zone: zone_s,
                indice: indice_s,
                disponibles: n,
                taille: n.min(jeu_pose::TAILLE_SERIE),
                record,
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(CombinaisonsPose { zones, combinaisons }),
        error: None,
    }))
}

/// POST /api/jeu/pose/parties : lance une série « Pose le pays ».
pub async fn lancer_pose(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<CreerPoseRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let zone = body.zone.trim();
    let indice = body.indice.trim();
    if jeu_pose::libelle_zone(zone).is_none() {
        return Err(ApiErreur::NonTrouve("Zone inconnue".into()));
    }
    if jeu_pose::forme_de_indice(indice).is_none() {
        return Err(ApiErreur::NonTrouve("Indice inconnu".into()));
    }
    let regles = moteur::charger_regles(pool.get_ref()).await?;

    let mut tx = pool.begin().await?;
    clore_ouvertes(&mut tx, utilisateur_id, "pose", &regles).await?;
    let serie = jeu_pose::composer_serie_pose(&mut tx, utilisateur_id, zone, indice).await?;
    if (serie.len() as i64) < jeu_pose::MINIMUM_SERIE {
        return Err(ApiErreur::Conflit(
            "Il n'y a pas encore assez de pays prêts pour jouer cette zone avec cet indice".into(),
        ));
    }
    assurer_joueur(&mut tx, utilisateur_id).await?;

    let partie = sqlx::query_as::<_, PartieRow>(&format!(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, zone, indice, epreuve_ids)
         VALUES ($1, 'afripulse', 'pose', $2, $3, $4)
         RETURNING {PARTIE_COLONNES}"
    ))
    .bind(utilisateur_id)
    .bind(zone)
    .bind(indice)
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

/// Bilan d'une série terminée : le record de la combinaison, et si c'est elle.
pub async fn bilan_pose(pool: &PgPool, partie: &PartieRow) -> Result<BilanPose, ApiErreur> {
    let zone = partie.zone.clone().unwrap_or_default();
    let indice = partie.indice.clone().unwrap_or_default();
    let ligne: Option<(i16, i16, i32, chrono::DateTime<chrono::Utc>, Option<Uuid>)> = sqlx::query_as(
        "SELECT bonnes, total, temps_ms, atteint_at, partie_id FROM jeu.record_pose
          WHERE utilisateur_id = $1 AND zone = $2 AND indice = $3",
    )
    .bind(partie.utilisateur_id)
    .bind(&zone)
    .bind(&indice)
    .fetch_optional(pool)
    .await?;
    Ok(BilanPose {
        zone,
        indice,
        nouveau_record: ligne.as_ref().is_some_and(|l| l.4 == Some(partie.id)),
        record: ligne.map(|(bonnes, total, temps_ms, atteint_at, _)| RecordPose {
            bonnes,
            total,
            temps_ms,
            atteint_at,
        }),
    })
}

// ─── Le Tour d'Afrique ───────────────────────────────────────────────────────

/// GET /api/jeu/tour : le plateau du membre (le départ s'écrit à la première
/// lecture).
pub async fn plateau(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let mut conn = pool.acquire().await?;
    let plateau = jeu_tour::calculer_plateau(&mut conn, utilisateur_id, None).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(plateau), error: None }))
}

/// GET /api/jeu/tour/apercu : les compteurs du membre, pour la tuile de la page
/// Activités. **N'écrit rien** : `GET /api/jeu/tour` fige le départ à la
/// première lecture, et une simple visite d'Activités ne doit pas le faire à la
/// place de la première ouverture du Tour (R5). `null` tant que le membre n'a
/// jamais ouvert le Tour.
pub async fn apercu(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let ligne: Option<(i64, i64)> = sqlx::query_as(
        "SELECT COUNT(et.pays_id) FILTER (WHERE et.etoiles >= 1),
                COALESCE(SUM(et.etoiles), 0)::bigint
           FROM jeu.tour t
           LEFT JOIN jeu.etape_tour et ON et.utilisateur_id = t.utilisateur_id
          WHERE t.utilisateur_id = $1
          GROUP BY t.utilisateur_id",
    )
    .bind(utilisateur_id)
    .fetch_optional(pool.get_ref())
    .await?;
    let compteurs = ligne.map(|(reussis, etoiles)| CompteursTour {
        reussis,
        etoiles,
        total: crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2.len() as i64,
    });
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: compteurs, error: None }))
}

/// POST /api/jeu/tour/etapes : lance l'étape d'un pays ouvert ou réussi.
pub async fn lancer_etape(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<LancerEtapeRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = garde_joueur(pool.get_ref(), &req).await?;
    let regles = moteur::charger_regles(pool.get_ref()).await?;

    let mut tx = pool.begin().await?;
    // Le serveur refait le calcul : ce que le client a affiché ne compte pas.
    let plateau = jeu_tour::calculer_plateau(&mut tx, utilisateur_id, None).await?;
    let pays = plateau
        .pays
        .iter()
        .find(|p| p.pays_id == body.pays_id)
        .ok_or_else(|| ApiErreur::NonTrouve("Ce pays ne fait pas partie du Tour".into()))?;
    match pays.etat {
        "voile" => {
            return Err(ApiErreur::Conflit(
                "Cette étape est encore voilée : réussissez d'abord un pays voisin".into(),
            ))
        }
        "bientot" => {
            return Err(ApiErreur::Conflit(
                "Cette étape arrive bientôt : il n'y a pas encore assez d'épreuves sur ce pays".into(),
            ))
        }
        _ => {}
    }

    clore_ouvertes(&mut tx, utilisateur_id, "etape", &regles).await?;
    let serie = jeu_tour::composer_etape(&mut tx, utilisateur_id, body.pays_id).await?;
    if (serie.len() as i64) < jeu_tour::TAILLE_ETAPE {
        return Err(ApiErreur::Conflit(
            "Cette étape arrive bientôt : il n'y a pas encore assez d'épreuves sur ce pays".into(),
        ));
    }
    assurer_joueur(&mut tx, utilisateur_id).await?;

    let partie = sqlx::query_as::<_, PartieRow>(&format!(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, pays_id, epreuve_ids)
         VALUES ($1, NULL, 'etape', $2, $3)
         RETURNING {PARTIE_COLONNES}"
    ))
    .bind(utilisateur_id)
    .bind(body.pays_id)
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

/// Bilan d'une étape terminée : étoiles de la partie, étoiles gardées, prime
/// versée, et les pays que cette réussite a ouverts (seulement à la PREMIÈRE
/// réussite : rejouer n'ouvre rien).
pub async fn bilan_etape(pool: &PgPool, partie: &PartieRow) -> Result<Option<BilanEtape>, ApiErreur> {
    let Some(pays_id) = partie.pays_id else {
        return Ok(None);
    };
    let mut conn = pool.acquire().await?;

    let (iso, nom): (Option<String>, String) =
        sqlx::query_as("SELECT LOWER(code_iso2), nom FROM shared.pays WHERE id = $1")
            .bind(pays_id)
            .fetch_one(&mut *conn)
            .await?;
    let comptees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM jeu.reponse WHERE partie_id = $1 AND issue <> 'injouable'",
    )
    .bind(partie.id)
    .fetch_one(&mut *conn)
    .await?;
    let etoiles = jeu_tour::etoiles(i64::from(partie.bonnes), comptees);

    // La première réussite date de la fin de CETTE partie : même transaction,
    // donc même `NOW()`.
    let (meilleures, premiere): (i16, bool) = sqlx::query_as(
        "SELECT et.etoiles, et.premiere_reussite_at IS NOT NULL
                            AND et.premiere_reussite_at = p.terminee_at
           FROM jeu.etape_tour et
           JOIN jeu.partie p ON p.id = $3
          WHERE et.utilisateur_id = $1 AND et.pays_id = $2",
    )
    .bind(partie.utilisateur_id)
    .bind(pays_id)
    .bind(partie.id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or((0, false));

    let prime: i32 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(montant), 0)::int FROM jeu.gain
          WHERE origine = 'tour' AND reference_id = $1 AND annule_at IS NULL",
    )
    .bind(partie.id)
    .fetch_one(&mut *conn)
    .await?;

    // Feature 025 : tampon, souvenirs déballés et langue du salut. Les étoiles
    // nouvelles de CETTE partie se lisent dans ses primes, une par étoile
    // (`tour:{uid}:{pays}:{k}`) : leurs rangs sont ceux des souvenirs gagnés.
    let tampon_at: Option<chrono::DateTime<chrono::Utc>> = sqlx::query_scalar(
        "SELECT premiere_reussite_at FROM jeu.etape_tour WHERE utilisateur_id = $1 AND pays_id = $2",
    )
    .bind(partie.utilisateur_id)
    .bind(pays_id)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    let rangs_nouveaux: Vec<i16> = sqlx::query_scalar(
        "SELECT split_part(cle_idempotence, ':', 4)::smallint FROM jeu.gain
          WHERE origine = 'tour' AND reference_id = $1 AND annule_at IS NULL
            AND cle_idempotence LIKE 'tour:%'",
    )
    .bind(partie.id)
    .fetch_all(&mut *conn)
    .await?;
    let souvenirs_gagnes: Vec<_> = jeu_tour_decor::souvenirs_publies(&mut conn, pays_id)
        .await?
        .into_iter()
        .filter(|s| rangs_nouveaux.contains(&s.rang))
        .collect();
    let salut_langue = jeu_tour_decor::decor_publie(&mut conn, pays_id).await?.and_then(|d| d.salut_langue);

    let pays_ouverts = if premiere {
        let avant = jeu_tour::calculer_plateau(&mut conn, partie.utilisateur_id, Some(pays_id)).await?;
        let apres = jeu_tour::calculer_plateau(&mut conn, partie.utilisateur_id, None).await?;
        jeu_tour::pays_ouverts_par(&avant, &apres)
    } else {
        Vec::new()
    };

    Ok(Some(BilanEtape {
        pays_id,
        iso: iso.unwrap_or_default(),
        nom,
        etoiles,
        meilleures_etoiles: meilleures,
        prime,
        pays_ouverts,
        tampon_at,
        premier_tampon: premiere,
        souvenirs_gagnes,
        salut_langue,
    }))
}

/// GET /api/jeu/tour/decors/{iso} (public) : l'arrivée dans un pays, replis
/// appliqués (feature 025). Ni souvenirs ni langue du salut : ils partent avec
/// le bilan d'étape (research R1). 404 hors de la carte du Tour.
pub async fn decor_arrivee(pool: web::Data<PgPool>, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let iso = chemin.into_inner().to_lowercase();
    if iso.len() != 2 || !jeu_tour::est_sur_la_carte(&iso) {
        return Err(ApiErreur::NonTrouve("Ce pays n'est pas sur la carte du Tour.".into()));
    }
    let mut conn = pool.acquire().await?;
    let pays: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, nom FROM shared.pays WHERE LOWER(code_iso2) = $1")
            .bind(&iso)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((pays_id, nom)) = pays else {
        return Err(ApiErreur::NonTrouve("Ce pays n'est pas sur la carte du Tour.".into()));
    };
    let decor = jeu_tour_decor::arrivee(&mut conn, pays_id, &iso, &nom).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(decor), error: None }))
}
