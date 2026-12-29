//! Le fil d'actualité composé par le serveur (note « Le fil AfricanS v2 » du
//! 21/12/2026, partie 6 ; décision n° 1 : les cadences de la maquette v2).
//!
//! Une seule règle, ici, place tout : elle note les publications, les varie,
//! puis ajoute les cartes qui ne sont pas des publications (jeu, à découvrir,
//! partenaire, application présentée, bienvenue). Avant elle, trois règles
//! différentes vivaient dans le navigateur (`intercalerCartesJeu`,
//! `intercalerPublicites`, `varierFil`).
//!
//! Tout est PUR : aucune base, aucune horloge implicite. La collecte des
//! fiches est dans `services/fil_sources.rs`, la route dans `handlers/fil.rs`.
//! Les règles reprennent `noter`, `composer` et `intercaler` de la maquette,
//! avec trois écarts voulus et notés là où ils s'appliquent.

use crate::services::fil_questions::{est_grave, sujets_de, Question, Tirage};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

// ── Envies ──────────────────────────────────────────────────────────────────

/// Les six envies de « Mes envies » et les sortes de cartes qu'elles montrent
/// (maquette v2, `FAMILLES`). « Tout » est l'absence d'envie.
pub const ENVIES: [(&str, &[&str]); 6] = [
    ("voir", &["lieu", "plat", "video", "duel", "centre", "souvenir"]),
    ("savoir", &["proverbe", "verite", "document", "question", "formation", "personnalite", "decouverte", "souvenir"]),
    ("ecouter", &["mot", "salle", "conte", "direct", "audio"]),
    ("relier", &["avis", "expert", "sejour", "evenement", "message", "profil"]),
    ("agir", &["idee", "avis-du-mois", "annonce", "pratique", "initiative"]),
    ("jouer", &["jeu", "duel", "verite"]),
];

pub fn envie_connue(id: &str) -> bool {
    ENVIES.iter().any(|(e, _)| *e == id)
}

fn sortes_de(envie: &str) -> Option<&'static [&'static str]> {
    ENVIES.iter().find(|(e, _)| *e == envie).map(|(_, s)| *s)
}

/// Combien de jours une carte reste fraîche (maquette, `VIE`). Les savoirs durent 90.
fn vie_jours(sorte: &str) -> f64 {
    match sorte {
        "message" => 2.0,
        "salle" | "direct" => 1.0,
        "jeu" => 3.0,
        "avis-du-mois" | "question" => 10.0,
        "annonce" => 14.0,
        "sejour" | "evenement" => 20.0,
        "avis" => 40.0,
        "idee" => 12.0,
        _ => 90.0,
    }
}

// ── Régions de l'Union africaine ────────────────────────────────────────────

/// Les cinq régions de l'UA (maquette, `REGIONS`), pour « Dans votre région ».
const REGIONS: [(&str, &[&str]); 5] = [
    ("nord", &["dz", "eg", "ly", "ma", "mr", "tn", "eh"]),
    ("ouest", &["bj", "bf", "cv", "ci", "gm", "gh", "gn", "gw", "lr", "ml", "ne", "ng", "sn", "sl", "tg"]),
    ("centre", &["bi", "cm", "cf", "td", "cg", "cd", "gq", "ga", "st"]),
    ("est", &["km", "dj", "er", "et", "ke", "mg", "mu", "rw", "sc", "so", "ss", "sd", "tz", "ug"]),
    ("australe", &["ao", "bw", "sz", "ls", "mw", "mz", "na", "za", "zm", "zw"]),
];

pub fn region_de(iso2: &str) -> Option<&'static str> {
    REGIONS.iter().find(|(_, p)| p.contains(&iso2)).map(|(r, _)| *r)
}

// ── Données d'entrée ────────────────────────────────────────────────────────

/// Contenu douloureux : jamais de carte ajoutée à côté, jamais de goût appris.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensible {
    /// Lieu de mémoire, deuil.
    Memoire,
    /// Avis de recherche d'une personne.
    Personne,
}

/// Quand une fiche n'est pas une publication mais une carte AJOUTÉE au fil
/// complet. Sous une envie ou une application, elle redevient une carte comme
/// les autres (une partie sous « Jouer », un plat sous « Voir »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ajout {
    Jeu,
    Decouvrir,
}

