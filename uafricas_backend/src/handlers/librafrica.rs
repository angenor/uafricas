//! Librafrica (migration 105) : le classement, la bibliothèque avec sa
//! recherche, la fiche. Lecture publique, titres en ligne seulement : un titre
//! relevé que son auteur n'a pas proposé n'existe pas pour ces routes.

use std::collections::{HashMap, HashSet};

use actix_web::{web, HttpResponse};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::services::librafrica::{chercher, mots_communs, passage, plat, racine, termes, Champ};
use crate::ApiResponse;

const PAR_PAGE: usize = 120;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ── Le classement ───────────────────────────────────────────────────────────

#[derive(Serialize, FromRow)]
struct Rayon { cle: String, nom: String }
#[derive(Serialize, FromRow)]
struct Famille { cle: String, rayon: String, nom: String }
#[derive(Serialize, FromRow)]
struct TypeTitre {
    cle: String, nom: String, famille: String, feminin: bool,
    fond: String, encre: String, carte: String, accent: String,
}
#[derive(Serialize, FromRow)]
struct Domaine { cle: String, nom: String }
#[derive(Serialize, FromRow)]
struct Metier { cle: String, nom: String, ligne_par_defaut: Option<String> }
#[derive(Serialize, FromRow)]
struct Territoire { code: String, nom: String, region: String, titres: i64 }

#[derive(Serialize)]
struct Classement {
    rayons: Vec<Rayon>,
    familles: Vec<Famille>,
    types: Vec<TypeTitre>,
    domaines: Vec<Domaine>,
    metiers: Vec<Metier>,
    territoires: Vec<Territoire>,
}

/// `GET /api/librafrica/classement`
pub async fn classement(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    Ok(ok(Classement {
        rayons: sqlx::query_as("SELECT cle, nom FROM media_content.librafrica_rayon ORDER BY ordre").fetch_all(p).await?,
        familles: sqlx::query_as("SELECT cle, rayon, nom FROM media_content.librafrica_famille ORDER BY ordre").fetch_all(p).await?,
        types: sqlx::query_as(
            "SELECT cle, nom, famille, feminin, fond::TEXT, encre::TEXT, carte::TEXT, accent::TEXT
               FROM media_content.librafrica_type ORDER BY ordre",
        ).fetch_all(p).await?,
        domaines: sqlx::query_as("SELECT cle, nom FROM media_content.librafrica_domaine ORDER BY ordre").fetch_all(p).await?,
        metiers: sqlx::query_as("SELECT cle, nom, ligne_par_defaut FROM media_content.librafrica_metier ORDER BY ordre").fetch_all(p).await?,
        territoires: sqlx::query_as(
            "SELECT t.code::TEXT, t.nom, t.region, COUNT(l.id) AS titres
               FROM media_content.librafrica_territoire t
               LEFT JOIN media_content.livre_territoire lt ON lt.code = t.code
               LEFT JOIN media_content.livre l ON l.id = lt.livre_id AND l.etat = 'publie' AND l.deleted_at IS NULL
              GROUP BY t.code ORDER BY t.ordre",
        ).fetch_all(p).await?,
    }))
}

// ── Les titres ──────────────────────────────────────────────────────────────

