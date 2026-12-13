//! « Quatre regards, un mot » (feature 026) : ce qui est propre au type de
//! réponse `mot`. Le reste (tirage, horloge, crédit, revue) est le moteur
//! commun de `services::jeu`.
//!
//! Trois règles :
//!
//! 1. **Une seule normalisation** ([`normaliser_mot`]) sert à l'écriture (la
//!    réserve) et au jugement : casse, accents, espaces, tirets et apostrophes
//!    ne comptent pas (FR-004).
//! 2. **La réponse est une suite de CLÉS de la réserve**, jamais un texte : une
//!    réponse ne peut contenir que des lettres réellement offertes.
//! 3. **Le coût d'un indice se retire du score de jeu crédité**, jamais des
//!    points d'engagement (FR-009), et un rejeu ne facture pas deux fois.

use rand::seq::SliceRandom;
use rand::Rng;
use sqlx::PgConnection;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu::{EpreuveRow, EtatIndices, LettreRevelee, PartieRow, ReglesJeu};

/// Énoncé fixe d'une épreuve « mot » : le schéma l'exige, il ne dit rien.
pub const ENONCE: &str = "Qu'ont-ils en commun ?";

/// Longueur du mot, après normalisation (FR-016).
pub const LONGUEUR_MIN: usize = 3;
pub const LONGUEUR_MAX: usize = 12;
/// Lettres intruses ajoutées à la réserve.
pub const INTRUS_MIN: usize = 2;
pub const INTRUS_MAX: usize = 6;
pub const INTRUS_DEFAUT: usize = 4;
/// Plafonds d'achat par épreuve (FR-008).
pub const LETTRES_MAX: i16 = 2;

/// Lettres fréquentes en français : des intrus plausibles, qui ne se
/// remarquent pas d'emblée.
const POOL_INTRUS: &[u8] = b"EEAAISTNRULODCMP";