/// Une carte candidate, quelle que soit son application.
#[derive(Clone, Debug)]
pub struct Fiche {
    /// Unique dans le fil : `<genre>-<id>`.
    pub cle: String,
    /// Ce que l'écran doit monter : `codimoi`, `gouvernance`, `jeu`…
    pub genre: &'static str,
    /// Nature de la carte, qui la range dans une envie (`proverbe`, `lieu`…).
    pub sorte: &'static str,
    /// Identifiant d'application du menu (`utils/navigation-modules.ts`).
    pub application: &'static str,
    pub auteur: Option<Uuid>,
    /// Codes ISO2 en minuscules.
    pub pays: Vec<String>,
    /// Codes des langues (inventaire AfroLang).
    pub langues: Vec<String>,
    pub publie_le: DateTime<Utc>,
    pub fin: Option<DateTime<Utc>>,
    pub direct: bool,
    pub sensible: Option<Sensible>,
    /// Prénom de l'ami qui l'a partagée, quand c'est un ami du lecteur.
    pub partage_par_ami: Option<String>,
    pub ajout: Option<Ajout>,
    /// Le contenu que montre la carte, pour les réactions : `(type, id)` de
    /// `services/reaction.rs`. Un partage vise le contenu partagé.
    pub cible: Option<(&'static str, Uuid)>,
    /// Texte cherché par « Dans le fil », déjà normalisé (`normaliser`).
    pub texte: String,
    /// La donnée que la carte du site attend, telle que sa route la sert.
    pub donnee: Value,
}

/// Ce que l'on sait du lecteur. Tout est facultatif : un visiteur n'a rien.
#[derive(Clone, Debug, Default)]
pub struct Lecteur {
    /// Pays où il vit (ISO2).
    pub ici: Option<String>,
    /// Pays suivis : son pays d'origine.
    pub pays_suivis: Vec<String>,
    /// Langues suivies dans AfroLang.
    pub langues_suivies: Vec<String>,
}

/// Le choix fait à l'écran.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Choix {
    pub envie: Option<String>,
    pub application: Option<String>,
    /// Mots cherchés, normalisés.
    pub mots: Option<String>,
}

impl Choix {
    /// Les cartes ajoutées ne paraissent que sur le fil complet (partie 6).
    pub fn fil_complet(&self) -> bool {
        self.envie.is_none() && self.application.is_none() && self.mots.is_none()
    }
}

/// Cadences des cartes ajoutées (`social.fil_reglage`, migration 81).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct Reglage {
    pub jeu_premier: i16,
    pub jeu_pas: i16,
    pub application_premier: i16,
    pub application_pas: i16,
    pub decouvrir_premier: i16,
    pub decouvrir_pas: i16,
    pub partenaire_premier: i16,
    pub partenaire_ecart: i16,
    pub bienvenue_rang: i16,
    pub profil_premier: i16,
    pub profil_pas: i16,
    pub engager_pas: i16,
    /// Questions d'engagement (migration 104) : publications avant la première,
    /// puis publications au moins entre deux.
    pub question_premier: i16,
    pub question_pas: i16,
}

impl Default for Reglage {
    /// Les valeurs de la maquette v2, identiques aux défauts de la migration 81.
    fn default() -> Self {
        Self {
            jeu_premier: 3,
            jeu_pas: 8,
            application_premier: 7,
            application_pas: 10,
            decouvrir_premier: 4,
            decouvrir_pas: 6,
            partenaire_premier: 9,
            partenaire_ecart: 14,
            bienvenue_rang: 5,
            profil_premier: 6,
            profil_pas: 16,
            engager_pas: 8,
            question_premier: 20,
            question_pas: 20,
        }
    }
}

// ── Raisons ─────────────────────────────────────────────────────────────────

/// Pourquoi une carte est là, en une ligne (partie 6). L'écran traduit la clé.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Raison {
    pub cle: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valeur: Option<String>,
}

impl Raison {
    fn simple(cle: &'static str) -> Self {
        Self { cle, valeur: None }
    }
    fn avec(cle: &'static str, valeur: &str) -> Self {
        Self { cle, valeur: Some(valeur.to_string()) }
    }
    /// Une raison tirée des attaches du lecteur.
    fn personnelle(&self) -> bool {
        matches!(self.cle, "pays" | "langue" | "gout" | "ici" | "region")
    }
}

// ── Noter ───────────────────────────────────────────────────────────────────

struct Notee {
    fiche: Fiche,
    note: f64,
    raison: Raison,
}

fn commun<'a>(a: &'a [String], b: &[String]) -> Option<&'a String> {
    a.iter().find(|x| b.contains(x))
}

