//! Les douze animaux (note « Le fil AfricanS v2 », partie 7, migration 82).
//!
//! Une réaction par membre et par contenu, désignée par `(type_objet, objet_id)`.
//! Ce module tient les règles que le navigateur ne peut pas tenir :
//! - quels contenus on peut réagir, et s'ils sont publiés ;
//! - quels animaux une carte sensible accepte (mémoire, personne recherchée) ;
//! - « J'aime pas » n'est jamais compté ni montré à un autre que son auteur ;
//! - seuls les sept animaux positifs créditent l'auteur (décision n° 2).

use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

/// Les douze, dans l'ordre de la ronde.
pub const ANIMAUX: [&str; 12] = [
    "jaime", "jadore", "fierte", "rire", "emerveille", "tendresse", "bravo",
    "bizarre", "triste", "pasaime", "force", "recueil",
];

/// Les sept qui créditent des points à l'auteur (décision n° 2).
pub const POSITIFS: [&str; 7] = ["jaime", "jadore", "fierte", "rire", "emerveille", "tendresse", "bravo"];

/// Le seul animal tenu secret : jamais compté, jamais montré aux autres.
pub const SECRET: &str = "pasaime";

/// Lieu de mémoire, deuil : la ronde sobre.
pub const SOBRE_MEMOIRE: [&str; 3] = ["triste", "recueil", "force"];
/// Personne recherchée.
pub const SOBRE_PERSONNE: [&str; 2] = ["tendresse", "force"];
/// « Un merci qui attend » : l'avis est heureux, on peut s'en réjouir.
pub const SOBRE_MERCI: [&str; 4] = ["bravo", "jadore", "tendresse", "force"];

/// Sensibilité d'un contenu, qui restreint les animaux permis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sobre {
    Memoire,
    Personne,
    Merci,
}

impl Sobre {
    pub fn cle(self) -> &'static str {
        match self {
            Sobre::Memoire => "memoire",
            Sobre::Personne => "personne",
            Sobre::Merci => "merci",
        }
    }
}

pub fn animal_connu(animal: &str) -> bool {
    ANIMAUX.contains(&animal)
}

pub fn est_positif(animal: &str) -> bool {
    POSITIFS.contains(&animal)
}

/// L'animal est-il permis sur un contenu de cette sensibilité ?
pub fn permis(sobre: Option<Sobre>, animal: &str) -> bool {
    match sobre {
        None => animal_connu(animal),
        Some(Sobre::Memoire) => SOBRE_MEMOIRE.contains(&animal),
        Some(Sobre::Personne) => SOBRE_PERSONNE.contains(&animal),
        Some(Sobre::Merci) => SOBRE_MERCI.contains(&animal),
    }
}

/// Un contenu réagissable : sa table, sa condition « publié », sa sensibilité.
struct Type {
    nom: &'static str,
    table: &'static str,
    publie: &'static str,
    sobre: Option<Sobre>,
}

