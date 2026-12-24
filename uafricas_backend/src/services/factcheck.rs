//! Afrofactcheck : les règles du jeu (migration 97, `Bouillons/afrofactcheck-v1/NOTE.md`).
//!
//! Tout ce qui décide est ici : ce qu'un lecteur peut voir, les sujets tirés,
//! le score, le niveau, la fin d'un duel. Une tournée toutes les dix minutes
//! ferme les duels échus et prévient l'auteur d'un vote terminé ; la lecture
//! n'attend jamais la tournée (`expire_le` et `vote_ferme_le` font foi).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::notification;

pub const PAGE: &str = "/universite/gouvernance/factcheck";
/// Questions d'une partie ou d'un duel.
pub const TAILLE: usize = 10;
/// Un sujet voté peut revenir au vote après ce délai.
pub const REPOS_VOTE_JOURS: i32 = 30;
const CADENCE_SECONDES: u64 = 600;

pub const THEMES: &[&str] = &[
    "Histoire", "Santé", "Sciences", "Éducation", "Économie", "Gouvernance", "Cultures", "Climat", "Découvertes",
    "Inventeurs", "Métiers", "Préjugés",
];

/// Un vote en cours : la vérité attend.
pub const VOTE_OUVERT: &str = "(f.vote_ferme_le IS NOT NULL AND f.vote_ferme_le > NOW())";

/// Un jeu de la liste, vérifié et publié. SEULE porte d'entrée des tirages.
pub const JOUABLE: &str = "(f.origine = 'africans' AND f.etat = 'publie' AND f.deleted_at IS NULL AND f.verifie_le IS NOT NULL)";

/// Ce que le membre `$1` (NULL = visiteur) peut lire. L'auteur voit aussi son
/// sujet avant sa parution ; un blocage, dans un sens ou l'autre, le cache.
pub const VISIBLE: &str = "(f.deleted_at IS NULL AND (
    (f.etat = 'publie' AND f.origine IN ('africans', 'fil')
       AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE f.origine = 'fil'
                        AND ((b.bloqueur_id = $1 AND b.bloque_id = f.cree_par) OR (b.bloqueur_id = f.cree_par AND b.bloque_id = $1))))
    OR (f.origine = 'membre' AND f.cree_par = $1 AND f.etat IN ('publie', 'brouillon', 'suspendu'))
    OR (f.origine = 'membre' AND f.etat = 'publie'
        AND NOT EXISTS (SELECT 1 FROM social.blocage b
             WHERE (b.bloqueur_id = $1 AND b.bloque_id = f.cree_par) OR (b.bloqueur_id = f.cree_par AND b.bloque_id = $1))
        AND (f.cible = 'tous'
             OR (f.cible = 'amis' AND EXISTS (SELECT 1 FROM social.amitie a
                  WHERE a.utilisateur_a_id = LEAST($1, f.cree_par) AND a.utilisateur_b_id = GREATEST($1, f.cree_par)))
             OR (f.cible = 'groupe' AND EXISTS (SELECT 1 FROM social.cercle_membre cm
                  JOIN social.cercle c ON c.id = cm.cercle_id AND c.createur_id = f.cree_par
                  WHERE cm.cercle_id = f.cercle_id AND cm.membre_id = $1))))))";

/// Sujets d'un duel que le membre `$1` n'a pas encore fini : leur réponse reste cachée.
pub const DANS_MON_DUEL: &str = "EXISTS (SELECT 1 FROM governance.factcheck_duel d
    WHERE d.etat IN ('attente', 'en_cours') AND d.expire_le > NOW()
      AND (d.auteur_id = $1 OR d.adversaire_id = $1) AND f.id = ANY(d.sujets)
      AND NOT EXISTS (SELECT 1 FROM governance.factcheck_duel_reponse r
           WHERE r.duel_id = d.id AND r.sujet_id = f.id
             AND r.cote = CASE WHEN d.facon = 'ici' THEN 2 WHEN d.auteur_id = $1 THEN 1 ELSE 2 END))";

// ── Règles pures ────────────────────────────────────────────────────────────

/// 80 % des questions comptées, arrondi au-dessus.
pub fn seuil_victoire(comptees: i64) -> i64 {
    (comptees * 8 + 9) / 10
}