/// Reprend `noter` de la maquette. Les goûts, les envies choisies et « Ça
/// bouge » viendront avec les gestes qui les nourrissent (étapes 2 et 3).
fn noter(f: Fiche, l: &Lecteur, t: DateTime<Utc>) -> Notee {
    let age = ((t - f.publie_le).num_seconds() as f64 / 86_400.0).max(0.0);
    let mut note = (-age / vie_jours(f.sorte)).exp();
    let mut raison = Raison::simple("recent");

    if let Some(p) = commun(&f.pays, &l.pays_suivis) {
        note += 0.5;
        raison = Raison::avec("pays", p);
    }
    if let Some(c) = commun(&f.langues, &l.langues_suivies) {
        note += 0.6;
        raison = Raison::avec("langue", c);
    }
    // Localisation : votre pays d'abord, puis votre région.
    if let Some(ici) = l.ici.as_deref() {
        if f.pays.iter().any(|p| p == ici) {
            note += 0.7;
            raison = Raison::avec("ici", ici);
        } else if let Some(r) = region_de(ici) {
            if f.pays.iter().any(|p| region_de(p) == Some(r)) {
                note += 0.35;
                if !matches!(raison.cle, "pays" | "langue") {
                    raison = Raison::avec("region", r);
                }
            }
        }
    }
    if f.direct {
        note += 1.1;
        raison = Raison::simple("direct");
    } else if f.fin.is_some_and(|fin| (fin - t).num_seconds() < 3 * 86_400) {
        note += 0.6;
        raison = Raison::simple("finit");
    }
    if let Some(ami) = f.partage_par_ami.as_deref() {
        note += 1.4;
        raison = Raison::avec("ami", ami);
    }
    Notee { fiche: f, note, raison }
}

// ── Composer ────────────────────────────────────────────────────────────────

/// Minuscules, sans accents : « Sénégal » et « senegal » se trouvent.
pub fn normaliser(texte: &str) -> String {
    texte
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ÿ' | 'ý' => 'y',
            '’' => '\'',
            autre => autre,
        })
        .collect()
}

fn retenue(f: &Fiche, c: &Choix, t: DateTime<Utc>) -> bool {
    if f.fin.is_some_and(|fin| fin <= t) {
        return false;
    }
    if let Some(e) = c.envie.as_deref() {
        if !sortes_de(e).is_some_and(|s| s.contains(&f.sorte)) {
            return false;
        }
    }
    if let Some(a) = c.application.as_deref() {
        if f.application != a {
            return false;
        }
    }
    if let Some(m) = c.mots.as_deref() {
        if !m.split_whitespace().all(|mot| f.texte.contains(mot)) {
            return false;
        }
    }
    true
}

/// Une publication rangée, avec sa raison.
#[derive(Clone, Debug)]
pub struct Rangee {
    pub fiche: Fiche,
    pub raison: Raison,
}

/// Reprend `composer` de la maquette : filtre, note, puis pose une à une en
/// variant. Les règles cèdent une à une, de la dernière à la première, quand
/// plus aucune candidate ne les respecte toutes :
/// 1. jamais deux sortes pareilles en trois cartes ;
/// 2. au rang 5, 10, 15…, une carte qui ne vient pas des attaches du lecteur ;
/// 3. jamais le même auteur deux fois en quatre cartes ;
/// 4. au plus trois cartes d'une application sur dix.
///
/// Écart voulu : la règle 2 écarte aussi « près de chez vous » et « dans votre
/// région ». Dans la maquette, une telle carte posée au rang 5 était relabellisée
/// « Autre horizon », ce qui était faux.
pub fn composer(fiches: Vec<Fiche>, l: &Lecteur, c: &Choix, t: DateTime<Utc>) -> Vec<Rangee> {
    let mut reste: Vec<Notee> = fiches
        .into_iter()
        .filter(|f| retenue(f, c, t))
        .map(|f| noter(f, l, t))
        .collect();
    reste.sort_by(|a, b| b.note.total_cmp(&a.note).then_with(|| a.fiche.cle.cmp(&b.fiche.cle)));

    let mut fil: Vec<Rangee> = Vec::with_capacity(reste.len());
    while !reste.is_empty() {
        let n = fil.len();
        let regle = |k: usize, x: &Notee| -> bool {
            match k {
                0 => !fil[n.saturating_sub(2)..].iter().any(|y| y.fiche.sorte == x.fiche.sorte),
                1 => n % 5 != 4 || !x.raison.personnelle(),
                2 => x.fiche.auteur.is_none()
                    || !fil[n.saturating_sub(3)..].iter().any(|y| y.fiche.auteur == x.fiche.auteur),
                _ => fil[n.saturating_sub(9)..]
                    .iter()
                    .filter(|y| y.fiche.application == x.fiche.application)
                    .count()
                    < 3,
            }
        };
        let mut i = 0;
        for garde in (0..=4).rev() {
            if let Some(j) = reste.iter().position(|x| (0..garde).all(|k| regle(k, x))) {
                i = j;
                break;
            }
        }
        let mut x = reste.remove(i);
        if n % 5 == 4 && !x.raison.personnelle() && !matches!(x.raison.cle, "ami" | "direct" | "finit") {
            x.raison = Raison::simple("ailleurs");
        }
        fil.push(Rangee { fiche: x.fiche, raison: x.raison });
    }
    fil
}