/// La liste fermée des contenus qu'on peut réagir (même liste que le CHECK de
/// la migration 82). La condition « publié » reprend celle des routes de liste.
const TYPES: &[Type] = &[
    Type { nom: "codimoi", table: "culture.codimoi", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "factcheck", table: "governance.factcheck", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "ideaforces", table: "governance.idea_force", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type {
        nom: "goodhabits",
        table: "governance.bad_habit",
        publie: "etat = 'publie' AND deleted_at IS NULL AND type_pratique = 'bonne'",
        sobre: None,
    },
    Type { nom: "fiche_pays", table: "country_profile.fiche_pays", publie: "TRUE", sobre: None },
    Type { nom: "site_touristique", table: "country_profile.site_touristique", publie: "deleted_at IS NULL", sobre: None },
    Type { nom: "recette_culinaire", table: "country_profile.recette_culinaire", publie: "deleted_at IS NULL", sobre: None },
    Type { nom: "personnalite_connue", table: "country_profile.personnalite_connue", publie: "deleted_at IS NULL", sobre: None },
    Type { nom: "secteur_developpement", table: "country_profile.secteur_developpement", publie: "TRUE", sobre: None },
    Type { nom: "profil", table: "iam.utilisateur", publie: "etat = 'actif' AND deleted_at IS NULL", sobre: None },
    Type { nom: "video", table: "media_content.video", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "chaine_tv", table: "media_content.chaine_tv", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "station_radio", table: "media_content.station_radio", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "emission_tele", table: "media_content.emission_tele", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "emission_radio", table: "media_content.emission_radio", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "episode_tele", table: "media_content.episode_tele", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "episode_radio", table: "media_content.episode_radio", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "salle_afrolang", table: "afrolang.salle", publie: "deleted_at IS NULL AND actif AND NOT suspendu", sobre: None },
    Type { nom: "mot_lexique", table: "afrolang.mot_lexique", publie: "etat = 'valide'", sobre: None },
    Type {
        nom: "avis_recherche",
        table: "retrouve_amis.avis_recherche",
        publie: "etat = 'actif' AND est_public AND deleted_at IS NULL",
        sobre: Some(Sobre::Personne),
    },
    // Fiche « Sous le baobab » d'Afroconnect (migration 125).
    Type { nom: "baobab_fiche", table: "retrouve_amis.baobab_fiche", publie: "verifie", sobre: None },
    Type { nom: "annonce", table: "marketplace.annonce", publie: "etat = 'publiee' AND deleted_at IS NULL", sobre: None },
    Type { nom: "programme_sabbatique", table: "exchange.programme", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    // Offre d'emploi d'Afrodiapertise (migration 95).
    Type { nom: "offre_emploi", table: "exchange.offre_emploi", publie: "statut = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "evenement", table: "media_content.evenement", publie: "etat = 'publie' AND deleted_at IS NULL", sobre: None },
    Type { nom: "decouverte", table: "jeu.decouverte", publie: "etat = 'publiee'", sobre: None },
    // Publication libre (migration 83) : l'audience se vérifie EN PLUS, par
    // `publication::visible` (la route des réactions s'en charge).
    Type { nom: "publication", table: "social.publication", publie: "etat = 'publiee' AND deleted_at IS NULL", sobre: None },
    // Statut d'Africanité (migration 84) : amis seulement, vérifié en plus par
    // `africanite::visible` (la route des réactions s'en charge).
    Type { nom: "africanite", table: "social.africanite", publie: "deleted_at IS NULL AND expire_at > NOW()", sobre: None },
];

fn type_de(nom: &str) -> Option<&'static Type> {
    TYPES.iter().find(|t| t.nom == nom)
}

/// Le nom canonique d'un type connu, `None` sinon (évite d'écrire une valeur
/// venue du navigateur ou d'une autre route sans l'avoir reconnue).
pub fn type_connu(nom: &str) -> Option<&'static str> {
    type_de(nom).map(|t| t.nom)
}

/// La sensibilité propre au type (une personne recherchée l'est toujours).
pub fn sobre_du_type(nom: &str) -> Option<Sobre> {
    type_de(nom).and_then(|t| t.sobre)
}

/// Le contenu existe-t-il et est-il publié ? `None` = type inconnu ou contenu
/// absent : la route répond 404 dans les deux cas, sans dire lequel.
pub async fn verifier_cible(pool: &PgPool, type_objet: &str, objet_id: Uuid) -> Result<Option<Option<Sobre>>, sqlx::Error> {
    let Some(t) = type_de(type_objet) else { return Ok(None) };
    // `table` et `publie` sont des constantes de ce fichier, jamais une donnée reçue.
    let sql = format!("SELECT EXISTS(SELECT 1 FROM {} WHERE id = $1 AND {})", t.table, t.publie);
    let existe: bool = sqlx::query_scalar(&sql).bind(objet_id).fetch_one(pool).await?;
    if existe && t.nom == "avis_recherche" {
        let merci: bool = sqlx::query_scalar("SELECT nature = 'merci' FROM retrouve_amis.avis_recherche WHERE id = $1").bind(objet_id).fetch_one(pool).await?;
        return Ok(Some(Some(if merci { Sobre::Merci } else { Sobre::Personne })));
    }
    Ok(existe.then_some(t.sobre))
}

/// Ce qu'une carte montre de ses réactions.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Resume {
    /// Nombre de réactions, « J'aime pas » jamais compté.
    pub total: i64,
    /// Les trois animaux les plus donnés, « J'aime pas » jamais montré.
    pub tetes: Vec<String>,
    /// L'animal du lecteur lui-même (le seul à pouvoir y lire « J'aime pas »).
    pub mien: Option<String>,
}

/// Range les comptes d'un contenu en résumé. Pur, pour être testé.
pub fn resumer(comptes: &[(String, i64)], mien: Option<String>) -> Resume {
    let mut visibles: Vec<&(String, i64)> = comptes.iter().filter(|(a, n)| a != SECRET && *n > 0).collect();
    // Plus donnés d'abord ; à égalité, l'ordre de la ronde.
    let rang = |a: &str| ANIMAUX.iter().position(|x| *x == a).unwrap_or(usize::MAX);
    visibles.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| rang(&x.0).cmp(&rang(&y.0))));
    Resume {
        total: visibles.iter().map(|(_, n)| n).sum(),
        tetes: visibles.iter().take(3).map(|(a, _)| a.clone()).collect(),
        mien,
    }
}