/// `info_auteur` est une présentation, pas un nom : pour un dépôt sans auteurs
/// saisis, l'auteur est le membre qui l'a proposé.
const TITRE_SQL: &str = "
SELECT l.id, l.slug, l.cote, l.titre, l.titre_court,
       COALESCE(l.auteurs,
                CASE WHEN l.origine = 'auteur' THEN btrim(concat_ws(' ', u.prenom, u.nom))
                     WHEN char_length(l.info_auteur) <= 80 THEN NULLIF(btrim(l.info_auteur), '') END) AS auteurs,
       COALESCE(l.annee::INTEGER, EXTRACT(YEAR FROM l.date_publication)::INTEGER) AS annee,
       l.type_cle, ty.nom AS type_nom, l.famille_cle, fa.nom AS famille_nom, fa.rayon, ra.nom AS rayon_nom,
       l.type_document, l.domaine_cle, l.domaine_libre, dom.nom AS domaine_nom,
       ARRAY(SELECT lt.code::TEXT FROM media_content.livre_territoire lt WHERE lt.livre_id = l.id ORDER BY lt.rang, lt.code) AS territoires,
       ARRAY(SELECT t.nom::TEXT FROM media_content.livre_territoire lt
               JOIN media_content.librafrica_territoire t ON t.code = lt.code
              WHERE lt.livre_id = l.id ORDER BY lt.rang, lt.code) AS territoires_noms,
       l.lieu, l.carte_x, l.carte_y, l.garde_a, l.echelle,
       COALESCE(l.forme, CASE WHEN l.document_pdf_url IS NOT NULL THEN 'pdf' WHEN l.lien IS NOT NULL THEN 'html' ELSE 'papier' END) AS forme,
       CASE WHEN media_content.librafrica_bloque(l.id) THEN 'signale'
            WHEN l.ouvert_a IS NOT NULL THEN
                 CASE WHEN l.fichier IS NULL AND l.lien IS NULL THEN 'bibliotheque'
                      WHEN NOT media_content.librafrica_en_regle(l.id) THEN 'attente'
                      WHEN l.ouvert_a = 'lire' OR (l.ouvert_a = 'date' AND l.ouvert_le <= CURRENT_DATE)
                      THEN CASE WHEN l.telechargement = 'fichier' OR l.lien IS NOT NULL THEN 'libre' ELSE 'lecture' END
                      ELSE l.ouvert_a END
            WHEN l.document_pdf_url IS NOT NULL AND l.acces::TEXT = 'lecture_telechargement' THEN 'libre'
            WHEN l.document_pdf_url IS NOT NULL THEN 'lecture'
            WHEN l.lien IS NOT NULL AND l.editeur IS NOT NULL THEN 'extrait'
            WHEN l.lien IS NOT NULL THEN 'libre'
            ELSE 'bibliotheque' END AS acces,
       l.image_couverture_url, l.commandee_par, l.probleme, l.trouve, l.en_faire, l.description, l.a_reprendre,
       ARRAY(SELECT m.metier::TEXT FROM media_content.livre_ligne_metier m
              WHERE m.livre_id = l.id AND (m.ecrite_par IS NULL OR m.acceptee_le IS NOT NULL) ORDER BY m.metier) AS metiers,
       ARRAY(SELECT m.texte::TEXT FROM media_content.livre_ligne_metier m
              WHERE m.livre_id = l.id AND (m.ecrite_par IS NULL OR m.acceptee_le IS NOT NULL) ORDER BY m.metier) AS metiers_textes,
       l.created_at
  FROM media_content.livre l
  LEFT JOIN iam.utilisateur u ON u.id = l.cree_par AND u.deleted_at IS NULL
  LEFT JOIN media_content.librafrica_type ty ON ty.cle = l.type_cle
  LEFT JOIN media_content.librafrica_famille fa ON fa.cle = l.famille_cle
  LEFT JOIN media_content.librafrica_rayon ra ON ra.cle = fa.rayon
  LEFT JOIN media_content.librafrica_domaine dom ON dom.cle = l.domaine_cle
 WHERE l.etat = 'publie' AND l.deleted_at IS NULL
 ORDER BY l.created_at DESC, l.id";

#[derive(Clone, FromRow)]
pub(crate) struct Titre {
    pub(crate) id: Uuid,
    slug: Option<String>,
    cote: Option<String>,
    pub(crate) titre: String,
    pub(crate) titre_court: Option<String>,
    auteurs: Option<String>,
    annee: Option<i32>,
    type_cle: Option<String>,
    type_nom: Option<String>,
    pub(crate) famille_cle: Option<String>,
    famille_nom: Option<String>,
    rayon: Option<String>,
    rayon_nom: Option<String>,
    type_document: String,
    pub(crate) domaine_cle: Option<String>,
    domaine_libre: Option<String>,
    domaine_nom: Option<String>,
    pub(crate) territoires: Vec<String>,
    territoires_noms: Vec<String>,
    lieu: Option<String>,
    carte_x: Option<f32>,
    carte_y: Option<f32>,
    garde_a: Option<String>,
    echelle: Option<String>,
    forme: String,
    acces: String,
    image_couverture_url: Option<String>,
    pub(crate) commandee_par: Option<String>,
    probleme: Option<String>,
    trouve: Option<String>,
    en_faire: Option<String>,
    description: String,
    pub(crate) a_reprendre: Vec<String>,
    metiers: Vec<String>,
    pub(crate) metiers_textes: Vec<String>,
    created_at: DateTime<Utc>,
}