/// Le mot réduit à ses lettres A–Z : « Éthiopie » → `ETHIOPIE`,
/// « pain de singe » → `PAINDESINGE`, « Grand-Bassam » → `GRANDBASSAM`.
pub fn normaliser_mot(mot: &str) -> String {
    mot.nfd()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Contrôle un mot saisi et renvoie sa forme normalisée. Refuse un mot dont une
/// lettre ne se ramène pas à A–Z (ɛ, ɔ, ŋ) : la réserve ne saurait l'offrir.
pub fn valider_mot(mot: &str) -> Result<String, String> {
    let hors_latin = mot
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .any(|c| c.is_alphabetic() && !c.is_ascii_alphabetic());
    if hors_latin {
        return Err("Le mot ne peut contenir que des lettres latines (A à Z, accents compris)".into());
    }
    let n = normaliser_mot(mot);
    if !(LONGUEUR_MIN..=LONGUEUR_MAX).contains(&n.chars().count()) {
        return Err(format!(
            "Le mot doit compter de {LONGUEUR_MIN} à {LONGUEUR_MAX} lettres (espaces et tirets non comptés)"
        ));
    }
    Ok(n)
}

/// Construit la réserve (une lettre par élément, MÉLANGÉE) et la suite de clés
/// (rangs à partir de 1) qui épelle le mot. `mot_norme` est la sortie de
/// [`normaliser_mot`].
pub fn construire_reserve<R: Rng>(mot_norme: &str, intrus: usize, rng: &mut R) -> (Vec<String>, Vec<i16>) {
    // (lettre, position dans le mot ou None pour un intrus)
    let mut elements: Vec<(char, Option<usize>)> =
        mot_norme.chars().enumerate().map(|(i, c)| (c, Some(i))).collect();
    for _ in 0..intrus.clamp(INTRUS_MIN, INTRUS_MAX) {
        let c = POOL_INTRUS[rng.gen_range(0..POOL_INTRUS.len())] as char;
        elements.push((c, None));
    }
    elements.shuffle(rng);

    let mut solution = vec![0i16; mot_norme.chars().count()];
    for (rang, (_, position)) in elements.iter().enumerate() {
        if let Some(p) = position {
            solution[*p] = (rang + 1) as i16;
        }
    }
    let reserve = elements.iter().map(|(c, _)| c.to_string()).collect();
    (reserve, solution)
}

/// Juge une réponse « mot ». `Err` : réponse mal formée (clé inconnue ou
/// répétée, nombre de lettres faux), refusée avant toute écriture.
pub fn evaluer(epreuve: &EpreuveRow, lettres: &[i16]) -> Result<bool, ApiErreur> {
    let attendu = normaliser_mot(epreuve.mot.as_deref().unwrap_or(""));
    let n = epreuve.propositions.len();
    if lettres.len() != attendu.chars().count() {
        return Err(ApiErreur::Validation("Remplissez toutes les cases du mot".into()));
    }
    let mut vues = vec![false; n];
    let mut compose = String::with_capacity(lettres.len());
    for &cle in lettres {
        let i = cle as usize;
        if cle < 1 || i > n || std::mem::replace(&mut vues[i - 1], true) {
            return Err(ApiErreur::Validation("Chaque lettre de la réserve ne sert qu'une fois".into()));
        }
        compose.push_str(&epreuve.propositions[i - 1]);
    }
    Ok(normaliser_mot(&compose) == attendu)
}

/// Retire un coût en pourcentage d'un montant, arrondi au plus proche, sans
/// jamais passer sous zéro. Arrondi et non troncature : les scores de base
/// valent 1 à 3, une troncature ramènerait à 0 toute épreuve facile dès le
/// premier indice.
pub fn appliquer_cout(montant: i32, cout_pct: i16) -> i32 {
    let reste = 100 - i32::from(cout_pct.clamp(0, 100));
    ((montant * reste + 50) / 100).max(0)
}

/// Coût cumulé des indices achetés pour un rang de partie.
pub async fn cout_pct(conn: &mut PgConnection, partie_id: Uuid, rang: i16) -> Result<i16, sqlx::Error> {
    let total: Option<i64> = sqlx::query_scalar(
        "SELECT SUM(cout_pct)::bigint FROM jeu.indice_mot WHERE partie_id = $1 AND rang = $2",
    )
    .bind(partie_id)
    .bind(rang)
    .fetch_one(conn)
    .await?;
    Ok(total.unwrap_or(0).clamp(0, 100) as i16)
}

/// Les indices sont-ils proposés dans ce cadre ? Pas en duel : le duel se gagne
/// au compte des bonnes réponses, un indice y serait gratuit.
pub fn indices_disponibles(cadre: &str) -> bool {
    cadre != "duel"
}

/// État des indices d'un rang : lettres révélées (les premières cases, dans
/// l'ordre), intrus retirés, coût cumulé.
pub async fn etat_indices(
    conn: &mut PgConnection,
    partie: &PartieRow,
    regles: &ReglesJeu,
    rang: i16,
    epreuve: &EpreuveRow,
) -> Result<EtatIndices, sqlx::Error> {
    let lignes: Vec<(String, i16, i16)> = sqlx::query_as(
        "SELECT nature, nombre, cout_pct FROM jeu.indice_mot WHERE partie_id = $1 AND rang = $2",
    )
    .bind(partie.id)
    .bind(rang)
    .fetch_all(conn)
    .await?;

    let solution = epreuve.solution.clone().unwrap_or_default();
    let mut etat = EtatIndices {
        disponibles: indices_disponibles(&partie.cadre),
        cout_lettre_pct: regles.cout_indice_lettre_pct,
        cout_intrus_pct: regles.cout_indice_intrus_pct,
        ..Default::default()
    };
    for (nature, nombre, cout) in lignes {
        etat.cout_pct += cout;
        match nature.as_str() {
            "lettre" => {
                etat.lettres = solution
                    .iter()
                    .take(nombre.max(0) as usize)
                    .enumerate()
                    .map(|(i, &cle)| LettreRevelee { position: (i + 1) as i16, cle })
                    .collect();
            }
            "intrus" => {
                etat.intrus = (1..=epreuve.propositions.len() as i16)
                    .filter(|k| !solution.contains(k))
                    .collect();
            }
            _ => {}
        }
    }
    etat.cout_pct = etat.cout_pct.clamp(0, 100);
    Ok(etat)
}

/// Achète un indice pour l'épreuve affichée. L'appelant tient la partie sous
/// `FOR UPDATE` et a vérifié qu'elle appartient au membre.
pub async fn acheter_indice(
    conn: &mut PgConnection,
    partie: &PartieRow,
    regles: &ReglesJeu,
    rang: i16,
    nature: &str,
    epreuve: &EpreuveRow,
    temps_ecoule: bool,
) -> Result<EtatIndices, ApiErreur> {
    if epreuve.type_reponse != "mot" {
        return Err(ApiErreur::Validation("Les indices ne servent qu'aux épreuves « Quatre regards »".into()));
    }
    if !matches!(nature, "lettre" | "intrus") {
        return Err(ApiErreur::Validation("Indice inconnu".into()));
    }
    if partie.etat != "en_cours" || partie.presentee_at.is_none() || partie.rang_courant != rang {
        return Err(ApiErreur::Conflit("Cette épreuve n'est plus affichée".into()));
    }
    if temps_ecoule {
        return Err(ApiErreur::Conflit("Le temps de cette épreuve est écoulé".into()));
    }
    if !indices_disponibles(&partie.cadre) {
        return Err(ApiErreur::Conflit("Pas d'indice en duel".into()));
    }

    let cout = if nature == "lettre" { regles.cout_indice_lettre_pct } else { regles.cout_indice_intrus_pct };
    let deja: Option<i16> = sqlx::query_scalar(
        "SELECT nombre FROM jeu.indice_mot WHERE partie_id = $1 AND rang = $2 AND nature = $3",
    )
    .bind(partie.id)
    .bind(rang)
    .bind(nature)
    .fetch_optional(&mut *conn)
    .await?;

    let plafond = if nature == "lettre" { LETTRES_MAX } else { 1 };
    // Ne jamais révéler tout le mot : il resterait seulement à valider.
    let lettres_max = LETTRES_MAX.min(epreuve.solution.as_ref().map_or(0, |s| s.len() as i16 - 1));
    let plafond = if nature == "lettre" { plafond.min(lettres_max) } else { plafond };
    if deja.unwrap_or(0) >= plafond {
        return Err(ApiErreur::Conflit("Vous avez déjà pris cet indice".into()));
    }

    sqlx::query(
        "INSERT INTO jeu.indice_mot (partie_id, rang, nature, nombre, cout_pct)
         VALUES ($1, $2, $3, 1, $4)
         ON CONFLICT (partie_id, rang, nature) DO UPDATE
            SET nombre = jeu.indice_mot.nombre + 1,
                cout_pct = jeu.indice_mot.cout_pct + EXCLUDED.cout_pct,
                updated_at = NOW()",
    )
    .bind(partie.id)
    .bind(rang)
    .bind(nature)
    .bind(cout)
    .execute(&mut *conn)
    .await?;

    Ok(etat_indices(conn, partie, regles, rang, epreuve).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn epreuve(mot: &str, reserve: Vec<String>, solution: Vec<i16>) -> EpreuveRow {
        EpreuveRow {
            id: Uuid::nil(),
            module_code: "regards".into(),
            enonce: ENONCE.into(),
            media_type: None,
            media_url: None,
            propositions: reserve,
            bonne_reponse: None,
            explication: None,
            difficulte: 1,
            type_source: None,
            source_id: None,
            type_reponse: "mot".into(),
            solution: Some(solution),
            appariements: None,
            valeurs: None,
            reponse_pays_id: None,
            pays_requis_ids: None,
            pays_toleres_ids: None,
            forme: None,
            pays_id: None,
            media_credit: None,
            media_source_url: None,
            mot: Some(mot.into()),
            mot_langue: None,
            mot_traduction: None,
            photos_url: None,
            photos_alt: None,
            photos_credit: None,
            photos_source: None,
        }
    }

    #[test]
    fn normalisation() {
        assert_eq!(normaliser_mot("Éthiopie"), "ETHIOPIE");
        assert_eq!(normaliser_mot("pain de singe"), "PAINDESINGE");
        assert_eq!(normaliser_mot("Grand-Bassam"), "GRANDBASSAM");
        assert_eq!(normaliser_mot("l'igname"), "LIGNAME");
        assert_eq!(normaliser_mot("Ç"), "C");
    }

    #[test]
    fn bornes_et_alphabet() {
        assert!(valider_mot("Fé").is_err());
        assert!(valider_mot("abcdefghijklm").is_err());
        assert!(valider_mot("kɔrɔ").is_err());
        assert_eq!(valider_mot("Kora").unwrap(), "KORA");
    }

    #[test]
    fn reserve_epelle_le_mot() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let (reserve, solution) = construire_reserve("BAOBAB", 4, &mut rng);
        assert_eq!(reserve.len(), 10);
        let epele: String = solution.iter().map(|&k| reserve[k as usize - 1].clone()).collect();
        assert_eq!(epele, "BAOBAB");
        let mut cles = solution.clone();
        cles.sort();
        cles.dedup();
        assert_eq!(cles.len(), 6, "clés distinctes malgré les lettres répétées");
    }

    #[test]
    fn jugement() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(3);
        let (reserve, solution) = construire_reserve("BAOBAB", 4, &mut rng);
        let e = epreuve("Baobab", reserve.clone(), solution.clone());
        assert!(evaluer(&e, &solution).unwrap());

        // Les deux B (et les deux A) sont interchangeables.
        let mut permute = solution.clone();
        permute.swap(0, 3);
        assert!(evaluer(&e, &permute).unwrap());

        // Une clé répétée, inconnue, ou un compte faux : refusé.
        let mut repetee = solution.clone();
        repetee[1] = repetee[0];
        assert!(evaluer(&e, &repetee).is_err());
        assert!(evaluer(&e, &[99, 1, 2, 3, 4, 5]).is_err());
        assert!(evaluer(&e, &solution[..5]).is_err());

        // Un mauvais mot bien formé : faux, sans erreur.
        let mut faux = solution.clone();
        faux.reverse();
        assert!(!evaluer(&e, &faux).unwrap());
    }

    #[test]
    fn cout_des_indices() {
        assert_eq!(appliquer_cout(12, 0), 12);
        assert_eq!(appliquer_cout(12, 25), 9);
        assert_eq!(appliquer_cout(12, 80), 2);
        assert_eq!(appliquer_cout(12, 130), 0);
        // Scores réels (1 à 3) : une lettre ne ruine pas une épreuve facile.
        assert_eq!(appliquer_cout(1, 25), 1);
        assert_eq!(appliquer_cout(1, 55), 0);
        assert_eq!(appliquer_cout(3, 25), 2);
        assert_eq!(appliquer_cout(3, 80), 1);
    }
}
