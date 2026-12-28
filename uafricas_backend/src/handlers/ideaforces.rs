//! Ideaforces et l'Observatoire de l'intégration africaine (maquette de
//! l'équipe design, `Bouillons/ideaforces-v3`, migration 100). Routes
//! `/api/ideaforces`, lues par `app/ideaforces/services.js` :
//!
//!   GET    ''                           tout le contenu public de la page
//!   GET    /moi                         ce que le membre a fait
//!   GET    /idees/{id}/apercu           titre et image, pour les réseaux sociaux
//!   POST   /idees                       publier, ou corriger (`corrige`)
//!   POST   /idees/preparer              l'agent range un récit dans la fiche
//!   POST   /idees/{id}/commentaires     avis, aide ou force manquante
//!   POST   /idees/{id}/synthese         l'auteur ouvre sa synthèse
//!   POST   /idees/{id}/{cacher|institution|verification}   équipe
//!   POST   /reactions                   soutenir (idée pendant 7 jours, avis)
//!   PUT|DELETE /reactions/{id}          un des douze animaux du fil
//!   POST   /fil                         relayer sur le fil d'actualité
//!   POST   /signalements                un par membre et par contenu
//!   PUT    /avis                        répondre à la consultation du mois
//!   PUT    /barometre                   les trois réponses d'un thème
//!   PUT|DELETE /observatoire/notes      noter un pays de 1 à 5
//!   POST   /etudes/contributions, /suivis
//!   POST   /sponsors, /sponsors/{id}/recu ; GET /recompenses/moi
//!   POST   /institutions/{code|confirmer} ; DELETE /institutions/moi
//!   PUT    /indices/{pays}, /comite ; POST|DELETE /documents   équipe
//!
//! Une idée paraît tout de suite : aucune file d'attente. Trois membres qui la
//! signalent la cachent (`services::ideaforces::seuil_signalements`), l'auteur
//! la corrige et elle reparaît. Les contrôles de la page aident ; ceux-ci
//! décident. Les idées restent dans `governance.idea_force`, que lisent aussi
//! le fil et le back-office : une idée cachée y est « suspendue ».

use std::collections::HashMap;
use std::path::PathBuf;

use actix_web::{web, HttpRequest, HttpResponse};
use base64::Engine;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::handlers::reactions;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::ideaforces::{
    self as regle, categorie_de_theme, coordonnees, doute_institution, theme_de_categorie, JOURS_HONNEUR, JOURS_VOTE,
    LISTES, MINIMUM_BAROMETRE, PAGE, SEUIL_SYNTHESE,
};
use crate::services::ideaforces_agent::Preparateur;
use crate::services::{audit, image_validation};
use crate::verifier_permission;
use crate::ApiResponse;

const IDEES_PAR_JOUR: i64 = 5;
const COMMENTAIRES_PAR_JOUR: i64 = 30;
const SIGNALEMENTS_PAR_JOUR: i64 = 20;
const CONTRIBUTIONS_PAR_JOUR: i64 = 10;
const OFFRES_PAR_JOUR: i64 = 3;
const AGENT_PAR_JOUR: i64 = 5;
const CODES_PAR_JOUR: i64 = 3;
const CODE_MINUTES: i32 = 15;
const CODE_ESSAIS: i16 = 5;
/// Plus que la page n'en montrera jamais ; les plus récentes d'abord.
const IDEES_SERVIES: i64 = 1000;
/// Sous ce nombre de réactions, on ne montre pas la part d'avis favorables d'un
/// défi citoyen : elle laisserait deviner qui n'a pas aimé.
const REACTIONS_MIN: i64 = 50;
const MOTIFS: [&str; 6] = [
    "Une personne est nommée",
    "Propos haineux ou insultants",
    "Photo choquante : nudité, insulte",
    "Moquerie d’une religion",
    "Information fausse",
    "Hors sujet ou publicité",
];
const MOIS: [&str; 12] = [
    "Janvier", "Février", "Mars", "Avril", "Mai", "Juin", "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre",
];

// ── Aides ───────────────────────────────────────────────────────────────────

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn cree(data: Value) -> HttpResponse {
    HttpResponse::Created().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn invalide(texte: &str) -> ApiErreur {
    ApiErreur::Validation(texte.to_string())
}

fn absente() -> ApiErreur {
    ApiErreur::NonTrouve("Cette idée n’est plus en ligne.".into())
}

fn sans_coordonnees(textes: &[&str]) -> Result<(), ApiErreur> {
    if textes.iter().any(|t| coordonnees(t)) {
        return Err(invalide("Retirez le numéro ou l’adresse : tout le monde les verrait."));
    }
    Ok(())
}

/// Un paragraphe nettoyé, ou une erreur s'il dépasse. Vide permis.
fn texte(valeur: &str, max: usize) -> Result<String, ApiErreur> {
    let t = paragraphe(valeur);
    if t.chars().count() > max {
        return Err(invalide(&format!("Un texte dépasse {max} caractères.")));
    }
    Ok(t)
}

fn non_vide(t: String) -> Option<String> {
    Some(t).filter(|t| !t.is_empty())
}

async fn limite(pool: &PgPool, table: &str, colonne: &str, uid: Uuid, max: i64) -> Result<(), ApiErreur> {
    // `table` et `colonne` sont des constantes de ce fichier.
    let n: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM governance.{table} WHERE {colonne} = $1 AND created_at > NOW() - INTERVAL '24 hours'"
    ))
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if n >= max {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup envoyé aujourd’hui. Réessayez demain.".into()));
    }
    Ok(())
}

fn nom_complet(prenom: Option<&str>, nom: Option<&str>) -> String {
    let n = format!("{} {}", prenom.unwrap_or_default(), nom.unwrap_or_default());
    let n = n.trim();
    if n.is_empty() { "Un membre".into() } else { n.into() }
}

fn lien_web(valeur: &str) -> Result<Option<String>, ApiErreur> {
    let l = ligne(valeur);
    if l.is_empty() {
        return Ok(None);
    }
    let bas = l.to_lowercase();
    if !(bas.starts_with("https://") || bas.starts_with("http://")) || l.contains(' ') || l.chars().count() > 500 {
        return Err(invalide("Le lien doit commencer par https://."));
    }
    Ok(Some(l))
}

/// Une image envoyée par la page (`data:image/jpeg;base64,…`), réencodée sans
/// métadonnée. Rend son adresse sous `/uploads/`.
fn ranger_image(
    upload_dir: &str,
    dossier: &str,
    donnee: &str,
    encoder: impl Fn(&[u8]) -> Result<Vec<u8>, image_validation::ErreurValidationPhoto>,
) -> Result<String, ApiErreur> {
    let illisible = || invalide("Cette photo ne s’ouvre pas. Choisissez un fichier JPG ou PNG.");
    let code = donnee.split_once(";base64,").filter(|(t, _)| t.starts_with("data:image/")).map(|(_, c)| c).ok_or_else(illisible)?;
    let brut = base64::engine::general_purpose::STANDARD.decode(code).map_err(|_| illisible())?;
    let jpeg = encoder(&brut).map_err(|e| ApiErreur::Validation(e.message()))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    let chemin = PathBuf::from(upload_dir).join(dossier);
    std::fs::create_dir_all(&chemin)
        .and_then(|()| std::fs::write(chemin.join(&nom), jpeg))
        .map_err(|e| {
            log::error!("Ideaforces : image non écrite : {e}");
            ApiErreur::BaseDeDonnees("La photo n’a pas pu être enregistrée.".into())
        })?;
    Ok(format!("/uploads/{dossier}/{nom}"))
}

fn effacer_image(upload_dir: &str, url: &str) {
    if let Some(nom) = url.strip_prefix("/uploads/ideaforces/").filter(|n| !n.contains("..")) {
        let _ = std::fs::remove_file(PathBuf::from(upload_dir).join("ideaforces").join(nom));
    }
}

async fn journal(pool: &PgPool, req: &HttpRequest, uid: Uuid, action: &str, table: &str, id: Option<Uuid>, etat: Option<Value>) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(uid), action, "governance", table, id, None, etat, ip.as_deref(), ua.as_deref()).await;
}

/// Le pays où compter un membre : sa résidence, sinon son origine.
#[derive(sqlx::FromRow, Default)]
struct Lieu {
    residence: Option<String>,
    origine: Option<String>,
    residence_id: Option<Uuid>,
    origine_id: Option<Uuid>,
}

async fn lieu_du_membre(pool: &PgPool, uid: Uuid) -> Result<Lieu, ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT r.code_iso2::TEXT AS residence, o.code_iso2::TEXT AS origine, r.id AS residence_id, o.id AS origine_id
           FROM iam.utilisateur u
           LEFT JOIN shared.pays r ON r.id = u.pays_residence_id
           LEFT JOIN shared.pays o ON o.id = u.pays_origine_id
          WHERE u.id = $1",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?)
}

/// Rang de la région d'un pays ; 5 pour les diasporas. Le Sahara occidental,
/// absent de la carte de la page, compte avec l'Afrique du Nord.
fn region_du_code(code: &str) -> i16 {
    match LISTES.pays_code(code) {
        Some(p) => p.region,
        None if code == "EH" => 4,
        None => 5,
    }
}

// ── Concours et consultations ───────────────────────────────────────────────

#[derive(sqlx::FromRow, Clone)]
pub struct RendezVous {
    pub id: Uuid,
    pub genre: String,
    pub question: String,
    pub theme: String,
    pub sujet: Option<String>,
    pub choix: Vec<String>,
    pub favorables: Vec<String>,
    pub debut: NaiveDate,
    pub fin: NaiveDate,
    pub suite: Option<String>,
}

pub const RDV_COLONNES: &str = "id, genre, question, theme, sujet, choix, favorables, debut, fin, suite";

async fn en_cours(pool: &PgPool, genre: &str) -> Result<Option<RendezVous>, ApiErreur> {
    Ok(sqlx::query_as(&format!(
        "SELECT {RDV_COLONNES} FROM governance.ideaforces_rendez_vous WHERE genre = $1 AND $2 BETWEEN debut AND fin"
    ))
    .bind(genre)
    .bind(Utc::now().date_naive())
    .fetch_optional(pool)
    .await?)
}

/// Le vote se ferme au lendemain du dernier jour, à minuit (temps universel).
fn cloture(r: &RendezVous) -> DateTime<Utc> {
    (r.fin + Duration::days(1)).and_time(chrono::NaiveTime::MIN).and_utc()
}

// ── Lire ────────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct Idee {
    id: Uuid,
    titre: String,
    probleme: String,
    solution: String,
    categorie: String,
    categorie_detail: Option<String>,
    theme: Option<String>,
    sujet: Option<String>,
    sujet_propose: bool,
    territoire: Option<String>,
    pays_nom: Option<String>,
    pays_code: Option<String>,
    lieu: Option<String>,
    pas: Option<Vec<String>>,
    cout: Option<String>,
    objectif: Option<String>,
    exemple: Option<String>,
    limite: Option<String>,
    acteurs: Option<String>,
    outils: Option<String>,
    chacun: Option<String>,
    pour: Vec<String>,
    echelle: Option<String>,
    appel: bool,
    origine_id: Option<Uuid>,
    type_auteur: String,
    type_autre: Option<String>,
    institution_nom: Option<String>,
    institution_type: Option<String>,
    institution_domaine: Option<String>,
    institution_verifiee: bool,
    rendez_vous_id: Option<Uuid>,
    photo_refus: Option<String>,
    etape: String,
    synthese: Option<String>,
    etat: String,
    cree_par: Uuid,
    created_at: DateTime<Utc>,
    soutiens: i32,
    prenom: Option<String>,
    nom: Option<String>,
    image: Option<String>,
    aime: i64,
    naime: i64,
}

