//! Visites guidées de sites africains (feature 023).
//!
//! Quatre règles tiennent ce fichier :
//!
//! 1. **La position d'un point est un secret** (FR-007) : le membre envoie
//!    l'endroit qu'il vise, seul ce service décide. Rien de ce qui part vers
//!    le navigateur ne porte `u`, `v`, le libellé ou l'explication d'un point
//!    qui n'est ni trouvé ni passé ; la tolérance ne part jamais.
//! 2. **Rien de déduit n'est stocké** (research R4) : arrêt courant, état d'un
//!    arrêt, tampon et carnet se recalculent à chaque lecture.
//! 3. **Le quiz d'un arrêt est une épreuve ordinaire** (research R3), servie
//!    dans UNE partie de cadre `visite` par la tentative, corrigée par le
//!    moteur existant. Ce service ne décide que du MOMENT où elle est servie.
//! 4. **Tout gain passe par `crediter`** avec une clé d'idempotence : refaire
//!    une visite sans faire mieux ne rapporte rien (FR-013).

use std::collections::{HashMap, HashSet};

use sqlx::PgConnection;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu::{PartieRow, Presentation, ReponseJoueur, PARTIE_COLONNES};
use crate::models::jeu_visite::*;
use crate::services::jeu::{self as moteur, SERVABLE_SQL};
use crate::services::jeu_tour;

/// Visées manquées après lesquelles l'indice renforcé est servi.
pub const SEUIL_INDICE_RENFORCE: i16 = 5;
/// Visées manquées après lesquelles un point peut être passé, et au-delà
/// desquelles aucune visée n'est plus acceptée sur l'arrêt (FR-008).
pub const SEUIL_PASSER: i16 = 10;

// ─── Géométrie (research R2) ─────────────────────────────────────────────────

/// Distance entre une visée et un point, dans l'unité de la tolérance : degrés
/// d'angle pour un panorama, pour cent de la largeur pour une photo.
///
/// Panorama équirectangulaire : cap = (u − 0,5) × 360°, inclinaison =
/// (0,5 − v) × 180°, et l'on mesure l'arc de grand cercle (formule de
/// haversine). Elle ne connaît ni raccord à ±180° (u = 0 et u = 1 sont le même
/// méridien) ni piège aux pôles, où tous les caps se rejoignent.
///
/// Photo : distance euclidienne, `v` ramené à l'échelle de `u` par le rapport
/// hauteur / largeur, pour qu'une tolérance de 6 % soit un cercle et non une
/// ellipse.
pub fn distance(nature: &str, largeur: i32, hauteur: i32, u1: f32, v1: f32, u2: f32, v2: f32) -> f64 {
    let (u1, v1, u2, v2) = (u1 as f64, v1 as f64, u2 as f64, v2 as f64);
    if nature == "panorama" {
        let cap1 = ((u1 - 0.5) * 360.0).to_radians();
        let cap2 = ((u2 - 0.5) * 360.0).to_radians();
        let inc1 = ((0.5 - v1) * 180.0).to_radians();
        let inc2 = ((0.5 - v2) * 180.0).to_radians();
        let a = ((inc2 - inc1) / 2.0).sin().powi(2)
            + inc1.cos() * inc2.cos() * ((cap2 - cap1) / 2.0).sin().powi(2);
        (2.0 * a.sqrt().min(1.0).asin()).to_degrees()
    } else {
        let rapport = if largeur > 0 { hauteur as f64 / largeur as f64 } else { 1.0 };
        let du = u2 - u1;
        let dv = (v2 - v1) * rapport;
        (du * du + dv * dv).sqrt() * 100.0
    }
}

// ─── Chargements ─────────────────────────────────────────────────────────────

