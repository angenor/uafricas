//! Les questions d'engagement du fil (migration 104 ; dossier « Engager sur le
//! fil » du 27/12/2026).
//!
//! Le fil en pose une après vingt publications, puis au moins vingt entre deux.
//! Le tirage est PUR (`Tirage`, testé) :
//! 1. la carte à la une du jour passe la première ;
//! 2. sinon, une question qui répond à l'image qui précède ;
//! 3. sinon la suivante, les questions « qui touchent juste » d'abord ;
//! 4. jamais deux fois la même application dans une composition, jamais deux
//!    « mots à donner » de suite, et on change de format quand c'est possible.
//!
//! Ce qui se lit en base est dans `preparer` : ce que le membre a déjà vu,
//! les applications qu'il utilise, le profil qu'il a CHOISI (jamais deviné).

use std::collections::{HashMap, HashSet};

use chrono::{Datelike, NaiveDate};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::services::fil::Fiche;

/// Une question prête à être posée à CE lecteur.
#[derive(Clone, Debug, Default)]
pub struct Question {
    pub cle: String,
    pub application: String,
    pub format: String,
    pub sujets: Vec<String>,
    pub a_la_une: bool,
    pub donnee: Value,
}

// ── Images ──────────────────────────────────────────────────────────────────

/// Sujet d'image → mots qui le trahissent dans la carte (sans accents).
const IMAGES: [(&str, &[&str]); 21] = [
    ("marche", &["marche", "marches", "etal", "panier", "commercante", "boutique"]),
    ("famille", &["famille", "familles", "grand-mere", "grand-pere", "grands-parents", "ancetre", "ancetres", "album"]),
    ("aine", &["ancien", "anciens", "aine", "aines", "vieux", "sage", "doyen"]),
    ("ecole", &["ecole", "ecoles", "eleve", "eleves", "enfant", "enfants"]),
    ("plat", &["recette", "cuisine", "plat"]),
    ("monument", &["monument", "paysage", "parc", "chute", "chutes", "mosquee", "pyramide", "ile"]),
    ("objet", &["masque", "statuette", "tissu", "pagne", "objet", "poterie", "bijou"]),
    ("village", &["village", "villages", "case", "cases"]),
    ("danse", &["danse", "danses", "concert", "mariage", "fete", "tambour"]),
    ("groupe", &["camarades", "promotion", "equipe", "retrouvailles"]),
    ("depart", &["aeroport", "valise", "depart", "voyage", "exil"]),
    ("artisan", &["artisan", "artisans", "artisane", "forgeron", "tisserand", "potiere"]),
    ("rue", &["route", "coupure", "embouteillage", "inondation", "dechets", "queue"]),
    ("entraide", &["entraide", "solidarite", "benevoles", "tontine", "voisins"]),
    ("choc", &["rumeur", "fausse", "arnaque", "scandale"]),
    ("livre", &["livre", "livres", "etudiant", "etudiante", "bibliotheque", "roman"]),
    ("diplome", &["diplome", "diplomes", "universite", "prix", "laureat"]),
    ("invention", &["invention", "inventeur", "machine", "bricolage", "solaire"]),
    ("chanson", &["chanson", "chansons", "chanteur", "chanteuse", "clip", "musique"]),
    ("chantier", &["hopital", "chantier", "medecin", "infirmiere"]),
    ("tuto", &["tutoriel", "astuce", "fabriquer", "reparer"]),
];

/// Une nouvelle grave dans un message libre : aucune question à côté.
const GRAVES: [&str; 18] = [
    "deuil", "deces", "decede", "decedee", "mort", "morte", "morts", "funerailles", "obseques", "enterrement",
    "condoleances", "attentat", "massacre", "naufrage", "genocide", "tue", "tues", "repose en paix",
];

fn mots(texte: &str) -> HashSet<&str> {
    texte.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|m| !m.is_empty()).collect()
}

/// Les sujets de la carte qui précède : sa sorte d'abord, puis ses mots.
pub fn sujets_de(f: &Fiche) -> Vec<&'static str> {
    let mut s: Vec<&'static str> = match f.sorte {
        "plat" => vec!["plat"],
        "lieu" => vec!["monument"],
        "annonce" => vec!["marche"],
        "verite" => vec!["choc"],
        "pratique" => vec!["entraide"],
        "video" | "audio" => vec!["chanson"],
        "souvenir" => vec!["famille"],
        "document" => vec!["objet"],
        _ => Vec::new(),
    };
    let presents = mots(&f.texte);
    for (sujet, liste) in IMAGES {
        if !s.contains(&sujet) && liste.iter().any(|m| presents.contains(m)) {
            s.push(sujet);
        }
    }
    s
}

pub fn est_grave(f: &Fiche) -> bool {
    f.sensible.is_some() || {
        let presents = mots(&f.texte);
        GRAVES.iter().any(|g| if g.contains(' ') { f.texte.contains(g) } else { presents.contains(g) })
    }
}

