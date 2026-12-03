//! Pays mystère (feature 021) : deviner un pays caché en six essais, guidé par
//! la distance, la direction, le sens (« plus chaud » ou « plus froid ») et un
//! indice de plus à chaque essai faux.
//!
//! Une manche est une épreuve d'une partie de cadre `mystere`. Les essais faux
//! se journalisent dans `jeu.essai_mystere` ; l'essai juste, ou le sixième,
//! devient la réponse ORDINAIRE (`services::jeu::repondre`) : correction,
//! découverte, multiplicateur de la Journée et fin de partie restent ceux du
//! moteur. Le pays attendu n'est donc jamais révélé avant la fin de la manche.

use chrono::Utc;
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::fiche_pays::region_depuis_code;
use crate::models::jeu::{Correction, PartieRow, ReglesJeu, ReponseJoueur};
use crate::services::jeu::{self as moteur, SERVABLE_MYSTERE_SQL};
use crate::services::jeu_pose::iso_de_zone;

/// Deux minutes pour une manche.
pub const DELAI_MANCHE_MS: i64 = 120_000;
/// Même tolérance réseau que les autres épreuves.
const TOLERANCE_MS: i64 = 2_000;
pub const ESSAIS_MAX: i64 = 6;
/// Manches d'une série, au plus.
pub const TAILLE_SERIE: i64 = 5;
/// En dessous, une zone n'est pas jouable.
pub const MINIMUM_SERIE: i64 = 3;

/// Score d'un pays trouvé selon l'essai (décision du porteur) : 1–2 → 4,
/// 3–4 → 2, 5–6 → 1.
pub fn score_selon_essais(essais: i64) -> i32 {
    match essais {
        1 | 2 => 4,
        3 | 4 => 2,
        5 | 6 => 1,
        _ => 0,
    }
}

/// Essais journalisés pour une manche (l'essai final compris, s'il a eu lieu).
pub async fn essais_de(conn: &mut PgConnection, partie_id: Uuid, rang: i16) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM jeu.essai_mystere WHERE partie_id = $1 AND rang = $2")
        .bind(partie_id)
        .bind(rang)
        .fetch_one(conn)
        .await
}

/// Distance du grand cercle, en kilomètres.
pub fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, lo1, la2, lo2) = (a.0.to_radians(), a.1.to_radians(), b.0.to_radians(), b.1.to_radians());
    let h = ((la2 - la1) / 2.0).sin().powi(2) + la1.cos() * la2.cos() * ((lo2 - lo1) / 2.0).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().asin()
}

/// Direction de `de` vers `vers`, en 8 points, dite en français.
pub fn direction(de: (f64, f64), vers: (f64, f64)) -> &'static str {
    let (la1, lo1, la2, lo2) = (de.0.to_radians(), de.1.to_radians(), vers.0.to_radians(), vers.1.to_radians());
    let y = (lo2 - lo1).sin() * la2.cos();
    let x = la1.cos() * la2.sin() - la1.sin() * la2.cos() * (lo2 - lo1).cos();
    let cap = (y.atan2(x).to_degrees() + 360.0) % 360.0;
    const POINTS: [&str; 8] =
        ["au nord", "au nord-est", "à l'est", "au sud-est", "au sud", "au sud-ouest", "à l'ouest", "au nord-ouest"];
    POINTS[(((cap + 22.5) / 45.0) as usize) % 8]
}

/// Arrondi à 50 km : assez pour guider, pas assez pour trianguler en un coup.
fn arrondi(km: f64) -> i32 {
    ((km / 50.0).round() * 50.0) as i32
}

/// Épreuves mystère servables d'une zone (une par pays attendu).
pub async fn compter_disponibles(conn: &mut PgConnection, zone: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT COUNT(DISTINCT e.reponse_pays_id) {SERVABLE_MYSTERE_SQL}
            AND EXISTS (SELECT 1 FROM shared.pays pz
                         WHERE pz.id = e.reponse_pays_id AND LOWER(pz.code_iso2) = ANY($1))"
    ))
    .bind(iso_de_zone(zone))
    .fetch_one(conn)
    .await
}