/// Ce que montrent la couverture et la ligne d'un titre.
#[derive(Serialize)]
pub(crate) struct Carte {
    /// Ce qui l'ouvre : la cote avec des tirets, sinon le nom d'adresse.
    r#ref: String,
    cote: Option<String>,
    titre: String,
    titre_court: Option<String>,
    auteurs: Option<String>,
    annee: Option<i32>,
    r#type: Option<String>,
    famille: Option<String>,
    rayon: Option<String>,
    type_document: String,
    domaine: Option<String>,
    domaine_libre: Option<String>,
    territoires: Vec<String>,
    lieu: Option<String>,
    carte_x: Option<f32>,
    carte_y: Option<f32>,
    garde_a: Option<String>,
    echelle: Option<String>,
    forme: String,
    acces: String,
    image: Option<String>,
    /// L'auteur a écrit ce qui a été trouvé.
    minute: bool,
    /// Avec le filtre d'un métier : la phrase écrite pour lui.
    #[serde(skip_serializing_if = "Option::is_none")]
    ligne: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trouvaille: Option<TrouvailleVue>,
}

#[derive(Serialize)]
pub(crate) struct TrouvailleVue {
    passage: Option<String>,
    ou: Vec<String>,
    voisin: bool,
}

/// Tous les titres en ligne.
pub(crate) async fn en_ligne(pool: &PgPool) -> Result<Vec<Titre>, sqlx::Error> {
    sqlx::query_as(TITRE_SQL).fetch_all(pool).await
}

impl Titre {
    pub(crate) fn reference(&self) -> String {
        match (&self.cote, &self.slug) {
            (Some(c), _) => c.replace(' ', "-"),
            (None, Some(s)) => s.clone(),
            _ => self.id.to_string(),
        }
    }

    pub(crate) fn a_sa_minute(&self) -> bool {
        self.probleme.is_some()
    }

    /// Les mots de cette question que ce titre contient aussi.
    pub(crate) fn mots_communs(&self, question: &str) -> usize {
        mots_communs(question, &self.champs().iter().map(|c| c.texte.as_str()).collect::<Vec<_>>().join(" "))
    }

    /// Ce titre répond-il à cette recherche ? La même règle que la bibliothèque.
    pub(crate) fn repond_a(&self, recherche: &str) -> bool {
        let noms = [self.titre.as_str(), self.titre_court.as_deref().unwrap_or(&self.titre)];
        chercher(recherche, self.cote.as_deref(), &noms, &self.champs()).is_some()
    }

    fn textes(&self) -> Vec<&str> {
        let minute: Vec<&str> = [&self.probleme, &self.trouve, &self.en_faire].into_iter().flatten().map(String::as_str).collect();
        if minute.is_empty() && !self.description.is_empty() { vec![&self.description] } else { minute }
    }