// ── Tirage ──────────────────────────────────────────────────────────────────

/// Les questions d'une composition, dans l'ordre où `preparer` les a rangées.
#[derive(Clone, Debug, Default)]
pub struct Tirage {
    reste: Vec<Question>,
    applications: HashSet<String>,
    dernier_format: String,
}

impl Tirage {
    pub fn nouveau(questions: Vec<Question>) -> Self {
        Self { reste: questions, ..Self::default() }
    }

    pub fn est_vide(&self) -> bool {
        self.reste.is_empty()
    }

    /// `sujets` : ceux de la carte qui précède (`sujets_de`).
    pub fn suivante(&mut self, sujets: &[&str]) -> Option<Question> {
        let permise = |q: &Question| {
            !self.applications.contains(&q.application) && !(q.format == "mot" && self.dernier_format == "mot")
        };
        let change = |q: &Question| q.format != self.dernier_format;
        let touche = |q: &Question| q.sujets.iter().any(|s| sujets.contains(&s.as_str()));
        let i = self
            .reste
            .iter()
            .position(|q| permise(q) && q.a_la_une)
            .or_else(|| self.reste.iter().position(|q| permise(q) && touche(q)))
            .or_else(|| self.reste.iter().position(|q| permise(q) && change(q)))
            .or_else(|| self.reste.iter().position(permise))?;
        let q = self.reste.remove(i);
        // La demande de profil n'est d'aucune application.
        if !q.application.is_empty() {
            self.applications.insert(q.application.clone());
        }
        self.dernier_format = q.format.clone();
        Some(q)
    }
}

/// Jour du mois de fil (1 à 28). Le rang 1 est un lundi.
pub fn rang_du_mois(jour: NaiveDate) -> i16 {
    // 1970-01-05 était un lundi.
    let lundi = NaiveDate::from_ymd_opt(1970, 1, 5).unwrap_or_default();
    (jour - lundi).num_days().rem_euclid(28) as i16 + 1
}

/// Remplace chaque `{compte}` ; `None` si l'un d'eux est inconnu ou à zéro.
fn chiffrer(t: &str, comptes: &HashMap<String, i64>) -> Option<String> {
    let mut sortie = String::with_capacity(t.len());
    let mut reste = t;
    while let Some(i) = reste.find('{') {
        let fin = i + reste[i..].find('}')?;
        let n = *comptes.get(&reste[i + 1..fin])?;
        if n <= 0 {
            return None;
        }
        sortie.push_str(&reste[..i]);
        sortie.push_str(&n.to_string());
        reste = &reste[fin + 1..];
    }
    sortie.push_str(reste);
    Some(sortie)
}

// ── Lecture ─────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct Ligne {
    cle: String,
    application: String,
    format: String,
    pour_tous: Option<String>,
    continent: Option<String>,
    diaspora: Option<String>,
    afrodescendant: Option<String>,
    reponses: Value,
    bouton: String,
    lien: String,
    recherche: Option<String>,
    sujets: Vec<String>,
    forte: bool,
    rang_mois: Option<i16>,
    journee: Option<String>,
    journee_nom: Option<String>,
}

const SQL_COMPTES: &str = "
SELECT 'langues_danger' AS nom, COUNT(*) AS n FROM afrolang.langue WHERE transmission = 1
UNION ALL SELECT 'sujets_afro', COUNT(*) FROM governance.factcheck WHERE origine = 'africans' AND portee = 'afrodescendants' AND etat = 'publie' AND deleted_at IS NULL
UNION ALL SELECT 'facultes', COUNT(*) FROM exchange.faculte WHERE statut = 'active' AND deleted_at IS NULL
UNION ALL SELECT 'centres', COUNT(DISTINCT LOWER(btrim(ville))) FROM culture.centre_culturel WHERE actif
UNION ALL SELECT 'the_producteurs', COUNT(*) FROM marketplace.filiere_pays p JOIN marketplace.filiere f ON f.id = p.filiere_id WHERE f.slug = 'the'
UNION ALL SELECT 'the_acheteurs', COUNT(*) FROM marketplace.importation_pays p JOIN marketplace.filiere f ON f.id = p.filiere_id WHERE f.slug = 'the'
UNION ALL SELECT 'alliances', COALESCE(MAX(libelle::int), 0) FROM social.question_fil_liste WHERE recherche = 'alliances'
UNION ALL SELECT CASE recherche WHEN 'expertise' THEN 'expertises' WHEN 'defi' THEN 'defis' WHEN 'theme' THEN 'themes'
                               WHEN 'memoire' THEN 'lieux_memoire' WHEN 'sujet_humantech' THEN 'sujets_humantech' ELSE recherche END, COUNT(*)
            FROM social.question_fil_liste WHERE recherche IN ('expertise', 'defi', 'theme', 'memoire', 'sujet_humantech') GROUP BY recherche
";