const IDEE_SELECT: &str = "SELECT i.id, i.titre, i.description_generale AS probleme, i.details_proposition AS solution,
        i.categorie_proposition AS categorie, i.categorie_proposition_detail AS categorie_detail,
        i.theme, i.sujet, i.sujet_propose, i.territoire, p.nom AS pays_nom, p.code_iso2::TEXT AS pays_code,
        i.ville_quartier_zone AS lieu, i.modalites_operationnelles AS pas, i.ressources_necessaires AS cout,
        i.impact_attendu AS objectif, i.exemple, i.limite, i.acteurs, i.outils, i.chacun, i.pour, i.echelle, i.appel,
        i.origine_id, i.type_auteur, i.type_autre, i.institution_nom, i.institution_type, i.institution_domaine,
        i.institution_verifiee, i.rendez_vous_id, i.photo_refus, i.etape, i.synthese, i.etat, i.cree_par, i.created_at,
        i.nombre_soutiens AS soutiens,
        CASE WHEN u.deleted_at IS NULL THEN u.prenom ELSE 'Un' END AS prenom,
        CASE WHEN u.deleted_at IS NULL THEN u.nom ELSE 'membre' END AS nom,
        (SELECT m.media_url FROM governance.idea_force_media m WHERE m.idea_force_id = i.id
          AND (m.type_mime IS NULL OR m.type_mime LIKE 'image/%') ORDER BY m.ordre, m.created_at LIMIT 1) AS image,
        COALESCE(r.aime, 0) AS aime, COALESCE(r.naime, 0) AS naime
   FROM governance.idea_force i
   JOIN iam.utilisateur u ON u.id = i.cree_par
   LEFT JOIN shared.pays p ON p.id = i.pays_id
   LEFT JOIN (SELECT objet_id, COUNT(*) FILTER (WHERE animal <> 'pasaime') AS aime,
                     COUNT(*) FILTER (WHERE animal = 'pasaime') AS naime
                FROM social.reaction WHERE type_objet = 'ideaforces' GROUP BY objet_id) r ON r.objet_id = i.id
  WHERE i.deleted_at IS NULL";

impl Idee {
    fn theme(&self) -> &str {
        self.theme.as_deref().unwrap_or_else(|| theme_de_categorie(&self.categorie))
    }

    /// Une idée d'avant la refonte n'a pas de défi : elle porte le nom de son thème.
    fn sujet(&self) -> String {
        if let Some(s) = &self.sujet {
            return s.clone();
        }
        match self.theme() {
            "autres" => self.categorie_detail.clone().unwrap_or_else(|| "Un autre défi".into()),
            t => LISTES.theme(t).map(|t| t.nom.clone()).unwrap_or_default(),
        }
    }

    fn territoire(&self) -> String {
        self.territoire.clone().unwrap_or_else(|| LISTES.nom_pays(self.pays_code.as_deref(), self.pays_nom.as_deref()))
    }

    fn auteur(&self) -> String {
        match &self.institution_nom {
            Some(n) if self.institution_verifiee => n.clone(),
            _ => nom_complet(self.prenom.as_deref(), self.nom.as_deref()),
        }
    }

    fn en_json(&self, commentaires: Vec<Value>, concours: Option<Uuid>) -> Value {
        let t = |v: &Option<String>| v.clone().unwrap_or_default();
        json!({
            "id": self.id, "titre": self.titre, "sujet": self.sujet(), "sujetPropose": self.sujet_propose,
            "theme": self.theme(), "auteur": self.auteur(), "type": self.type_auteur, "typeAutre": t(&self.type_autre),
            "verifie": self.institution_verifiee,
            "domaine": if self.institution_verifiee { t(&self.institution_domaine) } else { String::new() },
            "aVerifier": self.institution_nom.as_ref().filter(|_| !self.institution_verifiee)
                .map(|n| json!({ "nom": n, "type": self.institution_type })),
            "territoire": self.territoire(), "lieu": t(&self.lieu), "date": self.created_at,
            "aime": self.aime, "soutiens": self.soutiens,
            "statut": if self.etat == "publie" { self.etape.as_str() } else { "cachee" },
            "concours": concours.is_some() && self.rendez_vous_id == concours,
            "image": t(&self.image), "pour": self.pour, "echelle": t(&self.echelle), "appel": self.appel,
            "origine": self.origine_id, "synthese": t(&self.synthese),
            "reponses": {
                "probleme": self.probleme, "solution": self.solution, "pas": self.pas.clone().unwrap_or_default(),
                "cout": t(&self.cout), "exemple": t(&self.exemple), "limite": t(&self.limite), "objectif": t(&self.objectif),
                "acteurs": t(&self.acteurs), "outils": t(&self.outils), "chacun": t(&self.chacun),
            },
            "commentaires": commentaires,
        })
    }
}

async fn commentaires_de(pool: &PgPool, ids: &[Uuid]) -> Result<HashMap<Uuid, Vec<Value>>, ApiErreur> {
    let lignes: Vec<(Uuid, Uuid, Option<String>, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT c.idee_id, c.id, c.force, c.texte,
                CASE WHEN u.deleted_at IS NULL THEN u.prenom ELSE 'Un' END,
                CASE WHEN u.deleted_at IS NULL THEN u.nom ELSE 'membre' END
           FROM governance.ideaforces_commentaire c JOIN iam.utilisateur u ON u.id = c.membre_id
          WHERE c.idee_id = ANY($1) AND NOT c.cache ORDER BY c.created_at",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    let mut par_idee: HashMap<Uuid, Vec<Value>> = HashMap::new();
    for (idee, id, force, texte, prenom, nom) in lignes {
        par_idee.entry(idee).or_default().push(json!({
            "id": id, "auteur": nom_complet(prenom.as_deref(), nom.as_deref()), "texte": texte, "force": force.unwrap_or_default(),
        }));
    }
    Ok(par_idee)
}

/// GET /api/ideaforces : le contenu de la page. L'équipe reçoit aussi les
/// idées cachées, avec leur statut.
pub async fn contenu(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    agent: web::Data<Preparateur>,
    equipe: Option<AdminUtilisateur>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = extraire_utilisateur_id(&req);
    let voit_tout = equipe.is_some_and(|a| a.a_permission("gouvernance", "modifier"));
    let (concours, consultation) = (en_cours(pool, "concours").await?, en_cours(pool, "consultation").await?);
    let id_concours = concours.as_ref().map(|c| c.id);

    let idees: Vec<Idee> = sqlx::query_as(&format!(
        "{IDEE_SELECT} AND (i.etat = 'publie' OR ($1 AND i.etat = 'suspendu')) ORDER BY i.created_at DESC LIMIT $2"
    ))
    .bind(voit_tout)
    .bind(IDEES_SERVIES)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = idees.iter().map(|i| i.id).collect();
    let mut commentaires = commentaires_de(pool, &ids).await?;

    // Un défi citoyen : la première idée qui l'a proposé le signe.
    let mut sujets: Vec<Value> = Vec::new();
    let mut vus: Vec<String> = Vec::new();
    for i in idees.iter().rev().filter(|i| i.sujet_propose && i.etat == "publie") {
        let titre = i.sujet();
        if vus.contains(&titre) {
            continue;
        }
        let assez = i.aime + i.naime >= REACTIONS_MIN;
        sujets.push(json!({
            "titre": titre, "theme": i.theme(), "auteur": i.auteur(), "pays": i.territoire(), "date": i.created_at,
            "aime": if assez { i.aime } else { 0 }, "naime": if assez { i.naime } else { 0 },
        }));
        vus.push(titre);
    }
    let idees: Vec<Value> =
        idees.iter().map(|i| i.en_json(commentaires.remove(&i.id).unwrap_or_default(), id_concours)).collect();

    let avis = match &consultation {
        Some(c) => avis_de(pool, c.id, moi).await?,
        None => vec![],
    };
    let (barometre, barometre_pays) = barometre_public(pool).await?;
    let (documents, notes) = documents_publics(pool).await?;

    Ok(ok(json!({
        "idees": idees,
        "sujets": sujets,
        "consultation": consultation.as_ref().map(|c| json!({ "question": c.question, "theme": c.theme, "choix": c.choix })),
        "concours": concours.as_ref().map(|c| json!({ "question": c.question, "theme": c.theme, "sujet": c.sujet })),
        "avis": avis,
        "gagnants": { "concours": gagnants(pool, "concours").await?, "consultation": gagnants(pool, "consultation").await? },
        "recompenses": recompenses(pool).await?,
        "resultats": resultats(pool).await?,
        "notes": notes,
        "barometre": barometre,
        "barometrePays": barometre_pays,
        "comite": comite(pool).await?,
        "indices": indices(pool).await?,
        "documents": documents,
        "contributions": contributions(pool).await?,
        "appreciations": appreciations(pool, moi).await?,
        "agent": agent.ouvert(),
    })))
}

/// Les avis des autres : le sien est dans `/moi`.
async fn avis_de(pool: &PgPool, consultation: Uuid, moi: Option<Uuid>) -> Result<Vec<Value>, ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct Ligne {
        id: Uuid,
        choix: String,
        texte: String,
        prenom: Option<String>,
        nom: Option<String>,
        code: Option<String>,
        pays: Option<String>,
        votes: i64,
    }
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT a.id, a.choix, a.texte, u.prenom, u.nom, p.code_iso2::TEXT AS code, p.nom AS pays,
                (SELECT COUNT(*) FROM governance.ideaforces_soutien s WHERE s.cible_type = 'avis' AND s.cible_id = a.id) AS votes
           FROM governance.ideaforces_avis a JOIN iam.utilisateur u ON u.id = a.membre_id
           LEFT JOIN shared.pays p ON p.id = a.pays_id
          WHERE a.rendez_vous_id = $1 AND NOT a.cache AND u.deleted_at IS NULL AND ($2::UUID IS NULL OR a.membre_id <> $2)
          ORDER BY votes DESC, a.created_at DESC LIMIT 200",
    )
    .bind(consultation)
    .bind(moi)
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|a| {
            json!({ "id": a.id, "auteur": nom_complet(a.prenom.as_deref(), a.nom.as_deref()), "choix": a.choix, "texte": a.texte,
                    "pays": LISTES.nom_pays(a.code.as_deref(), a.pays.as_deref()), "votes": a.votes })
        })
        .collect())
}

#[derive(sqlx::FromRow)]
struct Place {
    prenom: Option<String>,
    nom: Option<String>,
    institution: Option<String>,
    photo: Option<String>,
    code: Option<String>,
    pays: Option<String>,
    votes: i64,
    texte: String,
}

/// Les trois meilleurs. La photo ne paraît qu'avec leur accord, et seulement
/// les trois jours où ils sont à l'honneur.
async fn podium(pool: &PgPool, r: &RendezVous) -> Result<Vec<Place>, ApiErreur> {
    let sql = if r.genre == "concours" {
        "SELECT u.prenom, u.nom, CASE WHEN i.institution_verifiee THEN i.institution_nom END AS institution,
                CASE WHEN i.photo_accord THEN u.photo_url END AS photo, p.code_iso2::TEXT AS code,
                COALESCE(p.nom, i.territoire) AS pays, i.nombre_soutiens::BIGINT AS votes, i.titre AS texte
           FROM governance.idea_force i JOIN iam.utilisateur u ON u.id = i.cree_par
           LEFT JOIN shared.pays p ON p.id = i.pays_id
          WHERE i.rendez_vous_id = $1 AND i.etat = 'publie' AND i.deleted_at IS NULL AND u.deleted_at IS NULL
            AND i.nombre_soutiens > 0
          ORDER BY i.nombre_soutiens DESC, i.created_at LIMIT 3"
    } else {
        "SELECT * FROM (
           SELECT u.prenom, u.nom, NULL::TEXT AS institution, CASE WHEN a.photo_accord THEN u.photo_url END AS photo,
                  p.code_iso2::TEXT AS code, p.nom AS pays, a.texte,
                  (SELECT COUNT(*) FROM governance.ideaforces_soutien s WHERE s.cible_type = 'avis' AND s.cible_id = a.id) AS votes,
                  a.created_at
             FROM governance.ideaforces_avis a JOIN iam.utilisateur u ON u.id = a.membre_id
             LEFT JOIN shared.pays p ON p.id = a.pays_id
            WHERE a.rendez_vous_id = $1 AND NOT a.cache AND u.deleted_at IS NULL) x
          WHERE votes > 0 ORDER BY votes DESC, created_at LIMIT 3"
    };
    Ok(sqlx::query_as(sql).bind(r.id).fetch_all(pool).await?)
}