/// Tire une série : les pays jamais joués d'abord, au hasard, un par pays.
pub async fn composer_serie(conn: &mut PgConnection, utilisateur_id: Uuid, zone: &str) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT id FROM (
             SELECT DISTINCT ON (e.reponse_pays_id) e.id,
                    EXISTS (SELECT 1 FROM jeu.reponse r
                             WHERE r.utilisateur_id = $2 AND r.epreuve_id = e.id) AS deja
               {SERVABLE_MYSTERE_SQL}
                AND EXISTS (SELECT 1 FROM shared.pays pz
                             WHERE pz.id = e.reponse_pays_id AND LOWER(pz.code_iso2) = ANY($1))
              ORDER BY e.reponse_pays_id, random()) t
          ORDER BY deja, random()
          LIMIT $3"
    ))
    .bind(iso_de_zone(zone))
    .bind(utilisateur_id)
    .bind(TAILLE_SERIE)
    .fetch_all(conn)
    .await
}

/// Ce qu'un essai faux apprend au joueur. Jamais le pays attendu.
#[derive(Debug, Serialize)]
pub struct EssaiFaux {
    pub numero: i64,
    pub pays: String,
    pub nom: String,
    pub distance_km: i32,
    pub direction: &'static str,
    /// `None` au premier essai ; vrai si plus proche que l'essai précédent.
    pub plus_chaud: Option<bool>,
    /// L'indice débloqué par cet essai, s'il en reste.
    pub indice: Option<String>,
    pub essais_restants: i64,
}

#[derive(Debug, Serialize)]
pub struct ResultatEssai {
    /// La manche est close : `correction` est renseignée.
    pub termine: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub essai: Option<EssaiFaux>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction: Option<Correction>,
}

/// Les indices d'une manche, dans l'ordre où ils se débloquent : la région
/// d'abord (sur toute l'Afrique), puis ceux de la dérivation (langue,
/// initiale de la capitale, monnaie).
/// La région n'apprend rien quand on joue déjà dans une région : elle n'est
/// donnée que sur toute l'Afrique.
fn indices(iso: &str, zone: &str, valeurs: Option<Vec<String>>) -> Vec<String> {
    let mut v = Vec::new();
    if zone == "afrique" {
        v.push(format!("Il se trouve en {}.", region_depuis_code(Some(iso))));
    }
    v.extend(valeurs.unwrap_or_default());
    v
}