pub async fn visite_publiee(conn: &mut PgConnection, id: Uuid) -> Result<VisiteRow, ApiErreur> {
    sqlx::query_as::<_, VisiteRow>(&format!(
        "SELECT {VISITE_COLONNES} FROM jeu.visite v
          WHERE v.id = $1 AND v.etat = 'publiee' AND v.deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Visite introuvable".into()))
}

async fn visite_par_id(conn: &mut PgConnection, id: Uuid) -> Result<VisiteRow, ApiErreur> {
    sqlx::query_as::<_, VisiteRow>(&format!("SELECT {VISITE_COLONNES} FROM jeu.visite v WHERE v.id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Visite introuvable".into()))
}

async fn arrets_de(conn: &mut PgConnection, visite_id: Uuid) -> Result<Vec<ArretRow>, sqlx::Error> {
    sqlx::query_as::<_, ArretRow>(&format!(
        "SELECT {ARRET_COLONNES} FROM jeu.arret_visite a
          WHERE a.visite_id = $1 AND a.deleted_at IS NULL
          ORDER BY a.ordre"
    ))
    .bind(visite_id)
    .fetch_all(conn)
    .await
}

async fn points_de(conn: &mut PgConnection, arret_ids: &[Uuid]) -> Result<Vec<PointRow>, sqlx::Error> {
    sqlx::query_as::<_, PointRow>(&format!(
        "SELECT {POINT_COLONNES} FROM jeu.point_interet p
          WHERE p.arret_id = ANY($1) AND p.deleted_at IS NULL
          ORDER BY p.arret_id, p.ordre, p.id"
    ))
    .bind(arret_ids)
    .fetch_all(conn)
    .await
}

/// La tentative, verrouillée, si elle appartient au membre.
async fn tentative_verrouillee(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<TentativeRow, ApiErreur> {
    let t = sqlx::query_as::<_, TentativeRow>(&format!(
        "SELECT {TENTATIVE_COLONNES} FROM jeu.tentative_visite t WHERE t.id = $1 FOR UPDATE"
    ))
    .bind(tentative_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Visite introuvable".into()))?;
    if t.utilisateur_id != utilisateur_id {
        return Err(ApiErreur::AccesInterdit("Cette visite n'est pas la vôtre".into()));
    }
    Ok(t)
}

/// Avancement de la tentative dans chaque arrêt.
#[derive(Debug, Clone, Default, sqlx::FromRow)]
struct AvancementRow {
    arret_id: Uuid,
    essais_manques: i16,
    quiz_rang: Option<i16>,
    quiz_ecarte: bool,
    franchi: bool,
}

async fn avancement(conn: &mut PgConnection, tentative_id: Uuid) -> Result<HashMap<Uuid, AvancementRow>, sqlx::Error> {
    let lignes = sqlx::query_as::<_, AvancementRow>(
        "SELECT arret_id, essais_manques, quiz_rang, quiz_ecarte, franchi_at IS NOT NULL AS franchi
           FROM jeu.arret_tentative WHERE tentative_id = $1",
    )
    .bind(tentative_id)
    .fetch_all(conn)
    .await?;
    Ok(lignes.into_iter().map(|l| (l.arret_id, l)).collect())
}

/// Issue de chaque point traité par la tentative : `trouve` ou `passe`.
async fn points_traites(conn: &mut PgConnection, tentative_id: Uuid) -> Result<HashMap<Uuid, String>, sqlx::Error> {
    let lignes: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT point_id, issue FROM jeu.point_tentative WHERE tentative_id = $1")
            .bind(tentative_id)
            .fetch_all(conn)
            .await?;
    Ok(lignes.into_iter().collect())
}

/// Issue de chaque rang répondu dans la partie de la tentative.
async fn issues_quiz(conn: &mut PgConnection, partie_id: Option<Uuid>) -> Result<HashMap<i16, String>, sqlx::Error> {
    let Some(partie_id) = partie_id else { return Ok(HashMap::new()) };
    let lignes: Vec<(i16, String)> =
        sqlx::query_as("SELECT rang, issue FROM jeu.reponse WHERE partie_id = $1")
            .bind(partie_id)
            .fetch_all(conn)
            .await?;
    Ok(lignes.into_iter().collect())
}

/// Rang de la dernière épreuve présentée dans la partie (0 si aucune).
async fn rang_courant(conn: &mut PgConnection, partie_id: Option<Uuid>) -> Result<i16, sqlx::Error> {
    let Some(partie_id) = partie_id else { return Ok(0) };
    Ok(sqlx::query_scalar("SELECT rang_courant FROM jeu.partie WHERE id = $1")
        .bind(partie_id)
        .fetch_optional(conn)
        .await?
        .unwrap_or(0))
}

fn credit_de(a: &ArretRow) -> CreditArret {
    CreditArret {
        arret: a.titre.clone(),
        auteur: a.credit_auteur.clone(),
        licence_libelle: a.licence_libelle.clone(),
        source_url: a.credit_source_url.clone(),
    }
}

/// Un arrêt est résolu quand ses points obligatoires sont tous traités et que
/// son quiz, s'il en a un pour cette tentative, a reçu une réponse.
fn est_resolu(
    arret: &ArretRow,
    points: &[PointRow],
    traites: &HashMap<Uuid, String>,
    av: Option<&AvancementRow>,
    issues: &HashMap<i16, String>,
) -> bool {
    let points_ok = points
        .iter()
        .filter(|p| p.arret_id == arret.id && p.obligatoire)
        .all(|p| traites.contains_key(&p.id));
    let quiz_ok = match av.and_then(|a| if a.quiz_ecarte { None } else { a.quiz_rang }) {
        Some(rang) => issues.contains_key(&rang),
        None => true,
    };
    points_ok && quiz_ok
}

// ─── État de tentative ───────────────────────────────────────────────────────

/// L'état complet d'une tentative, tel que le membre le reçoit. Les secrets
/// des points non traités n'y figurent pas (règle 1).
pub async fn etat_tentative(conn: &mut PgConnection, t: &TentativeRow) -> Result<EtatTentative, ApiErreur> {
    let visite = visite_par_id(&mut *conn, t.visite_id).await?;
    let arrets = arrets_de(&mut *conn, t.visite_id).await?;
    let av = avancement(&mut *conn, t.id).await?;
    let traites = points_traites(&mut *conn, t.id).await?;
    let issues = issues_quiz(&mut *conn, t.partie_id).await?;
    let rang_presente = rang_courant(&mut *conn, t.partie_id).await?;

    let courant = arrets.iter().find(|a| !av.get(&a.id).map(|x| x.franchi).unwrap_or(false));

    let sommaire = arrets
        .iter()
        .map(|a| ArretSommaire {
            id: a.id,
            ordre: a.ordre,
            titre: a.titre.clone(),
            statut: if av.get(&a.id).map(|x| x.franchi).unwrap_or(false) {
                "franchi"
            } else if Some(a.id) == courant.map(|c| c.id) {
                "courant"
            } else {
                "a_venir"
            },
        })
        .collect();

    let arret_courant = match courant {
        None => None,
        Some(a) => {
            let points = points_de(&mut *conn, &[a.id]).await?;
            let avc = av.get(&a.id).cloned().unwrap_or_default();
            let essais = avc.essais_manques;
            let servis = points
                .iter()
                .map(|p| {
                    let statut = match traites.get(&p.id).map(String::as_str) {
                        Some("trouve") => "trouve",
                        Some("passe") => "passe",
                        _ => "a_trouver",
                    };
                    let revele = statut != "a_trouver";
                    PointServi {
                        id: p.id,
                        indice: p.indice.clone(),
                        obligatoire: p.obligatoire,
                        statut,
                        libelle: revele.then(|| p.libelle.clone()),
                        explication: revele.then(|| p.explication.clone()),
                        u: revele.then_some(p.u),
                        v: revele.then_some(p.v),
                    }
                })
                .collect();
            let indices_renforces = if essais >= SEUIL_INDICE_RENFORCE {
                points
                    .iter()
                    .filter(|p| !traites.contains_key(&p.id))
                    .filter_map(|p| p.indice_renforce.clone().map(|texte| IndiceRenforce { point_id: p.id, texte }))
                    .collect()
            } else {
                Vec::new()
            };
            let rang_quiz = if avc.quiz_ecarte { None } else { avc.quiz_rang };
            let resolu = est_resolu(a, &points, &traites, Some(&avc), &issues);
            Some(ArretCourant {
                id: a.id,
                ordre: a.ordre,
                titre: a.titre.clone(),
                narration: a.narration.clone(),
                nature: a.nature.clone(),
                media_url: a.media_url.clone(),
                largeur: a.largeur,
                hauteur: a.hauteur,
                texte_alternatif: a.texte_alternatif.clone(),
                vue_u: a.vue_u,
                vue_v: a.vue_v,
                passer_dispo: essais >= SEUIL_PASSER
                    && points.iter().any(|p| !traites.contains_key(&p.id)),
                points: servis,
                essais_manques: essais,
                indices_renforces,
                quiz: EtatQuiz {
                    present: rang_quiz.is_some(),
                    servi: rang_quiz.map(|r| r <= rang_presente).unwrap_or(false),
                    repondu: rang_quiz.map(|r| issues.contains_key(&r)).unwrap_or(false),
                    rang: rang_quiz,
                },
                resolu,
                credit: resolu.then(|| credit_de(a)),
            })
        }
    };

    Ok(EtatTentative {
        tentative_id: t.id,
        visite_id: t.visite_id,
        slug: visite.slug,
        etat: t.etat.clone(),
        partie_id: t.partie_id,
        arrets: sommaire,
        arret_courant,
    })
}

// ─── Ouvrir ou reprendre ─────────────────────────────────────────────────────

/// Reprend la tentative en cours du membre, ou en ouvre une. À l'ouverture,
/// les quiz encore servables forment la série de la partie `visite`, dans
/// l'ordre des arrêts ; chaque arrêt retient le rang de son quiz.
pub async fn ouvrir_ou_reprendre(
    conn: &mut PgConnection,
    visite_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<TentativeRow, ApiErreur> {
    visite_publiee(&mut *conn, visite_id).await?;

    if let Some(t) = tentative_en_cours(&mut *conn, visite_id, utilisateur_id).await? {
        return Ok(t);
    }

    sqlx::query("INSERT INTO jeu.joueur (utilisateur_id) VALUES ($1) ON CONFLICT (utilisateur_id) DO NOTHING")
        .bind(utilisateur_id)
        .execute(&mut *conn)
        .await?;

    // Course entre deux onglets : l'index unique partiel garde une seule
    // tentative en cours ; le perdant relit celle du gagnant.
    let cree: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO jeu.tentative_visite (utilisateur_id, visite_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(utilisateur_id)
    .bind(visite_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(tentative_id) = cree else {
        return tentative_en_cours(&mut *conn, visite_id, utilisateur_id)
            .await?
            .ok_or_else(|| ApiErreur::Conflit("Visite déjà ouverte ailleurs, réessayez".into()));
    };

    let arrets = arrets_de(&mut *conn, visite_id).await?;
    let avec_quiz: Vec<Uuid> = arrets.iter().filter_map(|a| a.epreuve_id).collect();
    let servables: HashSet<Uuid> = if avec_quiz.is_empty() {
        HashSet::new()
    } else {
        sqlx::query_scalar::<_, Uuid>(&format!("SELECT e.id {SERVABLE_SQL} AND e.id = ANY($1)"))
            .bind(&avec_quiz)
            .fetch_all(&mut *conn)
            .await?
            .into_iter()
            .collect()
    };

    let mut serie: Vec<Uuid> = Vec::new();
    for a in &arrets {
        let (rang, ecarte) = match a.epreuve_id {
            Some(e) if servables.contains(&e) => {
                serie.push(e);
                (Some(serie.len() as i16), false)
            }
            // Épreuve retirée ou plus servable : l'arrêt est sans quiz pour
            // cette tentative, et rien n'est compté (FR-010).
            Some(_) => (None, true),
            None => (None, false),
        };
        sqlx::query(
            "INSERT INTO jeu.arret_tentative (tentative_id, arret_id, quiz_rang, quiz_ecarte)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(tentative_id)
        .bind(a.id)
        .bind(rang)
        .bind(ecarte)
        .execute(&mut *conn)
        .await?;
    }

    if !serie.is_empty() {
        let partie_id: Uuid = sqlx::query_scalar(
            "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, epreuve_ids)
             VALUES ($1, NULL, 'visite', $2) RETURNING id",
        )
        .bind(utilisateur_id)
        .bind(&serie)
        .fetch_one(&mut *conn)
        .await?;
        sqlx::query("UPDATE jeu.tentative_visite SET partie_id = $2 WHERE id = $1")
            .bind(tentative_id)
            .bind(partie_id)
            .execute(&mut *conn)
            .await?;
    }

    tentative_verrouillee(&mut *conn, tentative_id, utilisateur_id).await
}

async fn tentative_en_cours(
    conn: &mut PgConnection,
    visite_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<Option<TentativeRow>, sqlx::Error> {
    sqlx::query_as::<_, TentativeRow>(&format!(
        "SELECT {TENTATIVE_COLONNES} FROM jeu.tentative_visite t
          WHERE t.visite_id = $1 AND t.utilisateur_id = $2 AND t.etat = 'en_cours'"
    ))
    .bind(visite_id)
    .bind(utilisateur_id)
    .fetch_optional(conn)
    .await
}

/// La tentative en cours et l'arrêt demandé, qui doit être l'arrêt courant.
async fn exiger_arret_courant(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    arret_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<(TentativeRow, ArretRow), ApiErreur> {
    let t = tentative_verrouillee(&mut *conn, tentative_id, utilisateur_id).await?;
    if t.etat != "en_cours" {
        return Err(ApiErreur::Conflit("Cette visite est terminée".into()));
    }
    let arrets = arrets_de(&mut *conn, t.visite_id).await?;
    let av = avancement(&mut *conn, t.id).await?;
    let courant = arrets
        .into_iter()
        .find(|a| !av.get(&a.id).map(|x| x.franchi).unwrap_or(false))
        .ok_or_else(|| ApiErreur::Conflit("Tous les arrêts sont franchis : terminez la visite".into()))?;
    if courant.id != arret_id {
        return Err(ApiErreur::Conflit("Cet arrêt n'est pas l'arrêt en cours".into()));
    }
    // Un arrêt ajouté après l'ouverture n'a pas encore sa ligne d'avancement.
    sqlx::query(
        "INSERT INTO jeu.arret_tentative (tentative_id, arret_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(t.id)
    .bind(arret_id)
    .execute(&mut *conn)
    .await?;
    Ok((t, courant))
}

// ─── Viser, passer ───────────────────────────────────────────────────────────

/// Une visée : le point non traité le plus proche dans sa tolérance est
/// trouvé ; sinon la visée compte comme manquée.
pub async fn viser(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    arret_id: Uuid,
    utilisateur_id: Uuid,
    u: f32,
    v: f32,
) -> Result<ResultatVisee, ApiErreur> {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || u.is_nan() || v.is_nan() {
        return Err(ApiErreur::Validation("Visée hors de l'image".into()));
    }
    let (t, arret) = exiger_arret_courant(&mut *conn, tentative_id, arret_id, utilisateur_id).await?;
    let essais: i16 = sqlx::query_scalar(
        "SELECT essais_manques FROM jeu.arret_tentative
          WHERE tentative_id = $1 AND arret_id = $2 FOR UPDATE",
    )
    .bind(t.id)
    .bind(arret_id)
    .fetch_one(&mut *conn)
    .await?;
    if essais >= SEUIL_PASSER {
        return Err(ApiErreur::Conflit(
            "Plus de visée possible sur cet arrêt : passez le détail ou continuez".into(),
        ));
    }

    let points = points_de(&mut *conn, &[arret_id]).await?;
    let traites = points_traites(&mut *conn, t.id).await?;
    let touche = points
        .iter()
        .filter(|p| !traites.contains_key(&p.id))
        .map(|p| (p, distance(&arret.nature, arret.largeur, arret.hauteur, p.u, p.v, u, v)))
        .filter(|(p, d)| *d <= p.tolerance as f64)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p.clone());

    let point = match touche {
        Some(p) => {
            sqlx::query(
                "INSERT INTO jeu.point_tentative (tentative_id, point_id, issue) VALUES ($1, $2, 'trouve')
                 ON CONFLICT DO NOTHING",
            )
            .bind(t.id)
            .bind(p.id)
            .execute(&mut *conn)
            .await?;
            Some(PointRevele { id: p.id, libelle: p.libelle, explication: p.explication, u: p.u, v: p.v })
        }
        None => {
            sqlx::query(
                "UPDATE jeu.arret_tentative SET essais_manques = essais_manques + 1
                  WHERE tentative_id = $1 AND arret_id = $2",
            )
            .bind(t.id)
            .bind(arret_id)
            .execute(&mut *conn)
            .await?;
            None
        }
    };

    Ok(ResultatVisee { trouve: point.is_some(), point, etat: etat_tentative(&mut *conn, &t).await? })
}

/// Passe un point après `SEUIL_PASSER` visées manquées : il compte comme non
/// trouvé, et sa position est révélée.
pub async fn passer_point(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    arret_id: Uuid,
    point_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<EtatTentative, ApiErreur> {
    let (t, _) = exiger_arret_courant(&mut *conn, tentative_id, arret_id, utilisateur_id).await?;
    let essais: i16 = sqlx::query_scalar(
        "SELECT essais_manques FROM jeu.arret_tentative WHERE tentative_id = $1 AND arret_id = $2",
    )
    .bind(t.id)
    .bind(arret_id)
    .fetch_one(&mut *conn)
    .await?;
    if essais < SEUIL_PASSER {
        return Err(ApiErreur::Conflit("Cherchez encore un peu avant de passer ce détail".into()));
    }
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.point_interet WHERE id = $1 AND arret_id = $2 AND deleted_at IS NULL)",
    )
    .bind(point_id)
    .bind(arret_id)
    .fetch_one(&mut *conn)
    .await?;
    if !existe {
        return Err(ApiErreur::NonTrouve("Détail introuvable".into()));
    }
    sqlx::query(
        "INSERT INTO jeu.point_tentative (tentative_id, point_id, issue) VALUES ($1, $2, 'passe')
         ON CONFLICT DO NOTHING",
    )
    .bind(t.id)
    .bind(point_id)
    .execute(&mut *conn)
    .await?;
    etat_tentative(&mut *conn, &t).await
}

// ─── Quiz ────────────────────────────────────────────────────────────────────

/// Sert le quiz de l'arrêt courant, une fois ses points obligatoires traités.
///
/// Un quiz déjà servi et laissé sans réponse (rechargement) est compté sans
/// réponse, comme partout ailleurs dans le jeu : recharger ne permet pas de
/// revoir une question.
pub async fn servir_quiz(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    arret_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<QuizServi, ApiErreur> {
    let (t, _) = exiger_arret_courant(&mut *conn, tentative_id, arret_id, utilisateur_id).await?;
    let av = avancement(&mut *conn, t.id).await?;
    let avc = av.get(&arret_id).cloned().unwrap_or_default();
    let rang = match (avc.quiz_ecarte, avc.quiz_rang, t.partie_id) {
        (false, Some(r), Some(_)) => r,
        _ => return Err(ApiErreur::Conflit("Cet arrêt n'a pas de question".into())),
    };

    let points = points_de(&mut *conn, &[arret_id]).await?;
    let traites = points_traites(&mut *conn, t.id).await?;
    if points.iter().any(|p| p.obligatoire && !traites.contains_key(&p.id)) {
        return Err(ApiErreur::Conflit("Trouvez d'abord les détails de cet arrêt".into()));
    }

    let regles = moteur::charger_regles(&mut *conn).await?;
    let mut partie = sqlx::query_as::<_, PartieRow>(&format!(
        "SELECT {PARTIE_COLONNES} FROM jeu.partie WHERE id = $1 FOR UPDATE"
    ))
    .bind(t.partie_id)
    .fetch_one(&mut *conn)
    .await?;

    let issues = issues_quiz(&mut *conn, Some(partie.id)).await?;
    if issues.contains_key(&rang) {
        return Err(ApiErreur::Conflit("Vous avez déjà répondu à cette question".into()));
    }
    if rang <= partie.rang_courant {
        // Servie puis abandonnée : comptée sans réponse.
        moteur::repondre(&mut *conn, &mut partie, &regles, rang, &ReponseJoueur::default(), None).await?;
        return Err(ApiErreur::Conflit(
            "Cette question avait déjà été posée : elle est comptée sans réponse".into(),
        ));
    }

    // Les rangs sautés (arrêt supprimé depuis l'ouverture) sont consommés sans
    // réponse ; ils ne comptent pas, leur arrêt n'existant plus.
    let mut presentation: Option<Presentation> = None;
    while partie.rang_courant < rang && partie.etat == "en_cours" {
        let (p, _) = moteur::presenter_suivante(&mut *conn, &mut partie, &regles).await?;
        presentation = Some(p);
        if partie.rang_courant < rang {
            let r = partie.rang_courant;
            moteur::repondre(&mut *conn, &mut partie, &regles, r, &ReponseJoueur::default(), None).await?;
        }
    }
    let presentation =
        presentation.ok_or_else(|| ApiErreur::Conflit("La question n'a pas pu être servie".into()))?;
    Ok(QuizServi { presentation, etat: etat_tentative(&mut *conn, &t).await? })
}

// ─── Franchir, terminer ──────────────────────────────────────────────────────

pub async fn franchir(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    arret_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<EtatTentative, ApiErreur> {
    let (t, arret) = exiger_arret_courant(&mut *conn, tentative_id, arret_id, utilisateur_id).await?;
    let points = points_de(&mut *conn, &[arret_id]).await?;
    let traites = points_traites(&mut *conn, t.id).await?;
    let av = avancement(&mut *conn, t.id).await?;
    let issues = issues_quiz(&mut *conn, t.partie_id).await?;
    if !est_resolu(&arret, &points, &traites, av.get(&arret_id), &issues) {
        return Err(ApiErreur::Conflit("Terminez d'abord cet arrêt".into()));
    }
    sqlx::query(
        "UPDATE jeu.arret_tentative SET franchi_at = NOW()
          WHERE tentative_id = $1 AND arret_id = $2 AND franchi_at IS NULL",
    )
    .bind(t.id)
    .bind(arret_id)
    .execute(&mut *conn)
    .await?;
    etat_tentative(&mut *conn, &t).await
}

/// Clôt la tentative : étoiles, primes idempotentes, bilan.
///
/// Rejouable : une tentative déjà terminée renvoie son bilan sans rien
/// créditer. Renvoie aussi `true` si cet appel est la PREMIÈRE complétion de
/// la visite par le membre (pour l'engagement, après le COMMIT).
pub async fn terminer(
    conn: &mut PgConnection,
    tentative_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<(BilanVisite, bool), ApiErreur> {
    let mut t = tentative_verrouillee(&mut *conn, tentative_id, utilisateur_id).await?;
    let visite = visite_par_id(&mut *conn, t.visite_id).await?;
    let arrets = arrets_de(&mut *conn, t.visite_id).await?;
    let mut premiere = false;
    let mut gain = GainVisite { prime_completion: 0, prime_etoiles: 0, total: 0 };

    if t.etat == "en_cours" {
        let av = avancement(&mut *conn, t.id).await?;
        if arrets.iter().any(|a| !av.get(&a.id).map(|x| x.franchi).unwrap_or(false)) {
            return Err(ApiErreur::Conflit("Il reste des arrêts à visiter".into()));
        }
        // Une partie restée ouverte (quiz d'un arrêt supprimé depuis) est close.
        if let Some(partie_id) = t.partie_id {
            let regles = moteur::charger_regles(&mut *conn).await?;
            let mut partie = sqlx::query_as::<_, PartieRow>(&format!(
                "SELECT {PARTIE_COLONNES} FROM jeu.partie WHERE id = $1 FOR UPDATE"
            ))
            .bind(partie_id)
            .fetch_one(&mut *conn)
            .await?;
            moteur::clore(&mut *conn, &mut partie, &regles).await?;
        }

        let ids: Vec<Uuid> = arrets.iter().map(|a| a.id).collect();
        let points = points_de(&mut *conn, &ids).await?;
        let traites = points_traites(&mut *conn, t.id).await?;
        let issues = issues_quiz(&mut *conn, t.partie_id).await?;

        let mut bonnes: i64 = 0;
        let mut comptees: i64 = 0;
        for p in points.iter().filter(|p| p.obligatoire) {
            comptees += 1;
            if traites.get(&p.id).map(String::as_str) == Some("trouve") {
                bonnes += 1;
            }
        }
        for a in &arrets {
            let Some(rang) = av.get(&a.id).and_then(|x| if x.quiz_ecarte { None } else { x.quiz_rang }) else {
                continue;
            };
            match issues.get(&rang).map(String::as_str) {
                Some("injouable") => {}
                Some("bonne") => {
                    bonnes += 1;
                    comptees += 1;
                }
                _ => comptees += 1,
            }
        }
        // Rien à compter : la visite est un parcours, la terminer vaut 3 étoiles.
        let etoiles = if comptees == 0 { 3 } else { jeu_tour::etoiles(bonnes, comptees) };

        premiere = !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM jeu.tentative_visite
                            WHERE utilisateur_id = $1 AND visite_id = $2 AND etat = 'terminee')",
        )
        .bind(utilisateur_id)
        .bind(t.visite_id)
        .fetch_one(&mut *conn)
        .await?;

        sqlx::query(
            "UPDATE jeu.tentative_visite
                SET etat = 'terminee', terminee_at = NOW(), etoiles = $2, bonnes = $3, comptees = $4
              WHERE id = $1",
        )
        .bind(t.id)
        .bind(etoiles)
        .bind(bonnes as i16)
        .bind(comptees as i16)
        .execute(&mut *conn)
        .await?;
        t.etat = "terminee".into();
        t.etoiles = Some(etoiles);
        t.bonnes = Some(bonnes as i16);
        t.comptees = Some(comptees as i16);

        let (prime, prime_etoile): (i16, i16) =
            sqlx::query_as("SELECT prime_visite, prime_etoile_visite FROM jeu.regles WHERE id")
                .fetch_one(&mut *conn)
                .await?;
        let cle = format!("visite:{utilisateur_id}:{}", t.visite_id);
        if moteur::crediter(&mut *conn, utilisateur_id, prime as i32, "visite", t.visite_id, None, &cle).await? {
            gain.prime_completion = prime as i32;
        }
        for k in 1..=etoiles {
            let cle = format!("visite:{utilisateur_id}:{}:{k}", t.visite_id);
            if moteur::crediter(&mut *conn, utilisateur_id, prime_etoile as i32, "visite", t.visite_id, None, &cle)
                .await?
            {
                gain.prime_etoiles += prime_etoile as i32;
            }
        }
        gain.total = gain.prime_completion + gain.prime_etoiles;
    }

    let meilleures: i16 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(etoiles), 0)::smallint FROM jeu.tentative_visite
          WHERE utilisateur_id = $1 AND visite_id = $2 AND etat = 'terminee'",
    )
    .bind(utilisateur_id)
    .bind(t.visite_id)
    .fetch_one(&mut *conn)
    .await?;
    let site = site_de(&mut *conn, visite.site_touristique_id).await?;

    Ok((
        BilanVisite {
            visite_id: visite.id,
            slug: visite.slug,
            titre: visite.titre,
            etoiles: t.etoiles.unwrap_or(0),
            bonnes: t.bonnes.unwrap_or(0),
            comptees: t.comptees.unwrap_or(0),
            gain,
            premiere_completion: premiere,
            meilleures_etoiles: meilleures,
            credits: arrets.iter().map(credit_de).collect(),
            site,
        },
        premiere,
    ))
}

/// Code de zone (`ouest`, `centre`…) d'un pays, comme pour « Pose le pays ».
pub fn zone_du_pays(iso2: &str) -> Option<&'static str> {
    let libelle = crate::models::fiche_pays::region_depuis_code(Some(&iso2.to_lowercase()));
    crate::services::jeu_pose::ZONES
        .iter()
        .find(|(code, l)| *code != "afrique" && *l == libelle.as_str())
        .map(|(code, _)| *code)
}

#[derive(sqlx::FromRow)]
struct VisiteListeRow {
    id: Uuid,
    slug: String,
    titre: String,
    accroche: Option<String>,
    vignette_url: Option<String>,
    duree_minutes: i16,
    difficulte: i16,
    site_id: Uuid,
    site_nom: String,
    fiche_pays_id: Uuid,
    iso: String,
    pays_nom: String,
    nombre_arrets: i64,
    nombre_quiz: i64,
    mes_etoiles: Option<i16>,
}

const LISTE_SQL: &str = "
    SELECT v.id, v.slug, v.titre, v.accroche, v.vignette_url, v.duree_minutes, v.difficulte,
           s.id AS site_id, s.nom AS site_nom, s.fiche_pays_id,
           UPPER(p.code_iso2) AS iso, p.nom AS pays_nom,
           (SELECT COUNT(*) FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.deleted_at IS NULL) AS nombre_arrets,
           (SELECT COUNT(*) FROM jeu.arret_visite a
             WHERE a.visite_id = v.id AND a.deleted_at IS NULL AND a.epreuve_id IS NOT NULL) AS nombre_quiz,
           (SELECT MAX(t.etoiles) FROM jeu.tentative_visite t
             WHERE t.visite_id = v.id AND t.utilisateur_id = $1 AND t.etat = 'terminee') AS mes_etoiles
      FROM jeu.visite v
      JOIN country_profile.site_touristique s ON s.id = v.site_touristique_id
      JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id
      JOIN shared.pays p ON p.id = f.pays_id
     WHERE v.etat = 'publiee' AND v.deleted_at IS NULL";

/// Les visites publiées, filtrées. `utilisateur_id` : pour `mes_etoiles`.
pub async fn lister(
    conn: &mut PgConnection,
    utilisateur_id: Option<Uuid>,
    pays: Option<&str>,
    region: Option<&str>,
    difficulte: Option<i16>,
) -> Result<ListeVisites, ApiErreur> {
    let lignes = sqlx::query_as::<_, VisiteListeRow>(&format!("{LISTE_SQL} ORDER BY p.nom, v.titre"))
        .bind(utilisateur_id)
        .fetch_all(conn)
        .await?;
    let mut par_pays = std::collections::BTreeMap::new();
    for l in &lignes {
        *par_pays.entry(l.iso.clone()).or_insert(0i64) += 1;
    }
    let visites = lignes
        .into_iter()
        .filter(|l| pays.map(|p| p.eq_ignore_ascii_case(&l.iso)).unwrap_or(true))
        .filter(|l| region.map(|r| zone_du_pays(&l.iso) == Some(r)).unwrap_or(true))
        .filter(|l| difficulte.map(|d| d == l.difficulte).unwrap_or(true))
        .map(|l| VisiteListe {
            id: l.id,
            region: zone_du_pays(&l.iso).map(str::to_string),
            slug: l.slug,
            titre: l.titre,
            accroche: l.accroche,
            vignette_url: l.vignette_url,
            pays: PaysCourt { iso: l.iso, nom: l.pays_nom },
            site: SiteCourt { id: l.site_id, nom: l.site_nom, fiche_pays_id: l.fiche_pays_id },
            duree_minutes: l.duree_minutes,
            difficulte: l.difficulte,
            nombre_arrets: l.nombre_arrets,
            mes_etoiles: l.mes_etoiles,
        })
        .collect();
    Ok(ListeVisites { par_pays, visites })
}

/// Présentation d'une visite publiée avant de la commencer : ni média
/// d'arrêt, ni point, ni crédit.
pub async fn presentation(
    conn: &mut PgConnection,
    slug: &str,
    utilisateur_id: Option<Uuid>,
) -> Result<VisitePresentation, ApiErreur> {
    let l = sqlx::query_as::<_, VisiteListeRow>(&format!("{LISTE_SQL} AND v.slug = $2"))
        .bind(utilisateur_id)
        .bind(slug)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Visite introuvable".into()))?;
    let introduction: String = sqlx::query_scalar("SELECT introduction FROM jeu.visite WHERE id = $1")
        .bind(l.id)
        .fetch_one(&mut *conn)
        .await?;

    let mut ma_tentative = None;
    if let Some(uid) = utilisateur_id {
        if let Some(t) = tentative_en_cours(&mut *conn, l.id, uid).await? {
            let franchis: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM jeu.arret_tentative WHERE tentative_id = $1 AND franchi_at IS NOT NULL",
            )
            .bind(t.id)
            .fetch_one(&mut *conn)
            .await?;
            ma_tentative = Some(TentativeResumee { id: t.id, etat: t.etat, arrets_franchis: franchis });
        }
    }

    Ok(VisitePresentation {
        id: l.id,
        slug: l.slug,
        titre: l.titre,
        accroche: l.accroche,
        introduction,
        vignette_url: l.vignette_url,
        pays: PaysCourt { iso: l.iso, nom: l.pays_nom },
        site: SiteCourt { id: l.site_id, nom: l.site_nom, fiche_pays_id: l.fiche_pays_id },
        duree_minutes: l.duree_minutes,
        difficulte: l.difficulte,
        nombre_arrets: l.nombre_arrets,
        nombre_quiz: l.nombre_quiz,
        ma_tentative,
        terminee: l.mes_etoiles.is_some(),
    })
}

/// Slug de la visite publiée d'un site, s'il y en a une (bouton « Visiter »).
pub async fn visite_du_site(conn: &mut PgConnection, site_id: Uuid) -> Result<Option<String>, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT slug FROM jeu.visite
          WHERE site_touristique_id = $1 AND etat = 'publiee' AND deleted_at IS NULL
          ORDER BY publie_at LIMIT 1",
    )
    .bind(site_id)
    .fetch_optional(conn)
    .await?)
}

pub async fn site_de(conn: &mut PgConnection, site_id: Uuid) -> Result<SiteCourt, ApiErreur> {
    let (id, nom, fiche_pays_id): (Uuid, String, Uuid) = sqlx::query_as(
        "SELECT id, nom, fiche_pays_id FROM country_profile.site_touristique WHERE id = $1",
    )
    .bind(site_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Site introuvable".into()))?;
    Ok(SiteCourt { id, nom, fiche_pays_id })
}

#[cfg(test)]
mod tests {
    use super::distance;

    #[test]
    fn panorama_raccord_a_180_degres() {
        // u = 0 et u = 1 sont le même méridien : distance nulle.
        assert!(distance("panorama", 4096, 2048, 0.0, 0.5, 1.0, 0.5) < 1e-6);
        // Un dixième de tour à l'horizon : 36°.
        assert!((distance("panorama", 4096, 2048, 0.5, 0.5, 0.6, 0.5) - 36.0).abs() < 1e-3);
    }

    #[test]
    fn panorama_aux_poles_tous_les_caps_se_rejoignent() {
        assert!(distance("panorama", 4096, 2048, 0.1, 0.0, 0.9, 0.0) < 1e-3);
    }

    #[test]
    fn photo_tient_compte_du_rapport() {
        // Photo 2:1 : un écart vertical de 0,1 vaut 5 % de la largeur.
        assert!((distance("photo", 2000, 1000, 0.5, 0.5, 0.5, 0.6) - 5.0).abs() < 1e-4);
    }
}