// ── Intercaler ──────────────────────────────────────────────────────────────

/// Une annonce de partenaire, avec les pays qu'elle cible (vide = toute l'Afrique).
#[derive(Clone, Debug)]
pub struct Partenaire {
    pub cle: String,
    pub pays: Vec<String>,
    pub donnee: Value,
}

/// Ce qui peut s'ajouter au fil complet.
#[derive(Clone, Debug, Default)]
pub struct Ajouts {
    pub jeux: Vec<Fiche>,
    pub decouvrir: Vec<Fiche>,
    pub partenaires: Vec<Partenaire>,
    /// Applications à présenter, dans l'ordre (identifiants du menu).
    pub applications: Vec<&'static str>,
    pub bienvenue: bool,
    /// Cartes montrées plus tard (étapes 9 et 10) : leur place est déjà tenue.
    pub profil: bool,
    pub engager: bool,
    pub questions: Tirage,
}

/// Un élément du fil tel que l'écran le reçoit.
#[derive(Clone, Debug)]
pub enum Element {
    Publication(Rangee),
    Jeu(Fiche),
    Decouvrir(Fiche),
    Partenaire { annonce: Partenaire, voisin: Option<String> },
    Application(&'static str),
    Bienvenue,
    Profil,
    Engager,
    Question(Question),
}

impl Element {
    pub fn est_ajout(&self) -> bool {
        !matches!(self, Element::Publication(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sorte {
    Bienvenue,
    Question,
    Partenaire,
    Jeu,
    Decouvrir,
    Application,
    Profil,
    Engager,
}

fn cadence(n: i64, premier: i16, pas: i16) -> bool {
    let (p, s) = (i64::from(premier), i64::from(pas).max(1));
    n >= p && (n - p) % s == 0
}

/// Ajoute les cartes qui ne sont pas des publications (partie 6). `n` compte
/// les publications déjà posées : « après la 3ᵉ » = après la publication 3.
///
/// Deux règles en plus de la maquette (note v2) :
/// - jamais deux cartes ajoutées à la suite : une seule par intervalle, celles
///   qui attendent passent à l'intervalle suivant, par ordre de priorité ;
/// - jamais une carte ajoutée à côté d'un contenu douloureux.
///
/// Un partenaire n'est jamais posé à côté d'une carte reçue d'un ami (note du
/// 20/12, règle 3), et de préférence après une carte du même pays (règle 4).
pub fn intercaler(fil: Vec<Rangee>, mut a: Ajouts, r: &Reglage) -> Vec<Element> {
    let total = fil.len();
    let mut jeux = a.jeux.drain(..);
    let mut decouvrir = a.decouvrir.drain(..);
    let mut applications = a.applications.drain(..);
    let mut sortie: Vec<Element> = Vec::with_capacity(total * 2);
    let mut attente: Vec<Sorte> = Vec::new();
    let mut bienvenue_faite = false;
    // Index dans `sortie` du dernier partenaire posé.
    let mut dernier_partenaire: Option<usize> = None;
    // Publications posées avant la dernière question.
    let mut derniere_question: Option<i64> = None;

    let mut fil = fil.into_iter().peekable();
    let mut n: i64 = 0;
    while let Some(rangee) = fil.next() {
        n += 1;
        let avant_douloureux = rangee.fiche.sensible.is_some();
        let avant_ami = rangee.fiche.partage_par_ami.is_some();
        let pays_avant = rangee.fiche.pays.clone();
        let avant_grave = est_grave(&rangee.fiche);
        let sujets_avant = sujets_de(&rangee.fiche);
        sortie.push(Element::Publication(rangee));
        let suivante = fil.peek();
        // Après la dernière publication, rien : une carte ajoutée ne clôt pas le fil.
        let Some(suivante) = suivante else { break };
        let apres_douloureux = suivante.fiche.sensible.is_some();
        let apres_grave = est_grave(&suivante.fiche);
        let apres_ami = suivante.fiche.partage_par_ami.is_some();

        let mut echeances = Vec::new();
        if a.bienvenue && !bienvenue_faite && n == i64::from(r.bienvenue_rang) - 1 {
            echeances.push(Sorte::Bienvenue);
        }
        if cadence(n, r.jeu_premier, r.jeu_pas) {
            echeances.push(Sorte::Jeu);
        }
        if cadence(n, r.decouvrir_premier, r.decouvrir_pas) {
            echeances.push(Sorte::Decouvrir);
        }
        if cadence(n, r.application_premier, r.application_pas) {
            echeances.push(Sorte::Application);
        }
        if a.profil && cadence(n, r.profil_premier, r.profil_pas) {
            echeances.push(Sorte::Profil);
        }
        if a.engager && cadence(n, r.engager_pas, r.engager_pas) {
            echeances.push(Sorte::Engager);
        }
        for e in echeances {
            if !attente.contains(&e) {
                attente.push(e);
            }
        }
        // Le partenaire n'a pas de cadence fixe : il vient dès que l'écart le permet.
        let ecart_ok = match dernier_partenaire {
            None => n >= i64::from(r.partenaire_premier),
            Some(i) => sortie.len() - i > usize::try_from(r.partenaire_ecart).unwrap_or(14),
        };
        if ecart_ok && !a.partenaires.is_empty() && !attente.contains(&Sorte::Partenaire) {
            attente.push(Sorte::Partenaire);
        }

        // Comme le partenaire, une question attend que l'écart soit tenu.
        let question_due = derniere_question.map_or(i64::from(r.question_premier), |d| d + i64::from(r.question_pas));
        if n >= question_due && !a.questions.est_vide() && !attente.contains(&Sorte::Question) {
            attente.push(Sorte::Question);
        }

        if avant_douloureux || apres_douloureux || attente.is_empty() {
            continue;
        }
        attente.sort_by_key(|s| *s as u8);
        // Une seule carte ajoutée par intervalle : la première de l'attente qui
        // peut se poser ici. Une sorte épuisée quitte l'attente sans rien poser.
        let mut k = 0;
        while k < attente.len() {
            let s = attente[k];
            let element = match s {
                Sorte::Bienvenue => Some(Element::Bienvenue),
                // Jamais une question à côté d'un deuil ou d'une nouvelle grave.
                Sorte::Question if avant_grave || apres_grave => {
                    k += 1;
                    continue;
                }
                Sorte::Question => a.questions.suivante(&sujets_avant).map(Element::Question),
                // Le partenaire attend un intervalle sans carte d'ami.
                Sorte::Partenaire if avant_ami || apres_ami => {
                    k += 1;
                    continue;
                }
                Sorte::Partenaire => {
                    let i = a
                        .partenaires
                        .iter()
                        .position(|p| p.pays.iter().any(|x| pays_avant.contains(x)))
                        .unwrap_or(0);
                    let annonce = a.partenaires.remove(i);
                    let voisin = annonce.pays.iter().find(|x| pays_avant.contains(x)).cloned();
                    Some(Element::Partenaire { annonce, voisin })
                }
                Sorte::Jeu => jeux.next().map(Element::Jeu),
                Sorte::Decouvrir => decouvrir.next().map(Element::Decouvrir),
                Sorte::Application => applications.next().map(Element::Application),
                Sorte::Profil => Some(Element::Profil),
                Sorte::Engager => Some(Element::Engager),
            };
            attente.remove(k);
            let Some(e) = element else { continue };
            match s {
                Sorte::Bienvenue => bienvenue_faite = true,
                Sorte::Partenaire => dernier_partenaire = Some(sortie.len()),
                Sorte::Question => derniere_question = Some(n),
                _ => {}
            }
            sortie.push(e);
            break;
        }
    }
    sortie
}

/// Compose le fil entier d'un lecteur : publications variées, puis, sur le fil
/// complet seulement, les cartes ajoutées. Sous une envie ou une application,
/// parties et contenus à découvrir redeviennent des cartes ordinaires.
pub fn fil_complet(
    fiches: Vec<Fiche>,
    mut ajouts: Ajouts,
    lecteur: &Lecteur,
    choix: &Choix,
    reglage: &Reglage,
    t: DateTime<Utc>,
) -> Vec<Element> {
    if !choix.fil_complet() {
        let mut toutes = fiches;
        toutes.append(&mut ajouts.jeux);
        toutes.append(&mut ajouts.decouvrir);
        return composer(toutes, lecteur, choix, t).into_iter().map(Element::Publication).collect();
    }
    let rangees = composer(fiches, lecteur, choix, t);
    ajouts.jeux.retain(|f| retenue(f, choix, t));
    ajouts.decouvrir.retain(|f| retenue(f, choix, t));
    intercaler(rangees, ajouts, reglage)
}

/// Nombre de publications de chaque envie, pour la pastille de l'envie choisie.
pub fn compter_envie(fiches: &[Fiche], ajouts: &Ajouts, envie: &str, t: DateTime<Utc>) -> usize {
    let choix = Choix { envie: Some(envie.to_string()), ..Choix::default() };
    fiches
        .iter()
        .chain(ajouts.jeux.iter())
        .chain(ajouts.decouvrir.iter())
        .filter(|f| retenue(f, &choix, t))
        .count()
}

// ── Tests ───────────────────────────────────────────────────────────────────
// Ceux d'`africans-fil/tests/fil.test.mjs` (note du 20/12) transposés, puis les
// règles de la note v2.

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    fn t0() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).unwrap()
    }

    const SORTES: [&str; 4] = ["mot", "lieu", "proverbe", "idee"];
    const APPLIS: [&str; 4] = ["afrolang", "afripulse", "codimoi", "ideaforces"];

    fn f(i: usize) -> Fiche {
        Fiche {
            cle: format!("f{i:03}"),
            genre: "codimoi",
            sorte: SORTES[i % 4],
            application: APPLIS[i % 4],
            auteur: Some(Uuid::from_u128(i as u128 + 1)),
            pays: vec![],
            langues: vec![],
            publie_le: t0() - Duration::hours(i as i64),
            fin: None,
            direct: false,
            sensible: None,
            partage_par_ami: None,
            cible: None,
            ajout: None,
            texte: String::new(),
            donnee: Value::Null,
        }
    }

    fn liste(n: usize) -> Vec<Fiche> {
        (0..n).map(f).collect()
    }

    fn rangees(n: usize) -> Vec<Rangee> {
        composer(liste(n), &Lecteur::default(), &Choix::default(), t0())
    }

    fn partenaires(n: usize) -> Vec<Partenaire> {
        (0..n).map(|i| Partenaire { cle: format!("p{i}"), pays: vec![], donnee: Value::Null }).collect()
    }

    fn positions(s: &[Element], ok: impl Fn(&Element) -> bool) -> Vec<usize> {
        s.iter().enumerate().filter(|(_, e)| ok(e)).map(|(i, _)| i).collect()
    }

    fn jeu(i: usize) -> Fiche {
        Fiche { cle: format!("jeu-{i}"), genre: "jeu", sorte: "jeu", application: "activites", ajout: Some(Ajout::Jeu), ..f(i) }
    }

    #[test]
    fn variete_du_fil() {
        let r = rangees(24);
        assert_eq!(r.len(), 24);
        for i in 2..12 {
            let s: std::collections::HashSet<_> = r[i - 2..=i].iter().map(|x| x.fiche.sorte).collect();
            assert_eq!(s.len(), 3, "rang {i}");
        }
    }

    #[test]
    fn meme_auteur_jamais_deux_fois_en_quatre() {
        // Six cartes d'un auteur, quatre rangs d'écart : il faut au moins 21 cartes,
        // sinon la règle cède en fin de fil, comme prévu.
        let mut fiches = liste(24);
        let a = Uuid::from_u128(999);
        for x in fiches.iter_mut().take(6) {
            x.auteur = Some(a);
        }
        let r = composer(fiches, &Lecteur::default(), &Choix::default(), t0());
        let rangs: Vec<_> = r.iter().enumerate().filter(|(_, x)| x.fiche.auteur == Some(a)).map(|(i, _)| i).collect();
        for w in rangs.windows(2) {
            assert!(w[1] - w[0] >= 4, "{rangs:?}");
        }
    }

    #[test]
    fn les_attaches_font_monter_une_carte_sur_cinq_vient_d_ailleurs() {
        let mut fiches = liste(20);
        let mut sn = f(50);
        sn.sorte = "lieu";
        sn.pays = vec!["sn".into()];
        sn.publie_le = t0() - Duration::days(5);
        fiches.push(sn);
        let l = Lecteur { ici: Some("sn".into()), ..Lecteur::default() };
        let r = composer(fiches, &l, &Choix::default(), t0());
        assert!(r.iter().position(|x| x.fiche.cle == "f050").unwrap() < 4);
        assert!(!r[4].raison.personnelle());
        assert_eq!(r.iter().find(|x| x.fiche.cle == "f050").unwrap().raison, Raison::avec("ici", "sn"));
    }

    #[test]
    fn region_langue_et_ami() {
        let l = Lecteur { ici: Some("sn".into()), langues_suivies: vec!["wol".into()], ..Lecteur::default() };
        let mut ml = f(1);
        ml.pays = vec!["ml".into()];
        let mut wol = f(2);
        wol.langues = vec!["wol".into()];
        let mut ami = f(3);
        ami.partage_par_ami = Some("Kofi".into());
        let r = composer(vec![ml, wol, ami], &l, &Choix::default(), t0());
        let raison = |cle: &str| r.iter().find(|x| x.fiche.cle == cle).unwrap().raison.clone();
        assert_eq!(raison("f001"), Raison::avec("region", "ouest"));
        assert_eq!(raison("f002"), Raison::avec("langue", "wol"));
        assert_eq!(raison("f003"), Raison::avec("ami", "Kofi"));
        assert_eq!(r[0].fiche.cle, "f003", "une carte partagée par un ami passe devant");
    }

    #[test]
    fn un_contenu_termine_ne_parait_pas() {
        let mut fini = f(1);
        fini.fin = Some(t0() - Duration::days(1));
        assert!(composer(vec![fini], &Lecteur::default(), &Choix::default(), t0()).is_empty());
        let mut bientot = f(2);
        bientot.fin = Some(t0() + Duration::days(1));
        assert_eq!(composer(vec![bientot], &Lecteur::default(), &Choix::default(), t0())[0].raison.cle, "finit");
    }

    #[test]
    fn envie_application_et_mots_filtrent() {
        let mut fiches = liste(8);
        fiches[0].texte = normaliser("Le mafé du Sénégal");
        let par_envie = Choix { envie: Some("ecouter".into()), ..Choix::default() };
        assert!(composer(fiches.clone(), &Lecteur::default(), &par_envie, t0()).iter().all(|x| x.fiche.sorte == "mot"));
        let par_appli = Choix { application: Some("codimoi".into()), ..Choix::default() };
        assert!(composer(fiches.clone(), &Lecteur::default(), &par_appli, t0()).iter().all(|x| x.fiche.application == "codimoi"));
        let par_mots = Choix { mots: Some(normaliser("SENEGAL mafe")), ..Choix::default() };
        let r = composer(fiches, &Lecteur::default(), &par_mots, t0());
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].fiche.cle, "f000");
    }

