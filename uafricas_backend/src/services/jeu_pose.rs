//! « Pose le pays » (feature 020, research R7) : zones, indices, composition
//! d'une série.
//!
//! Une série est une `jeu.partie` de cadre `pose` : horloge, correction et
//! crédit sont ceux de `services::jeu`. Ce fichier ne décide que des épreuves
//! tirées.
//!
//! - **Zone** : `afrique` ou une des cinq régions. La correspondance pays →
//!   région est celle d'Afripulse ([`region_depuis_code`]) : aucune seconde
//!   source de vérité.
//! - **Indice** : une forme de dérivation « carte ». Chaque forme a une source
//!   par fiche pays, et `serie_variee_sql` prend une épreuve par source avant
//!   toute deuxième : une série ne demande donc jamais deux fois le même pays.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2;
use crate::models::fiche_pays::region_depuis_code;
use crate::services::jeu::{serie_variee_sql, SERVABLE_SQL};

/// Nombre de questions d'une série, au plus.
pub const TAILLE_SERIE: i64 = 10;
/// En dessous, la combinaison n'est pas jouable.
pub const MINIMUM_SERIE: i64 = 3;

/// Les zones, dans l'ordre d'affichage. Le libellé d'une région est celui de
/// `region_depuis_code`.
pub const ZONES: &[(&str, &str)] = &[
    ("afrique", "Toute l'Afrique"),
    ("ouest", "Afrique de l'Ouest"),
    ("centre", "Afrique Centrale"),
    ("est", "Afrique de l'Est"),
    ("australe", "Afrique Australe"),
    ("nord", "Afrique du Nord"),
];

pub const INDICES: &[&str] = &["nom", "capitale", "drapeau", "silhouette"];

pub fn libelle_zone(code: &str) -> Option<&'static str> {
    ZONES.iter().find(|(c, _)| *c == code).map(|(_, l)| *l)
}

/// Codes ISO2 (minuscules) des pays d'une zone. Vide si la zone est inconnue.
pub fn iso_de_zone(code: &str) -> Vec<String> {
    let Some(libelle) = libelle_zone(code) else {
        return Vec::new();
    };
    PAYS_AFRICAINS_ISO2
        .iter()
        .filter(|iso| code == "afrique" || region_depuis_code(Some(iso)) == libelle)
        .map(|iso| iso.to_string())
        .collect()
}

/// La forme de dérivation qui porte un indice.
pub fn forme_de_indice(indice: &str) -> Option<&'static str> {
    match indice {
        "nom" => Some("carte_nom"),
        "capitale" => Some("carte_capitale"),
        "drapeau" => Some("carte_drapeau"),
        // Silhouette (feature 021) : une épreuve à CHOIX, dont le pays est
        // `pays_id` et non `reponse_pays_id`.
        "silhouette" => Some("silhouette"),
        _ => None,
    }
}

/// Filtre commun : épreuves « carte » de la forme, dont le pays attendu est
/// dans la zone. `$1` : forme, `$2` : codes ISO2.
const FILTRE_POSE: &str = "AND e.forme = $1
     AND EXISTS (SELECT 1 FROM shared.pays pz
                  WHERE pz.id = COALESCE(e.reponse_pays_id, e.pays_id) AND LOWER(pz.code_iso2) = ANY($2))";

/// Épreuves servables d'une combinaison, une par pays attendu.
pub async fn compter_disponibles<'e, E: PgExecutor<'e>>(
    ex: E,
    zone: &str,
    indice: &str,
) -> Result<i64, sqlx::Error> {
    let Some(forme) = forme_de_indice(indice) else {
        return Ok(0);
    };
    sqlx::query_scalar(&format!(
        "SELECT COUNT(DISTINCT COALESCE(e.reponse_pays_id, e.pays_id)) {SERVABLE_SQL} {FILTRE_POSE}"
    ))
    .bind(forme)
    .bind(iso_de_zone(zone))
    .fetch_one(ex)
    .await
}

/// Décompte de toutes les combinaisons en une requête : `(zone, indice) → n`.
pub async fn disponibles_par_combinaison<'e, E: PgExecutor<'e>>(
    ex: E,
) -> Result<Vec<(String, String, i64)>, sqlx::Error> {
    // Le pays attendu et la forme suffisent : la zone se déduit en Rust.
    let lignes: Vec<(String, Option<String>)> = sqlx::query_as(&format!(
        "SELECT DISTINCT e.forme,
                (SELECT LOWER(pz.code_iso2) FROM shared.pays pz
                  WHERE pz.id = COALESCE(e.reponse_pays_id, e.pays_id))
           {SERVABLE_SQL}
            AND e.forme IN ('carte_nom', 'carte_capitale', 'carte_drapeau', 'silhouette')"
    ))
    .fetch_all(ex)
    .await?;
    let lignes: Vec<(String, String)> =
        lignes.into_iter().filter_map(|(f, iso)| Some((f, iso?))).collect();

    let mut sortie = Vec::new();
    for (zone, _) in ZONES {
        let pays = iso_de_zone(zone);
        for indice in INDICES {
            let forme = forme_de_indice(indice).unwrap_or_default();
            let n = lignes
                .iter()
                .filter(|(f, iso)| f == forme && pays.contains(iso))
                .count() as i64;
            sortie.push((zone.to_string(), indice.to_string(), n));
        }
    }
    Ok(sortie)
}

/// Compose une série : les épreuves jamais répondues par le membre d'abord
/// (elles seules rapportent, R2), un pays au plus une fois.
pub async fn composer_serie_pose(
    conn: &mut PgConnection,
    utilisateur_id: Uuid,
    zone: &str,
    indice: &str,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let Some(forme) = forme_de_indice(indice) else {
        return Ok(Vec::new());
    };
    let tirage = serie_variee_sql(
        FILTRE_POSE,
        "EXISTS (SELECT 1 FROM jeu.reponse r WHERE r.utilisateur_id = $3 AND r.epreuve_id = e.id)",
    );
    let tirees: Vec<Uuid> = sqlx::query_scalar(&tirage)
        .bind(forme)
        .bind(iso_de_zone(zone))
        .bind(utilisateur_id)
        .fetch_all(&mut *conn)
        .await?;
    // Une épreuve par pays attendu : une saisie manuelle de la même forme
    // pourrait doubler un pays.
    let pays: std::collections::HashMap<Uuid, Option<Uuid>> = sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
        "SELECT id, COALESCE(reponse_pays_id, pays_id) FROM jeu.epreuve WHERE id = ANY($1)",
    )
    .bind(&tirees)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();
    let ids: Vec<(Uuid, Option<Uuid>)> =
        tirees.into_iter().map(|id| (id, pays.get(&id).copied().flatten())).collect();

    let mut vus = std::collections::HashSet::new();
    Ok(ids
        .into_iter()
        .filter(|(_, pays)| vus.insert(*pays))
        .map(|(id, _)| id)
        .take(TAILLE_SERIE as usize)
        .collect())
}
