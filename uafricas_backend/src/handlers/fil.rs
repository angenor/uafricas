//! GET /api/fil : le fil d'actualité composé par le serveur (note du fil v2,
//! partie 6 ; étape 1 de `CONSIGNE-CLAUDE-CODE.md`).
//!
//! Les cartes viennent des routes de liste qui servaient déjà la page
//! d'accueil, APPELÉES ICI telles quelles, avec les paramètres que le
//! navigateur leur passait : chaque carte reçoit exactement la donnée qu'elle
//! affichait. Rien n'est réécrit des requêtes des modules. La règle d'ordre est
//! dans `services::fil`, pure et testée.
//!
//! Une composition est gardée 30 minutes (`RegistreFil`) : la page suivante est
//! lue dans la même liste, si bien que ce qui a déjà été vu ne bouge plus.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, NaiveDate, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::services::fil_questions::{self, Tirage};
use crate::errors::ApiErreur;
use crate::handlers::{
    afrolang, annonces, codimoi, element_social, evenements, experts, fiche_pays_social, fil_contenus,
    gouvernance, media_social, partenaires, profil_social, retrouve_amis_public, sabbatiques, vidafrica,
};
use crate::services::fil::{
    self as regle, Ajout, Ajouts, Choix, Element, Fiche, Lecteur, Partenaire, Raison, Reglage, Sensible,
};
use crate::services::jeu_fil;
use crate::services::{publication, reaction};
use crate::ApiResponse;

/// Nombre d'éléments demandés à chaque source, comme la page le faisait.
const PAR_SOURCE: &str = "page=1&par_page=30";
/// Cartes rendues au premier appel, puis à chaque suite (partie 6 : 9, puis 6).
const PREMIERE_PAGE: usize = 9;
const PAGE_MAX: usize = 20;
/// Durée de vie d'une composition (note du 20/12, partie 9).
const DUREE_MEMBRE: Duration = Duration::from_secs(30 * 60);
/// Un visiteur reçoit une composition commune, refaite toutes les 5 minutes.
const DUREE_VISITEUR: Duration = Duration::from_secs(5 * 60);
/// Une recherche d'un membre est gardée 2 minutes : la recherche du site
/// interroge le fil à chaque mot tapé.
const DUREE_RECHERCHE: Duration = Duration::from_secs(2 * 60);
const COMPOSITIONS_MAX: usize = 2_000;

/// Les applications présentées, dans l'ordre de la maquette v2 (partie 6),
/// puis les autres. Identifiants de `utils/navigation-modules.ts`.
pub const APPLICATIONS_PRESENTEES: [&str; 21] = [
    "afrolang", "rootstree", "afrozmarket", "humantech", "ideaforces", "sabbafrica", "codimoi", "afripulse",
    "diapertise", "factcheck", "goodways", "africalive", "librafrica", "muniversa", "africans_international",
    "vidafrica", "tele", "radio", "afroculture", "africonnect", "dix_projets",
];

// ── Registre des compositions ───────────────────────────────────────────────

struct Composition {
    cree: Instant,
    duree: Duration,
    /// `None` pour une composition de visiteur.
    lecteur: Option<Uuid>,
    choix: Choix,
    cartes: Arc<Vec<Value>>,
    total: usize,
    par_application: Arc<HashMap<&'static str, usize>>,
}

/// Compositions en mémoire, partagées entre workers (mono-instance, comme
/// `RegistreAppels`). Purge paresseuse à chaque écriture.
#[derive(Clone, Default)]
pub struct RegistreFil {
    inner: Arc<Mutex<HashMap<String, Arc<Composition>>>>,
}

impl RegistreFil {
    pub fn new() -> Self {
        Self::default()
    }

    fn lire(&self, cle: &str) -> Option<Arc<Composition>> {
        let carte = self.inner.lock().ok()?;
        carte.get(cle).filter(|c| c.cree.elapsed() < c.duree).cloned()
    }

    fn garder(&self, cle: String, c: Composition) -> Arc<Composition> {
        let c = Arc::new(c);
        if let Ok(mut carte) = self.inner.lock() {
            carte.retain(|_, x| x.cree.elapsed() < x.duree);
            if carte.len() >= COMPOSITIONS_MAX {
                if let Some(plus_vieille) = carte.iter().min_by_key(|(_, x)| x.cree).map(|(k, _)| k.clone()) {
                    carte.remove(&plus_vieille);
                }
            }
            carte.insert(cle, c.clone());
        }
        c
    }
}

// ── Paramètres et réponse ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct FilParams {
    /// Une des six envies ; absente = « Tout ».
    pub envie: Option<String>,
    /// Identifiant d'application du menu (`activites` pour les jeux).
    pub application: Option<String>,
    /// Mots cherchés (« Dans le fil »). `recherche` : le nom que la recherche
    /// du site passe à toutes ses rubriques.
    #[serde(alias = "recherche")]
    pub q: Option<String>,
    /// Curseur rendu par l'appel précédent.
    pub apres: Option<String>,
    pub limite: Option<usize>,
}

#[derive(Serialize)]
struct RaisonSortie<'a> {
    cle: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    valeur: Option<&'a str>,
    /// Nom à afficher quand la valeur est un code de langue.
    #[serde(skip_serializing_if = "Option::is_none")]
    nom: Option<&'a str>,
}