/// Applications sans premier contenu : leurs questions attendent (dossier,
/// « Avant le lancement »).
const SQL_VIDES: &str = "
SELECT a FROM (VALUES
  ('librafrica', EXISTS (SELECT 1 FROM media_content.livre WHERE etat = 'publie' AND deleted_at IS NULL)),
  ('muniversa', EXISTS (SELECT 1 FROM media_content.mooc WHERE etat IN ('publie', 'en_cours') AND deleted_at IS NULL)),
  ('vidafrica', EXISTS (SELECT 1 FROM media_content.video WHERE etat = 'publie' AND deleted_at IS NULL)),
  ('africans_international', EXISTS (SELECT 1 FROM innovation.africantive WHERE etat = 'publie' AND deleted_at IS NULL)),
  ('afroculture', EXISTS (SELECT 1 FROM culture.centre_culturel WHERE actif))
) v(a, ouverte) WHERE NOT ouverte";

/// Applications où le membre a déjà fait quelque chose : on ne l'y invite plus.
const SQL_UTILISEES: &str = "
SELECT a FROM (VALUES
  ('afrolang', EXISTS (SELECT 1 FROM afrolang.espace_liste WHERE utilisateur_id = $1) OR EXISTS (SELECT 1 FROM afrolang.mot_lexique WHERE auteur_id = $1)),
  ('codimoi', EXISTS (SELECT 1 FROM culture.codimoi WHERE cree_par = $1 AND deleted_at IS NULL)),
  ('afroculture', EXISTS (SELECT 1 FROM culture.programmation_inscription WHERE utilisateur_id = $1)),
  ('rootstree', EXISTS (SELECT 1 FROM arbre_genealogique.arbres WHERE utilisateur_id = $1 AND deleted_at IS NULL)),
  ('africonnect', EXISTS (SELECT 1 FROM retrouve_amis.avis_recherche WHERE auteur_id = $1 AND deleted_at IS NULL)),
  ('afripulse', EXISTS (SELECT 1 FROM country_profile.afripulse_contribution WHERE utilisateur_id = $1)),
  ('afrozmarket', EXISTS (SELECT 1 FROM marketplace.annonce WHERE cree_par = $1 AND deleted_at IS NULL)),
  ('diapertise', EXISTS (SELECT 1 FROM iam.expertise WHERE utilisateur_id = $1 AND deleted_at IS NULL)),
  ('factcheck', EXISTS (SELECT 1 FROM governance.factcheck_partie WHERE membre_id = $1)),
  ('ideaforces', EXISTS (SELECT 1 FROM governance.idea_force WHERE cree_par = $1 AND deleted_at IS NULL)),
  ('goodways', EXISTS (SELECT 1 FROM governance.bad_habit WHERE cree_par = $1 AND type_pratique = 'bonne' AND deleted_at IS NULL)),
  ('africalive', EXISTS (SELECT 1 FROM media_content.evenement WHERE cree_par = $1 AND deleted_at IS NULL) OR EXISTS (SELECT 1 FROM media_content.video_africalive WHERE auteur_id = $1 AND deleted_at IS NULL)),
  ('humantech', EXISTS (SELECT 1 FROM iam.demande_biblio_humaine WHERE utilisateur_id = $1 AND deleted_at IS NULL)),
  ('librafrica', EXISTS (SELECT 1 FROM media_content.livre WHERE cree_par = $1 AND deleted_at IS NULL)),
  ('muniversa', EXISTS (SELECT 1 FROM media_content.mooc_inscription WHERE utilisateur_id = $1)),
  ('africans_international', EXISTS (SELECT 1 FROM innovation.africantive WHERE cree_par = $1 AND deleted_at IS NULL)),
  ('vidafrica', EXISTS (SELECT 1 FROM media_content.video WHERE cree_par = $1 AND deleted_at IS NULL))
) v(a, utilisee) WHERE utilisee";

/// Écartées d'elles-mêmes : un mois après la première vue, au moins cent
/// lecteurs, et moins de deux sur cent ont répondu ou ouvert la page.
const SQL_FAIBLES: &str = "
SELECT cle FROM social.question_fil_vue GROUP BY cle
HAVING COUNT(*) >= 100 AND MIN(vue_le) < NOW() - INTERVAL '30 days'
   AND COUNT(*) FILTER (WHERE repondue_le IS NOT NULL OR ouverte_le IS NOT NULL) * 50 < COUNT(*)";