    #[test]
    fn partenaires_pas_au_debut_rares_jamais_pres_d_un_contenu_douloureux() {
        let s = intercaler(rangees(60), Ajouts { partenaires: partenaires(5), ..Ajouts::default() }, &Reglage::default());
        let i = positions(&s, |e| matches!(e, Element::Partenaire { .. }));
        assert!(i[0] >= 9, "{i:?}");
        assert!(i.len() >= 2);
        for w in i.windows(2) {
            assert!(w[1] - w[0] > 14, "{i:?}");
        }
        let mut douloureux = rangees(60);
        for x in &mut douloureux {
            x.fiche.sensible = Some(Sensible::Memoire);
        }
        let s = intercaler(douloureux, Ajouts { partenaires: partenaires(5), jeux: (0..9).map(jeu).collect(), ..Ajouts::default() }, &Reglage::default());
        assert!(s.iter().all(|e| !e.est_ajout()), "aucune carte ajoutée à côté d'un contenu douloureux");
    }

    #[test]
    fn partenaire_jamais_a_cote_d_une_carte_d_ami_et_pres_du_meme_pays() {
        let mut fil = rangees(30);
        for x in &mut fil {
            x.fiche.partage_par_ami = Some("Awa".into());
        }
        let s = intercaler(fil, Ajouts { partenaires: partenaires(2), ..Ajouts::default() }, &Reglage::default());
        assert!(positions(&s, |e| matches!(e, Element::Partenaire { .. })).is_empty());

        let mut fil = rangees(30);
        for x in &mut fil {
            x.fiche.pays = vec!["gh".into()];
        }
        let mut p = partenaires(2);
        p[1].pays = vec!["gh".into()];
        let s = intercaler(fil, Ajouts { partenaires: p, ..Ajouts::default() }, &Reglage::default());
        let Some(Element::Partenaire { annonce, voisin }) = s.iter().find(|e| matches!(e, Element::Partenaire { .. })) else {
            panic!("aucun partenaire")
        };
        assert_eq!(annonce.cle, "p1");
        assert_eq!(voisin.as_deref(), Some("gh"));
    }

