//! « Aujourd'hui pour vous », la colonne de droite du fil (fil v2, étape 7 ;
//! note partie 12).
//!
//! Huit encarts possibles. Chaque jour : ceux que le membre a épinglés
//! (« Chaque jour »), plus trois choisis selon le jour, ses envies, un direct
//! en cours ou un duel qui attend. Un encart masqué ne revient pas de la
//! journée ; un encart retiré ne revient plus. Ces choix sont gardés sur le
//! compte (`social.encart_choix`), donc ils survivent à une reconnexion.
//!
//! Le contenu tiré pour une journée (proverbe, mot, vrai ou faux, idée,
//! recette) est écrit dans `social.encart_du_jour` au premier qui ouvre la
//! colonne : il ne change pas dans la journée, sauf s'il est retiré.

use std::collections::HashMap;

use chrono::{NaiveDate, Utc};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

pub const ENCARTS: [&str; 8] = ["defi", "direct", "mot", "proverbe", "vrai_ou_faux", "idee", "recette", "amis"];
pub const MODES: [&str; 3] = ["chaque_jour", "selon_jour", "retire"];
/// Encarts choisis selon le jour, en plus des épinglés.
pub const PAR_JOUR: usize = 3;

pub fn encart_connu(e: &str) -> bool {
    ENCARTS.contains(&e)
}

pub fn jour_utc() -> NaiveDate {
    Utc::now().date_naive()
}

/// Les encarts que chaque envie met en avant.
fn encarts_de_l_envie(envie: Option<&str>) -> &'static [&'static str] {
    match envie {
        Some("voir") => &["recette", "direct"],
        Some("savoir") => &["vrai_ou_faux", "proverbe", "mot"],
        Some("ecouter") => &["direct", "proverbe"],
        Some("relier") => &["amis", "defi"],
        Some("agir") => &["idee"],
        Some("jouer") => &["defi", "vrai_ou_faux"],
        _ => &[],
    }
}

#[derive(Debug, Clone, Default)]
pub struct Choix {
    pub mode: String,
    pub masque_aujourdhui: bool,
}