async fn gagnants(pool: &PgPool, genre: &str) -> Result<Value, ApiErreur> {
    let aujourdhui = Utc::now().date_naive();
    let dernier: Option<RendezVous> = sqlx::query_as(&format!(
        "SELECT {RDV_COLONNES} FROM governance.ideaforces_rendez_vous WHERE genre = $1 AND fin < $2 ORDER BY fin DESC LIMIT 1"
    ))
    .bind(genre)
    .bind(aujourdhui)
    .fetch_optional(pool)
    .await?;
    let Some(r) = dernier else { return Ok(json!({ "question": "", "podium": [] })) };
    let honneur = (aujourdhui - r.fin).num_days() <= JOURS_HONNEUR;
    let places: Vec<Value> = podium(pool, &r)
        .await?
        .into_iter()
        .map(|p| {
            json!({ "auteur": p.institution.unwrap_or_else(|| nom_complet(p.prenom.as_deref(), p.nom.as_deref())),
                    "pays": LISTES.nom_pays(p.code.as_deref(), p.pays.as_deref()), "votes": p.votes, "texte": p.texte,
                    "photo": p.photo.filter(|_| honneur).unwrap_or_default() })
        })
        .collect();
    let cadeau: Option<(String, String)> = sqlx::query_as(
        "SELECT lot, sponsor FROM governance.ideaforces_sponsor
          WHERE rendez_vous_id = $1 AND etat IN ('promis', 'remis') ORDER BY created_at LIMIT 1",
    )
    .bind(r.id)
    .fetch_optional(pool)
    .await?;
    Ok(json!({ "question": r.question, "podium": places,
               "cadeau": cadeau.map(|(lot, sponsor)| json!({ "lot": lot, "sponsor": sponsor })) }))
}

/// Ce qui est à gagner maintenant, et ce qui vient d'être remis.
async fn recompenses(pool: &PgPool) -> Result<Vec<Value>, ApiErreur> {
    let lignes: Vec<(Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT id, cible, sponsor, lot, etat FROM governance.ideaforces_sponsor
          WHERE (etat = 'promis' AND (vote_fin > NOW() OR rendez_vous_id IS NULL))
             OR (etat = 'remis' AND rendez_vous_id IS NULL AND echeance > NOW() - INTERVAL '30 days')
          ORDER BY etat, created_at DESC LIMIT 60",
    )
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, cible, sponsor, lot, etat)| json!({ "id": id, "cible": cible, "sponsor": sponsor, "lot": lot, "etat": etat }))
        .collect())
}

fn part(n: i64, total: i64) -> i64 {
    if total == 0 { 0 } else { (n * 200 + total) / (total * 2) }
}

fn nom_periode(r: &RendezVous, aujourdhui: NaiveDate) -> String {
    if r.genre == "concours" {
        return match (aujourdhui - r.fin).num_days() {
            n if n <= 0 => "Cette semaine".into(),
            1..=7 => "Semaine dernière".into(),
            _ => format!("Semaine {}", r.debut.iso_week().week()),
        };
    }
    let mois = MOIS[r.debut.month0() as usize];
    if r.debut.year() == aujourdhui.year() { mois.into() } else { format!("{mois} {}", r.debut.year()) }
}

async fn resultats(pool: &PgPool) -> Result<Vec<Value>, ApiErreur> {
    let aujourdhui = Utc::now().date_naive();
    let rdv: Vec<RendezVous> = sqlx::query_as(&format!(
        "SELECT {RDV_COLONNES} FROM governance.ideaforces_rendez_vous
          WHERE fin < $1 OR (genre = 'concours' AND debut <= $1) ORDER BY fin DESC, genre LIMIT 24"
    ))
    .bind(aujourdhui)
    .fetch_all(pool)
    .await?;
    let mut liste = Vec::with_capacity(rdv.len());
    for r in rdv {
        let ouvert = r.fin >= aujourdhui;
        let mut v = json!({
            "periode": nom_periode(&r, aujourdhui), "type": if r.genre == "concours" { "Concours" } else { "Consultation" },
            "theme": r.theme, "question": r.question, "ouvert": ouvert,
            "suite": r.suite.clone().unwrap_or_else(|| if ouvert { "En cours" } else { "À consulter" }.into()),
        });
        if ouvert {
            liste.push(v);
            continue;
        }
        if r.genre == "concours" {
            let (participants, idees): (i64, i64) = sqlx::query_as(
                "WITH i AS (SELECT id, cree_par FROM governance.idea_force
                             WHERE rendez_vous_id = $1 AND etat = 'publie' AND deleted_at IS NULL)
                 SELECT (SELECT COUNT(*) FROM (SELECT cree_par FROM i UNION
                           SELECT s.membre_id FROM governance.ideaforces_soutien s JOIN i ON i.id = s.cible_id
                            WHERE s.cible_type = 'idee') m), (SELECT COUNT(*) FROM i)",
            )
            .bind(r.id)
            .fetch_one(pool)
            .await?;
            v["participants"] = json!(participants);
            v["idees"] = json!(idees);
            v["resultat"] = json!(podium(pool, &r).await?.into_iter().next().map(|p| p.texte).unwrap_or_default());
        } else {
            let votes: Vec<(Option<String>, i64, i64)> = sqlx::query_as(
                "SELECT p.code_iso2::TEXT, COUNT(*), COUNT(*) FILTER (WHERE a.choix = ANY($2))
                   FROM governance.ideaforces_avis a LEFT JOIN shared.pays p ON p.id = a.pays_id
                  WHERE a.rendez_vous_id = $1 GROUP BY 1",
            )
            .bind(r.id)
            .bind(&r.favorables)
            .fetch_all(pool)
            .await?;
            let mut regions = [(0i64, 0i64); 6];
            for (code, n, oui) in &votes {
                if let Some(c) = code {
                    let k = region_du_code(c) as usize;
                    regions[k] = (regions[k].0 + n, regions[k].1 + oui);
                }
            }
            let (total, oui) = votes.iter().fold((0, 0), |(t, o), (_, n, f)| (t + n, o + f));
            let idees: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM governance.idea_force WHERE theme = $1 AND etat = 'publie' AND deleted_at IS NULL
                    AND created_at >= $2 AND created_at < $3",
            )
            .bind(&r.theme)
            .bind(r.debut.and_time(chrono::NaiveTime::MIN).and_utc())
            .bind(cloture(&r))
            .fetch_one(pool)
            .await?;
            v["participants"] = json!(total);
            v["idees"] = json!(idees);
            v["favorables"] = json!(part(oui, total));
            if total > 0 {
                v["regions"] = json!(regions.iter().map(|(n, o)| [*n, part(*o, *n)]).collect::<Vec<_>>());
            }
        }
        liste.push(v);
    }
    Ok(liste)
}

/// Le dernier relevé mensuel. Un pays sous 20 réponses n'est pas servi.
async fn barometre_public(pool: &PgPool) -> Result<(Value, Value), ApiErreur> {
    let points: Vec<(String, i16, Option<String>, Vec<i32>)> = sqlx::query_as(
        "SELECT question, region, pays::TEXT, notes FROM governance.ideaforces_barometre_point
          WHERE mois = (SELECT MAX(mois) FROM governance.ideaforces_barometre_mois)",
    )
    .fetch_all(pool)
    .await?;
    let mut regions: HashMap<&str, [[i32; 5]; 6]> = HashMap::new();
    let mut pays: Map<String, Value> = Map::new();
    for (question, region, code, notes) in &points {
        let r = &mut regions.entry(question.as_str()).or_default()[(*region).clamp(0, 5) as usize];
        for (k, n) in notes.iter().enumerate().take(5) {
            r[k] += n;
        }
        let assez = notes.iter().map(|n| i64::from(*n)).sum::<i64>() >= MINIMUM_BAROMETRE;
        if let Some(p) = code.as_deref().and_then(|c| LISTES.pays_code(c)).filter(|_| assez) {
            pays.entry(p.nom.clone()).or_insert_with(|| json!({}))[question] = json!(notes);
        }
    }
    Ok((json!(regions), if pays.is_empty() { Value::Null } else { Value::Object(pays) }))
}

async fn documents_publics(pool: &PgPool) -> Result<(Vec<Value>, Vec<Value>), ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct Ligne {
        id: Uuid,
        pays: Option<String>,
        r#type: String,
        titre: String,
        pour: Option<String>,
        image: Option<String>,
        lien: Option<String>,
    }
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT id, pays::TEXT, type, titre, pour, image, lien FROM governance.ideaforces_document
          WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT 1000",
    )
    .fetch_all(pool)
    .await?;
    let (mut documents, mut notes) = (vec![], vec![]);
    for d in lignes {
        match d.pays.as_deref().and_then(|c| LISTES.pays_code(c)) {
            Some(p) => documents.push(json!({ "id": d.id, "pays": p.nom, "type": d.r#type, "titre": d.titre, "lien": d.lien.unwrap_or_default() })),
            None if d.r#type != "Rapport" => notes.push(json!({
                "type": d.r#type, "titre": d.titre, "pour": d.pour.unwrap_or_default(),
                "image": d.image.unwrap_or_else(|| "note-alerte".into()),
            })),
            None => {}
        }
    }
    Ok((documents, notes))
}

async fn comite(pool: &PgPool) -> Result<Value, ApiErreur> {
    let membres: Vec<(i64, String, String, String)> =
        sqlx::query_as("SELECT id, fonction, nom, photo FROM governance.ideaforces_comite ORDER BY ordre").fetch_all(pool).await?;
    if membres.is_empty() {
        return Ok(Value::Null);
    }
    Ok(membres.into_iter().map(|(id, fonction, nom, photo)| json!({ "id": id, "fonction": fonction, "nom": nom, "photo": photo })).collect())
}

async fn indices(pool: &PgPool) -> Result<Value, ApiErreur> {
    let lignes: Vec<(String, sqlx::types::Json<Value>)> =
        sqlx::query_as("SELECT pays::TEXT, notes FROM governance.ideaforces_indice").fetch_all(pool).await?;
    Ok(Value::Object(lignes.into_iter().filter_map(|(c, n)| Some((LISTES.pays_code(&c)?.nom.clone(), n.0))).collect()))
}

async fn contributions(pool: &PgPool) -> Result<Vec<Value>, ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct Ligne {
        id: Uuid,
        etude: String,
        genre: String,
        texte: String,
        lien: Option<String>,
        prenom: Option<String>,
        nom: Option<String>,
        code: Option<String>,
        pays: Option<String>,
    }
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT c.id, c.etude, c.genre, c.texte, c.lien, u.prenom, u.nom, p.code_iso2::TEXT AS code, p.nom AS pays
           FROM governance.ideaforces_contribution c JOIN iam.utilisateur u ON u.id = c.membre_id
           LEFT JOIN shared.pays p ON p.id = COALESCE(u.pays_residence_id, u.pays_origine_id)
          WHERE NOT c.cache AND u.deleted_at IS NULL ORDER BY c.created_at DESC LIMIT 300",
    )
    .fetch_all(pool)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|c| {
            json!({ "id": c.id, "etude": c.etude, "genre": c.genre, "texte": c.texte, "lien": c.lien.unwrap_or_default(),
                    "auteur": nom_complet(c.prenom.as_deref(), c.nom.as_deref()),
                    "pays": LISTES.nom_pays(c.code.as_deref(), c.pays.as_deref()) })
        })
        .collect())
}