/// Les profils choisis pour les questions ; à défaut, le lien avec l'Afrique
/// que le membre a lui-même déclaré dans son profil. `None` = rien dit encore.
pub async fn profils(pool: &PgPool, uid: Uuid) -> Result<Option<Vec<String>>, sqlx::Error> {
    if let Some(p) = sqlx::query_scalar::<_, Vec<String>>("SELECT profils FROM social.question_fil_profil WHERE utilisateur_id = $1 AND profils IS NOT NULL")
        .bind(uid)
        .fetch_optional(pool)
        .await?
    {
        return Ok(Some(p));
    }
    let lien: Option<String> =
        sqlx::query_scalar("SELECT lien_afrique::text FROM iam.utilisateur WHERE id = $1").bind(uid).fetch_optional(pool).await?.flatten();
    Ok(match lien.as_deref() {
        Some("resident_afrique") => Some(vec!["continent".into()]),
        Some("diaspora") => Some(vec!["diaspora".into()]),
        Some("afrodescendant") => Some(vec!["afrodescendant".into()]),
        Some(_) => Some(Vec::new()),
        None => None,
    })
}

/// Les questions que ce lecteur peut recevoir, dans l'ordre du tirage. Une
/// panne ici ne casse pas le fil : il part sans question.
pub async fn preparer(pool: &PgPool, lecteur: Option<Uuid>, jour: NaiveDate) -> Vec<Question> {
    match lire(pool, lecteur, jour).await {
        Ok(q) => q,
        Err(e) => {
            log::error!("Fil : questions illisibles : {e}");
            Vec::new()
        }
    }
}

async fn lire(pool: &PgPool, lecteur: Option<Uuid>, jour: NaiveDate) -> Result<Vec<Question>, sqlx::Error> {
    let comptes: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(SQL_COMPTES).fetch_all(pool).await?.into_iter().collect();
    let vides: HashSet<String> = sqlx::query_scalar(SQL_VIDES).fetch_all(pool).await?.into_iter().collect();
    let faibles: HashSet<String> = sqlx::query_scalar(SQL_FAIBLES).fetch_all(pool).await?.into_iter().collect();
    let (mut utilisees, mut ecartees, mut choisis, mut demander) = (HashSet::new(), HashSet::new(), None, false);
    if let Some(uid) = lecteur {
        utilisees = sqlx::query_scalar::<_, String>(SQL_UTILISEES).bind(uid).fetch_all(pool).await?.into_iter().collect();
        // « Moins de questions comme celle-ci » : l'application se tait 90 jours.
        // Une question vue dans l'heure compte dans la même visite.
        ecartees = sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT q.application FROM social.question_fil_vue v JOIN social.question_fil q USING (cle)
              WHERE v.utilisateur_id = $1
                AND ((v.moins AND v.vue_le > NOW() - INTERVAL '90 days') OR v.vue_le > NOW() - INTERVAL '1 hour')",
        )
        .bind(uid)
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();
        choisis = profils(pool, uid).await?;
        // Demandé, sans réponse : on laisse passer une semaine.
        demander = choisis.is_none()
            && !sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (SELECT 1 FROM social.question_fil_profil WHERE utilisateur_id = $1 AND demande_le > NOW() - INTERVAL '7 days')",
            )
            .bind(uid)
            .fetch_one(pool)
            .await?;
    }
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT cle, application, format, pour_tous, continent, diaspora, afrodescendant, reponses, bouton, lien, recherche,
                sujets, forte, rang_mois, journee::text AS journee, journee_nom
           FROM social.question_fil q
          WHERE actif AND NOT EXISTS (SELECT 1 FROM social.question_fil_vue v WHERE v.cle = q.cle AND v.utilisateur_id = $1)",
    )
    .bind(lecteur)
    .fetch_all(pool)
    .await?;

    let date = format!("{:02}-{:02}", jour.month(), jour.day());
    let grand_jour = lignes.iter().any(|l| l.journee.as_deref() == Some(date.as_str()));
    let rang = rang_du_mois(jour);
    let graine = format!("{}|{jour}", lecteur.map(|u| u.to_string()).unwrap_or_default());
    let mut rangees: Vec<(bool, [u8; 32], Question)> = Vec::new();
    for l in lignes {
        if l.journee.as_deref().is_some_and(|j| j != date)
            || vides.contains(&l.application)
            || faibles.contains(&l.cle)
            || ecartees.contains(&l.application)
            || (l.format == "inviter" && utilisees.contains(&l.application))
            // Un visiteur n'a ni voix ni publication : le vote et le mot
            // demandent un compte, on ne les lui montre pas pour les refuser.
            || (lecteur.is_none() && matches!(l.format.as_str(), "voter" | "mot"))
        {
            continue;
        }
        let empreinte: [u8; 32] = Sha256::digest(format!("{graine}|{}", l.cle).as_bytes()).into();
        let version = l.pour_tous.clone().or_else(|| {
            // Deux profils : l'un ou l'autre, selon la question.
            let v: Vec<&String> = choisis
                .iter()
                .flatten()
                .filter_map(|p| match p.as_str() {
                    "continent" => l.continent.as_ref(),
                    "diaspora" => l.diaspora.as_ref(),
                    _ => l.afrodescendant.as_ref(),
                })
                .collect();
            (!v.is_empty()).then(|| v[usize::from(empreinte[0]) % v.len()].clone())
        });
        let Some(question) = version.and_then(|v| chiffrer(&v, &comptes)) else { continue };
        let Some(bouton) = chiffrer(&l.bouton, &comptes) else { continue };
        let a_la_une = l.journee.is_some() || (!grand_jour && l.rang_mois == Some(rang));
        let donnee = json!({
            "cle": l.cle, "format": l.format, "application": l.application, "question": question,
            "reponses": l.reponses, "bouton": bouton, "lien": l.lien, "recherche": l.recherche, "journee": l.journee_nom,
        });
        rangees.push((!l.forte, empreinte, Question { cle: l.cle, application: l.application, format: l.format, sujets: l.sujets, a_la_une, donnee }));
    }
    // Un tiers des places aux questions fortes en tête, le reste au hasard du jour.
    rangees.sort_by(|a, b| (a.0 && a.1[1] % 3 == 0, a.1).cmp(&(b.0 && b.1[1] % 3 == 0, b.1)));
    let mut questions: Vec<Question> = rangees.into_iter().map(|r| r.2).collect();
    // Un membre qui n'a encore rien dit : la première carte lui demande son profil.
    if demander {
        questions.insert(0, Question {
            cle: "profil".into(),
            format: "profil".into(),
            a_la_une: true,
            donnee: json!({ "cle": "profil", "format": "profil" }),
            ..Question::default()
        });
    }
    Ok(questions)
}