    fn questions(n: usize) -> Tirage {
        Tirage::nouveau((0..n).map(|i| Question { cle: format!("q{i}"), application: format!("a{i}"), format: "inviter".into(), ..Question::default() }).collect())
    }

    #[test]
    fn vingt_publications_au_moins_avant_chaque_question() {
        // Avec toutes les autres cartes en concurrence, puis seules.
        let charge = Ajouts {
            jeux: (0..40).map(jeu).collect(),
            decouvrir: (100..140).map(f).collect(),
            partenaires: partenaires(9),
            applications: vec!["afrolang", "rootstree", "afrozmarket", "humantech", "ideaforces"],
            bienvenue: true,
            questions: questions(12),
            ..Ajouts::default()
        };
        for (ajouts, attendu) in [(charge, 5), (Ajouts { questions: questions(12), ..Ajouts::default() }, 5)] {
            let s = intercaler(rangees(110), ajouts, &Reglage::default());
            let avant: Vec<usize> = positions(&s, |e| matches!(e, Element::Question(_)))
                .into_iter()
                .map(|i| s[..i].iter().filter(|e| !e.est_ajout()).count())
                .collect();
            assert_eq!(avant.len(), attendu, "{avant:?}");
            assert!(avant[0] >= 20 && avant.windows(2).all(|w| w[1] - w[0] >= 20), "{avant:?}");
        }
    }