#[derive(Serialize)]
struct FilReponse {
    cartes: Vec<Value>,
    /// Curseur de la suite ; absent quand tout a été servi (« Vous avez tout vu »).
    suivant: Option<String>,
    /// Publications de ce choix (la pastille de l'envie choisie).
    total: usize,
    /// Publications par application, pour « Filtrer le fil » (premier appel seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    par_application: Option<Arc<HashMap<&'static str, usize>>>,
}

// ── Route ───────────────────────────────────────────────────────────────────

pub async fn fil(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    registre: web::Data<RegistreFil>,
    params: web::Query<FilParams>,
) -> Result<HttpResponse, ApiErreur> {
    let lecteur = fiche_pays_social::extraire_utilisateur_id(&req);
    let choix = lire_choix(&params)?;
    let limite = params.limite.unwrap_or(PREMIERE_PAGE).clamp(1, PAGE_MAX);

    // La suite d'une composition gardée, si elle est encore là et au même lecteur.
    let (instantane, offset, premier) = match params.apres.as_deref().and_then(lire_curseur) {
        Some((id, offset)) => match registre.lire(&id).filter(|c| c.lecteur == lecteur && c.choix == choix) {
            Some(c) => ((id, c), offset, false),
            None => (composer(&req, &pool, &registre, lecteur, &choix).await?, offset, false),
        },
        None => (composer(&req, &pool, &registre, lecteur, &choix).await?, 0, true),
    };
    let (id, c) = instantane;
    let fin = (offset + limite).min(c.cartes.len());
    let mut cartes = c.cartes.get(offset..fin).map(<[Value]>::to_vec).unwrap_or_default();
    joindre_reactions(pool.get_ref(), &mut cartes, lecteur).await;
    joindre_rappels(pool.get_ref(), &mut cartes, lecteur).await;
    let suivant = (fin < c.cartes.len()).then(|| format!("{id}.{fin}"));

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(FilReponse {
            cartes,
            suivant,
            total: c.total,
            par_application: premier.then(|| c.par_application.clone()),
        }),
        error: None,
    }))
}

fn lire_choix(p: &FilParams) -> Result<Choix, ApiErreur> {
    let propre = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let envie = propre(&p.envie);
    if let Some(e) = envie.as_deref() {
        if !regle::envie_connue(e) {
            return Err(ApiErreur::Validation(format!("Envie inconnue : {e}")));
        }
    }
    let application = propre(&p.application);
    if application.as_deref().is_some_and(|a| a.len() > 40 || !a.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
        return Err(ApiErreur::Validation("Application inconnue".into()));
    }
    let mots = propre(&p.q).map(|q| regle::normaliser(&q.chars().take(80).collect::<String>()));
    let mots = mots.filter(|m| m.chars().count() >= 2);
    Ok(Choix { envie, application, mots })
}

fn lire_curseur(s: &str) -> Option<(String, usize)> {
    let (id, offset) = s.split_once('.')?;
    (id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit())).then_some(())?;
    Some((id.to_string(), offset.parse().ok()?))
}

/// Compose (ou relit, pour un visiteur) le fil entier de ce choix.
async fn composer(
    req: &HttpRequest,
    pool: &web::Data<PgPool>,
    registre: &RegistreFil,
    lecteur: Option<Uuid>,
    choix: &Choix,
) -> Result<(String, Arc<Composition>), ApiErreur> {
    // Les visiteurs partagent une composition par choix : sans elle, chaque
    // visite lancerait les quinze requêtes de liste. La recherche d'un membre
    // est relue aussi, brièvement. Sinon, un membre reçoit un fil neuf : ce
    // qu'il vient de publier y paraît.
    let duree = match (lecteur, &choix.mots) {
        (None, _) => DUREE_VISITEUR,
        (Some(_), Some(_)) => DUREE_RECHERCHE,
        (Some(_), None) => DUREE_MEMBRE,
    };
    let cle_partagee = (lecteur.is_none() || choix.mots.is_some()).then(|| {
        let bout = |s: &Option<String>| s.clone().unwrap_or_default();
        let qui = lecteur.map(|u| u.to_string()).unwrap_or_default();
        let brut = format!("{qui}|{}|{}|{}", bout(&choix.envie), bout(&choix.application), bout(&choix.mots));
        Sha256::digest(brut.as_bytes()).iter().take(16).map(|o| format!("{o:02x}")).collect::<String>()
    });
    if let Some(cle) = cle_partagee.as_deref() {
        if let Some(c) = registre.lire(cle) {
            return Ok((cle.to_string(), c));
        }
    }

    let t = Utc::now();
    let contexte = charger_lecteur(pool.get_ref(), lecteur).await;
    let (fiches, mut ajouts) = collecter(req, pool, lecteur, &contexte, choix).await;
    // Les questions n'entrent que dans le fil complet.
    if choix.envie.is_none() && choix.application.is_none() && choix.mots.is_none() {
        ajouts.questions = Tirage::nouveau(fil_questions::preparer(pool.get_ref(), lecteur, t.date_naive()).await);
    }
    let reglage = sqlx::query_as::<_, Reglage>(
        "SELECT jeu_premier, jeu_pas, application_premier, application_pas, decouvrir_premier, decouvrir_pas,
                partenaire_premier, partenaire_ecart, bienvenue_rang, profil_premier, profil_pas, engager_pas,
                question_premier, question_pas
           FROM social.fil_reglage WHERE id",
    )
    .fetch_optional(pool.get_ref())
    .await
    .ok()
    .flatten()
    .unwrap_or_default();

    let mut par_application: HashMap<&'static str, usize> = HashMap::new();
    for f in fiches.iter().chain(ajouts.jeux.iter()).chain(ajouts.decouvrir.iter()) {
        if f.fin.is_none_or(|fin| fin > t) {
            *par_application.entry(f.application).or_default() += 1;
        }
    }

    let elements = regle::fil_complet(fiches, ajouts, &contexte.lecteur, choix, &reglage, t);
    let total = elements.iter().filter(|e| !e.est_ajout()).count();
    let cartes: Vec<Value> = elements.into_iter().map(|e| sortie(e, &contexte.noms_langues)).collect();

    let id = cle_partagee.unwrap_or_else(|| Uuid::new_v4().simple().to_string());
    let c = registre.garder(
        id.clone(),
        Composition {
            cree: Instant::now(),
            duree,
            lecteur,
            choix: choix.clone(),
            cartes: Arc::new(cartes),
            total,
            par_application: Arc::new(par_application),
        },
    );
    Ok((id, c))
}