// ── Vérifier ────────────────────────────────────────────────────────────────

#[derive(serde::Serialize, sqlx::FromRow)]
pub struct Trouvaille {
    pub libelle: String,
    pub lien: String,
}

/// Recherches par pays : le terme est un nom de pays.
fn par_pays(recherche: &str) -> bool {
    recherche.ends_with("_pays") || recherche == "production"
}

/// Ce qui, absent, s'ajoute au compte des manques. Jamais une école ni un pays.
fn se_compte(recherche: &str) -> bool {
    !par_pays(recherche) && !matches!(recherche, "ecole" | "langue_danger" | "peuple" | "memoire")
}

/// Le contenu cherché : `(sql, lien)`. `$1` = motif (expression régulière) déjà normalisé, ou
/// l'identifiant du pays. Quatre lignes montrées, le total à part.
fn sql_de(recherche: &str) -> Option<&'static str> {
    Some(match recherche {
        "langue" => "SELECT DISTINCT ON (l.code) l.nom AS libelle, '/afrolang#/langue/' || l.code AS lien, (social.norme_recherche(n.nom) = $2) AS exact
                       FROM afrolang.nom_langue n JOIN afrolang.langue l ON l.code = n.code WHERE social.norme_recherche(n.nom) ~ $1 ORDER BY l.code, exact DESC",
        "langue_danger" => "SELECT DISTINCT ON (l.code) l.nom AS libelle, '/afrolang#/langue/' || l.code AS lien, (social.norme_recherche(n.nom) = $2) AS exact
                       FROM afrolang.nom_langue n JOIN afrolang.langue l ON l.code = n.code WHERE l.transmission = 1 AND social.norme_recherche(n.nom) ~ $1 ORDER BY l.code, exact DESC",
        "proverbe" => "SELECT LEFT(contenu, 140) AS libelle, '/codi-moi?s=' || id AS lien, FALSE AS exact
                         FROM culture.codimoi WHERE etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(contenu) ~ $1",
        "centre" => "SELECT nom || ', ' || COALESCE(ville, '') AS libelle, '/centres/' || id AS lien, FALSE AS exact
                       FROM culture.centre_culturel WHERE actif AND social.norme_recherche(COALESCE(ville, '')) ~ $1",
        // Une école est un indice sur une personne : on dit combien d'avis PUBLICS la citent, jamais lesquels.
        "ecole" => "SELECT '' AS libelle, '/retrouve-amis' AS lien, FALSE AS exact FROM retrouve_amis.avis_recherche
                     WHERE est_public AND etat = 'actif' AND deleted_at IS NULL
                       AND social.norme_recherche(COALESCE(ecole, '') || ' ' || COALESCE(ecole_rencontre, '')) ~ $1",
        "acheteur" => "SELECT f.nom || ' : ' || string_agg(p.nom, ', ' ORDER BY i.valeur_musd DESC NULLS LAST) AS libelle, '/marche-africain/filieres/' || f.slug AS lien, FALSE AS exact
                         FROM marketplace.filiere f JOIN LATERAL (SELECT pays_id, valeur_musd FROM marketplace.importation_pays WHERE filiere_id = f.id ORDER BY valeur_musd DESC NULLS LAST LIMIT 5) i ON TRUE
                         JOIN shared.pays p ON p.id = i.pays_id WHERE social.norme_recherche(f.nom) ~ $1 GROUP BY f.id, f.nom, f.slug",
        "annonce" => "SELECT titre AS libelle, '/marche-africain/' || id AS lien, FALSE AS exact FROM marketplace.annonce
                       WHERE etat = 'publiee' AND deleted_at IS NULL AND (expire_at IS NULL OR expire_at > NOW()) AND social.norme_recherche(titre) ~ $1",
        "expert_ville" => "SELECT COALESCE(e.metier, e.domaine_autre, '') || ', ' || COALESCE(e.ville, '') AS libelle, '/afrodiapertise/expert/' || e.utilisateur_id AS lien, FALSE AS exact
                             FROM iam.expertise e WHERE e.statut = 'valide' AND e.deleted_at IS NULL
                              AND social.norme_recherche(COALESCE(e.ville, '') || ' ' || COALESCE(e.origine, '')) ~ $1",
        // L'affirmation seule : le verdict ne sort jamais avant la réponse.
        "factcheck" => "SELECT contenu AS libelle, '/universite/gouvernance/factcheck?vue=liste' AS lien, FALSE AS exact FROM governance.factcheck
                         WHERE origine = 'africans' AND etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(contenu) ~ $1",
        "idee" => "SELECT titre AS libelle, '/universite/gouvernance/ideaforces/idee/' || id AS lien, FALSE AS exact FROM governance.idea_force
                    WHERE etat = 'publie' AND cachee_par IS NULL AND deleted_at IS NULL AND social.norme_recherche(titre) ~ $1",
        "video_africalive" => "SELECT titre AS libelle, '/evenements/videos/' || id AS lien, FALSE AS exact FROM media_content.video_africalive
                                WHERE etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(description, '')) ~ $1",
        "livre" => "SELECT titre || COALESCE(', ' || NULLIF(info_auteur, ''), '') AS libelle, '/bibliotheque/numerique' AS lien, FALSE AS exact FROM media_content.livre
                     WHERE etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(info_auteur, '') || ' ' || COALESCE(description, '')) ~ $1",
        "faculte" => "SELECT titre AS libelle, '/universite/facultes/' || id AS lien, FALSE AS exact FROM exchange.faculte
                       WHERE statut = 'active' AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(array_to_string(domaines_etudes, ' '), '')) ~ $1",
        "formation" => "SELECT titre AS libelle, '/universite/formations/' || id AS lien, FALSE AS exact FROM media_content.mooc
                         WHERE etat IN ('publie', 'en_cours') AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(description, '')) ~ $1",
        "initiative" => "SELECT titre AS libelle, '/africantives/' || id AS lien, FALSE AS exact FROM innovation.africantive
                          WHERE etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(description, '')) ~ $1",
        "video" => "SELECT titre AS libelle, '/vidafrica/' || slug AS lien, FALSE AS exact FROM media_content.video
                     WHERE etat = 'publie' AND deleted_at IS NULL AND social.norme_recherche(titre || ' ' || COALESCE(auteur_reel, '')) ~ $1",
        "video_langue" => "SELECT v.titre AS libelle, '/vidafrica/' || v.slug AS lien, FALSE AS exact FROM media_content.video v
                            WHERE v.etat = 'publie' AND v.deleted_at IS NULL AND (
                                -- Le formulaire écrit le nom de la langue, les seeds son code ISO.
                                social.norme_recherche(CASE v.langue_originale WHEN 'fr' THEN 'francais' WHEN 'en' THEN 'anglais' WHEN 'ar' THEN 'arabe'
                                  WHEN 'pt' THEN 'portugais' WHEN 'sw' THEN 'swahili' WHEN 'wo' THEN 'wolof' WHEN 'ha' THEN 'haoussa' WHEN 'am' THEN 'amharique'
                                  WHEN 'zu' THEN 'zoulou' WHEN 'ln' THEN 'lingala' WHEN 'bm' THEN 'bambara' WHEN 'yo' THEN 'yoruba' WHEN 'ff' THEN 'peul'
                                  ELSE COALESCE(v.langue_originale, '') END) ~ $1
                                OR EXISTS (SELECT 1 FROM media_content.piste_sous_titre s WHERE s.video_id = v.id AND s.etat = 'publie'
                                             AND s.deleted_at IS NULL AND social.norme_recherche(s.langue::text) ~ $1))",
        "lieu" => "SELECT libelle, lien, FALSE AS exact FROM social.question_fil_liste WHERE recherche = 'lieu' AND norme ~ $1
                   UNION ALL
                   SELECT s.nom || ', ' || p.nom, '/afripulse/pays/' || LOWER(p.code_iso2), FALSE FROM country_profile.site_touristique s
                     JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
                    WHERE s.deleted_at IS NULL AND NOT s.suspendu AND social.norme_recherche(s.nom || ' ' || COALESCE(s.ville, '')) ~ $1
                      AND NOT EXISTS (SELECT 1 FROM social.question_fil_liste l WHERE l.recherche = 'lieu' AND l.norme LIKE social.norme_recherche(s.nom) || '%')",
        // Par pays.
        "codimoi_pays" => "SELECT LEFT(contenu, 140) AS libelle, '/codi-moi?s=' || id AS lien, FALSE AS exact FROM culture.codimoi WHERE etat = 'publie' AND deleted_at IS NULL AND pays_id = $1",
        "production" => "SELECT f.nom AS libelle, '/marche-africain/filieres/' || f.slug AS lien, FALSE AS exact FROM marketplace.filiere_pays x JOIN marketplace.filiere f ON f.id = x.filiere_id WHERE x.pays_id = $1 ORDER BY x.rang",
        "factcheck_pays" => "SELECT f.contenu AS libelle, '/universite/gouvernance/factcheck?vue=pays&pays=' || LOWER(p.code_iso2) AS lien, FALSE AS exact FROM governance.factcheck f JOIN shared.pays p ON p.id = $1
                              WHERE f.origine = 'africans' AND f.etat = 'publie' AND f.deleted_at IS NULL AND LOWER(p.code_iso2) = ANY(SELECT LOWER(x) FROM unnest(f.pays_iso) x)",
        "idee_pays" => "SELECT titre AS libelle, '/universite/gouvernance/ideaforces/idee/' || id AS lien, FALSE AS exact FROM governance.idea_force WHERE etat = 'publie' AND cachee_par IS NULL AND deleted_at IS NULL AND pays_id = $1",
        "goodways_pays" => "SELECT titre AS libelle, '/universite/gouvernance/goodways?pratique=' || COALESCE(code, id::text) AS lien, FALSE AS exact FROM governance.bad_habit WHERE type_pratique = 'bonne' AND etat = 'publie' AND deleted_at IS NULL AND pays_id = $1",
        "humantech_pays" => "SELECT COALESCE(NULLIF(d.fonction, ''), 'Bibliothèque vivante') AS libelle, '/bibliotheque/humaine/personne/' || d.utilisateur_id AS lien, FALSE AS exact
                               FROM iam.demande_biblio_humaine d WHERE d.statut = 'valide' AND d.deleted_at IS NULL AND d.pays_origine_id = $1",
        "faculte_pays" => "SELECT f.titre || ', ' || e.nom AS libelle, '/universite/facultes/' || f.id AS lien, FALSE AS exact FROM exchange.faculte f JOIN exchange.ecole_partenaire e ON e.id = f.ecole_partenaire_id
                            WHERE f.statut = 'active' AND f.deleted_at IS NULL AND e.pays_id = $1",
        "initiative_pays" => "SELECT titre AS libelle, '/africantives/' || id AS lien, FALSE AS exact FROM innovation.africantive WHERE etat = 'publie' AND deleted_at IS NULL AND pays_id = $1",
        _ => return None,
    })
}