/// Notes des usagers, sans celles du lecteur : la page ajoute les siennes.
async fn appreciations(pool: &PgPool, moi: Option<Uuid>) -> Result<Value, ApiErreur> {
    let lignes: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT pays::TEXT, dimension, COUNT(*), SUM(note)::BIGINT FROM governance.ideaforces_note
          WHERE $1::UUID IS NULL OR membre_id <> $1 GROUP BY pays, dimension",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?;
    let mut pays: Map<String, Value> = Map::new();
    for (code, dimension, n, total) in lignes {
        if let Some(p) = LISTES.pays_code(&code) {
            pays.entry(p.nom.clone()).or_insert_with(|| json!({}))[&dimension] = json!([n, total]);
        }
    }
    Ok(Value::Object(pays))
}

/// GET /api/ideaforces/moi
pub async fn moi(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let concours = en_cours(pool, "concours").await?.map(|c| c.id);
    let miennes: Vec<Idee> = sqlx::query_as(&format!(
        "{IDEE_SELECT} AND i.cree_par = $1 AND i.etat IN ('publie', 'suspendu') ORDER BY i.created_at DESC"
    ))
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = miennes.iter().map(|i| i.id).collect();
    let mut commentaires = commentaires_de(pool, &ids).await?;
    let idees: Vec<Value> = miennes
        .iter()
        .map(|i| {
            let mut v = i.en_json(commentaires.remove(&i.id).unwrap_or_default(), concours);
            v["refus"] = json!(i.photo_refus.clone().unwrap_or_default());
            v
        })
        .collect();

    let animaux: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT objet_id, animal FROM social.reaction WHERE type_objet = 'ideaforces' AND membre_id = $1")
            .bind(uid)
            .fetch_all(pool)
            .await?;
    let soutient: Vec<Uuid> = sqlx::query_scalar("SELECT cible_id FROM governance.ideaforces_soutien WHERE membre_id = $1")
        .bind(uid)
        .fetch_all(pool)
        .await?;
    // Ses idées paraissent d'elles-mêmes sur le fil ; celles des autres, par un partage.
    let fil: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM governance.idea_force WHERE cree_par = $1 AND sur_fil AND deleted_at IS NULL
         UNION SELECT contribution_id FROM governance.partage_contribution
          WHERE utilisateur_id = $1 AND type_contribution = 'ideaforces' AND deleted_at IS NULL",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let signales: Vec<Uuid> = sqlx::query_scalar(
        "SELECT s.cible_id FROM governance.ideaforces_signalement s
           LEFT JOIN governance.idea_force i ON s.cible_type = 'idee' AND i.id = s.cible_id
          WHERE s.membre_id = $1 AND s.created_at > COALESCE(i.signalements_depuis, '-infinity')",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let suivis: Vec<String> = sqlx::query_scalar("SELECT titre FROM governance.ideaforces_suivi WHERE membre_id = $1")
        .bind(uid)
        .fetch_all(pool)
        .await?;
    let avis: Option<(String, String, bool)> = sqlx::query_as(
        "SELECT a.choix, a.texte, a.photo_accord FROM governance.ideaforces_avis a
           JOIN governance.ideaforces_rendez_vous r ON r.id = a.rendez_vous_id
          WHERE a.membre_id = $1 AND $2 BETWEEN r.debut AND r.fin",
    )
    .bind(uid)
    .bind(Utc::now().date_naive())
    .fetch_optional(pool)
    .await?;
    let barometre: Vec<(String, i16)> =
        sqlx::query_as("SELECT question, note FROM governance.ideaforces_barometre WHERE membre_id = $1").bind(uid).fetch_all(pool).await?;
    let notes: Vec<(String, String, i16)> =
        sqlx::query_as("SELECT pays::TEXT, dimension, note FROM governance.ideaforces_note WHERE membre_id = $1").bind(uid).fetch_all(pool).await?;

    Ok(ok(json!({
        "animaux": animaux.into_iter().map(|(id, a)| (id.to_string(), json!(a))).collect::<Map<_, _>>(),
        "soutient": soutient, "fil": fil, "signales": signales, "suivis": suivis, "idees": idees,
        "avis": avis.map(|(choix, texte, photo)| json!({ "choix": choix, "texte": texte, "photo": photo })),
        "barometre": if barometre.is_empty() { Value::Null }
                     else { Value::Object(barometre.into_iter().map(|(q, n)| (q, json!(n))).collect()) },
        "notesUsagers": notes.into_iter()
            .filter_map(|(c, d, n)| Some((format!("{}|{d}", LISTES.pays_code(&c)?.nom), json!(n)))).collect::<Map<_, _>>(),
        "institution": institution_du(pool, uid).await?.map(|i| i.en_json()),
        // Une offre est publique dès l'envoi : la liste commune la montre déjà.
        "sponsors": [],
    })))
}

/// GET /api/ideaforces/idees/{id}/apercu : pour les robots des réseaux sociaux.
pub async fn apercu(pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let i: Idee = sqlx::query_as(&format!("{IDEE_SELECT} AND i.etat = 'publie' AND i.id = $1"))
        .bind(chemin.into_inner())
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(absente)?;
    let resume = if i.solution.is_empty() { &i.probleme } else { &i.solution };
    Ok(ok(json!({ "titre": i.titre, "description": resume, "image": i.image })))
}

// ── Publier une idée ────────────────────────────────────────────────────────

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Reponses {
    probleme: String,
    solution: String,
    objectif: String,
    pas: Vec<String>,
    cout: String,
    exemple: String,
    limite: String,
    acteurs: String,
    outils: String,
    chacun: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeeRequete {
    titre: String,
    sujet: String,
    #[serde(default)]
    sujet_propose: bool,
    #[serde(default)]
    theme: String,
    territoire: String,
    #[serde(default)]
    type_demande: String,
    #[serde(default)]
    type_autre: String,
    #[serde(default)]
    concours: bool,
    #[serde(default)]
    photo: bool,
    #[serde(default)]
    image: String,
    #[serde(default)]
    fil: bool,
    #[serde(default)]
    lieu: String,
    #[serde(default)]
    pour: Vec<String>,
    #[serde(default)]
    echelle: String,
    #[serde(default)]
    appel: bool,
    origine: Option<String>,
    corrige: Option<String>,
    reponses: Reponses,
}

fn identifiant(v: &Option<String>) -> Result<Option<Uuid>, ApiErreur> {
    match v.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => Uuid::parse_str(v).map(Some).map_err(|_| invalide("Identifiant mal formé.")),
        None => Ok(None),
    }
}

