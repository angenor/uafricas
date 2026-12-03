//! « Le Tour d'Afrique » (feature 020) : départ, plateau, étapes.
//!
//! Trois règles tiennent ce fichier :
//!
//! 1. **Le plateau n'est jamais stocké** (research R4). On ne garde que le
//!    départ (`jeu.tour`) et les étapes (`jeu.etape_tour`) ; l'état de chaque
//!    pays se recalcule à chaque lecture. Un pays qui devient prêt après l'ajout
//!    d'épreuves change d'état tout seul.
//! 2. **Un pays non prêt ne bloque jamais** (FR-011) : le parcours le traverse
//!    et ouvre ses voisins à son tour.
//! 3. **Le serveur refait le calcul avant de lancer une étape** : une étape
//!    voilée ou non prête est refusée, quoi que le client ait affiché.
//!
//! Les étoiles et la prime d'une étape terminée s'écrivent dans
//! `services::jeu::terminer`, sous le verrou de la partie (R3).

use std::collections::{HashMap, HashSet, VecDeque};

use sqlx::PgConnection;
use uuid::Uuid;

use crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2;
use crate::models::jeu_tour::{CompteursTour, PaysPlateau, Plateau};
use crate::services::jeu::{serie_variee_sql, SERVABLE_SQL};

/// Épreuves servables qu'il faut à un pays pour être une étape.
pub const SEUIL_PRET: i64 = 5;
/// Épreuves d'une étape.
pub const TAILLE_ETAPE: i64 = 5;

/// Écarte les épreuves dont la bonne réponse est le pays lui-même (alias `e`).
///
/// Dans l'étape d'un pays, « De quel pays vient ce plat ? », « Désignez sur la
/// carte le pays dont la capitale est Bamako » ou « Lequel est le plus
/// peuplé ? » quand le pays figure parmi les choix ont leur réponse donnée
/// d'avance par l'étape. Deux cas : la réponse est un pays désigné
/// (`reponse_pays_id`), ou une proposition dont le texte est le nom du pays
/// (`propositions` est indexé à partir de 1 par `bonne_reponse`).
///
/// Appliqué au tirage ET au compte qui dit si un pays est prêt : sinon un
/// pays « ouvert » pourrait ne plus avoir de quoi composer une étape.
pub const SANS_REPONSE_PAYS_SQL: &str = "
     AND e.reponse_pays_id IS DISTINCT FROM e.pays_id
     AND NOT (e.type_reponse = 'choix'
              AND e.propositions[e.bonne_reponse] = (SELECT pp.nom FROM shared.pays pp WHERE pp.id = e.pays_id))";

fn codes_carte() -> Vec<String> {
    PAYS_AFRICAINS_ISO2.iter().map(|c| c.to_string()).collect()
}

/// Le pays (ISO2, minuscules ou majuscules) est-il sur la carte du Tour ?
pub fn est_sur_la_carte(iso: &str) -> bool {
    PAYS_AFRICAINS_ISO2.iter().any(|c| c.eq_ignore_ascii_case(iso))
}

/// Étoiles d'une étape (R3) : des proportions, pas des comptes. Sur 5
/// épreuves : 5 → 3, 4 → 2, 3 → 1. `comptees` exclut les épreuves injouables.
pub fn etoiles(bonnes: i64, comptees: i64) -> i16 {
    if comptees <= 0 {
        return 0;
    }
    // En entiers : bonnes / comptees ≥ 0,8 ⇔ 5·bonnes ≥ 4·comptees.
    if bonnes >= comptees {
        3
    } else if 5 * bonnes >= 4 * comptees {
        2
    } else if 5 * bonnes >= 3 * comptees {
        1
    } else {
        0
    }
}