/// Résumés de plusieurs contenus d'un coup (une page du fil), en deux requêtes.
pub async fn resumes(
    pool: &PgPool,
    cibles: &[(String, Uuid)],
    lecteur: Option<Uuid>,
) -> Result<HashMap<(String, Uuid), Resume>, sqlx::Error> {
    if cibles.is_empty() {
        return Ok(HashMap::new());
    }
    let types: Vec<String> = cibles.iter().map(|(t, _)| t.clone()).collect();
    let ids: Vec<Uuid> = cibles.iter().map(|(_, i)| *i).collect();
    // « J'aime pas » est écarté ICI, dans la requête : il ne quitte jamais la base
    // pour un autre que son auteur.
    let comptes: Vec<(String, Uuid, String, i64)> = sqlx::query_as(
        "SELECT r.type_objet, r.objet_id, r.animal, COUNT(*)
           FROM social.reaction r
           JOIN unnest($1::text[], $2::uuid[]) AS c(type_objet, objet_id)
             ON c.type_objet = r.type_objet AND c.objet_id = r.objet_id
          WHERE r.animal <> 'pasaime'
          GROUP BY 1, 2, 3",
    )
    .bind(&types)
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let miens: Vec<(String, Uuid, String)> = match lecteur {
        Some(moi) => {
            sqlx::query_as(
                "SELECT r.type_objet, r.objet_id, r.animal
                   FROM social.reaction r
                   JOIN unnest($1::text[], $2::uuid[]) AS c(type_objet, objet_id)
                     ON c.type_objet = r.type_objet AND c.objet_id = r.objet_id
                  WHERE r.membre_id = $3",
            )
            .bind(&types)
            .bind(&ids)
            .bind(moi)
            .fetch_all(pool)
            .await?
        }
        None => Vec::new(),
    };
    let mut par_cible: HashMap<(String, Uuid), Vec<(String, i64)>> = HashMap::new();
    for (t, i, a, n) in comptes {
        par_cible.entry((t, i)).or_default().push((a, n));
    }
    let mut mien_de: HashMap<(String, Uuid), String> = miens.into_iter().map(|(t, i, a)| ((t, i), a)).collect();
    Ok(cibles
        .iter()
        .map(|c| {
            let comptes = par_cible.get(c).map(Vec::as_slice).unwrap_or(&[]);
            (c.clone(), resumer(comptes, mien_de.remove(c)))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(a: &str, n: i64) -> (String, i64) {
        (a.to_string(), n)
    }

    #[test]
    fn jaime_pas_n_est_jamais_compte_ni_montre() {
        let r = resumer(&[c("pasaime", 50), c("jaime", 2)], None);
        assert_eq!(r.total, 2);
        assert_eq!(r.tetes, vec!["jaime"]);
        let r = resumer(&[c("pasaime", 3)], None);
        assert_eq!(r, Resume::default());
    }

    #[test]
    fn son_propre_jaime_pas_reste_visible_pour_soi() {
        let r = resumer(&[c("jaime", 1)], Some("pasaime".into()));
        assert_eq!(r.mien.as_deref(), Some("pasaime"));
        assert_eq!(r.total, 1);
    }

    #[test]
    fn trois_tetes_les_plus_donnees_puis_l_ordre_de_la_ronde() {
        let r = resumer(&[c("bravo", 2), c("triste", 5), c("jaime", 2), c("rire", 1)], None);
        assert_eq!(r.tetes, vec!["triste", "jaime", "bravo"]);
        assert_eq!(r.total, 10);
    }

    #[test]
    fn cartes_sensibles_n_acceptent_que_la_ronde_sobre() {
        assert!(permis(Some(Sobre::Personne), "tendresse"));
        assert!(permis(Some(Sobre::Personne), "force"));
        assert!(!permis(Some(Sobre::Personne), "jaime"));
        assert!(!permis(Some(Sobre::Personne), "pasaime"));
        assert!(permis(Some(Sobre::Memoire), "recueil"));
        assert!(!permis(Some(Sobre::Memoire), "rire"));
        assert!(permis(None, "bizarre"));
        assert!(!permis(None, "licorne"));
    }

    #[test]
    fn seuls_les_sept_positifs_creditent() {
        for a in ["jaime", "jadore", "fierte", "rire", "emerveille", "tendresse", "bravo"] {
            assert!(est_positif(a), "{a}");
        }
        for a in ["bizarre", "triste", "pasaime", "force", "recueil"] {
            assert!(!est_positif(a), "{a}");
        }
    }

    #[test]
    fn types_et_animaux_suivent_les_migrations_82_et_84() {
        let sql = include_str!("../../doc/bd/schemas/82_social_reaction.sql");
        // La liste des types vit désormais dans la 84, qui redéfinit le CHECK.
        let types = include_str!("../../doc/bd/schemas/84_social_africanite_defis.sql");
        let types = &types[types.find("ADD CONSTRAINT ck_reaction_type_objet").expect("CHECK des types")..];
        // La 95 y ajoute les offres d'emploi d'Afrodiapertise.
        let types = &format!("{types}{}", include_str!("../../doc/bd/schemas/95_afrodiapertise.sql"));
        // La 125, les fiches du baobab d'Afroconnect.
        let types = &format!("{types}{}", include_str!("../../doc/bd/schemas/125_afroconnect_photos.sql"));
        for t in TYPES {
            assert!(types.contains(&format!("'{}'", t.nom)), "type absent du CHECK : {}", t.nom);
        }
        for a in ANIMAUX {
            assert!(sql.contains(&format!("'{a}'")), "animal absent du CHECK : {a}");
        }
        assert_eq!(sobre_du_type("avis_recherche"), Some(Sobre::Personne));
        assert_eq!(type_connu("codimoi; DROP"), None);
    }
}