/// Le choix des encarts du jour, sans base : testé seul.
/// `disponibles` : encarts qui ont un contenu aujourd'hui (ordre de `ENCARTS`).
/// `urgents` : un direct en cours, un duel qui attend une réponse.
/// Rend la liste affichée, chacun avec « épinglé ».
pub fn choisir(
    disponibles: &[&'static str],
    choix: &HashMap<String, Choix>,
    urgents: &[&str],
    envie: Option<&str>,
    graine: &str,
) -> Vec<(&'static str, bool)> {
    let mode = |e: &str| choix.get(e).map(|c| c.mode.as_str()).unwrap_or("selon_jour");
    let masque = |e: &str| choix.get(e).is_some_and(|c| c.masque_aujourdhui);
    let visibles: Vec<&'static str> =
        disponibles.iter().copied().filter(|e| mode(e) != "retire" && !masque(e)).collect();

    let epingles: Vec<&'static str> = visibles.iter().copied().filter(|e| mode(e) == "chaque_jour").collect();
    let mut autres: Vec<&'static str> = visibles.iter().copied().filter(|e| mode(e) != "chaque_jour").collect();
    let envie = encarts_de_l_envie(envie);
    let empreinte = |e: &str| -> [u8; 32] { Sha256::digest(format!("{graine}:{e}").as_bytes()).into() };
    autres.sort_by_key(|e| (!urgents.contains(e), !envie.contains(e), empreinte(e)));
    autres.truncate(PAR_JOUR);

    // À l'affichage : le défi d'abord, le direct ensuite, puis l'ordre des encarts.
    let mut tous: Vec<(&'static str, bool)> =
        epingles.into_iter().map(|e| (e, true)).chain(autres.into_iter().map(|e| (e, false))).collect();
    tous.sort_by_key(|(e, _)| ENCARTS.iter().position(|x| x == e).unwrap_or(99));
    tous
}

// ── Contenus tirés pour la journée ────────────────────────────────────────

/// Pour chaque encart tiré : le contenu d'un identifiant s'il est encore
/// publié (JSON), et le tirage d'un identifiant au hasard.
struct Tirable {
    encart: &'static str,
    contenu: &'static str,
    tirer: &'static str,
}

const TIRABLES: [Tirable; 5] = [
    Tirable {
        encart: "proverbe",
        contenu: r#"SELECT jsonb_build_object('id', c.id, 'texte', c.contenu, 'explication', c.explication,
                        'peuple', NULLIF(c.groupe_ethnique, ''), 'pays', p.nom, 'iso', LOWER(p.code_iso2))::text
                      FROM culture.codimoi c LEFT JOIN shared.pays p ON p.id = c.pays_id
                     WHERE c.id = $1 AND c.type = 'proverbe_adage' AND c.etat = 'publie' AND c.deleted_at IS NULL"#,
        tirer: r#"SELECT id FROM culture.codimoi
                   WHERE type = 'proverbe_adage' AND etat = 'publie' AND deleted_at IS NULL
                   ORDER BY random() LIMIT 1"#,
    },
    Tirable {
        encart: "mot",
        contenu: r#"SELECT jsonb_build_object('id', m.id, 'signification', m.signification,
                        'mots', (SELECT jsonb_agg(jsonb_build_object('langue', x.langue, 'mot', x.mot,
                                       'prononciation', x.prononciation) ORDER BY x.langue)
                                   FROM afrolang.mot_lexique x
                                  WHERE x.signification_norm = m.signification_norm AND x.etat = 'valide'))::text
                      FROM afrolang.mot_lexique m WHERE m.id = $1 AND m.etat = 'valide'"#,
        tirer: "SELECT id FROM afrolang.mot_lexique WHERE etat = 'valide' ORDER BY random() LIMIT 1",
    },
    Tirable {
        encart: "vrai_ou_faux",
        contenu: r#"SELECT jsonb_build_object('id', f.id, 'texte', left(COALESCE(NULLIF(f.prejuge_titre, ''), f.contenu), 240),
                        'verdict', f.verdict, 'pays', p.nom,
                        'explication', left(COALESCE(NULLIF(f.realite_description, ''), NULLIF(f.realite_titre, '')), 240))::text
                      FROM governance.factcheck f LEFT JOIN shared.pays p ON p.id = f.pays_id
                     WHERE f.id = $1 AND f.etat = 'publie' AND f.deleted_at IS NULL AND f.origine = 'fil' AND f.verdict IN ('vrai', 'faux')"#,
        tirer: r#"SELECT id FROM governance.factcheck
                   WHERE etat = 'publie' AND deleted_at IS NULL AND origine = 'fil' AND verdict IN ('vrai', 'faux')
                   ORDER BY random() LIMIT 1"#,
    },
    Tirable {
        encart: "idee",
        contenu: r#"SELECT jsonb_build_object('id', i.id, 'titre', i.titre,
                        'resume', left(i.description_generale, 180), 'pays', COALESCE(p.nom, i.territoire),
                        'soutiens', i.nombre_soutiens)::text
                      FROM governance.idea_force i LEFT JOIN shared.pays p ON p.id = i.pays_id
                     WHERE i.id = $1 AND i.etat = 'publie' AND i.deleted_at IS NULL"#,
        tirer: "SELECT id FROM governance.idea_force WHERE etat = 'publie' AND deleted_at IS NULL ORDER BY random() LIMIT 1",
    },
    Tirable {
        encart: "recette",
        contenu: r#"SELECT jsonb_build_object('id', r.id, 'titre', r.titre, 'image', r.images[1],
                        'credit', r.credit_photo, 'pays', p.nom, 'iso', LOWER(p.code_iso2),
                        'lien', '/opportunite-afrique/' || f.id || '/recettes/' || r.id)::text
                      FROM country_profile.recette_culinaire r
                      JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id
                      JOIN shared.pays p ON p.id = f.pays_id
                     WHERE r.id = $1 AND r.deleted_at IS NULL AND NOT r.suspendu AND NULLIF(r.images[1], '') IS NOT NULL"#,
        tirer: r#"SELECT id FROM country_profile.recette_culinaire
                   WHERE deleted_at IS NULL AND NOT suspendu AND NULLIF(images[1], '') IS NOT NULL
                   ORDER BY random() LIMIT 1"#,
    },
];