/// Écrit le départ du membre à sa première lecture du Tour, et le renvoie.
/// Pays d'origine, sinon de résidence (s'il est sur la carte), sinon le départ
/// par défaut des règles. Figé ensuite (R5).
pub async fn assurer_depart(conn: &mut PgConnection, utilisateur_id: Uuid) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        "INSERT INTO jeu.tour (utilisateur_id, depart_pays_id)
         SELECT $1, COALESCE(
                    (SELECT p.id FROM iam.utilisateur u JOIN shared.pays p ON p.id = u.pays_origine_id
                      WHERE u.id = $1 AND LOWER(p.code_iso2) = ANY($2)),
                    (SELECT p.id FROM iam.utilisateur u JOIN shared.pays p ON p.id = u.pays_residence_id
                      WHERE u.id = $1 AND LOWER(p.code_iso2) = ANY($2)),
                    (SELECT pays_depart_tour_id FROM jeu.regles WHERE id),
                    (SELECT id FROM shared.pays WHERE LOWER(code_iso2) = 'sn'))
         ON CONFLICT (utilisateur_id) DO NOTHING",
    )
    .bind(utilisateur_id)
    .bind(codes_carte())
    .execute(&mut *conn)
    .await?;

    sqlx::query_scalar("SELECT depart_pays_id FROM jeu.tour WHERE utilisateur_id = $1")
        .bind(utilisateur_id)
        .fetch_one(conn)
        .await
}

/// Les 55 pays de la carte : id, ISO2, nom, épreuves servables rattachées.
async fn pays_de_la_carte(conn: &mut PgConnection) -> Result<Vec<(Uuid, String, String, i64)>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT p.id, LOWER(p.code_iso2), p.nom, COALESCE(s.n, 0)
           FROM shared.pays p
           LEFT JOIN (SELECT e.pays_id, COUNT(*) AS n {SERVABLE_SQL} {SANS_REPONSE_PAYS_SQL} GROUP BY e.pays_id) s
                  ON s.pays_id = p.id
          WHERE LOWER(p.code_iso2) = ANY($1)
          ORDER BY p.nom"
    ))
    .bind(codes_carte())
    .fetch_all(conn)
    .await
}

async fn voisinage(conn: &mut PgConnection) -> Result<HashMap<Uuid, Vec<Uuid>>, sqlx::Error> {
    let paires: Vec<(Uuid, Uuid)> = sqlx::query_as("SELECT pays_id, voisin_id FROM jeu.voisinage")
        .fetch_all(conn)
        .await?;
    let mut graphe: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (a, b) in paires {
        graphe.entry(a).or_default().push(b);
    }
    Ok(graphe)
}

/// Pays ouverts (R4) : parcours en largeur depuis le départ ET depuis chaque
/// pays réussi ; un pays réussi OU non prêt ouvre ses voisins.
///
/// Partir aussi des réussis n'est pas redondant : un pays « bientôt » traversé
/// peut devenir prêt plus tard sans être réussi, et le parcours s'arrêterait
/// alors à lui. Les pays réussis au-delà garderaient leurs étoiles, mais leurs
/// voisins se re-voileraient : une progression gagnée ne se perd jamais.
fn ouverts(
    depart: Uuid,
    graphe: &HashMap<Uuid, Vec<Uuid>>,
    reussis: &HashSet<Uuid>,
    prets: &HashSet<Uuid>,
) -> HashSet<Uuid> {
    let mut ouverts: HashSet<Uuid> = reussis.iter().copied().chain([depart]).collect();
    let mut file: VecDeque<Uuid> = ouverts.iter().copied().collect();
    while let Some(pays) = file.pop_front() {
        if !(reussis.contains(&pays) || !prets.contains(&pays)) {
            continue;
        }
        for voisin in graphe.get(&pays).into_iter().flatten() {
            if ouverts.insert(*voisin) {
                file.push_back(*voisin);
            }
        }
    }
    ouverts
}