/// Une carte telle que l'écran la reçoit : `genre` dit quel composant la monte.
fn sortie(e: Element, noms_langues: &HashMap<String, String>) -> Value {
    let raison = |r: &Raison| {
        let nom = (r.cle == "langue").then(|| r.valeur.as_deref().and_then(|v| noms_langues.get(v))).flatten();
        serde_json::to_value(RaisonSortie { cle: r.cle, valeur: r.valeur.as_deref(), nom: nom.map(String::as_str) })
            .unwrap_or(Value::Null)
    };
    match e {
        Element::Publication(r) => json!({
            "cle": r.fiche.cle, "genre": r.fiche.genre, "sorte": r.fiche.sorte,
            "application": r.fiche.application, "raison": raison(&r.raison),
            "cible": cible_sortie(&r.fiche), "sobre": sobre_sortie(&r.fiche), "donnee": r.fiche.donnee,
        }),
        Element::Jeu(f) => json!({ "cle": f.cle, "genre": "jeu", "sorte": "jeu", "application": f.application, "donnee": f.donnee }),
        Element::Decouvrir(f) => json!({
            "cle": f.cle, "genre": "decouvrir", "sorte": f.sorte, "application": f.application,
            "cible": cible_sortie(&f), "sobre": sobre_sortie(&f), "donnee": f.donnee,
        }),
        Element::Partenaire { annonce, voisin } => json!({
            "cle": annonce.cle, "genre": "partenaire", "sorte": "partenaire", "donnee": annonce.donnee, "voisin": voisin,
        }),
        Element::Application(id) => json!({ "cle": format!("application-{id}"), "genre": "application", "sorte": "application", "application": id }),
        Element::Bienvenue => json!({ "cle": "bienvenue", "genre": "bienvenue", "sorte": "bienvenue" }),
        Element::Profil => json!({ "cle": "profil", "genre": "profil", "sorte": "profil" }),
        Element::Question(q) => json!({
            "cle": format!("question-{}", q.cle), "genre": "question", "sorte": "question", "application": q.application, "donnee": q.donnee,
        }),
        Element::Engager => json!({ "cle": "engager", "genre": "engager", "sorte": "engager" }),
    }
}

fn cible_sortie(f: &Fiche) -> Value {
    f.cible.map_or(Value::Null, |(t, id)| json!({ "type": t, "id": id }))
}

/// Ronde sobre : la sensibilité de la carte, sinon celle de son type.
fn sobre_sortie(f: &Fiche) -> Value {
    let sobre = match f.sensible {
        Some(Sensible::Memoire) => Some(reaction::Sobre::Memoire),
        Some(Sensible::Personne) if texte(&f.donnee, &["nature"]) == Some("merci") => Some(reaction::Sobre::Merci),
        Some(Sensible::Personne) => Some(reaction::Sobre::Personne),
        None => f.cible.and_then(|(t, _)| reaction::sobre_du_type(t)),
    };
    sobre.map_or(Value::Null, |s| Value::from(s.cle()))
}

/// Ajoute à chaque carte d'une page le résumé de ses réactions, lu à l'instant :
/// la composition gardée ne fige jamais les réactions, et « la mienne » n'est
/// servie qu'au lecteur lui-même.
async fn joindre_reactions(pool: &PgPool, cartes: &mut [Value], lecteur: Option<Uuid>) {
    let cible = |c: &Value| -> Option<(String, Uuid)> {
        let x = c.get("cible")?;
        Some((x.get("type")?.as_str()?.to_string(), uuid(x, &["id"])?))
    };
    let cibles: Vec<(String, Uuid)> = cartes.iter().filter_map(cible).collect();
    let resumes = match reaction::resumes(pool, &cibles, lecteur).await {
        Ok(r) => r,
        Err(e) => {
            log::error!("Fil : réactions illisibles : {e}");
            return;
        }
    };
    for c in cartes.iter_mut() {
        if let Some(r) = cible(c).and_then(|k| resumes.get(&k)) {
            if let Some(o) = c.as_object_mut() {
                o.insert("reactions".into(), serde_json::to_value(r).unwrap_or(Value::Null));
            }
        }
    }
}