pub fn victoire(bonnes: i64, comptees: i64) -> bool {
    comptees > 0 && bonnes >= seuil_victoire(comptees)
}

/// Griot dès 80 %, Connaisseur dès 50 %, Voyageur en dessous.
pub fn niveau(bonnes: i64, comptees: i64) -> &'static str {
    if victoire(bonnes, comptees) {
        "griot"
    } else if comptees > 0 && bonnes * 2 >= comptees {
        "connaisseur"
    } else {
        "voyageur"
    }
}

/// Le verdict de la base tel que la page le lit.
pub fn verdict_public(verdict: Option<&str>) -> Option<&'static str> {
    match verdict {
        Some("vrai") => Some("vrai"),
        Some("faux") | Some("trompeur") => Some("faux"),
        Some("partiellement_vrai") => Some("nuance"),
        _ => None,
    }
}

/// `None` : sujet à nuancer, les deux réponses passent et rien ne compte.
pub fn juger(verdict: Option<&str>, choix: &str) -> Option<bool> {
    match verdict_public(verdict) {
        Some("nuance") | None => None,
        Some(v) => Some(v == choix),
    }
}

/// Le partage du duel « les deux » : cinq et cinq, complété par l'autre côté
/// si l'un manque, puis un sujet de chaque en alternance.
pub fn meler(afrique: &[Uuid], afro: &[Uuid], taille: usize) -> Vec<Uuid> {
    let moitie = taille / 2;
    let b = afro.len().min(moitie);
    let a = afrique.len().min(taille - b);
    let b = afro.len().min(taille - a);
    let mut sortie = Vec::with_capacity(a + b);
    for i in 0..a.max(b) {
        if i < a {
            sortie.push(afrique[i]);
        }
        if i < b {
            sortie.push(afro[i]);
        }
    }
    sortie
}