/// Le plateau du membre. `sans` : calculer comme si cette étape n'était pas
/// réussie (sert à dire quels pays une réussite vient d'ouvrir).
pub async fn calculer_plateau(
    conn: &mut PgConnection,
    utilisateur_id: Uuid,
    sans: Option<Uuid>,
) -> Result<Plateau, sqlx::Error> {
    let depart = assurer_depart(&mut *conn, utilisateur_id).await?;
    let pays = pays_de_la_carte(&mut *conn).await?;
    let graphe = voisinage(&mut *conn).await?;

    type LigneEtape = (Uuid, i16, chrono::DateTime<chrono::Utc>, Option<chrono::DateTime<chrono::Utc>>);
    let lignes: Vec<LigneEtape> = sqlx::query_as(
        "SELECT pays_id, etoiles, updated_at, premiere_reussite_at FROM jeu.etape_tour WHERE utilisateur_id = $1",
    )
    .bind(utilisateur_id)
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .filter(|l: &LigneEtape| Some(l.0) != sans)
    .collect();
    let etapes: HashMap<Uuid, i16> = lignes.iter().map(|l| (l.0, l.1)).collect();
    let tampons: HashMap<Uuid, chrono::DateTime<chrono::Utc>> =
        lignes.iter().filter(|l| l.1 >= 1).filter_map(|l| Some((l.0, l.3?))).collect();
    let pion = pays_du_pion(&lignes.iter().map(|l| (l.0, l.1, l.2)).collect::<Vec<_>>(), depart);
    // Décors publiés : le client précharge la photo du pays visé (feature 025).
    let decores: HashSet<Uuid> = sqlx::query_scalar(
        "SELECT pays_id FROM jeu.decor_pays WHERE deleted_at IS NULL AND etat = 'publie'",
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .collect();

    let reussis: HashSet<Uuid> = etapes.iter().filter(|(_, e)| **e >= 1).map(|(p, _)| *p).collect();
    let prets: HashSet<Uuid> =
        pays.iter().filter(|(_, _, _, n)| *n >= SEUIL_PRET).map(|(id, ..)| *id).collect();
    let ouverts = ouverts(depart, &graphe, &reussis, &prets);

    let mut depart_iso = String::new();
    let mut pion_iso = String::new();
    let plateau: Vec<PaysPlateau> = pays
        .into_iter()
        .map(|(id, iso, nom, n)| {
            if id == depart {
                depart_iso = iso.clone();
            }
            if id == pion {
                pion_iso = iso.clone();
            }
            let etoiles = etapes.get(&id).copied().unwrap_or(0);
            let etat = if etoiles >= 1 {
                "reussi"
            } else if n < SEUIL_PRET {
                "bientot"
            } else if ouverts.contains(&id) {
                "ouvert"
            } else {
                "voile"
            };
            PaysPlateau {
                iso,
                pays_id: id,
                nom,
                etat,
                etoiles,
                epreuves_disponibles: n,
                tampon_at: tampons.get(&id).copied(),
                a_decor: decores.contains(&id),
            }
        })
        .collect();

    let compteurs = CompteursTour {
        reussis: plateau.iter().filter(|p| p.etat == "reussi").count() as i64,
        etoiles: plateau.iter().map(|p| i64::from(p.etoiles)).sum(),
        total: plateau.len() as i64,
    };
    // Un pion sur un pays hors carte (impossible en pratique) retombe au départ.
    if pion_iso.is_empty() {
        pion_iso = depart_iso.clone();
    }
    Ok(Plateau { depart: depart_iso, pion: pion_iso, pays: plateau, compteurs })
}

/// Pays jouables (ouverts ou réussis) dans `apres` qui ne l'étaient pas dans
/// `avant`.
pub fn pays_ouverts_par(avant: &Plateau, apres: &Plateau) -> Vec<String> {
    let jouable = |etat: &str| matches!(etat, "ouvert" | "reussi");
    let deja: HashSet<&str> =
        avant.pays.iter().filter(|p| jouable(p.etat)).map(|p| p.iso.as_str()).collect();
    apres
        .pays
        .iter()
        .filter(|p| p.etat == "ouvert" && !deja.contains(p.iso.as_str()))
        .map(|p| p.iso.clone())
        .collect()
}

/// Tire les 5 épreuves d'une étape : celles du pays, les neuves d'abord, de
/// formes et de modules variés (rotation de `serie_variee_sql`).
///
/// Anti-fuite (feature 025, R1) : si la photo du décor publié du pays montre
/// un site touristique, les épreuves tirées de ce site sont écartées — la
/// photo vue à l'arrivée en donnerait la réponse.
pub async fn composer_etape(
    conn: &mut PgConnection,
    utilisateur_id: Uuid,
    pays_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let site_du_decor = crate::services::jeu_tour_decor::site_du_decor(&mut *conn, pays_id).await?;
    let filtre = format!(
        "AND e.pays_id = $1
         AND ($4::uuid IS NULL OR NOT (e.type_source = 'site_touristique' AND e.source_id = $4))
         {SANS_REPONSE_PAYS_SQL}"
    );
    let tirage = serie_variee_sql(
        &filtre,
        "EXISTS (SELECT 1 FROM jeu.reponse r WHERE r.utilisateur_id = $2 AND r.epreuve_id = e.id)",
    );
    sqlx::query_scalar(&format!("{tirage} LIMIT $3"))
        .bind(pays_id)
        .bind(utilisateur_id)
        .bind(TAILLE_ETAPE)
        .bind(site_du_decor)
        .fetch_all(conn)
        .await
}

/// Pays où poser le pion (feature 025, R3) : le pays réussi dont l'étape a
/// été jouée en dernier, sinon le départ.
pub fn pays_du_pion(etapes: &[(Uuid, i16, chrono::DateTime<chrono::Utc>)], depart: Uuid) -> Uuid {
    etapes
        .iter()
        .filter(|(_, etoiles, _)| *etoiles >= 1)
        .max_by_key(|(_, _, maj)| *maj)
        .map(|(p, ..)| *p)
        .unwrap_or(depart)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_pion_suit_la_derniere_etape_reussie() {
        let [sn, ml, ne] = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
        let t = |h: i64| chrono::DateTime::<chrono::Utc>::from_timestamp(h * 3600, 0).unwrap();
        // NE joué en dernier mais raté : le pion reste au Mali.
        let etapes = [(sn, 3, t(1)), (ml, 1, t(2)), (ne, 0, t(3))];
        assert_eq!(pays_du_pion(&etapes, sn), ml);
        assert_eq!(pays_du_pion(&[], sn), sn);
    }

    #[test]
    fn etoiles_sur_cinq() {
        assert_eq!(etoiles(5, 5), 3);
        assert_eq!(etoiles(4, 5), 2);
        assert_eq!(etoiles(3, 5), 1);
        assert_eq!(etoiles(2, 5), 0);
        // Une épreuve neutralisée : mêmes proportions sur 4.
        assert_eq!(etoiles(4, 4), 3);
        assert_eq!(etoiles(3, 4), 1);
        assert_eq!(etoiles(0, 0), 0);
    }

    /// SN (départ, réussi) — ML (traversé quand il était « bientôt ») — NE
    /// (réussi) — NG. ML devient prêt sans être réussi : NG doit rester ouvert.
    #[test]
    fn un_pays_reussi_ouvre_toujours_ses_voisins() {
        let [sn, ml, ne, ng] = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
        let mut graphe: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for (a, b) in [(sn, ml), (ml, ne), (ne, ng)] {
            graphe.entry(a).or_default().push(b);
            graphe.entry(b).or_default().push(a);
        }
        let reussis = HashSet::from([sn, ne]);
        let prets = HashSet::from([sn, ml, ne, ng]);
        let o = ouverts(sn, &graphe, &reussis, &prets);
        assert!(o.contains(&ng), "les voisins d'un pays réussi restent ouverts");
        assert!(o.contains(&ml));
    }
}