async fn lire(pool: &PgPool, t: &Tirable, id: Uuid) -> Result<Option<Value>, sqlx::Error> {
    let texte: Option<String> = sqlx::query_scalar(t.contenu).bind(id).fetch_optional(pool).await?;
    Ok(texte.and_then(|s| serde_json::from_str(&s).ok()))
}

/// Le contenu du jour d'un encart : celui déjà tiré s'il est encore publié,
/// sinon un nouveau tirage, écrit pour le reste de la journée.
async fn du_jour(pool: &PgPool, t: &Tirable, jour: NaiveDate) -> Result<Option<Value>, sqlx::Error> {
    let tire: Option<Uuid> =
        sqlx::query_scalar("SELECT contenu_id FROM social.encart_du_jour WHERE jour = $1 AND encart = $2")
            .bind(jour)
            .bind(t.encart)
            .fetch_optional(pool)
            .await?;
    if let Some(id) = tire
        && let Some(v) = lire(pool, t, id).await?
    {
        return Ok(Some(v));
    }
    let Some(nouveau): Option<Uuid> = sqlx::query_scalar(t.tirer).fetch_optional(pool).await? else {
        return Ok(None);
    };
    // Premier tirage du jour, ou remplacement d'un contenu retiré entre-temps.
    // Deux lecteurs en même temps : le premier écrit, le second relit le sien.
    let retenu: Uuid = sqlx::query_scalar(
        r#"INSERT INTO social.encart_du_jour (jour, encart, contenu_id) VALUES ($1, $2, $3)
           ON CONFLICT (jour, encart) DO UPDATE SET contenu_id = EXCLUDED.contenu_id
            WHERE social.encart_du_jour.contenu_id IS NOT DISTINCT FROM $4
           RETURNING contenu_id"#,
    )
    .bind(jour)
    .bind(t.encart)
    .bind(nouveau)
    .bind(tire)
    .fetch_optional(pool)
    .await?
    .unwrap_or(nouveau);
    lire(pool, t, retenu).await
}

/// Un direct d'Africalive en cours (fin absente : trois heures).
async fn direct_en_cours(pool: &PgPool) -> Result<Option<Value>, sqlx::Error> {
    let texte: Option<String> = sqlx::query_scalar(
        r#"SELECT jsonb_build_object('id', e.id, 'titre', e.titre, 'debut', e.date_heure_debut,
                  'image', e.image_couverture_url)::text
             FROM media_content.evenement e
            WHERE e.etat = 'publie' AND e.deleted_at IS NULL AND e.suivi = 'africalive'
              AND e.date_heure_debut <= NOW()
              AND COALESCE(e.date_heure_fin, e.date_heure_debut + INTERVAL '3 hours') > NOW()
            ORDER BY e.date_heure_debut DESC LIMIT 1"#,
    )
    .fetch_optional(pool)
    .await?;
    Ok(texte.and_then(|s| serde_json::from_str(&s).ok()))
}

pub struct Colonne {
    pub encarts: Vec<(String, bool, Value)>,
    pub choix: HashMap<String, Choix>,
}