/// Rangées de l'accueil : `candidats` est déjà mélangé ; un sujet ne sert
/// qu'une fois dans toute la page.
pub struct Candidat {
    pub id: Uuid,
    pub portee: String,
    pub theme: String,
    pub pays: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct Rangee {
    /// continent | diaspora | pays | theme
    pub genre: &'static str,
    /// Code du pays ou nom du thème.
    pub cle: Option<String>,
    pub sujets: Vec<Uuid>,
}

pub fn composer_rangees(candidats: &[Candidat], par_rangee: usize, max: usize) -> Vec<Rangee> {
    let mut pris: Vec<Uuid> = Vec::new();
    let mut rangees: Vec<Rangee> = Vec::new();
    let mut deja: Vec<(&'static str, String)> = Vec::new();
    // Au moins deux sujets : une rangée d'une carte a l'air cassée.
    let mut poser = |genre: &'static str, cle: Option<String>, garde: &dyn Fn(&Candidat) -> bool, rangees: &mut Vec<Rangee>| {
        let sujets: Vec<Uuid> =
            candidats.iter().filter(|c| garde(c) && !pris.contains(&c.id)).take(par_rangee).map(|c| c.id).collect();
        if sujets.len() < 2 {
            return false;
        }
        pris.extend(&sujets);
        rangees.push(Rangee { genre, cle, sujets });
        true
    };
    poser("diaspora", None, &|c| c.portee == "afrodescendants", &mut rangees);
    poser("continent", None, &|c| c.portee != "afrodescendants", &mut rangees);
    // L'ordre des pays et des thèmes suit le mélange : il change à chaque visite.
    let mut avance = true;
    while rangees.len() < max && avance {
        avance = false;
        for genre in ["pays", "theme"] {
            if rangees.len() >= max {
                break;
            }
            for c in candidats {
                let cle = if genre == "pays" { c.pays.first().cloned() } else { Some(c.theme.clone()) };
                let Some(cle) = cle else { continue };
                if (genre == "pays" && c.portee != "pays") || deja.iter().any(|(g, k)| *g == genre && *k == cle) {
                    continue;
                }
                deja.push((genre, cle.clone()));
                let garde: Box<dyn Fn(&Candidat) -> bool> = if genre == "pays" {
                    let k = cle.clone();
                    Box::new(move |x: &Candidat| x.portee == "pays" && x.pays.contains(&k))
                } else {
                    let k = cle.clone();
                    Box::new(move |x: &Candidat| x.theme == k)
                };
                if poser(genre, Some(cle), &*garde, &mut rangees) {
                    avance = true;
                    break;
                }
            }
        }
    }
    rangees
}

/// Coupe la phrase autour du mot faux (« Le mot qui ment », sujet d'un membre).
/// Rend les morceaux et le rang du faux, dès 0.
pub fn decouper(phrase: &str, faux: &str) -> Option<(Vec<String>, i16)> {
    let faux = faux.trim();
    if faux.is_empty() {
        return None;
    }
    let debut = phrase.match_indices(faux).map(|(i, _)| i).find(|&i| {
        let avant = phrase[..i].chars().next_back();
        let apres = phrase[i + faux.len()..].chars().next();
        !avant.is_some_and(char::is_alphanumeric) && !apres.is_some_and(char::is_alphanumeric)
    })?;
    let morceler = |t: &str| -> Vec<String> {
        let mots: Vec<&str> = t.split_whitespace().collect();
        mots.chunks(3).map(|c| c.join(" ")).collect()
    };
    let utile = |t: &str| t.chars().any(char::is_alphanumeric);
    let mut morceaux: Vec<String> = morceler(&phrase[..debut]);
    let rang = morceaux.len();
    morceaux.push(faux.to_string());
    let reste = &phrase[debut + faux.len()..];
    if utile(reste) {
        morceaux.extend(morceler(reste));
    }
    if morceaux.len() < 2 {
        return None;
    }
    // Douze morceaux au plus : on regroupe la fin, jamais le mot faux.
    while morceaux.len() > 12 {
        if morceaux.len() - rang > 2 {
            let dernier = morceaux.pop().unwrap_or_default();
            if let Some(m) = morceaux.last_mut() {
                m.push(' ');
                m.push_str(&dernier);
            }
        } else {
            return None;
        }
    }
    Some((morceaux, rang as i16))
}

// ── Tirages ─────────────────────────────────────────────────────────────────

/// Dix sujets pour une partie : les moins joués par le membre d'abord.
pub async fn tirer_partie(
    pool: &PgPool,
    membre: Option<Uuid>,
    jeu: &str,
    portee: Option<&str>,
    pays: Option<&str>,
    theme: Option<&str>,
    premier: Option<Uuid>,
) -> Result<Vec<Uuid>, ApiErreur> {
    let sql = format!(
        "SELECT f.id FROM governance.factcheck f
          WHERE {JOUABLE} AND NOT {VOTE_OUVERT} AND NOT {DANS_MON_DUEL}
            AND ($2 <> 'mot' OR f.morceaux IS NOT NULL)
            AND (f.id IS NOT DISTINCT FROM $6 OR (
                 ($3::TEXT IS NULL OR f.portee = $3 OR ($3 = 'afrique' AND f.portee IN ('continent', 'pays')))
                 AND ($4::TEXT IS NULL OR $4 = ANY(f.pays_iso))
                 AND ($5::TEXT IS NULL OR f.theme = $5)))
          ORDER BY (f.id IS NOT DISTINCT FROM $6) DESC,
                   (SELECT COUNT(*) FROM governance.factcheck_partie_reponse r
                      JOIN governance.factcheck_partie p ON p.id = r.partie_id
                     WHERE p.membre_id = $1 AND r.sujet_id = f.id),
                   random()
          LIMIT {TAILLE}"
    );
    Ok(sqlx::query_scalar(&sql)
        .bind(membre)
        .bind(jeu)
        .bind(portee)
        .bind(pays)
        .bind(theme)
        .bind(premier)
        .fetch_all(pool)
        .await?)
}

/// Les sujets d'un duel, tirés de la liste seule, jamais à nuancer. Ceux d'un
/// duel précédent (`revanche`) ou en cours entre les deux ne reviennent qu'à défaut.
pub async fn tirer_duel(
    pool: &PgPool,
    choix: &str,
    auteur: Uuid,
    adversaire: Option<Uuid>,
    revanche: Option<Uuid>,
) -> Result<Vec<Uuid>, ApiErreur> {
    let mut cotes: Vec<Vec<Uuid>> = Vec::new();
    for (cote, portees) in [("afrique", ["continent", "pays"]), ("afro", ["afrodescendants", "afrodescendants"])] {
        if choix != "deux" && choix != cote {
            cotes.push(Vec::new());
            continue;
        }
        let sql = format!(
            "SELECT f.id FROM governance.factcheck f
              WHERE {JOUABLE} AND NOT {VOTE_OUVERT} AND f.verdict IN ('vrai', 'faux') AND f.portee = ANY($1)
              ORDER BY EXISTS (SELECT 1 FROM governance.factcheck_duel d
                        WHERE f.id = ANY(d.sujets)
                          AND (d.id = $4 OR (d.etat IN ('attente', 'en_cours') AND d.expire_le > NOW()
                               AND (d.auteur_id IN ($2, $3) OR d.adversaire_id IN ($2, $3))))),
                       random()
              LIMIT {TAILLE}"
        );
        cotes.push(
            sqlx::query_scalar(&sql)
                .bind(portees.map(String::from).to_vec())
                .bind(auteur)
                .bind(adversaire)
                .bind(revanche)
                .fetch_all(pool)
                .await?,
        );
    }
    Ok(meler(&cotes[0], &cotes[1], TAILLE))
}

// ── Tournée ─────────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct Echu {
    id: Uuid,
    auteur_id: Uuid,
    adversaire_id: Option<Uuid>,
    facon: String,
}