pub async fn publier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    corps: web::Json<IdeeRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let (pool, c) = (pool.get_ref(), corps.into_inner());
    let (corrige, origine) = (identifiant(&c.corrige)?, identifiant(&c.origine)?);
    if corrige.is_none() {
        limite(pool, "idea_force", "cree_par", uid, IDEES_PAR_JOUR).await?;
    }

    // Le défi : dans la liste, déjà proposé par un membre, ou nouveau.
    let titre = ligne(&c.titre);
    if !(5..=140).contains(&titre.chars().count()) {
        return Err(invalide("Écrivez votre idée en une phrase de 5 à 140 caractères."));
    }
    let mut sujet = ligne(&c.sujet);
    let mut propose = false;
    let theme = if let Some(d) = LISTES.defi(&sujet) {
        d.theme.clone()
    } else if let Some((s, t)) = sqlx::query_as::<_, (String, String)>(
        "SELECT sujet, theme FROM governance.idea_force
          WHERE sujet_propose AND lower(sujet) = lower($1) AND theme IS NOT NULL AND deleted_at IS NULL
            AND (etat = 'publie' OR id = $2) ORDER BY created_at LIMIT 1",
    )
    .bind(&sujet)
    .bind(corrige)
    .fetch_optional(pool)
    .await?
    {
        // Le premier qui l'a proposé reste son auteur, sauf s'il corrige son idée.
        sujet = s;
        propose = corrige.is_some()
            && sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM governance.idea_force WHERE id = $1 AND sujet_propose AND sujet = $2)")
                .bind(corrige)
                .bind(&sujet)
                .fetch_one(pool)
                .await?;
        t
    } else if corrige.is_some() && LISTES.theme(&c.theme).is_some_and(|t| t.nom == sujet) {
        // Une idée d'avant la refonte porte le nom de son thème.
        c.theme.clone()
    } else {
        if !c.sujet_propose {
            return Err(invalide("Choisissez un défi."));
        }
        if !(5..=120).contains(&sujet.chars().count()) {
            return Err(invalide("Écrivez le nouveau défi en 5 à 120 caractères."));
        }
        propose = true;
        LISTES.theme(&c.theme).ok_or_else(|| invalide("Choisissez un thème."))?.id.clone()
    };
    if !LISTES.territoire_connu(&c.territoire) {
        return Err(invalide("Choisissez un pays ou un territoire."));
    }

    let r = &c.reponses;
    let probleme = texte(&r.probleme, 1000)?;
    let solution = if c.appel { String::new() } else { texte(&r.solution, 1000)? };
    if probleme.is_empty() {
        return Err(invalide("Dites quel est le problème."));
    }
    if solution.is_empty() && !c.appel {
        return Err(invalide("Dites ce que vous proposez, ou choisissez « J’ai seulement le problème »."));
    }
    let mut pas: Vec<String> = Vec::new();
    for p in r.pas.iter().map(|p| ligne(p)).filter(|p| !p.is_empty()).take(10) {
        pas.push(texte(&p, 200)?);
    }
    let (objectif, limite_, chacun) = (texte(&r.objectif, 1000)?, texte(&r.limite, 400)?, texte(&r.chacun, 600)?);
    let (exemple, acteurs, lieu) = (texte(&r.exemple, 300)?, texte(&ligne(&r.acteurs), 300)?, texte(&ligne(&c.lieu), 120)?);
    let cout = Some(r.cout.clone()).filter(|x| LISTES.couts.contains(x));
    let outils: Vec<&str> = r.outils.split(',').map(str::trim).filter(|o| LISTES.outils.iter().any(|x| x == o)).collect();
    let pour: Vec<String> = LISTES.beneficiaires.iter().filter(|b| c.pour.contains(b)).cloned().collect();
    let echelle = Some(c.echelle.as_str()).filter(|e| ["nous", "commune", "pays", "afrique"].contains(e));
    let mut visibles = vec![&titre, &sujet, &probleme, &solution, &objectif, &limite_, &chacun, &exemple, &acteurs, &lieu];
    visibles.extend(&pas);
    sans_coordonnees(&visibles.into_iter().map(String::as_str).collect::<Vec<_>>())?;

    // Qui parle : le compte décide, jamais la page. Sans confirmation, « citoyen ».
    let demande = Some(c.type_demande.as_str()).filter(|t| LISTES.types.iter().any(|x| x.id == *t)).unwrap_or("citoyen");
    let institution = if LISTES.est_institution(demande) {
        institution_du(pool, uid).await?.filter(|i| i.r#type == demande)
    } else {
        None
    };
    let verifiee = institution.as_ref().is_some_and(|i| i.doute.is_empty());
    let type_auteur = if LISTES.est_institution(demande) && !verifiee { "citoyen" } else { demande };
    let type_autre = if type_auteur == "autre" { non_vide(ligne(&c.type_autre).chars().take(40).collect()) } else { None };
    if let Some(t) = &type_autre {
        sans_coordonnees(&[t])?;
    }

    let rendez_vous = if c.concours && corrige.is_none() {
        let concours = en_cours(pool, "concours").await?.ok_or_else(|| invalide("Il n’y a pas de concours cette semaine."))?;
        if concours.sujet.as_deref() != Some(sujet.as_str()) {
            return Err(invalide(&format!(
                "Le concours porte sur le défi « {} ». Choisissez-le pour participer.",
                concours.sujet.as_deref().unwrap_or_default()
            )));
        }
        Some(concours.id)
    } else {
        None
    };
    if let Some(o) = origine {
        let existe: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM governance.idea_force WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL)",
        )
        .bind(o)
        .fetch_one(pool)
        .await?;
        if !existe {
            return Err(absente());
        }
    }
    let pays_id: Option<Uuid> = match LISTES.pays_nomme(&c.territoire) {
        Some(p) => sqlx::query_scalar("SELECT id FROM shared.pays WHERE code_iso2 = $1").bind(&p.code).fetch_optional(pool).await?,
        None => {
            sqlx::query_scalar("SELECT id FROM shared.pays WHERE replace(nom, '''', '’') = $1").bind(&c.territoire).fetch_optional(pool).await?
        }
    };
    let categorie = categorie_de_theme(&theme);
    let detail = (categorie == "autre").then(|| LISTES.theme(&theme).map(|t| t.nom.clone())).flatten();

    if let Some(id) = corrige {
        let a_moi: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM governance.idea_force
               WHERE id = $1 AND cree_par = $2 AND etat IN ('publie', 'suspendu') AND deleted_at IS NULL)",
        )
        .bind(id)
        .bind(uid)
        .fetch_one(pool)
        .await?;
        if !a_moi {
            return Err(absente());
        }
    }
    let nouvelle_image = if c.image.is_empty() {
        None
    } else {
        Some(ranger_image(&upload_dir, "ideaforces", &c.image, |b| image_validation::photo_et_vignette(b).map(|(g, _)| g))?)
    };

    let id = corrige.unwrap_or_else(Uuid::new_v4);
    let mut tx = pool.begin().await?;
    // Une insertion minimale, puis la même écriture pour une idée neuve et une correction.
    if corrige.is_none() {
        sqlx::query(
            "INSERT INTO governance.idea_force (id, titre, slug, territoire, description_generale, details_proposition,
                                                categorie_proposition, etat, cree_par, rendez_vous_id, photo_accord, sur_fil, origine_id)
             VALUES ($1, $2, $3, $4, '', '', $5, 'publie', $6, $7, $8, $9, $10)",
        )
        .bind(id)
        .bind(&titre)
        .bind(format!("idee-{}", id.simple()))
        .bind(&c.territoire)
        .bind(categorie)
        .bind(uid)
        .bind(rendez_vous)
        .bind(c.photo && rendez_vous.is_some())
        .bind(c.fil)
        .bind(origine)
        .execute(&mut *tx)
        .await?;
    }
    let anciennes: Vec<String> = sqlx::query_scalar(
        "DELETE FROM governance.idea_force_media WHERE idea_force_id = $1 RETURNING media_url",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let ecrit = sqlx::query(
        "UPDATE governance.idea_force SET
            titre = $2, sujet = $3, sujet_propose = $4, theme = $5, territoire = $6, pays_id = $7, categorie_proposition = $8,
            categorie_proposition_detail = $9, description_generale = $10, details_proposition = $11, impact_attendu = $12,
            modalites_operationnelles = $13, ressources_necessaires = $14, exemple = $15, limite = $16, acteurs = $17,
            outils = $18, chacun = $19, ville_quartier_zone = $20, pour = $21, echelle = $22, appel = $23, type_auteur = $24,
            type_autre = $25, institution_nom = $26, institution_type = $27, institution_domaine = $28,
            institution_verifiee = $29, etat = 'publie', cachee_par = NULL, photo_refus = NULL,
            signalements_depuis = CASE WHEN $30 THEN NOW() END
          WHERE id = $1 AND cree_par = $31 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(&titre)
    .bind(&sujet)
    .bind(propose)
    .bind(&theme)
    .bind(&c.territoire)
    .bind(pays_id)
    .bind(categorie)
    .bind(detail)
    .bind(&probleme)
    .bind(&solution)
    .bind(non_vide(objectif))
    .bind(Some(pas).filter(|p| !p.is_empty()))
    .bind(cout)
    .bind(non_vide(exemple))
    .bind(non_vide(limite_))
    .bind(non_vide(acteurs))
    .bind(non_vide(outils.join(", ")))
    .bind(non_vide(chacun))
    .bind(non_vide(lieu))
    .bind(&pour)
    .bind(echelle)
    .bind(c.appel)
    .bind(type_auteur)
    .bind(type_autre)
    .bind(institution.as_ref().map(|i| &i.nom))
    .bind(institution.as_ref().map(|i| &i.r#type))
    .bind(institution.as_ref().map(|i| &i.domaine))
    .bind(verifiee)
    .bind(corrige.is_some())
    .bind(uid)
    .execute(&mut *tx)
    .await?;
    if ecrit.rows_affected() != 1 {
        return Err(absente());
    }
    if let Some(url) = &nouvelle_image {
        sqlx::query("INSERT INTO governance.idea_force_media (idea_force_id, media_url, type_mime) VALUES ($1, $2, 'image/jpeg')")
            .bind(id)
            .bind(url)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    for url in &anciennes {
        effacer_image(&upload_dir, url);
    }
    journal(pool, &req, uid, if corrige.is_some() { "UPDATE" } else { "CREATE" }, "idee_force", Some(id), None).await;
    Ok(cree(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct TexteRequete {
    texte: String,
}

/// POST /api/ideaforces/idees/preparer : rien n'est enregistré, sinon qu'un
/// appel a eu lieu (cinq par jour).
pub async fn preparer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    agent: web::Data<Preparateur>,
    corps: web::Json<TexteRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let ferme = || ApiErreur::NonTrouve("L’agent ne répond pas. Remplissez la fiche vous-même.".into());
    if !agent.ouvert() {
        return Err(ferme());
    }
    let recit = paragraphe(&corps.texte);
    if !(20..=1500).contains(&recit.chars().count()) {
        return Err(invalide("Écrivez entre une phrase et 1 500 caractères."));
    }
    sans_coordonnees(&[&recit])?;
    limite(pool.get_ref(), "ideaforces_agent", "membre_id", uid, AGENT_PAR_JOUR).await?;
    sqlx::query("INSERT INTO governance.ideaforces_agent (membre_id) VALUES ($1)").bind(uid).execute(pool.get_ref()).await?;
    agent.preparer(&recit).await.map(ok).ok_or_else(ferme)
}

// ── Commenter, soutenir, réagir, relayer ────────────────────────────────────

#[derive(Deserialize)]
pub struct CommentaireRequete {
    texte: String,
    #[serde(default)]
    force: String,
}

pub async fn commenter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<CommentaireRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let (pool, id) = (pool.get_ref(), chemin.into_inner());
    let force = Some(corps.force.as_str()).filter(|f| !f.is_empty());
    if force.is_some_and(|f| f != "aide" && !LISTES.forces.iter().any(|x| x.id == f)) {
        return Err(invalide("Cette force n’existe pas."));
    }
    let t = texte(&corps.texte, if force.is_some() { 400 } else { 300 })?;
    if t.is_empty() {
        return Err(invalide("Écrivez votre commentaire."));
    }
    sans_coordonnees(&[&t])?;
    let (auteur, titre): (Uuid, String) = sqlx::query_as(
        "SELECT cree_par, titre FROM governance.idea_force WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(absente)?;
    limite(pool, "ideaforces_commentaire", "membre_id", uid, COMMENTAIRES_PAR_JOUR).await?;
    let commentaire: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_commentaire (idee_id, membre_id, force, texte) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(id)
    .bind(uid)
    .bind(force)
    .bind(&t)
    .fetch_one(pool)
    .await?;
    if auteur != uid {
        let quoi = match force {
            Some("aide") => "On vous propose de l’aide pour",
            Some(_) => "Une force a été ajoutée à",
            None => "Un nouvel avis sur",
        };
        notification::creer_notification_de(
            pool,
            auteur,
            uid,
            "ideaforces.commentaire",
            &format!("{quoi} votre idée « {titre} »."),
            Some(&format!("{PAGE}/idee/{id}")),
        )
        .await;
    }
    Ok(cree(json!({ "id": commentaire })))
}

#[derive(Deserialize)]
pub struct SoutienRequete {
    cible: Uuid,
    r#type: String,
    actif: bool,
}

/// POST /api/ideaforces/reactions : un soutien, sur une idée (sept jours) ou un
/// avis de la consultation en cours.
pub async fn soutenir(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<SoutienRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    if corps.r#type != "soutient" {
        return Err(invalide("Réaction inconnue."));
    }
    let mut tx = pool.begin().await?;
    // La ligne est verrouillée : le compteur et le passage en synthèse suivent un seul vote à la fois.
    let idee: Option<(Uuid, String, bool, String)> = sqlx::query_as(
        "SELECT cree_par, titre, created_at > NOW() - make_interval(days => $2), etape FROM governance.idea_force
          WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(corps.cible)
    .bind(JOURS_VOTE)
    .fetch_optional(&mut *tx)
    .await?;
    let genre = if let Some((_, _, ouvert, _)) = &idee {
        if !ouvert {
            return Err(ApiErreur::Conflit("Le vote sur cette idée est terminé.".into()));
        }
        "idee"
    } else {
        let auteur: Uuid = sqlx::query_scalar(
            "SELECT a.membre_id FROM governance.ideaforces_avis a
               JOIN governance.ideaforces_rendez_vous r ON r.id = a.rendez_vous_id
              WHERE a.id = $1 AND NOT a.cache AND $2 BETWEEN r.debut AND r.fin",
        )
        .bind(corps.cible)
        .bind(Utc::now().date_naive())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Ce contenu n’est plus en ligne.".into()))?;
        if auteur == uid {
            return Err(invalide("Vous ne pouvez pas soutenir votre propre avis."));
        }
        "avis"
    };
    let change = if corps.actif {
        sqlx::query("INSERT INTO governance.ideaforces_soutien (cible_type, cible_id, membre_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
    } else {
        sqlx::query("DELETE FROM governance.ideaforces_soutien WHERE cible_type = $1 AND cible_id = $2 AND membre_id = $3")
    }
    .bind(genre)
    .bind(corps.cible)
    .bind(uid)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    let mut synthese = None;
    if let (true, Some((auteur, titre, _, etape))) = (change, idee) {
        let total: i32 = sqlx::query_scalar(
            "UPDATE governance.idea_force SET nombre_soutiens = GREATEST(0, nombre_soutiens + $2) WHERE id = $1 RETURNING nombre_soutiens",
        )
        .bind(corps.cible)
        .bind(if corps.actif { 1 } else { -1 })
        .fetch_one(&mut *tx)
        .await?;
        if corps.actif && total >= SEUIL_SYNTHESE && etape == "debat" {
            sqlx::query(
                "UPDATE governance.idea_force SET etape = 'synthese', synthese_avant = NOW() + make_interval(days => $2) WHERE id = $1",
            )
            .bind(corps.cible)
            .bind(regle::JOURS_SYNTHESE)
            .execute(&mut *tx)
            .await?;
            synthese = Some((auteur, titre));
        }
    }
    tx.commit().await?;
    if let Some((auteur, titre)) = synthese {
        notification::creer_notification(
            pool.get_ref(),
            auteur,
            "ideaforces.synthese",
            &format!(
                "Votre idée « {titre} » a {SEUIL_SYNTHESE} soutiens. Relisez sa synthèse : sans réponse, elle s’ouvre dans {} jours.",
                regle::JOURS_SYNTHESE
            ),
            Some(&format!("{PAGE}/idee/{}", corps.cible)),
        )
        .await;
    }
    Ok(ok(json!({})))
}

/// PUT et DELETE /api/ideaforces/reactions/{id} : les animaux du fil.
pub async fn reagir(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<reactions::ReactionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    membre_actif(pool.get_ref(), &req).await?;
    reactions::reagir(req, pool, web::Path::from(("ideaforces".to_string(), chemin.into_inner())), corps).await
}

pub async fn retirer_reaction(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    reactions::retirer(req, pool, web::Path::from(("ideaforces".to_string(), chemin.into_inner()))).await
}

#[derive(Deserialize)]
pub struct FilRequete {
    idee: Uuid,
    #[serde(default)]
    mot: String,
    actif: bool,
}

/// POST /api/ideaforces/fil. Une idée paraît d'elle-même sur le fil au nom de
/// son auteur (`sur_fil`) ; les autres membres la relaient par un partage.
pub async fn relayer(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<FilRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let mot = texte(&corps.mot, 500)?;
    sans_coordonnees(&[&mot])?;
    let auteur: Uuid =
        sqlx::query_scalar("SELECT cree_par FROM governance.idea_force WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL")
            .bind(corps.idee)
            .fetch_optional(pool)
            .await?
            .ok_or_else(absente)?;
    let mut tx = pool.begin().await?;
    if auteur == uid {
        sqlx::query("UPDATE governance.idea_force SET sur_fil = $2 WHERE id = $1").bind(corps.idee).bind(corps.actif).execute(&mut *tx).await?;
    }
    sqlx::query(
        "UPDATE governance.partage_contribution SET deleted_at = NOW()
          WHERE type_contribution = 'ideaforces' AND contribution_id = $1 AND utilisateur_id = $2 AND deleted_at IS NULL",
    )
    .bind(corps.idee)
    .bind(uid)
    .execute(&mut *tx)
    .await?;
    // Son auteur ne la partage que s'il ajoute un mot : sinon elle paraîtrait deux fois.
    if corps.actif && (auteur != uid || !mot.is_empty()) {
        limite(pool, "partage_contribution", "utilisateur_id", uid, COMMENTAIRES_PAR_JOUR).await?;
        sqlx::query(
            "INSERT INTO governance.partage_contribution (type_contribution, contribution_id, utilisateur_id, legende)
             VALUES ('ideaforces', $1, $2, $3)",
        )
        .bind(corps.idee)
        .bind(uid)
        .bind(non_vide(mot))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(ok(json!({})))
}

// ── Signaler, cacher ────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SignalementRequete {
    cible: Uuid,
    motif: String,
}

async fn prevenir_cachee(pool: &PgPool, auteur: Uuid, id: Uuid, titre: &str, par: &str) {
    notification::creer_notification(
        pool,
        auteur,
        "ideaforces.cachee",
        &format!("Votre idée « {titre} » est cachée : {par}. Corrigez-la, elle reparaît aussitôt."),
        Some(&format!("{PAGE}/idee/{id}")),
    )
    .await;
}

pub async fn signaler(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<SignalementRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    if !MOTIFS.contains(&corps.motif.as_str()) {
        return Err(invalide("Choisissez un motif."));
    }
    limite(pool, "ideaforces_signalement", "membre_id", uid, SIGNALEMENTS_PAR_JOUR).await?;
    let deja = || ApiErreur::Conflit("Vous l’avez déjà signalée.".into());
    let mut tx = pool.begin().await?;
    let idee: Option<(Uuid, String, i32, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT cree_par, titre, nombre_soutiens, signalements_depuis FROM governance.idea_force
          WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(corps.cible)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((auteur, titre, soutiens, depuis)) = idee {
        // Une idée corrigée repart de zéro : on peut la signaler de nouveau.
        let pris = sqlx::query(
            "INSERT INTO governance.ideaforces_signalement (cible_type, cible_id, membre_id, motif) VALUES ('idee', $1, $2, $3)
             ON CONFLICT (cible_type, cible_id, membre_id) DO UPDATE SET motif = EXCLUDED.motif, created_at = NOW()
              WHERE ideaforces_signalement.created_at <= $4",
        )
        .bind(corps.cible)
        .bind(uid)
        .bind(&corps.motif)
        .bind(depuis)
        .execute(&mut *tx)
        .await?;
        if pris.rows_affected() == 0 {
            return Err(deja());
        }
        let nombre: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM governance.ideaforces_signalement
              WHERE cible_type = 'idee' AND cible_id = $1 AND created_at > COALESCE($2, '-infinity'::timestamptz)",
        )
        .bind(corps.cible)
        .bind(depuis)
        .fetch_one(&mut *tx)
        .await?;
        let cachee = nombre >= regle::seuil_signalements(soutiens);
        if cachee {
            sqlx::query("UPDATE governance.idea_force SET etat = 'suspendu', cachee_par = 'signalements' WHERE id = $1")
                .bind(corps.cible)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        if cachee {
            prevenir_cachee(pool, auteur, corps.cible, &titre, "plusieurs membres l’ont signalée").await;
        }
        return Ok(ok(json!({ "cachee": cachee })));
    }
    // Un commentaire, un avis ou une contribution se cache à trois signalements.
    for (genre, table) in [("commentaire", "ideaforces_commentaire"), ("avis", "ideaforces_avis"), ("contribution", "ideaforces_contribution")] {
        let trouve: Option<(bool,)> =
            sqlx::query_as(&format!("SELECT cache FROM governance.{table} WHERE id = $1 AND NOT cache FOR UPDATE"))
                .bind(corps.cible)
                .fetch_optional(&mut *tx)
                .await?;
        if trouve.is_none() {
            continue;
        }
        let pris = sqlx::query(
            "INSERT INTO governance.ideaforces_signalement (cible_type, cible_id, membre_id, motif) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
        )
        .bind(genre)
        .bind(corps.cible)
        .bind(uid)
        .bind(&corps.motif)
        .execute(&mut *tx)
        .await?;
        if pris.rows_affected() == 0 {
            return Err(deja());
        }
        let nombre: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM governance.ideaforces_signalement WHERE cible_type = $1 AND cible_id = $2")
                .bind(genre)
                .bind(corps.cible)
                .fetch_one(&mut *tx)
                .await?;
        let cache = nombre >= regle::seuil_signalements(0);
        if cache {
            sqlx::query(&format!("UPDATE governance.{table} SET cache = TRUE WHERE id = $1")).bind(corps.cible).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        return Ok(ok(json!({ "cachee": cache })));
    }
    Err(ApiErreur::NonTrouve("Ce contenu n’est plus en ligne.".into()))
}

#[derive(Deserialize)]
pub struct CacherRequete {
    cacher: bool,
}

/// POST /api/ideaforces/idees/{id}/cacher : l'équipe, pour une urgence.
pub async fn cacher(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<CacherRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let (auteur, titre): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.idea_force
            SET etat = CASE WHEN $2 THEN 'suspendu' ELSE 'publie' END, cachee_par = CASE WHEN $2 THEN 'equipe' END,
                signalements_depuis = CASE WHEN $2 THEN signalements_depuis ELSE NOW() END
          WHERE id = $1 AND etat = CASE WHEN $2 THEN 'publie' ELSE 'suspendu' END AND deleted_at IS NULL RETURNING cree_par, titre",
    )
    .bind(id)
    .bind(corps.cacher)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(absente)?;
    if corps.cacher {
        prevenir_cachee(pool.get_ref(), auteur, id, &titre, "l’équipe d’AfricanS l’a retirée").await;
    }
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "idee_force", Some(id), Some(json!({ "cacher": corps.cacher }))).await;
    Ok(ok(json!({})))
}

/// POST /api/ideaforces/idees/{id}/institution : l'équipe connaît l'institution.
pub async fn confirmer_institution_idee(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let (auteur, nom): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.idea_force SET institution_verifiee = TRUE, type_auteur = institution_type, type_autre = NULL
          WHERE id = $1 AND institution_nom IS NOT NULL AND NOT institution_verifiee AND deleted_at IS NULL
         RETURNING cree_par, institution_nom",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette idée n’attend aucune confirmation.".into()))?;
    // Le doute est levé aussi pour les prochaines idées de ce compte.
    sqlx::query("UPDATE governance.ideaforces_institution SET doute = '' WHERE membre_id = $1 AND nom = $2")
        .bind(auteur)
        .bind(&nom)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "idee_force", Some(id), Some(json!({ "institution": nom }))).await;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoRequete {
    #[serde(default)]
    refus_photo: String,
}

/// POST /api/ideaforces/idees/{id}/verification : retirer la photo d'une idée,
/// en disant pourquoi. L'idée reste en ligne.
pub async fn refuser_photo(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<Uuid>,
    corps: web::Json<PhotoRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let motif = ligne(&corps.refus_photo);
    if motif.is_empty() {
        return Ok(ok(json!({})));
    }
    if motif.chars().count() > 120 {
        return Err(invalide("Le motif tient en 120 caractères."));
    }
    let mut tx = pool.begin().await?;
    let (auteur, titre): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.idea_force SET photo_refus = $2 WHERE id = $1 AND deleted_at IS NULL RETURNING cree_par, titre",
    )
    .bind(id)
    .bind(&motif)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(absente)?;
    let urls: Vec<String> =
        sqlx::query_scalar("DELETE FROM governance.idea_force_media WHERE idea_force_id = $1 RETURNING media_url").bind(id).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    for u in &urls {
        effacer_image(&upload_dir, u);
    }
    notification::creer_notification(
        pool.get_ref(),
        auteur,
        "ideaforces.photo_retiree",
        &format!("La photo de votre idée « {titre} » est retirée : {motif}. Votre idée reste en ligne."),
        Some(&format!("{PAGE}/idee/{id}")),
    )
    .await;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "idee_force", Some(id), Some(json!({ "refus_photo": motif }))).await;
    Ok(ok(json!({})))
}

/// POST /api/ideaforces/idees/{id}/synthese : l'auteur la relit et l'ouvre à tous.
pub async fn ouvrir_synthese(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<TexteRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let t = texte(&corps.texte, 6000)?;
    if t.is_empty() {
        return Err(invalide("Écrivez la synthèse."));
    }
    sans_coordonnees(&[&t])?;
    let fait = sqlx::query(
        "UPDATE governance.idea_force SET synthese = $3, etape = 'consulter'
          WHERE id = $1 AND cree_par = $2 AND etape = 'synthese' AND etat = 'publie' AND deleted_at IS NULL",
    )
    .bind(chemin.into_inner())
    .bind(uid)
    .bind(&t)
    .execute(pool.get_ref())
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::Conflit("Cette synthèse est déjà ouverte à tous.".into()));
    }
    Ok(ok(json!({})))
}

// ── La consultation du mois ─────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct AvisRequete {
    choix: String,
    texte: String,
    #[serde(default)]
    photo: bool,
}