/// Compose la colonne du jour pour un membre (ou un visiteur).
pub async fn composer(pool: &PgPool, membre: Option<Uuid>, envie: Option<&str>) -> Result<Colonne, sqlx::Error> {
    let jour = jour_utc();
    let mut contenus: HashMap<&'static str, Value> = HashMap::new();
    for t in &TIRABLES {
        if let Some(v) = du_jour(pool, t, jour).await? {
            contenus.insert(t.encart, v);
        }
    }
    let mut urgents: Vec<&str> = Vec::new();
    if let Some(v) = direct_en_cours(pool).await? {
        contenus.insert("direct", v);
        urgents.push("direct");
    }

    let mut choix: HashMap<String, Choix> = HashMap::new();
    if let Some(m) = membre {
        let lignes: Vec<(String, String, Option<NaiveDate>)> =
            sqlx::query_as("SELECT encart, mode, masque_le FROM social.encart_choix WHERE membre_id = $1")
                .bind(m)
                .fetch_all(pool)
                .await?;
        for (encart, mode, masque_le) in lignes {
            choix.insert(encart, Choix { mode, masque_aujourdhui: masque_le == Some(jour) });
        }

        // Le défi : un duel qui attend la réponse du membre le rend prioritaire.
        let duel_attend: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM social.duel_defi WHERE adversaire_id = $1 AND etat = 'attente')",
        )
        .bind(m)
        .fetch_one(pool)
        .await?;
        if duel_attend {
            urgents.push("defi");
        }
        contenus.insert("defi", serde_json::json!({ "duel_attend": duel_attend }));

        let demandes: i64 = sqlx::query_scalar(
            r#"SELECT COUNT(*) FROM social.demande_amitie
                WHERE destinataire_id = $1 AND statut = 'en_attente' AND deleted_at IS NULL"#,
        )
        .bind(m)
        .fetch_one(pool)
        .await?;
        let amis: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM social.amitie WHERE utilisateur_a_id = $1 OR utilisateur_b_id = $1",
        )
        .bind(m)
        .fetch_one(pool)
        .await?;
        let activites = activites_amis(pool, m).await?;
        contenus.insert("amis", serde_json::json!({ "demandes": demandes, "amis": amis, "activites": activites }));
        if proverbe_garde(pool, m, &contenus).await? {
            if let Some(Value::Object(o)) = contenus.get_mut("proverbe") {
                o.insert("garde".into(), Value::Bool(true));
            }
        }
    }

    let disponibles: Vec<&'static str> = ENCARTS.iter().copied().filter(|e| contenus.contains_key(e)).collect();
    let graine = format!("{jour}:{}", membre.map(|m| m.to_string()).unwrap_or_default());
    let encarts = choisir(&disponibles, &choix, &urgents, envie, &graine)
        .into_iter()
        .filter_map(|(e, epingle)| contenus.remove(e).map(|v| (e.to_string(), epingle, v)))
        .collect();
    Ok(Colonne { encarts, choix })
}

/// « Vos amis, maintenant » : ce que les amis ont fait depuis deux jours, le
/// plus récent d'abord (défi relevé, publication, proverbe). Seulement ce que
/// le membre peut voir : statut visible, publication publique ou aux amis.
const SQL_ACTIVITES_AMIS: &str = r#"
WITH amis AS (
  SELECT CASE WHEN utilisateur_a_id = $1 THEN utilisateur_b_id ELSE utilisateur_a_id END AS id
    FROM social.amitie WHERE utilisateur_a_id = $1 OR utilisateur_b_id = $1
), faits AS (
  (SELECT DISTINCT ON (a.auteur_id) a.auteur_id AS ami, 'defi' AS fait, a.created_at AS le, NULL::uuid AS cible
    FROM social.africanite a JOIN amis ON amis.id = a.auteur_id
   WHERE a.defi IS NOT NULL AND a.deleted_at IS NULL AND a.expire_at > NOW() AND a.traitement = 'prete'
   ORDER BY a.auteur_id, a.created_at DESC)
  UNION ALL
  (SELECT DISTINCT ON (p.auteur_id) p.auteur_id, 'publication', p.created_at, p.id
    FROM social.publication p JOIN amis ON amis.id = p.auteur_id
   WHERE p.etat = 'publiee' AND p.deleted_at IS NULL AND p.audience IN ('public', 'amis')
     AND p.created_at > NOW() - INTERVAL '2 days'
   ORDER BY p.auteur_id, p.created_at DESC)
  UNION ALL
  (SELECT DISTINCT ON (c.cree_par) c.cree_par, 'proverbe', c.created_at, c.id
    FROM culture.codimoi c JOIN amis ON amis.id = c.cree_par
   WHERE c.type = 'proverbe_adage' AND c.etat = 'publie' AND c.deleted_at IS NULL
     AND c.created_at > NOW() - INTERVAL '2 days'
   ORDER BY c.cree_par, c.created_at DESC)
)
SELECT jsonb_build_object('id', u.id, 'prenom', u.prenom, 'nom', u.nom, 'photo_url', u.photo_url,
                          'fait', f.fait, 'le', f.le, 'cible', f.cible)::text
  FROM faits f
  JOIN iam.utilisateur u ON u.id = f.ami AND u.deleted_at IS NULL AND u.etat = 'actif'
 WHERE NOT EXISTS (SELECT 1 FROM social.blocage b
                    WHERE (b.bloqueur_id = f.ami AND b.bloque_id = $1) OR (b.bloqueur_id = $1 AND b.bloque_id = f.ami))
 ORDER BY f.le DESC
 LIMIT 3