    #[test]
    fn pas_de_question_a_cote_d_une_nouvelle_grave() {
        let mut fil = rangees(30);
        for r in &mut fil[18..24] {
            r.fiche.texte = normaliser("Le décès de notre oncle");
        }
        let s = intercaler(fil, Ajouts { questions: questions(3), ..Ajouts::default() }, &Reglage::default());
        let i = positions(&s, |e| matches!(e, Element::Question(_)));
        assert_eq!(i, vec![25], "elle attend d'être loin des six annonces");
    }

    #[test]
    fn cadences_de_la_maquette() {
        let ajouts = Ajouts {
            jeux: (0..10).map(jeu).collect(),
            applications: vec!["afrolang", "rootstree", "afrozmarket", "humantech"],
            bienvenue: true,
            ..Ajouts::default()
        };
        let s = intercaler(rangees(30), ajouts, &Reglage::default());
        // Nombre de publications posées avant chaque carte ajoutée.
        let avant = |ok: &dyn Fn(&Element) -> bool| -> Vec<usize> {
            positions(&s, ok).into_iter().map(|i| s[..i].iter().filter(|e| !e.est_ajout()).count()).collect()
        };
        assert_eq!(avant(&|e| matches!(e, Element::Bienvenue)), vec![4], "« Bienvenue » en 5ᵉ position");
        assert_eq!(avant(&|e| matches!(e, Element::Jeu(_))), vec![3, 11, 19, 27]);
        assert_eq!(avant(&|e| matches!(e, Element::Application(_))), vec![7, 17, 27 + 1]);
    }