/// Ferme les duels échus, prévient les auteurs des votes terminés, efface les
/// parties sans compte de plus de deux jours. Chaque ligne n'est prise qu'une
/// fois : l'`UPDATE … RETURNING` la réserve avant tout envoi.
pub async fn tournee(pool: &PgPool) -> Result<(), ApiErreur> {
    let echus: Vec<Echu> = sqlx::query_as(
        "UPDATE governance.factcheck_duel SET etat = 'expire', termine_le = NOW()
          WHERE etat IN ('attente', 'en_cours') AND expire_le <= NOW()
          RETURNING id, auteur_id, adversaire_id, facon",
    )
    .fetch_all(pool)
    .await?;
    for d in echus.iter().filter(|d| d.facon != "ici") {
        let lien = format!("{PAGE}?vue=duel&duel={}", d.id);
        let texte = match d.facon.as_str() {
            _ if d.adversaire_id.is_some() => "Votre duel Afrofactcheck est terminé : les 24 heures sont passées.",
            "ouvert" => "Personne n’a relevé votre duel ouvert en 24 heures. Vous pouvez en lancer un autre.",
            _ => "Votre invitation en duel n’a pas été acceptée en 24 heures.",
        };
        notification::creer_notification(pool, d.auteur_id, "jeu.factcheck_duel_expire", texte, Some(&lien)).await;
        if let Some(a) = d.adversaire_id {
            notification::creer_notification(pool, a, "jeu.factcheck_duel_expire", texte, Some(&lien)).await;
        }
    }

    // « Vote terminé » : l'auteur du sujet et ceux qui ont voté. La
    // réservation passe par `vote_averti_tour`, écrit avant l'envoi.
    let fermes: Vec<(Uuid, String, Uuid, i16, String)> = sqlx::query_as(
        "UPDATE governance.factcheck SET vote_averti_tour = vote_tour
          WHERE vote_ferme_le <= NOW() AND vote_averti_tour < vote_tour
          RETURNING id, contenu, cree_par, vote_tour, origine",
    )
    .fetch_all(pool)
    .await?;
    for (id, phrase, auteur, tour, origine) in fermes {
        let mut membres: Vec<Uuid> = sqlx::query_scalar(
            "SELECT membre_id FROM governance.factcheck_vote WHERE sujet_id = $1 AND tour = $2 AND vu_le IS NULL",
        )
        .bind(id)
        .bind(tour)
        .fetch_all(pool)
        .await?;
        if origine == "membre" && !membres.contains(&auteur) {
            membres.push(auteur);
        }
        let court: String = phrase.chars().take(80).collect();
        let texte = format!("Le vote est terminé : « {court} ». La vérité est tombée.");
        let lien = format!("{PAGE}?vue=jeu&jeu=vote&sujet={id}");
        for m in membres {
            notification::creer_notification(pool, m, "jeu.factcheck_vote", &texte, Some(&lien)).await;
        }
    }

    sqlx::query("DELETE FROM governance.factcheck_partie WHERE membre_id IS NULL AND created_at < NOW() - INTERVAL '2 days'")
        .execute(pool)
        .await?;
    Ok(())
}