/// « Me prévenir » du lecteur sur les événements de la page, lu à chaque
/// page comme les réactions (la composition gardée ne le fige pas).
async fn joindre_rappels(pool: &PgPool, cartes: &mut [Value], lecteur: Option<Uuid>) {
    let Some(moi) = lecteur else { return };
    let id_evenement = |c: &Value| -> Option<Uuid> {
        (c.get("genre")?.as_str()? == "evenement").then(|| uuid(c, &["donnee", "id"]))?
    };
    let ids: Vec<Uuid> = cartes.iter().filter_map(id_evenement).collect();
    let rappels = evenements::mes_rappels(pool, moi, &ids).await;
    for c in cartes.iter_mut() {
        let Some(id) = id_evenement(c) else { continue };
        let rappel = rappels.get(&id).map(|e| json!({ "actif": true, "par_email": e })).unwrap_or(json!({ "actif": false, "par_email": false }));
        if let Some(d) = c.get_mut("donnee").and_then(Value::as_object_mut) {
            d.insert("rappel".into(), rappel);
        }
    }
}

// ── Le lecteur ──────────────────────────────────────────────────────────────

struct Contexte {
    lecteur: Lecteur,
    /// Amis du lecteur : identifiant → prénom.
    amis: HashMap<Uuid, String>,
    /// Nom de pays en minuscules → ISO2 en minuscules.
    pays: HashMap<String, String>,
    /// Code de langue suivie → nom.
    noms_langues: HashMap<String, String>,
}

async fn charger_lecteur(pool: &PgPool, lecteur: Option<Uuid>) -> Contexte {
    let pays: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT LOWER(nom), LOWER(code_iso2) FROM shared.pays WHERE code_iso2 IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .collect();

    let mut c = Contexte { lecteur: Lecteur::default(), amis: HashMap::new(), pays, noms_langues: HashMap::new() };
    let Some(uid) = lecteur else { return c };

    if let Ok(Some((ici, origine))) = sqlx::query_as::<_, (Option<String>, Option<String>)>(
        "SELECT LOWER(pr.code_iso2), LOWER(po.code_iso2)
           FROM iam.utilisateur u
           LEFT JOIN shared.pays pr ON pr.id = u.pays_residence_id
           LEFT JOIN shared.pays po ON po.id = u.pays_origine_id
          WHERE u.id = $1",
    )
    .bind(uid)
    .fetch_optional(pool)
    .await
    {
        // Le pays d'origine est « suivi » ; celui où l'on vit est « près de chez vous ».
        c.lecteur.pays_suivis = origine.filter(|o| Some(o) != ici.as_ref()).into_iter().collect();
        c.lecteur.ici = ici;
    }

    let langues: Vec<(String, String)> = sqlx::query_as(
        "SELECT l.code, l.nom FROM afrolang.espace_liste e
           JOIN afrolang.langue l ON l.code = e.code
          WHERE e.utilisateur_id = $1 AND e.liste = 'suivis'",
    )
    .bind(uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    c.lecteur.langues_suivies = langues.iter().map(|(code, _)| code.clone()).collect();
    c.noms_langues = langues.into_iter().collect();

    c.amis = sqlx::query_as::<_, (Uuid, Option<String>)>(
        "SELECT u.id, u.prenom FROM social.amitie a
           JOIN iam.utilisateur u ON u.id = CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END
          WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1) AND u.deleted_at IS NULL",
    )
    .bind(uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(id, prenom)| (id, prenom.unwrap_or_default()))
    .collect();
    c
}

// ── Collecte ────────────────────────────────────────────────────────────────

/// Le champ `data` d'une réponse de route de liste, ou rien si elle échoue :
/// une source en panne retire ses cartes, elle ne casse pas le fil.
async fn donnee(reponse: Result<HttpResponse, ApiErreur>) -> Option<Value> {
    let reponse = reponse.ok()?;
    if !reponse.status().is_success() {
        return None;
    }
    let octets = actix_web::body::to_bytes(reponse.into_body()).await.ok()?;
    let mut v: Value = serde_json::from_slice(&octets).ok()?;
    Some(v.get_mut("data")?.take())
}

fn tableau(v: Option<Value>, champ: &str) -> Vec<Value> {
    match v {
        Some(Value::Object(mut o)) => match o.remove(champ) {
            Some(Value::Array(a)) => a,
            _ => Vec::new(),
        },
        Some(Value::Array(a)) if champ.is_empty() => a,
        _ => Vec::new(),
    }
}

fn texte<'a>(v: &'a Value, chemin: &[&str]) -> Option<&'a str> {
    chemin.iter().try_fold(v, |v, k| v.get(*k))?.as_str()
}

fn date(v: &Value, chemin: &[&str]) -> Option<DateTime<Utc>> {
    let s = texte(v, chemin)?;
    DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Utc)).or_else(|| {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().and_then(|d| d.and_hms_opt(23, 59, 59)).map(|d| d.and_utc())
    })
}

fn uuid(v: &Value, chemin: &[&str]) -> Option<Uuid> {
    texte(v, chemin).and_then(|s| Uuid::parse_str(s).ok())
}

/// Tout le texte d'une carte, sans les adresses, pour « Dans le fil ».
fn texte_cherche(v: &Value) -> String {
    fn parcourir(v: &Value, sortie: &mut String) {
        match v {
            Value::String(s) if !s.starts_with('/') && !s.starts_with("http") && s.len() < 2_000 => {
                sortie.push_str(s);
                sortie.push(' ');
            }
            Value::Array(a) => a.iter().for_each(|x| parcourir(x, sortie)),
            Value::Object(o) => o.values().for_each(|x| parcourir(x, sortie)),
            _ => {}
        }
    }
    let mut s = String::new();
    parcourir(v, &mut s);
    regle::normaliser(&s)
}