/// Un terme tapé par un membre, rendu littéral dans une expression régulière.
fn echapper(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        if !c.is_alphanumeric() && !c.is_whitespace() {
            s.push('\\');
        }
        s.push(c);
    }
    s
}

pub struct Verification {
    pub total: i64,
    pub trouvailles: Vec<Trouvaille>,
}

/// Cherche ce que le lecteur a tapé dans l'application, sans quitter le fil.
/// `compter` : ce qui manque s'ajoute aux manques, sans dire qui cherchait.
pub async fn verifier(pool: &PgPool, recherche: &str, terme: &str, compter: bool) -> Result<Verification, ApiErreur> {
    let terme: String = terme.trim().chars().take(80).collect();
    if terme.chars().count() < 2 {
        return Err(ApiErreur::Validation("Tapez au moins deux lettres".into()));
    }
    let norme: String = sqlx::query_scalar("SELECT social.norme_recherche($1)").bind(&terme).fetch_one(pool).await?;
    let norme = norme.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let echappe = echapper(&norme);
    if norme.is_empty() {
        return Err(ApiErreur::Validation("Tapez au moins deux lettres".into()));
    }
    // En début de mot : « eau » trouve « L'eau potable », pas « réseau » ;
    // « mali » ne trouve pas « Somalie ».
    let motif = format!("\\m{echappe}");
    let base = sql_de(recherche).unwrap_or(
        "SELECT libelle, lien, (norme = $2) AS exact FROM social.question_fil_liste WHERE recherche = $3 AND norme ~ $1",
    );
    let tri = if recherche == "production" { "" } else { "ORDER BY exact DESC, LENGTH(libelle), libelle" };
    let enveloppe = |t: &str| format!("SELECT libelle, lien FROM ({base}) x {t} LIMIT 4");
    let total_sql = format!("SELECT COUNT(*) FROM ({base}) x");
    let (total, trouvailles) = if par_pays(recherche) {
        let pays: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM shared.pays WHERE social.norme_recherche(nom) ~ $1 ORDER BY LENGTH(nom) LIMIT 1",
        )
        .bind(format!("^{echappe}"))
        .fetch_optional(pool)
        .await?;
        let Some(pays) = pays else {
            return Err(ApiErreur::Validation("Ce pays n'a pas été reconnu".into()));
        };
        (
            sqlx::query_scalar(&total_sql).bind(pays).fetch_one(pool).await?,
            sqlx::query_as::<_, Trouvaille>(&enveloppe(tri)).bind(pays).fetch_all(pool).await?,
        )
    } else {
        // PostgreSQL refuse un paramètre lié que la requête n'emploie pas.
        let (deux, trois) = (base.contains("$2"), base.contains("$3"));
        let sql = enveloppe(tri);
        let mut a = sqlx::query_scalar::<_, i64>(&total_sql).bind(&motif);
        let mut b = sqlx::query_as::<_, Trouvaille>(&sql).bind(&motif);
        if deux {
            (a, b) = (a.bind(&norme), b.bind(&norme));
        }
        if trois {
            (a, b) = (a.bind(recherche), b.bind(recherche));
        }
        (a.fetch_one(pool).await?, b.fetch_all(pool).await?)
    };
    if total == 0 && compter && se_compte(recherche) {
        sqlx::query(
            "INSERT INTO social.question_fil_manque (recherche, terme_norme, terme) VALUES ($1, LEFT($2, 80), $3)
             ON CONFLICT (recherche, terme_norme) DO UPDATE SET nombre = question_fil_manque.nombre + 1, dernier_le = NOW()",
        )
        .bind(recherche)
        .bind(&norme)
        .bind(&terme)
        .execute(pool)
        .await?;
    }
    Ok(Verification { total, trouvailles })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::fil::normaliser;
    use chrono::Utc;

    fn fiche(sorte: &'static str, texte: &str) -> Fiche {
        Fiche {
            cle: "f".into(), genre: "publication", sorte, application: "africans", auteur: None, pays: vec![], langues: vec![],
            publie_le: Utc::now(), fin: None, direct: false, sensible: None, partage_par_ami: None, ajout: None, cible: None,
            texte: normaliser(texte), donnee: Value::Null,
        }
    }

    fn q(application: &str, format: &str) -> Question {
        Question { cle: format!("{application}-{format}"), application: application.into(), format: format.into(), ..Question::default() }
    }

    #[test]
    fn jamais_deux_fois_la_meme_application_ni_deux_mots_de_suite() {
        let mut t = Tirage::nouveau(vec![q("a", "mot"), q("b", "mot"), q("a", "voter"), q("c", "voter"), q("d", "mot")]);
        let f = fiche("message", "bonjour");
        let suite: Vec<Question> = std::iter::from_fn(|| t.suivante(&sujets_de(&f))).collect();
        let cles: Vec<&str> = suite.iter().map(|x| x.cle.as_str()).collect();
        assert_eq!(cles, ["a-mot", "c-voter", "b-mot"], "« d » est un mot après un mot, « a » est déjà passée");
    }

    #[test]
    fn la_une_puis_l_image_passent_devant() {
        let mut marche = q("m", "inviter");
        marche.sujets = vec!["marche".into()];
        let mut une = q("u", "inviter");
        une.a_la_une = true;
        let mut t = Tirage::nouveau(vec![q("a", "voter"), marche, une]);
        let f = fiche("message", "Au marché de Bouaké ce matin");
        let s = sujets_de(&f);
        assert_eq!(t.suivante(&s).unwrap().application, "u");
        assert_eq!(t.suivante(&s).unwrap().application, "m");
        assert_eq!(t.suivante(&s).unwrap().application, "a");
        assert!(t.suivante(&s).is_none());
    }

    #[test]
    fn une_nouvelle_grave_se_reconnait_au_mot_entier() {
        assert!(est_grave(&fiche("message", "Le décès de notre tante nous attriste")));
        assert!(est_grave(&fiche("message", "Repose en paix, mon frère")));
        assert!(!est_grave(&fiche("message", "Le statut de la mortadelle")));
    }

    #[test]
    fn un_chiffre_absent_ou_nul_retire_la_question() {
        let c = HashMap::from([("langues_danger".to_string(), 81), ("centres".to_string(), 0)]);
        assert_eq!(chiffrer("{langues_danger} langues sont en danger.", &c).as_deref(), Some("81 langues sont en danger."));
        assert!(chiffrer("{centres} villes", &c).is_none());
        assert!(chiffrer("{inconnu} villes", &c).is_none());
        assert_eq!(chiffrer("Sans chiffre", &c).as_deref(), Some("Sans chiffre"));
    }

    #[test]
    fn un_terme_tape_reste_litteral() {
        assert_eq!(echapper("a.b(c"), "a\\.b\\(c");
        assert_eq!(echapper("thé vert"), "thé vert");
    }

    #[test]
    fn le_rang_un_tombe_un_lundi() {
        for n in 0..60 {
            let j = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap() + chrono::Duration::days(n);
            assert_eq!((rang_du_mois(j) - 1) % 7, j.weekday().num_days_from_monday() as i16);
        }
    }
}