pub async fn donner_avis(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<AvisRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let c = en_cours(pool.get_ref(), "consultation").await?.ok_or_else(|| ApiErreur::NonTrouve("La consultation est terminée.".into()))?;
    if !c.choix.contains(&corps.choix) {
        return Err(invalide("Choisissez une réponse."));
    }
    let t = texte(&corps.texte, 600)?;
    if t.is_empty() {
        return Err(invalide("Dites pourquoi, en une phrase."));
    }
    sans_coordonnees(&[&t])?;
    let l = lieu_du_membre(pool.get_ref(), uid).await?;
    let mut tx = pool.begin().await?;
    let avant: Option<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, choix, texte FROM governance.ideaforces_avis WHERE rendez_vous_id = $1 AND membre_id = $2 FOR UPDATE",
    )
    .bind(c.id)
    .bind(uid)
    .fetch_optional(&mut *tx)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_avis (rendez_vous_id, membre_id, choix, texte, photo_accord, pays_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (rendez_vous_id, membre_id) DO UPDATE SET choix = EXCLUDED.choix, texte = EXCLUDED.texte,
             photo_accord = EXCLUDED.photo_accord, pays_id = EXCLUDED.pays_id, cache = FALSE, updated_at = NOW()
         RETURNING id",
    )
    .bind(c.id)
    .bind(uid)
    .bind(&corps.choix)
    .bind(&t)
    .bind(corps.photo)
    .bind(l.residence_id.or(l.origine_id))
    .fetch_one(&mut *tx)
    .await?;
    // Un avis réécrit n'emporte pas les voix données au précédent.
    if avant.is_some_and(|(_, choix, texte)| choix != corps.choix || texte != t) {
        sqlx::query("DELETE FROM governance.ideaforces_soutien WHERE cible_type = 'avis' AND cible_id = $1").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM governance.ideaforces_signalement WHERE cible_type = 'avis' AND cible_id = $1").bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(ok(json!({})))
}