/// Retire toute adresse e-mail de la donnée d'une carte. Plusieurs routes de
/// liste reprises ici la servent avec l'auteur (annonce, séjour, expert,
/// événement) ; aucune carte ne l'affiche, et le fil ne la relaie pas.
fn retirer_emails(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.remove("email");
            o.values_mut().for_each(retirer_emails);
        }
        Value::Array(a) => a.iter_mut().for_each(retirer_emails),
        _ => {}
    }
}

/// Fabrique une fiche à partir de la donnée d'une carte.
struct Patron<'a> {
    ctx: &'a Contexte,
}

impl Patron<'_> {
    #[allow(clippy::too_many_arguments)]
    fn fiche(
        &self,
        genre: &'static str,
        id: &str,
        sorte: &'static str,
        application: &'static str,
        donnee: Value,
        publie_le: Option<DateTime<Utc>>,
        auteur: Option<Uuid>,
        partageur: bool,
        pays_noms: &[&str],
    ) -> Fiche {
        let mut donnee = donnee;
        retirer_emails(&mut donnee);
        let pays = pays_noms
            .iter()
            .filter_map(|n| self.ctx.pays.get(&n.trim().to_lowercase()).cloned())
            .collect();
        let partage_par_ami = partageur
            .then(|| auteur.and_then(|a| self.ctx.amis.get(&a)).cloned())
            .flatten()
            .filter(|p| !p.is_empty());
        Fiche {
            cle: format!("{genre}-{id}"),
            genre,
            sorte,
            application,
            auteur,
            pays,
            langues: Vec::new(),
            publie_le: publie_le.unwrap_or_else(Utc::now),
            fin: None,
            direct: false,
            sensible: None,
            partage_par_ami,
            ajout: None,
            cible: cible_de(genre, id, &donnee),
            texte: texte_cherche(&donnee),
            donnee,
        }
    }
}

/// Le contenu que montre une carte, pour les réactions. Un partage vise le
/// contenu partagé : ses réactions s'additionnent d'un partage à l'autre.
/// Un type que `services/reaction.rs` ne connaît pas ne donne rien.
fn cible_de(genre: &str, id: &str, d: &Value) -> Option<(&'static str, Uuid)> {
    let connu = |chemin: &[&str]| texte(d, chemin).and_then(reaction::type_connu);
    let propre = || Uuid::parse_str(id).ok();
    match genre {
        "codimoi" => Some(("codimoi", propre()?)),
        "publication" => Some(("publication", propre()?)),
        "gouvernance" => Some((connu(&["type"])?, propre()?)),
        "territoire_partage" => Some(("fiche_pays", uuid(d, &["fiche", "id"])?)),
        "element_partage" => Some((connu(&["element", "type_objet"])?, uuid(d, &["element", "objet_id"])?)),
        "profil_partage" => Some(("profil", uuid(d, &["profil", "id"])?)),
        "contribution_partage" => Some((connu(&["contribution", "type_contribution"])?, uuid(d, &["contribution", "id"])?)),
        "video_partage" => Some(("video", uuid(d, &["video", "id"])?)),
        "media_partage" => Some((connu(&["media", "type_media"])?, uuid(d, &["media", "media_id"])?)),
        "afrolang_direct" => Some(("salle_afrolang", propre()?)),
        "avis_recherche" => Some(("avis_recherche", propre()?)),
        "annonce" => Some(("annonce", propre()?)),
        "sabbatique" => Some(("programme_sabbatique", propre()?)),
        "expert" => Some(("profil", propre()?)),
        "evenement" => Some(("evenement", propre()?)),
        // Une carte par sens : on réagit au premier mot validé.
        "mot" => Some(("mot_lexique", d.get("mots")?.get(0).and_then(|m| uuid(m, &["id"]))?)),
        "decouvrir" => {
            let t = match texte(d, &["genre"]) {
                Some("plat") => "recette_culinaire",
                Some("personnalite") => "personnalite_connue",
                Some("decouverte") => "decouverte",
                _ => "site_touristique",
            };
            Some((t, uuid(d, &["id"])?))
        }
        _ => None,
    }
}

fn sorte_contribution(type_contribution: &str) -> (&'static str, &'static str) {
    match type_contribution {
        "factcheck" => ("verite", "factcheck"),
        "ideaforces" => ("idee", "ideaforces"),
        _ => ("pratique", "goodways"),
    }
}

/// Mots validés du lexique d'AfroLang (migration 70), une carte par sens :
/// le mot dans chacune des langues où il a été validé.
const SQL_MOTS: &str = r#"
WITH codes AS (
  SELECT nom_norm, MIN(code) AS code FROM afrolang.nom_langue
   GROUP BY nom_norm HAVING COUNT(DISTINCT code) = 1
)
SELECT md5(m.signification_norm) AS cle,
       MIN(m.signification) AS signification,
       MAX(COALESCE(m.decide_at, m.created_at)) AS le,
       jsonb_agg(jsonb_build_object('id', m.id, 'langue', m.langue, 'code', c.code, 'mot', m.mot,
                                    'prononciation', m.prononciation) ORDER BY m.langue)::text AS mots,
       COALESCE(array_agg(DISTINCT c.code) FILTER (WHERE c.code IS NOT NULL), '{}') AS codes
  FROM afrolang.mot_lexique m
  LEFT JOIN codes c ON c.nom_norm = m.langue_norm
 WHERE m.etat = 'valide'
 GROUP BY m.signification_norm
 ORDER BY le DESC
 LIMIT 20