    fn champs(&self) -> Vec<Champ<'static>> {
        let j = |v: &[&Option<String>]| v.iter().filter_map(|x| x.as_deref()).collect::<Vec<_>>().join(" ");
        vec![
            Champ { texte: format!("{} {}", self.titre, self.titre_court.as_deref().unwrap_or("")), poids: 6.0, nom: "titre" },
            Champ { texte: j(&[&self.auteurs, &self.commandee_par]), poids: 5.0, nom: "auteur" },
            Champ { texte: format!("{} {}", j(&[&self.lieu]), self.territoires_noms.join(" ")), poids: 5.0, nom: "lieu" },
            Champ {
                texte: [self.textes().join(" "), self.metiers_textes.join(" "), self.a_reprendre.join(" ")].join(" "),
                poids: 2.0,
                nom: "resume",
            },
            Champ {
                texte: format!(
                    "{} {} {} {}",
                    j(&[&self.domaine_nom, &self.domaine_libre, &self.type_nom, &self.famille_nom, &self.rayon_nom, &self.garde_a]),
                    self.type_document, self.forme, self.annee.map(|a| a.to_string()).unwrap_or_default(),
                ),
                poids: 2.0,
                nom: "sujet",
            },
        ]
    }

    /// Le dernier mot du premier auteur, pour ranger par auteur.
    fn nom_tri(&self) -> String {
        let a = plat(self.auteurs.as_deref().unwrap_or("zzz"));
        a.split(" et ").next().unwrap_or("").split(',').next().unwrap_or("").split_whitespace().last().unwrap_or("").to_string()
    }

    pub(crate) fn carte(self, trouvaille: Option<TrouvailleVue>) -> Carte {
        Carte {
            minute: self.trouve.is_some(),
            r#ref: self.reference(),
            cote: self.cote,
            titre: self.titre,
            titre_court: self.titre_court,
            auteurs: self.auteurs,
            annee: self.annee,
            r#type: self.type_cle,
            famille: self.famille_cle,
            rayon: self.rayon,
            type_document: self.type_document,
            domaine: self.domaine_cle,
            domaine_libre: self.domaine_libre,
            territoires: self.territoires,
            lieu: self.lieu,
            carte_x: self.carte_x,
            carte_y: self.carte_y,
            garde_a: self.garde_a,
            echelle: self.echelle,
            forme: self.forme,
            acces: self.acces,
            image: self.image_couverture_url,
            ligne: None,
            trouvaille,
        }
    }
}

#[derive(Deserialize)]
pub struct Filtres {
    q: Option<String>,
    rayon: Option<String>,
    famille: Option<String>,
    r#type: Option<String>,
    domaine: Option<String>,
    metier: Option<String>,
    echelle: Option<String>,
    pays: Option<String>,
    auteur: Option<String>,
    de: Option<i32>,
    a: Option<i32>,
    forme: Option<String>,
    /// Avec une recherche : pertinence, recents, anciens, auteur.
    tri: Option<String>,
    /// Sans recherche : domaine, rayon, famille, pays, garde, forme, annee, titre.
    rang: Option<String>,
    page: Option<usize>,
}

#[derive(Serialize)]
struct Resultats {
    titres: Vec<Carte>,
    total: usize,
    pages: usize,
    /// Tous les titres en ligne, sans les filtres : les boutons des rayons.
    rayons: HashMap<String, usize>,
    en_ligne: usize,
    comptes: Comptes,
    /// Débuts de mots à surligner.
    racines: Vec<String>,
}

/// De quoi remplir la carte, les régions et la page d'un pays. Un titre sur deux
/// pays compte dans chacun, mais une seule fois dans une région.
#[derive(Serialize, Default)]
struct Comptes {
    /// Avec tous les filtres, sauf le pays : la carte garde ses autres nombres.
    pays: HashMap<String, usize>,
    regions: HashMap<String, usize>,
    /// `af` et `am`, les deux cartes.
    zones: HashMap<&'static str, usize>,
    familles: HashMap<String, usize>,
    domaines: HashMap<String, usize>,
}

fn zone(code: &str, region: &str) -> Option<&'static str> {
    match region {
        "Caraïbes" | "Amériques" => Some("am"),
        r if r.starts_with("Afrique") => Some("af"),
        _ if code == "RE" => Some("af"),
        _ => None,
    }
}

fn vaut(filtre: &Option<String>, valeur: &Option<String>) -> bool {
    match filtre.as_deref().filter(|f| !f.is_empty()) {
        None => true,
        Some(f) => valeur.as_deref() == Some(f),
    }
}