// ── Récompenses ─────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct OffreRequete {
    sponsor: String,
    cible: String,
    lot: String,
}

pub async fn offrir(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<OffreRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let (sponsor, lot) = (ligne(&corps.sponsor), ligne(&corps.lot));
    if !(2..=80).contains(&sponsor.chars().count()) || !(3..=80).contains(&lot.chars().count()) {
        return Err(invalide("Écrivez le nom de votre organisation et votre récompense, en 80 caractères au plus."));
    }
    sans_coordonnees(&[&sponsor, &lot])?;
    let bloque: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM governance.ideaforces_sponsor WHERE etat = 'retire' AND (membre_id = $1 OR lower(sponsor) = lower($2)))",
    )
    .bind(uid)
    .bind(&sponsor)
    .fetch_one(pool)
    .await?;
    if bloque {
        return Err(ApiErreur::AccesInterdit("Une récompense promise n’a pas été remise : vous ne pouvez plus en proposer.".into()));
    }
    limite(pool, "ideaforces_sponsor", "membre_id", uid, OFFRES_PAR_JOUR).await?;
    let (rendez_vous, fin) = if matches!(corps.cible.as_str(), "concours" | "consultation") {
        let r = en_cours(pool, &corps.cible).await?.ok_or_else(|| ApiErreur::NonTrouve("Il n’y a rien en cours pour le moment.".into()))?;
        let fin = cloture(&r);
        (Some(r.id), fin)
    } else {
        let citoyen: bool = LISTES.defi(&corps.cible).is_some()
            || sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM governance.idea_force WHERE sujet_propose AND sujet = $1 AND etat = 'publie' AND deleted_at IS NULL)",
            )
            .bind(&corps.cible)
            .fetch_one(pool)
            .await?;
        if !citoyen {
            return Err(invalide("Choisissez un défi de la liste."));
        }
        (None, Utc::now() + Duration::days(i64::from(JOURS_VOTE)))
    };
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_sponsor (membre_id, sponsor, lot, cible, rendez_vous_id, vote_fin)
         SELECT $1, $2, $3, $4, $5, $6 WHERE NOT EXISTS (
            SELECT 1 FROM governance.ideaforces_sponsor
             WHERE etat = 'promis' AND cible = $4 AND rendez_vous_id IS NOT DISTINCT FROM $5 AND echeance IS NULL)
         RETURNING id",
    )
    .bind(uid)
    .bind(&sponsor)
    .bind(&lot)
    .bind(&corps.cible)
    .bind(rendez_vous)
    .bind(fin)
    .fetch_optional(pool)
    .await?;
    let id = id.ok_or_else(|| ApiErreur::Conflit("Une récompense y est déjà annoncée. Choisissez un autre défi.".into()))?;
    Ok(cree(json!({ "id": id })))
}

/// GET /api/ideaforces/recompenses/moi : ce que le membre a gagné et n'a pas confirmé.
pub async fn mes_recompenses(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let lots: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, lot, sponsor FROM governance.ideaforces_sponsor WHERE gagnant_id = $1 AND etat = 'promis' ORDER BY echeance",
    )
    .bind(uid)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lots.into_iter().map(|(id, lot, sponsor)| json!({ "id": id, "lot": lot, "sponsor": sponsor })).collect()))
}

pub async fn confirmer_recu(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let (sponsor, lot): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.ideaforces_sponsor SET etat = 'remis' WHERE id = $1 AND gagnant_id = $2 AND etat = 'promis' RETURNING membre_id, lot",
    )
    .bind(chemin.into_inner())
    .bind(uid)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette récompense n’attend pas votre confirmation.".into()))?;
    notification::creer_notification_de(
        pool.get_ref(),
        sponsor,
        uid,
        "ideaforces.recompense_recue",
        &format!("Le gagnant a bien reçu « {lot} ». Merci !"),
        Some(&format!("{PAGE}/recompenses")),
    )
    .await;
    Ok(ok(json!({})))
}

// ── Institutions ────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct Institution {
    nom: String,
    r#type: String,
    domaine: String,
    doute: String,
    fin: DateTime<Utc>,
}

impl Institution {
    fn en_json(&self) -> Value {
        json!({ "nom": self.nom, "type": self.r#type, "domaine": self.domaine, "doute": self.doute, "fin": self.fin.timestamp_millis() })
    }
}

async fn institution_du(pool: &PgPool, uid: Uuid) -> Result<Option<Institution>, ApiErreur> {
    Ok(sqlx::query_as("SELECT nom, type, domaine, doute, fin FROM governance.ideaforces_institution WHERE membre_id = $1 AND fin > NOW()")
        .bind(uid)
        .fetch_optional(pool)
        .await?)
}

#[derive(Deserialize)]
pub struct CodeRequete {
    nom: String,
    r#type: String,
    courriel: String,
}

fn empreinte(id: Uuid, code: &str) -> String {
    Sha256::digest(format!("{id}:{code}")).iter().map(|o| format!("{o:02x}")).collect()
}

/// Partie après le @ d'une adresse bien formée.
fn domaine_du_courriel(courriel: &str) -> Option<&str> {
    let (local, domaine) = courriel.split_once('@')?;
    let propre = |t: &str| !t.is_empty() && t.is_ascii() && !t.chars().any(|c| c.is_whitespace() || c.is_control() || "<>,;\"()[]\\@".contains(c));
    let extension = domaine.rsplit_once('.')?.1;
    (propre(local) && propre(domaine) && courriel.len() <= 120 && !domaine.starts_with('.') && !domaine.contains("..")
        && extension.len() >= 2 && extension.chars().all(|c| c.is_ascii_alphabetic()))
    .then_some(domaine)
}

pub async fn envoyer_code(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    smtp: web::Data<SmtpConfig>,
    corps: web::Json<CodeRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let nom = ligne(&corps.nom);
    if !(3..=90).contains(&nom.chars().count()) {
        return Err(invalide("Écrivez le nom officiel de l’institution."));
    }
    sans_coordonnees(&[&nom])?;
    if !LISTES.est_institution(&corps.r#type) {
        return Err(invalide("Choisissez une institution."));
    }
    let courriel = corps.courriel.trim().to_lowercase();
    let domaine = domaine_du_courriel(&courriel).ok_or_else(|| invalide("Vérifiez l’adresse de courriel."))?;
    let code = format!("{:06}", rand::random::<u32>() % 1_000_000);
    let id = Uuid::new_v4();
    // Compté et réservé dans la même transaction : trois envois par jour, pas un de plus.
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('ideaforces_code:' || $1::TEXT, 0))").bind(uid).execute(&mut *tx).await?;
    let envois: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM governance.ideaforces_code WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    if envois >= CODES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Trois codes ont déjà été envoyés aujourd’hui. Réessayez demain.".into()));
    }
    sqlx::query(
        "INSERT INTO governance.ideaforces_code (id, membre_id, nom, type, domaine, code_hash, expire_at)
         VALUES ($1, $2, $3, $4, $5, $6, NOW() + make_interval(mins => $7))",
    )
    .bind(id)
    .bind(uid)
    .bind(&nom)
    .bind(&corps.r#type)
    .bind(domaine)
    .bind(empreinte(id, &code))
    .bind(CODE_MINUTES)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let html = format!(
        "<p>Bonjour,</p><p>Quelqu’un demande à publier une idée sur Ideaforces, la page d’AfricanS, au nom d’une institution \
         qui utilise cette adresse.</p><p>Le code à lui donner : <strong style=\"font-size:22px\">{code}</strong></p>\
         <p>Il est valable {CODE_MINUTES} minutes. Si vous n’attendez pas ce message, ignorez-le : sans le code, rien ne \
         paraîtra au nom de votre institution.</p><p>L’équipe AfricanS</p>"
    );
    if let Err(e) = crate::email::envoyer_html(&smtp, &courriel, "Votre code Ideaforces", html).await {
        log::error!("Ideaforces : code non envoyé : {e}");
        return Err(ApiErreur::BaseDeDonnees("Le courriel n’est pas parti. Vérifiez l’adresse, puis réessayez.".into()));
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct ConfirmationRequete {
    code: String,
}

pub async fn confirmer_code(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<ConfirmationRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    // L'essai est compté avant de comparer : des envois simultanés n'en gagnent aucun.
    let (id, nom, genre, domaine, attendu): (Uuid, String, String, String, String) = sqlx::query_as(
        "UPDATE governance.ideaforces_code SET essais = essais + 1
          WHERE id = (SELECT id FROM governance.ideaforces_code WHERE membre_id = $1 ORDER BY created_at DESC LIMIT 1)
            AND NOT utilise AND expire_at > NOW() AND essais < $2
         RETURNING id, nom, type, domaine, code_hash::TEXT",
    )
    .bind(uid)
    .bind(CODE_ESSAIS)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| invalide("Ce code n’est plus valable. Demandez-en un autre."))?;
    if empreinte(id, corps.code.trim()) != attendu {
        return Err(invalide("Ce code n’est pas le bon."));
    }
    let fin = Utc::now() + chrono::Months::new(regle::MOIS_CONFIRMATION);
    let i = Institution { doute: doute_institution(&nom, &domaine).into(), nom, r#type: genre, domaine, fin };
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE governance.ideaforces_code SET utilise = TRUE WHERE id = $1").bind(id).execute(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO governance.ideaforces_institution (membre_id, nom, type, domaine, doute, fin) VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (membre_id) DO UPDATE SET nom = EXCLUDED.nom, type = EXCLUDED.type, domaine = EXCLUDED.domaine,
             doute = EXCLUDED.doute, fin = EXCLUDED.fin, confirmee_le = NOW()",
    )
    .bind(uid)
    .bind(&i.nom)
    .bind(&i.r#type)
    .bind(&i.domaine)
    .bind(&i.doute)
    .bind(i.fin)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ok(json!({ "institution": i.en_json() })))
}

pub async fn quitter_institution(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("DELETE FROM governance.ideaforces_institution WHERE membre_id = $1").bind(uid).execute(pool.get_ref()).await?;
    Ok(ok(json!({})))
}

// ── L'Observatoire ──────────────────────────────────────────────────────────

/// PUT /api/ideaforces/barometre : les trois réponses d'un thème.
pub async fn repondre_barometre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    corps: web::Json<HashMap<String, i16>>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let rang = LISTES
        .barometre
        .iter()
        .position(|g| g.len() == corps.len() && g.iter().all(|q| corps.get(q).is_some_and(|n| (1..=5).contains(n))))
        .ok_or_else(|| invalide("Répondez aux trois questions."))?;
    let l = lieu_du_membre(pool.get_ref(), uid).await?;
    // Sur l'accueil des diasporas, un membre qui vit hors d'Afrique répond pour
    // son pays d'origine ; sur l'intégration, il compte avec les diasporas.
    let africain = |c: &Option<String>| c.as_deref().filter(|c| region_du_code(c) < 5).map(str::to_string);
    let code = if rang == 1 { africain(&l.residence).or_else(|| africain(&l.origine)) } else { None }
        .or(l.residence)
        .or(l.origine)
        .ok_or_else(|| invalide("Indiquez d’abord votre pays de résidence dans votre profil : le baromètre se lit par région."))?;
    let mut tx = pool.begin().await?;
    for (question, note) in corps.iter() {
        sqlx::query(
            "INSERT INTO governance.ideaforces_barometre (membre_id, question, note, region, pays) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (membre_id, question) DO UPDATE SET note = EXCLUDED.note, region = EXCLUDED.region,
                 pays = EXCLUDED.pays, updated_at = NOW()",
        )
        .bind(uid)
        .bind(question)
        .bind(note)
        .bind(region_du_code(&code))
        .bind(LISTES.pays_code(&code).map(|p| &p.code))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct NoteRequete {
    pays: String,
    dimension: String,
    #[serde(default)]
    note: i16,
}

fn pays_et_dimension(r: &NoteRequete) -> Result<&'static str, ApiErreur> {
    let pays = LISTES.pays_nomme(&r.pays).ok_or_else(|| invalide("Pays inconnu."))?;
    if !LISTES.dimensions.contains(&r.dimension) {
        return Err(invalide("Point inconnu."));
    }
    Ok(&pays.code)
}

pub async fn noter_pays(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<NoteRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let code = pays_et_dimension(&corps)?;
    if !(1..=5).contains(&corps.note) {
        return Err(invalide("La note va de 1 à 5."));
    }
    sqlx::query(
        "INSERT INTO governance.ideaforces_note (membre_id, pays, dimension, note) VALUES ($1, $2, $3, $4)
         ON CONFLICT (membre_id, pays, dimension) DO UPDATE SET note = EXCLUDED.note, updated_at = NOW()",
    )
    .bind(uid)
    .bind(code)
    .bind(&corps.dimension)
    .bind(corps.note)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({})))
}