"#;

#[derive(sqlx::FromRow)]
struct LigneMot {
    cle: String,
    signification: String,
    le: DateTime<Utc>,
    mots: String,
    codes: Vec<String>,
}

async fn collecter(
    req: &HttpRequest,
    pool: &web::Data<PgPool>,
    lecteur: Option<Uuid>,
    ctx: &Contexte,
    choix: &Choix,
) -> (Vec<Fiche>, Ajouts) {
    // `from_query` n'échoue pas sur ces paramètres fixes ; `?` ne sert qu'au typage.
    fn q<T: DeserializeOwned>() -> Option<web::Query<T>> {
        web::Query::from_query(PAR_SOURCE).ok()
    }
    fn q_n<T: DeserializeOwned>(par_page: u32) -> Option<web::Query<T>> {
        web::Query::from_query(&format!("page=1&par_page={par_page}")).ok()
    }
    let (
        posts, contributions, p_fiches, p_elements, p_profils, p_contrib, p_videos, p_medias, salles, avis, annonces_,
        programmes, experts_, evenements_, contenus, publicites, cartes_jeu, mots, publications_,
    ) = tokio::join!(
        async { donnee(codimoi::lister_posts(pool.clone(), req.clone(), q()?).await).await },
        async { 
            let choix = web::Query::from_query(&format!("{PAR_SOURCE}&fil=true")).ok()?;
            donnee(gouvernance::lister_contributions(req.clone(), pool.clone(), choix).await).await
        },
        async { donnee(fiche_pays_social::lister_partages(pool.clone(), q()?).await).await },
        async { donnee(element_social::lister_partages_elements(pool.clone(), q()?).await).await },
        async { donnee(profil_social::lister_partages_profils(pool.clone(), q()?).await).await },
        async { donnee(gouvernance::lister_partages_contributions(pool.clone(), q()?).await).await },
        async { donnee(vidafrica::lister_partages_videos(pool.clone(), q()?).await).await },
        async { donnee(media_social::lister_partages_medias(pool.clone(), q()?).await).await },
        // Les salles EN DIRECT : la page n'en voyait que parmi les 30 plus
        // récentes ; 100 est le plafond de la route.
        async {
            donnee(afrolang::lister_salles(pool.clone(), q_n(100)?).await).await
        },
        async { donnee(retrouve_amis_public::rechercher_avis_publics(pool.clone(), q()?).await).await },
        async { donnee(annonces::lister_annonces(pool.clone(), q()?).await).await },
        async { donnee(sabbatiques::lister_programmes(pool.clone(), q()?).await).await },
        async { donnee(experts::lister_experts(pool.clone(), q()?).await).await },
        async {
            donnee(evenements::lister_evenements(pool.clone(), q_n(50)?).await)
                .await
        },
        async { donnee(fil_contenus::contenus_du_fil(pool.clone()).await).await },
        // Les annonces ne paraissent que sur le fil complet : la route compte un
        // affichage à chaque appel, elle n'est donc appelée que pour lui.
        async {
            if choix.fil_complet() { donnee(partenaires::publicites_du_fil(pool.clone(), req.clone()).await).await } else { None }
        },
        jeu_fil::cartes_du_fil(pool.get_ref(), lecteur),
        sqlx::query_as::<_, LigneMot>(SQL_MOTS).fetch_all(pool.get_ref()),
        // Publications libres que CE lecteur peut lire (audience, blocages).
        publication::cartes(pool.get_ref(), lecteur, None, 60),
    );

    let p = Patron { ctx };
    let mut fiches: Vec<Fiche> = Vec::new();

    let posts = tableau(posts, "posts");
    let ids: Vec<Uuid> = posts.iter().filter_map(|d| uuid(d, &["id"])).collect();
    let sobres: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM culture.codimoi WHERE id = ANY($1) AND sobre").bind(&ids).fetch_all(pool.get_ref()).await.unwrap_or_default();
    for d in posts {
        let sorte = match texte(&d, &["type"]) {
            Some("bonne_pratique") => "pratique",
            Some("ressource_historique") => "document",
            Some("souvenir") => "souvenir",
            _ => "proverbe",
        };
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let (le, auteur, pays) = (date(&d, &["created_at"]), uuid(&d, &["auteur", "id"]), texte(&d, &["pays"]).map(str::to_string));
        let sobre = uuid(&d, &["id"]).is_some_and(|u| sobres.contains(&u));
        let mut f = p.fiche("codimoi", &id, sorte, "codimoi", d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>());
        if sobre {
            f.sensible = Some(Sensible::Memoire);
        }
        fiches.push(f);
    }
    for d in tableau(contributions, "contributions") {
        let (sorte, appli) = sorte_contribution(texte(&d, &["type"]).unwrap_or_default());
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let (le, auteur) = (date(&d, &["date_creation"]), uuid(&d, &["auteur", "id"]));
        let pays = texte(&d, &["localisation", "pays"]).map(str::to_string);
        fiches.push(p.fiche("gouvernance", &id, sorte, appli, d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>()));
    }
    // Les six sources de partage : l'auteur est la personne qui partage.
    let partages: [(&'static str, Vec<Value>); 6] = [
        ("territoire_partage", tableau(p_fiches, "partages")),
        ("element_partage", tableau(p_elements, "partages")),
        ("profil_partage", tableau(p_profils, "partages")),
        ("contribution_partage", tableau(p_contrib, "partages")),
        ("video_partage", tableau(p_videos, "partages")),
        ("media_partage", tableau(p_medias, "partages")),
    ];
    for (genre, lignes) in partages {
        for d in lignes {
            let (sorte, appli, pays): (&'static str, &'static str, Option<String>) = match genre {
                "territoire_partage" => ("lieu", "afripulse", texte(&d, &["fiche", "nom"]).map(str::to_string)),
                "element_partage" => {
                    let sorte = match texte(&d, &["element", "type_objet"]) {
                        Some("recette_culinaire") => "plat",
                        Some("personnalite_connue") => "personnalite",
                        Some("secteur_developpement") => "initiative",
                        _ => "lieu",
                    };
                    (sorte, "afripulse", texte(&d, &["element", "territoire_nom"]).map(str::to_string))
                }
                "profil_partage" => ("profil", "humantech", texte(&d, &["profil", "pays"]).map(str::to_string)),
                "contribution_partage" => {
                    let (s, a) = sorte_contribution(texte(&d, &["contribution", "type_contribution"]).unwrap_or_default());
                    (s, a, None)
                }
                "video_partage" => ("video", "vidafrica", None),
                _ => {
                    let radio = texte(&d, &["media", "type_media"]).is_some_and(|t| t.contains("radio"));
                    if radio { ("audio", "radio", None) } else { ("video", "tele", None) }
                }
            };
            let id = texte(&d, &["id"]).unwrap_or_default().to_string();
            let (le, auteur) = (date(&d, &["created_at"]), uuid(&d, &["auteur", "id"]));
            fiches.push(p.fiche(genre, &id, sorte, appli, d, le, auteur, true, &pays.as_deref().into_iter().collect::<Vec<_>>()));
        }
    }

    // Salles AfroLang en direct, avec leur langue de l'inventaire.
    let salles: Vec<Value> = tableau(salles, "salles")
        .into_iter()
        .filter(|s| s.get("sessions_en_cours").and_then(Value::as_i64).unwrap_or(0) > 0)
        .collect();
    let ids_salles: Vec<Uuid> = salles.iter().filter_map(|s| uuid(s, &["id"])).collect();
    let langues_salles: HashMap<Uuid, String> = if ids_salles.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (Uuid, String)>(
            "SELECT id, langue_inventaire FROM afrolang.salle WHERE id = ANY($1) AND langue_inventaire IS NOT NULL",
        )
        .bind(&ids_salles)
        .fetch_all(pool.get_ref())
        .await
        .unwrap_or_default()
        .into_iter()
        .collect()
    };
    for d in salles {
        let id = uuid(&d, &["id"]);
        let pays: Vec<String> = d
            .get("pays_origine")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| texte(x, &["nom"]).map(str::to_string)).collect())
            .unwrap_or_default();
        let le = date(&d, &["updated_at"]);
        let mut f = p.fiche("afrolang_direct", &id.map(|i| i.to_string()).unwrap_or_default(), "salle", "afrolang", d, le, None, false, &pays.iter().map(String::as_str).collect::<Vec<_>>());
        f.direct = true;
        f.langues = id.and_then(|i| langues_salles.get(&i).cloned()).into_iter().collect();
        fiches.push(f);
    }

    // Avis de recherche : l'auteur n'est jamais servi (anonymat garanti par le module).
    for d in tableau(avis, "avis") {
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let le = date(&d, &["created_at"]);
        let pays = texte(&d, &["pays", "nom"]).map(str::to_string);
        let mut f = p.fiche("avis_recherche", &id, "avis", "africonnect", d, le, None, false, &pays.as_deref().into_iter().collect::<Vec<_>>());
        f.sensible = Some(Sensible::Personne);
        fiches.push(f);
    }
    // Sur le fil complet, une annonce du marché par jour : du pays du membre si
    // possible, la même toute la journée. Sous une envie ou un mot, elles y sont toutes.
    let mut du_marche = tableau(annonces_, "annonces");
    if choix.fil_complet() && !du_marche.is_empty() {
        let chez_moi: Vec<Value> = du_marche
            .iter()
            .filter(|d| texte(d, &["pays"]).and_then(|n| ctx.pays.get(&n.to_lowercase())).is_some_and(|iso| ctx.lecteur.ici.as_ref() == Some(iso)))
            .cloned()
            .collect();
        if !chez_moi.is_empty() {
            du_marche = chez_moi;
        }
        let jour = Utc::now().timestamp() / 86_400;
        let graine = lecteur.map_or(0, |u| u.as_u128() as i64).wrapping_add(jour);
        let i = graine.rem_euclid(du_marche.len() as i64) as usize;
        du_marche = vec![du_marche.swap_remove(i)];
    }
    for d in du_marche {
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let (le, auteur) = (date(&d, &["created_at"]), uuid(&d, &["user", "uid"]));
        let pays = texte(&d, &["pays"]).map(str::to_string);
        fiches.push(p.fiche("annonce", &id, "annonce", "afrozmarket", d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>()));
    }
    for d in tableau(programmes, "programmes") {
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let (le, auteur, fin) = (date(&d, &["created_at"]), uuid(&d, &["user", "uid"]), date(&d, &["date_fin"]));
        let pays = texte(&d, &["pays"]).map(str::to_string);
        let mut f = p.fiche("sabbatique", &id, "sejour", "sabbafrica", d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>());
        f.fin = fin;
        fiches.push(f);
    }
    for d in tableau(experts_, "experts") {
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let le = date(&d, &["dateDerniereMiseAJour"]);
        let auteur = uuid(&d, &["id"]);
        let pays = texte(&d, &["pays"]).map(str::to_string);
        fiches.push(p.fiche("expert", &id, "expert", "diapertise", d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>()));
    }
    // Événements d'Africalive à venir ou en cours.
    for d in tableau(evenements_, "evenements") {
        let statut = texte(&d, &["statut"]).unwrap_or_default().to_string();
        if statut != "a_venir" && statut != "en_cours" {
            continue;
        }
        let id = texte(&d, &["id"]).unwrap_or_default().to_string();
        let (le, auteur) = (date(&d, &["created_at"]), uuid(&d, &["user", "uid"]));
        let fin = date(&d, &["date_heure_fin"]).or_else(|| date(&d, &["date_heure_debut"]).map(|x| x + chrono::Duration::hours(3)));
        let pays = texte(&d, &["pays"]).map(str::to_string);
        let mut f = p.fiche("evenement", &id, "evenement", "africalive", d, le, auteur, false, &pays.as_deref().into_iter().collect::<Vec<_>>());
        f.fin = fin;
        f.direct = statut == "en_cours";
        fiches.push(f);
    }
    // Mots du lexique d'AfroLang.
    for m in mots.unwrap_or_default() {
        let donnee = json!({
            "signification": m.signification,
            "mots": serde_json::from_str::<Value>(&m.mots).unwrap_or(Value::Array(Vec::new())),
        });
        let mut f = p.fiche("mot", &m.cle, "mot", "afrolang", donnee, Some(m.le), None, false, &[]);
        f.langues = m.codes;
        fiches.push(f);
    }

    // Publications libres (étape 3). Un ami qui publie : raison « ami ».
    match publications_ {
        Ok(liste) => {
            for (l, d) in liste {
                let mut f = p.fiche("publication", &l.id.to_string(), "message", "africans", d, Some(l.created_at), Some(l.auteur_id), true, &[]);
                f.pays = l.pays_iso.into_iter().collect();
                fiches.push(f);
            }
        }
        Err(e) => log::error!("Fil : publications illisibles : {e}"),
    }

    // Cartes ajoutées au fil complet ; sous une envie, des cartes ordinaires.
    let mut ajouts = Ajouts {
        applications: APPLICATIONS_PRESENTEES.to_vec(),
        bienvenue: true,
        ..Ajouts::default()
    };
    for carte in cartes_jeu {
        let Ok(d) = serde_json::to_value(&carte) else { continue };
        let id = texte(&d, &["id"]).map(str::to_string).unwrap_or_else(|| Uuid::new_v4().to_string());
        let genre_jeu = texte(&d, &["type"]).unwrap_or("jeu").to_string();
        let mut f = p.fiche("jeu", &format!("{genre_jeu}-{id}"), "jeu", "activites", d, Some(Utc::now()), None, false, &[]);
        f.ajout = Some(Ajout::Jeu);
        ajouts.jeux.push(f);
    }
    // Les parties jouées DANS la carte (fil v2, étape 6) : une par jeu, jamais
    // deux fois le même, intercalées une carte sur deux en tête des jeux. La
    // carte charge sa question une fois montée : rien de répondu n'est gardé.
    for (rang, jeu) in ["langue", "cuisine", "mystere"].into_iter().enumerate() {
        let d = json!({ "type": "partie", "jeu": jeu });
        let mut f = p.fiche("jeu", &format!("partie-{jeu}"), "jeu", "activites", d, Some(Utc::now()), None, false, &[]);
        f.ajout = Some(Ajout::Jeu);
        ajouts.jeux.insert((rang * 2).min(ajouts.jeux.len()), f);
    }
    for d in tableau(contenus, "contenus") {
        let (sorte, appli) = match texte(&d, &["genre"]) {
            Some("plat") => ("plat", "afripulse"),
            Some("personnalite") => ("personnalite", "afripulse"),
            Some("decouverte") => ("decouverte", "activites"),
            _ => ("lieu", "afripulse"),
        };
        let id = format!("{}-{}", texte(&d, &["genre"]).unwrap_or("contenu"), texte(&d, &["id"]).unwrap_or_default());
        let iso = texte(&d, &["pays_iso"]).map(str::to_lowercase);
        let mut f = p.fiche("decouvrir", &id, sorte, appli, d, Some(Utc::now() - chrono::Duration::days(30)), None, false, &[]);
        f.pays = iso.into_iter().collect();
        f.ajout = Some(Ajout::Decouvrir);
        ajouts.decouvrir.push(f);
    }
    ajouts.partenaires = tableau(publicites, "")
        .into_iter()
        .map(|d| Partenaire { cle: format!("partenaire-{}", texte(&d, &["id"]).unwrap_or_default()), pays: Vec::new(), donnee: d })
        .collect();

    (fiches, ajouts)
}