"#;

async fn activites_amis(pool: &PgPool, membre: Uuid) -> Result<Vec<Value>, sqlx::Error> {
    let lignes: Vec<String> = sqlx::query_scalar(SQL_ACTIVITES_AMIS).bind(membre).fetch_all(pool).await?;
    Ok(lignes.iter().filter_map(|s| serde_json::from_str(s).ok()).collect())
}

async fn proverbe_garde(pool: &PgPool, membre: Uuid, contenus: &HashMap<&'static str, Value>) -> Result<bool, sqlx::Error> {
    let Some(id) = contenus
        .get("proverbe")
        .and_then(|v| v.get("id"))
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
    else {
        return Ok(false);
    };
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM social.garde WHERE membre_id = $1 AND type_contenu = 'proverbe' AND contenu_id = $2)",
    )
    .bind(membre)
    .bind(id)
    .fetch_one(pool)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(mode: &str, masque: bool) -> Choix {
        Choix { mode: mode.into(), masque_aujourdhui: masque }
    }

    #[test]
    fn trois_plus_les_epingles() {
        let tous: Vec<&'static str> = ENCARTS.to_vec();
        let mut choix = HashMap::new();
        choix.insert("proverbe".to_string(), c("chaque_jour", false));
        choix.insert("idee".to_string(), c("chaque_jour", false));
        let r = choisir(&tous, &choix, &[], None, "2026-12-22:m");
        assert_eq!(r.len(), 5);
        assert!(r.contains(&("proverbe", true)) && r.contains(&("idee", true)));
    }

    #[test]
    fn masque_et_retire_ne_paraissent_pas() {
        let tous: Vec<&'static str> = ENCARTS.to_vec();
        let mut choix = HashMap::new();
        for e in ["defi", "direct", "mot", "vrai_ou_faux", "idee"] {
            choix.insert(e.to_string(), c("retire", false));
        }
        choix.insert("recette".to_string(), c("chaque_jour", true));
        let r = choisir(&tous, &choix, &["defi"], None, "g");
        let ids: Vec<_> = r.iter().map(|(e, _)| *e).collect();
        assert_eq!(ids, vec!["proverbe", "amis"]);
    }

    #[test]
    fn urgent_puis_envie_puis_jour() {
        let tous: Vec<&'static str> = ENCARTS.to_vec();
        let r = choisir(&tous, &HashMap::new(), &["direct"], Some("agir"), "g");
        let ids: Vec<_> = r.iter().map(|(e, _)| *e).collect();
        assert!(ids.contains(&"direct") && ids.contains(&"idee"));
        assert_eq!(r.len(), 3);
        // Même graine, même jour : même choix.
        assert_eq!(r, choisir(&tous, &HashMap::new(), &["direct"], Some("agir"), "g"));
    }
}