pub async fn retirer_note(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<NoteRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let code = pays_et_dimension(&corps)?;
    sqlx::query("DELETE FROM governance.ideaforces_note WHERE membre_id = $1 AND pays = $2 AND dimension = $3")
        .bind(uid)
        .bind(code)
        .bind(&corps.dimension)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct ContributionRequete {
    etude: String,
    genre: String,
    texte: String,
    #[serde(default)]
    lien: String,
}

pub async fn contribuer(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<ContributionRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    if !LISTES.etudes.contains(&corps.etude) {
        return Err(invalide("Étude inconnue."));
    }
    if !["Témoignage", "Chiffre", "Document"].contains(&corps.genre.as_str()) {
        return Err(invalide("Choisissez un témoignage, un chiffre ou un document."));
    }
    let t = texte(&corps.texte, 600)?;
    if t.is_empty() {
        return Err(invalide("Écrivez votre contribution."));
    }
    sans_coordonnees(&[&t])?;
    let lien = lien_web(&corps.lien)?;
    limite(pool.get_ref(), "ideaforces_contribution", "membre_id", uid, CONTRIBUTIONS_PAR_JOUR).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_contribution (membre_id, etude, genre, texte, lien) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(uid)
    .bind(&corps.etude)
    .bind(&corps.genre)
    .bind(&t)
    .bind(lien)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(cree(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct SuiviRequete {
    titre: String,
    actif: bool,
}

pub async fn suivre(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<SuiviRequete>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    if !LISTES.etudes.contains(&corps.titre) {
        return Err(invalide("Étude inconnue."));
    }
    if corps.actif {
        sqlx::query("INSERT INTO governance.ideaforces_suivi (membre_id, titre) VALUES ($1, $2) ON CONFLICT DO NOTHING")
    } else {
        sqlx::query("DELETE FROM governance.ideaforces_suivi WHERE membre_id = $1 AND titre = $2")
    }
    .bind(uid)
    .bind(&corps.titre)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({})))
}

/// PUT /api/ideaforces/indices/{pays} : les notes connues des experts.
pub async fn enregistrer_indices(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
    corps: web::Json<HashMap<String, f64>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let pays = LISTES.pays_nomme(&chemin).ok_or_else(|| invalide("Pays inconnu."))?;
    if corps.iter().any(|(d, n)| !LISTES.dimensions.contains(d) || !(0.0..=100.0).contains(n)) {
        return Err(invalide("Chaque note va de 0 à 100."));
    }
    let notes = json!(corps.iter().map(|(d, n)| (d.clone(), json!(n.round() as i64))).collect::<Map<_, _>>());
    sqlx::query(
        "INSERT INTO governance.ideaforces_indice (pays, notes, modifie_par) VALUES ($1, $2, $3)
         ON CONFLICT (pays) DO UPDATE SET notes = EXCLUDED.notes, modifie_par = EXCLUDED.modifie_par, updated_at = NOW()",
    )
    .bind(&pays.code)
    .bind(sqlx::types::Json(&notes))
    .bind(admin.id)
    .execute(pool.get_ref())
    .await?;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "ideaforces_indice", None, Some(json!({ "pays": pays.nom, "notes": notes }))).await;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct DocumentRequete {
    /// Vide : une note ou une alerte générale, ou la parution d'une étude.
    #[serde(default)]
    pub pays: String,
    pub r#type: String,
    pub titre: String,
    #[serde(default)]
    pub lien: String,
    #[serde(default)]
    pub pour: String,
    #[serde(default)]
    pub image: String,
}

pub async fn ajouter_document(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    corps: web::Json<DocumentRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let pool = pool.get_ref();
    let pays = match corps.pays.as_str() {
        "" => None,
        nom => Some(&LISTES.pays_nomme(nom).ok_or_else(|| invalide("Pays inconnu."))?.code),
    };
    let titre = ligne(&corps.titre);
    if !["Note", "Alerte", "Rapport"].contains(&corps.r#type.as_str()) || !(3..=140).contains(&titre.chars().count()) {
        return Err(invalide("Donnez un titre de 3 à 140 caractères."));
    }
    let image = Some(corps.image.as_str()).filter(|i| ["note-alerte", "note-frontiere", "note-diplome"].contains(i));
    let lien = lien_web(&corps.lien)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_document (pays, type, titre, pour, image, lien, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(pays)
    .bind(&corps.r#type)
    .bind(&titre)
    .bind(non_vide(ligne(&corps.pour).chars().take(120).collect()))
    .bind(image)
    .bind(&lien)
    .bind(admin.id)
    .fetch_one(pool)
    .await?;
    // La parution d'une étude suivie : chacun est prévenu une fois.
    if corps.r#type == "Rapport" {
        let suivis: Vec<Uuid> =
            sqlx::query_scalar("DELETE FROM governance.ideaforces_suivi WHERE titre = $1 RETURNING membre_id").bind(&titre).fetch_all(pool).await?;
        let vers = lien.unwrap_or_else(|| format!("{PAGE}/observatoire/rapports"));
        for membre in suivis {
            notification::creer_notification(pool, membre, "ideaforces.etude_parue", &format!("L’étude « {titre} » est parue."), Some(&vers)).await;
        }
    }
    journal(pool, &req, admin.id, "CREATE", "ideaforces_document", Some(id), None).await;
    Ok(cree(json!({ "id": id })))
}

pub async fn retirer_document(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let fait = sqlx::query("UPDATE governance.ideaforces_document SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Ce document est déjà retiré.".into()));
    }
    journal(pool.get_ref(), &req, admin.id, "DELETE", "ideaforces_document", Some(id), None).await;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct MembreComite {
    id: i64,
    fonction: String,
    #[serde(default)]
    nom: String,
    #[serde(default)]
    photo: String,
}

#[derive(Deserialize)]
pub struct ComiteRequete {
    comite: Vec<MembreComite>,
}

/// PUT /api/ideaforces/comite : la liste complète, dans l'ordre.
pub async fn enregistrer_comite(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    corps: web::Json<ComiteRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    if corps.comite.is_empty() || corps.comite.len() > 30 {
        return Err(invalide("Le comité compte de 1 à 30 personnes."));
    }
    let anciennes: Vec<String> = sqlx::query_scalar("SELECT photo FROM governance.ideaforces_comite WHERE photo <> ''").fetch_all(pool.get_ref()).await?;
    let mut lignes = Vec::with_capacity(corps.comite.len());
    for m in &corps.comite {
        let (fonction, nom) = (ligne(&m.fonction), ligne(&m.nom));
        if !(2..=90).contains(&fonction.chars().count()) || nom.chars().count() > 80 {
            return Err(invalide("Écrivez la fonction en 2 à 90 caractères, et le nom en 80 au plus."));
        }
        let photo = if m.photo.starts_with("data:") {
            ranger_image(&upload_dir, "ideaforces/comite", &m.photo, |b| image_validation::image_profil(b, 240, 240))?
        } else {
            // La page renvoie l'adresse complète d'une photo déjà rangée : on n'accepte qu'une des nôtres.
            anciennes.iter().find(|a| m.photo.ends_with(a.as_str())).cloned().unwrap_or_default()
        };
        lignes.push((m.id, fonction, nom, photo));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM governance.ideaforces_comite").execute(&mut *tx).await?;
    for (ordre, (id, fonction, nom, photo)) in lignes.iter().enumerate() {
        sqlx::query("INSERT INTO governance.ideaforces_comite (id, ordre, fonction, nom, photo) VALUES ($1, $2, $3, $4, $5)")
            .bind(id)
            .bind(ordre as i16)
            .bind(fonction)
            .bind(nom)
            .bind(photo)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    for a in anciennes.iter().filter(|a| !lignes.iter().any(|l| &l.3 == *a)) {
        effacer_image(&upload_dir, a);
    }
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "ideaforces_comite", None, None).await;
    Ok(ok(json!({})))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courriels() {
        assert_eq!(domaine_du_courriel("maire@ville.gouv.sn"), Some("ville.gouv.sn"));
        for c in ["", "maire", "@gouv.sn", "a@b", "a@b@gouv.sn", "a b@gouv.sn", "a@gouv.sn\nBcc: x@y.sn", "a@.sn", "a,b@gouv.sn", "a@gouv.s1"] {
            assert_eq!(domaine_du_courriel(c), None, "{c}");
        }
    }

    #[test]
    fn parts_et_periodes() {
        assert_eq!((part(0, 0), part(1, 3), part(2, 3), part(1, 1)), (0, 33, 67, 100));
        let j = |a, m, d| NaiveDate::from_ymd_opt(a, m, d).unwrap();
        let r = |genre: &str, debut, fin| RendezVous {
            id: Uuid::nil(), genre: genre.into(), question: String::new(), theme: String::new(), sujet: None, choix: vec![],
            favorables: vec![], debut, fin, suite: None,
        };
        let auj = j(2027, 1, 6);
        assert_eq!(nom_periode(&r("concours", j(2027, 1, 4), j(2027, 1, 10)), auj), "Cette semaine");
        assert_eq!(nom_periode(&r("concours", j(2026, 12, 28), j(2027, 1, 3)), auj), "Semaine dernière");
        assert_eq!(nom_periode(&r("concours", j(2026, 11, 2), j(2026, 11, 8)), auj), "Semaine 45");
        assert_eq!(nom_periode(&r("consultation", j(2026, 12, 1), j(2026, 12, 31)), auj), "Décembre 2026");
    }
}