pub fn demarrer(pool: PgPool) {
    tokio::spawn(async move {
        let mut horloge = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        horloge.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            horloge.tick().await;
            if let Err(e) = tournee(&pool).await {
                log::error!("Afrofactcheck, tournée : {e}");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<Uuid> {
        (0..n).map(|_| Uuid::new_v4()).collect()
    }

    #[test]
    fn victoire_a_quatre_vingts_pour_cent() {
        assert_eq!(seuil_victoire(10), 8);
        assert_eq!(seuil_victoire(9), 8);
        assert_eq!(seuil_victoire(4), 4);
        assert_eq!(seuil_victoire(1), 1);
        assert!(victoire(8, 10) && !victoire(7, 10) && !victoire(0, 0));
    }

    #[test]
    fn niveaux() {
        assert_eq!(niveau(8, 10), "griot");
        assert_eq!(niveau(7, 10), "connaisseur");
        assert_eq!(niveau(5, 10), "connaisseur");
        assert_eq!(niveau(4, 10), "voyageur");
        assert_eq!(niveau(0, 0), "voyageur");
    }

    #[test]
    fn la_nuance_ne_compte_pas() {
        assert_eq!(juger(Some("partiellement_vrai"), "vrai"), None);
        assert_eq!(juger(Some("faux"), "faux"), Some(true));
        assert_eq!(juger(Some("vrai"), "faux"), Some(false));
    }

    #[test]
    fn duel_cinq_et_cinq_puis_complete() {
        let (a, b) = (ids(30), ids(30));
        let m = meler(&a, &b, 10);
        assert_eq!(m.len(), 10);
        assert_eq!(m.iter().filter(|x| a.contains(x)).count(), 5);
        assert!(a.contains(&m[0]) && b.contains(&m[1]));
        assert_eq!(meler(&a, &b[..2], 10).len(), 10);
        assert_eq!(meler(&a[..3], &b, 10).len(), 10);
        assert_eq!(meler(&[], &b[..8], 10).len(), 8);
        assert_eq!(meler(&a, &[], 10).len(), 10);
        let mut unique = m.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), 10);
    }

    #[test]
    fn rangees_sans_doublon() {
        let c = |portee: &str, theme: &str, pays: &[&str]| Candidat {
            id: Uuid::new_v4(),
            portee: portee.into(),
            theme: theme.into(),
            pays: pays.iter().map(|p| p.to_string()).collect(),
        };
        let mut l = Vec::new();
        for i in 0..40 {
            l.push(match i % 4 {
                0 => c("afrodescendants", "Inventeurs", &["us"]),
                1 => c("pays", "Histoire", &["ml"]),
                2 => c("pays", "Santé", &["sn"]),
                _ => c("continent", "Climat", &[]),
            });
        }
        let r = composer_rangees(&l, 4, 6);
        assert_eq!(r.len(), 6);
        let mut tous: Vec<Uuid> = r.iter().flat_map(|x| x.sujets.clone()).collect();
        let n = tous.len();
        tous.sort();
        tous.dedup();
        assert_eq!(tous.len(), n);
        assert!(composer_rangees(&[], 4, 6).is_empty());
    }

    #[test]
    fn decoupe_autour_du_mot_faux() {
        let (m, i) = decouper("L’esclavage a été aboli à Madagascar en 1796.", "1796").unwrap();
        assert_eq!(m[i as usize], "1796");
        assert_eq!(m.last().unwrap(), "1796");
        assert!(decouper("Le Mali est grand", "Mal").is_none());
        assert!(decouper("Mali", "Mali").is_none());
        let (m, i) = decouper("En 2002, le Sénégal a battu le Brésil, champion du monde.", "le Brésil").unwrap();
        assert_eq!((m[i as usize].as_str(), m.len() > i as usize + 1), ("le Brésil", true));
    }
}