/// `GET /api/librafrica/titres`
pub async fn titres(pool: web::Data<PgPool>, f: web::Query<Filtres>) -> Result<HttpResponse, ApiErreur> {
    let tous: Vec<Titre> = sqlx::query_as(TITRE_SQL).fetch_all(pool.get_ref()).await?;
    let en_ligne = tous.len();
    let mut rayons = HashMap::new();
    for r in tous.iter().filter_map(|t| t.rayon.clone()) {
        *rayons.entry(r).or_insert(0) += 1;
    }

    // Trois métiers ont une phrase générale : elle vaut pour tous les titres.
    let metier_general = match f.metier.as_deref().filter(|m| !m.is_empty()) {
        None => true,
        Some(m) => sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM media_content.librafrica_metier WHERE cle = $1 AND ligne_par_defaut IS NOT NULL)",
        ).bind(m).fetch_one(pool.get_ref()).await?,
    };
    let q: String = f.q.as_deref().unwrap_or("").trim().chars().take(120).collect();
    let cherche = !termes(&q).is_empty();
    let auteur = plat(f.auteur.as_deref().unwrap_or(""));
    let pays = f.pays.as_deref().unwrap_or("").to_uppercase();

    let regions: HashMap<String, String> =
        sqlx::query_as::<_, (String, String)>("SELECT code::TEXT, region FROM media_content.librafrica_territoire")
            .fetch_all(pool.get_ref())
            .await?
            .into_iter()
            .collect();
    let mut comptes = Comptes::default();

    let mut trouves: Vec<(Titre, f32, Option<TrouvailleVue>)> = tous
        .into_iter()
        .filter(|t| {
            vaut(&f.rayon, &t.rayon)
                && vaut(&f.famille, &t.famille_cle)
                && vaut(&f.r#type, &t.type_cle)
                && vaut(&f.domaine, &t.domaine_cle)
                && vaut(&f.echelle, &t.echelle)
                && vaut(&f.forme, &Some(t.forme.clone()))
                && (metier_general || f.metier.as_ref().is_some_and(|m| t.metiers.contains(m)))
                && (auteur.is_empty() || plat(t.auteurs.as_deref().unwrap_or("")).contains(&auteur))
                && f.de.is_none_or(|a| t.annee.is_some_and(|x| x >= a))
                && f.a.is_none_or(|a| t.annee.is_some_and(|x| x <= a))
        })
        .filter_map(|t| {
            if !cherche {
                return Some((t, 0.0, None));
            }
            let noms = [t.titre.as_str(), t.titre_court.as_deref().unwrap_or(&t.titre)];
            let r = chercher(&q, t.cote.as_deref(), &noms, &t.champs())?;
            let vue = TrouvailleVue { passage: passage(&q, &t.textes()), ou: r.ou, voisin: r.voisin };
            Some((t, r.note, Some(vue)))
        })
        .collect();
    for (t, ..) in &trouves {
        let (mut r, mut z) = (HashSet::new(), HashSet::new());
        for code in &t.territoires {
            *comptes.pays.entry(code.clone()).or_insert(0) += 1;
            if let Some(region) = regions.get(code) {
                r.insert(region.clone());
                z.extend(zone(code, region));
            }
        }
        r.into_iter().for_each(|x| *comptes.regions.entry(x).or_insert(0) += 1);
        z.into_iter().for_each(|x| *comptes.zones.entry(x).or_insert(0) += 1);
    }
    trouves.retain(|(t, ..)| pays.is_empty() || t.territoires.contains(&pays));
    for (t, ..) in &trouves {
        for (cle, dans) in [(&t.famille_cle, &mut comptes.familles), (&t.domaine_cle, &mut comptes.domaines)] {
            if let Some(c) = cle {
                *dans.entry(c.clone()).or_insert(0) += 1;
            }
        }
    }

    if cherche {
        match f.tri.as_deref() {
            Some("recents") => trouves.sort_by_key(|(t, ..)| std::cmp::Reverse(t.annee)),
            Some("anciens") => trouves.sort_by_key(|(t, ..)| t.annee.unwrap_or(i32::MAX)),
            Some("auteur") => trouves.sort_by_key(|(t, ..)| t.nom_tri()),
            _ => trouves.sort_by(|a, b| b.1.total_cmp(&a.1)),
        }
    } else {
        match f.rang.as_deref() {
            Some("annee") => trouves.sort_by_key(|(t, ..)| t.annee.unwrap_or(i32::MAX)),
            Some("titre") => trouves.sort_by_key(|(t, ..)| plat(t.titre_court.as_deref().unwrap_or(&t.titre))),
            rang => {
                let groupe = |t: &Titre| -> String {
                    match rang {
                        Some("rayon") => t.rayon.clone(),
                        Some("famille") => t.famille_cle.clone(),
                        Some("pays") => t.territoires.first().cloned(),
                        Some("garde") => t.garde_a.clone(),
                        Some("forme") => Some(t.forme.clone()),
                        _ => t.domaine_cle.clone(),
                    }
                    .unwrap_or_default()
                };
                let mut taille: HashMap<String, usize> = HashMap::new();
                for (t, ..) in &trouves {
                    *taille.entry(groupe(t)).or_insert(0) += 1;
                }
                // Les étagères les plus fournies d'abord ; sans classement, à la fin.
                trouves.sort_by_cached_key(|(t, ..)| {
                    let g = groupe(t);
                    (g.is_empty(), std::cmp::Reverse(taille[&g]), g, t.cote.clone().unwrap_or("~".into()))
                });
            }
        }
    }

    let total = trouves.len();
    let page = f.page.unwrap_or(1).max(1);
    Ok(ok(Resultats {
        titres: trouves
            .into_iter()
            .skip((page - 1).saturating_mul(PAR_PAGE))
            .take(PAR_PAGE)
            .map(|(t, _, v)| {
                let ligne = f.metier.as_ref().and_then(|m| t.metiers.iter().position(|x| x == m)).map(|i| t.metiers_textes[i].clone());
                Carte { ligne, ..t.carte(v) }
            })
            .collect(),
        total,
        pages: total.div_ceil(PAR_PAGE).max(1),
        rayons,
        en_ligne,
        comptes,
        racines: termes(&q).iter().map(|t| racine(t).to_string()).filter(|r| r.len() > 2).collect(),
    }))
}