/// Un essai sur la manche en cours. Renvoie aussi `true` si la partie vient
/// d'être terminée par cet essai (effets d'après COMMIT à la charge de
/// l'appelant).
pub async fn essayer(
    conn: &mut PgConnection,
    partie: &mut PartieRow,
    regles: &ReglesJeu,
    rang: i16,
    iso: &str,
) -> Result<(ResultatEssai, bool), ApiErreur> {
    if partie.cadre != "mystere" {
        return Err(ApiErreur::Conflit("Cette partie n'est pas un Pays mystère".into()));
    }
    // Manche déjà close : on rend sa correction, sans rien écrire.
    let deja: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM jeu.reponse WHERE partie_id = $1 AND rang = $2)")
        .bind(partie.id)
        .bind(rang)
        .fetch_one(&mut *conn)
        .await?;
    if deja {
        let (correction, fini) = moteur::repondre(conn, partie, regles, rang, &ReponseJoueur::default(), None).await?;
        return Ok((ResultatEssai { termine: true, essai: None, correction: Some(correction) }, fini));
    }
    if partie.etat != "en_cours" {
        return Err(ApiErreur::Conflit("Cette partie est terminée".into()));
    }
    let Some(presentee_at) = partie.presentee_at.filter(|_| rang == partie.rang_courant) else {
        return Err(ApiErreur::Conflit("Cette manche n'est pas la manche en cours".into()));
    };

    let zone = partie.zone.clone().unwrap_or_else(|| "afrique".into());
    let iso = iso.trim().to_lowercase();
    if !iso_de_zone(&zone).contains(&iso) {
        return Err(ApiErreur::Validation("Désignez un pays de la zone jouée".into()));
    }
    let joue: (Uuid, String, Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT id, nom, latitude::float8, longitude::float8 FROM shared.pays WHERE LOWER(code_iso2) = $1",
    )
    .bind(&iso)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiErreur::Validation("Pays inconnu".into()))?;

    let epreuve_id = partie.epreuve_ids[(rang - 1) as usize];
    let (cible_id, cible_iso, cible_lat, cible_lon, valeurs): (Uuid, String, Option<f64>, Option<f64>, Option<Vec<String>>) =
        sqlx::query_as(
            "SELECT p.id, LOWER(p.code_iso2), p.latitude::float8, p.longitude::float8, e.valeurs
               FROM jeu.epreuve e JOIN shared.pays p ON p.id = e.reponse_pays_id
              WHERE e.id = $1",
        )
        .bind(epreuve_id)
        .fetch_one(&mut *conn)
        .await?;

    let reponse = ReponseJoueur { pays: Some(iso.clone()), ..Default::default() };
    // Temps écoulé : la manche se clôt, le moteur la compte sans réponse.
    let ecoule = (Utc::now() - presentee_at).num_milliseconds();
    if ecoule > DELAI_MANCHE_MS + TOLERANCE_MS {
        let (correction, fini) = moteur::repondre(conn, partie, regles, rang, &reponse, None).await?;
        return Ok((ResultatEssai { termine: true, essai: None, correction: Some(correction) }, fini));
    }

    let precedents: Vec<i32> = sqlx::query_scalar(
        "SELECT distance_km FROM jeu.essai_mystere WHERE partie_id = $1 AND rang = $2 ORDER BY numero",
    )
    .bind(partie.id)
    .bind(rang)
    .fetch_all(&mut *conn)
    .await?;
    let numero = precedents.len() as i64 + 1;

    let km = match (joue.2, joue.3, cible_lat, cible_lon) {
        (Some(a), Some(b), Some(c), Some(d)) => distance_km((a, b), (c, d)),
        _ => 0.0,
    };
    let inseres = sqlx::query(
        "INSERT INTO jeu.essai_mystere (partie_id, rang, numero, pays_id, distance_km)
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(partie.id)
    .bind(rang)
    .bind(numero as i16)
    .bind(joue.0)
    .bind(arrondi(km))
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if inseres == 0 {
        return Err(ApiErreur::Conflit("Vous avez déjà proposé ce pays pour cette manche".into()));
    }

    // Trouvé, ou dernier essai : la réponse ordinaire clôt la manche.
    if joue.0 == cible_id || numero >= ESSAIS_MAX {
        let (correction, fini) = moteur::repondre(conn, partie, regles, rang, &reponse, None).await?;
        return Ok((ResultatEssai { termine: true, essai: None, correction: Some(correction) }, fini));
    }

    let dist = arrondi(km);
    let liste = indices(&cible_iso, &zone, valeurs);
    let essai = EssaiFaux {
        numero,
        pays: iso,
        nom: joue.1,
        distance_km: dist,
        direction: match (joue.2, joue.3, cible_lat, cible_lon) {
            (Some(a), Some(b), Some(c), Some(d)) => direction((a, b), (c, d)),
            _ => "",
        },
        plus_chaud: precedents.last().map(|p| dist < *p),
        indice: liste.get((numero - 1) as usize).cloned(),
        essais_restants: ESSAIS_MAX - numero,
    };
    Ok((ResultatEssai { termine: false, essai: Some(essai), correction: None }, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_degressif() {
        assert_eq!(score_selon_essais(1), 4);
        assert_eq!(score_selon_essais(2), 4);
        assert_eq!(score_selon_essais(4), 2);
        assert_eq!(score_selon_essais(6), 1);
        assert_eq!(score_selon_essais(7), 0);
    }

    #[test]
    fn dakar_abidjan() {
        let dakar = (14.69, -17.45);
        let yamoussoukro = (6.82, -5.28);
        let km = distance_km(dakar, yamoussoukro);
        assert!((1500.0..1700.0).contains(&km), "{km}");
        assert_eq!(direction(dakar, yamoussoukro), "au sud-est");
        assert_eq!(direction(yamoussoukro, dakar), "au nord-ouest");
    }
}