    #[test]
    fn jamais_deux_cartes_ajoutees_a_la_suite() {
        let ajouts = Ajouts {
            jeux: (0..20).map(jeu).collect(),
            decouvrir: (100..120).map(f).collect(),
            partenaires: partenaires(5),
            applications: vec!["afrolang", "rootstree", "afrozmarket", "humantech", "ideaforces", "sabbafrica"],
            bienvenue: true,
            profil: true,
            engager: true,
            questions: questions(6),
        };
        let s = intercaler(rangees(80), ajouts, &Reglage::default());
        for w in s.windows(2) {
            assert!(!(w[0].est_ajout() && w[1].est_ajout()));
        }
        assert!(!s.last().unwrap().est_ajout());
    }

    #[test]
    fn cartes_ajoutees_seulement_sur_le_fil_complet() {
        let ajouts = Ajouts { jeux: (0..5).map(jeu).collect(), partenaires: partenaires(2), bienvenue: true, ..Ajouts::default() };
        let complet = fil_complet(liste(40), ajouts.clone(), &Lecteur::default(), &Choix::default(), &Reglage::default(), t0());
        assert!(complet.iter().any(Element::est_ajout));
        let jouer = Choix { envie: Some("jouer".into()), ..Choix::default() };
        let s = fil_complet(liste(40), ajouts, &Lecteur::default(), &jouer, &Reglage::default(), t0());
        assert_eq!(s.len(), 5, "sous « Jouer », les parties sont des cartes ordinaires, sans partenaire ni bienvenue");
        assert!(s.iter().all(|e| matches!(e, Element::Publication(r) if r.fiche.sorte == "jeu")));
    }

    #[test]
    fn chaque_envie_est_connue_et_compte_ses_cartes() {
        assert!(envie_connue("relier") && !envie_connue("relier2"));
        let a = Ajouts { jeux: (0..3).map(jeu).collect(), ..Ajouts::default() };
        assert_eq!(compter_envie(&liste(8), &a, "jouer", t0()), 3);
        assert_eq!(compter_envie(&liste(8), &a, "ecouter", t0()), 2);
    }
}