// ── La fiche ────────────────────────────────────────────────────────────────

#[derive(FromRow)]
struct Detail {
    limite: Option<String>,
    depot: Option<String>,
    lien: Option<String>,
    editeur: Option<String>,
    document_pdf_url: Option<String>,
    fichier: Option<String>,
    ouvert_a: Option<String>,
    ouvert_le: Option<NaiveDate>,
    telechargement: String,
    usages: Vec<String>,
    a_refaire: Vec<String>,
    projet: Option<String>,
    info_auteur: String,
    origine: String,
    auteur_accord_le: Option<DateTime<Utc>>,
    date_publication: Option<NaiveDate>,
}

#[derive(Serialize)]
struct Ligne { metier: String, texte: String }

#[derive(Serialize)]
struct Fiche {
    id: Uuid,
    #[serde(flatten)]
    carte: Carte,
    probleme: Option<String>,
    trouve: Option<String>,
    en_faire: Option<String>,
    limite: Option<String>,
    description: String,
    lignes: Vec<Ligne>,
    commandee_par: Option<String>,
    a_reprendre: Vec<String>,
    a_refaire: Vec<String>,
    /// Le projet qu'il aide à préparer : `?vue=projets&projet=`.
    projet: Option<String>,
    depot: Option<String>,
    editeur: Option<String>,
    /// Vrai pour un dépôt signé ici : `/titres/{id}/acces` dit ce que CE lecteur peut ouvrir.
    signe: bool,
    /// « À partir d'une date » : quand le texte s'ouvrira.
    ouvert_le: Option<NaiveDate>,
    telechargement: String,
    /// Ce que l'auteur permet sans qu'on lui demande.
    usages: Vec<String>,
    /// Lien du dépôt d'origine (https), si le texte est ouvert à tous.
    lien: Option<String>,
    /// Fichier déposé sur Librafrica.
    document: Option<String>,
    telechargeable: bool,
    /// Présentation de l'auteur, écrite par lui à son dépôt.
    a_propos_auteur: Option<String>,
    /// Date de la mise en ligne par l'auteur ; vide pour un document d'avant.
    accord_le: Option<DateTime<Utc>>,
    date_publication: Option<NaiveDate>,
    ajoute_le: DateTime<Utc>,
    /// Les vrais voisins de cote, dans l'ordre de l'étagère.
    avant: Vec<Carte>,
    apres: Vec<Carte>,
    cousins: Vec<Carte>,
}

/// `GET /api/librafrica/titres/{ref}` : cote (`BJ-363-BEN-2019`) ou nom d'adresse.
pub async fn fiche(pool: web::Data<PgPool>, chemin: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let r = chemin.into_inner();
    let mut tous: Vec<Titre> = sqlx::query_as(TITRE_SQL).fetch_all(p).await?;
    let i = tous
        .iter()
        .position(|t| t.reference().eq_ignore_ascii_case(&r) || t.slug.as_deref() == Some(&r) || t.id.to_string() == r)
        .ok_or_else(|| ApiErreur::NonTrouve("Ce titre n'est pas dans la bibliothèque".into()))?;
    let t = tous.remove(i);

    let d: Detail = sqlx::query_as(
        "SELECT limite, depot, lien, editeur, document_pdf_url, fichier, ouvert_a, ouvert_le, telechargement, usages, a_refaire, projet, info_auteur, origine, auteur_accord_le, date_publication
           FROM media_content.livre WHERE id = $1",
    ).bind(t.id).fetch_one(p).await?;
    let metiers: Vec<Metier> = sqlx::query_as(
        "SELECT cle, nom, ligne_par_defaut FROM media_content.librafrica_metier ORDER BY ordre",
    ).fetch_all(p).await?;
    sqlx::query("UPDATE media_content.livre SET nombre_vues = nombre_vues + 1 WHERE id = $1").bind(t.id).execute(p).await?;

    let lignes = metiers
        .into_iter()
        .filter_map(|m| {
            let ecrite = t.metiers.iter().position(|x| *x == m.cle).map(|i| t.metiers_textes[i].clone());
            Some(Ligne { texte: ecrite.or(m.ligne_par_defaut)?, metier: m.cle })
        })
        .collect();

    let (mut avant, mut apres, mut cousins) = (Vec::new(), Vec::new(), Vec::new());
    for x in &tous {
        if let (Some(ici), Some(la)) = (&t.cote, &x.cote) {
            if la < ici { avant.push(x) } else { apres.push(x) }
        }
        let meme_domaine = t.domaine_cle.is_some() && x.domaine_cle == t.domaine_cle;
        if meme_domaine || x.territoires.iter().any(|c| t.territoires.contains(c)) {
            cousins.push((!meme_domaine, x));
        }
    }
    avant.sort_by(|a, b| b.cote.cmp(&a.cote));
    avant.truncate(5);
    avant.reverse();
    apres.sort_by(|a, b| a.cote.cmp(&b.cote));
    apres.truncate(5);
    cousins.sort_by_key(|(loin, _)| *loin);
    let cartes = |v: Vec<&Titre>| v.into_iter().map(|t| t.clone().carte(None)).collect::<Vec<_>>();
    let (avant, apres) = (cartes(avant), cartes(apres));
    let cousins = cartes(cousins.into_iter().take(4).map(|(_, t)| t).collect());

    let presentation = d.info_auteur.trim();
    let a_propos_auteur = (!presentation.is_empty() && t.auteurs.as_deref() != Some(presentation)).then(|| presentation.to_string());
    let (probleme, trouve, en_faire) = (t.probleme.clone(), t.trouve.clone(), t.en_faire.clone());
    let (description, commandee_par, a_reprendre, ajoute_le) =
        (t.description.clone(), t.commandee_par.clone(), t.a_reprendre.clone(), t.created_at);
    let id = t.id;
    let carte = t.carte(None);
    // Fermé, un texte ne laisse sortir ni son fichier ni son lien.
    let ouvert = carte.acces != "signale" && (d.ouvert_a.is_none() || matches!(carte.acces.as_str(), "libre" | "lecture"));
    let lisible = d.telechargement == "fichier" || !matches!(carte.forme.as_str(), "word" | "epub");
    let document = d.document_pdf_url.filter(|_| ouvert).or_else(|| {
        d.fichier.filter(|_| ouvert && lisible).map(|_| format!("/api/librafrica/titres/{id}/texte"))
    });
    Ok(ok(Fiche {
        id,
        signe: d.ouvert_a.is_some(),
        ouvert_le: d.ouvert_le,
        telechargement: d.telechargement,
        usages: d.usages,
        telechargeable: document.is_some() && carte.acces == "libre",
        carte,
        probleme,
        trouve,
        en_faire,
        limite: d.limite,
        description,
        lignes,
        commandee_par,
        a_reprendre,
        a_refaire: d.a_refaire,
        projet: d.projet,
        depot: d.depot,
        editeur: d.editeur,
        lien: d.lien.filter(|_| ouvert),
        document,
        a_propos_auteur,
        accord_le: if d.origine == "ancien" { None } else { d.auteur_accord_le },
        date_publication: d.date_publication,
        ajoute_le,
        avant,
        apres,
        cousins,
    }))
}
