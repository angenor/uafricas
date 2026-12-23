// ════════════════════════════════════════════════════════════════════════════
// Afrodiapertise : Diapertise, Sabbafrica et les offres d'emploi (migration 95)
//
// La page (`uafricas_frontend/app/afrodiapertise/`, maquette de l'équipe
// design) filtre elle-même ; ces routes lui servent ce qui est publié et
// gardent ce que les membres y font. Réponse `{ success, data, error }`. Le
// serveur fixe lui-même identifiants, statuts, auteurs, dates et étapes : il
// ignore ceux qu'envoie le navigateur et refait tous les contrôles des
// formulaires.
//
//   GET    /api/afrodiapertise                         public : experts et annonces publiés
//   GET    /api/afrodiapertise/moi                     membre ; `aVerifier` pour l'équipe
//   POST   /api/afrodiapertise/experts                 ma fiche, remise en vérification
//   POST   /api/afrodiapertise/besoins                 offre d'emploi ou congé, en vérification
//   POST   /api/afrodiapertise/besoins/{id}/retenir    l'auteur de l'annonce
//   POST   /api/afrodiapertise/propositions            candidature, ou message à un expert
//   DELETE /api/afrodiapertise/propositions/{id}       tant qu'elle n'est pas acceptée
//   POST   /api/afrodiapertise/propositions/{id}/bilan une fois le congé terminé
//   PUT    /api/afrodiapertise/gardes/{id}             mettre de côté, ou retirer
//   PUT    /api/afrodiapertise/{experts|besoins}/{id}/reaction
//   POST   /api/afrodiapertise/{experts|besoins}/{id}/commentaires
//   DELETE /api/afrodiapertise/{experts|besoins}/{id}/commentaires/{cid}
//   POST   /api/afrodiapertise/signalements
//   PUT    /api/afrodiapertise/{experts|besoins}/{id}/statut   l'équipe
//
// Les tables : `iam.expertise` (experts), `exchange.programme` (congés),
// `exchange.offre_emploi`, `exchange.proposition`, `exchange.commentaire_fiche`,
// `exchange.garde`, `exchange.signalement_fiche` ; les « J'aime » vont dans
// `social.reaction` (un expert y est son `profil`). L'équipe : administrateurs,
// permissions `expertise.valider` ou `programme.modifier`.
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use base64::Engine;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::afripulse::{ligne, paragraphe};
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::middleware::admin::{charger_permissions, est_role_administrateur};
use crate::models::amitie::paire_canonique;
use crate::models::messagerie::{evt_message, MessageResponse};
use crate::models::notification;
use crate::services::messagerie_sse::RegistreSse;
use crate::services::{audit, engagement, image_validation, reaction};
use crate::ApiResponse;

// ── Les listes de la page (`app/afrodiapertise/reference.js`) ───────────────
// À garder alignées : une valeur absente d'ici est refusée.

const DOMAINES: &[&str] = &[
    "ia", "sante", "pharmacie", "recherche", "energie", "espace", "informatique", "electronique", "mines",
    "agriculture", "industrie", "finance", "droit", "climat", "telecoms", "eau", "immobilier", "mecanique",
    "transport", "villes", "education", "commerce", "agroalimentaire", "localites", "dechets", "peche",
    "elevage", "culture", "formation", "entreprises", "mobilite", "habitat", "tourisme", "textile", "secours",
    "paix",
];
const LIENS_AFRIQUE: &[&str] = &["diaspora", "afrodescendant", "continent", "ami"];
const TEMPS: &[&str] = &["heure", "jours", "mois", "long"];
const SITUATIONS: &[&str] = &[
    "en_emploi", "recherche_nouvelles_opportunites", "recherche_emploi", "retraite", "consultance",
    "volontariat_expertise",
];
/// `(objectif, cadre)` : le cadre rapproche la fiche des annonces.
const OBJECTIFS: &[(&str, &str)] = &[
    ("volontariat", "volontariat"), ("benevolat", "volontariat"), ("travail_vacances", "volontariat"),
    ("consultance", "mission"), ("offre_services_court_terme", "mission"), ("recherche_emploi", "travail"),
    ("reseautage", ""),
];
/// `(contrat, temps, cadre)`
const CONTRATS: &[(&str, &str, &str)] = &[
    ("cdi", "long", "travail"), ("cdd", "long", "travail"), ("partiel", "jours", "travail"),
    ("consultance", "jours", "mission"),
];
const NIVEAUX: &[&str] = &["debutant", "deux", "cinq", "dix"];
const LIEUX: &[&str] = &["distance", "place", "mixte"];
const CADRES: &[&str] = &["volontariat", "mission", "travail"];
const DUREES: &[&str] = &["2_semaines", "3_semaines", "1_mois", "6_semaines", "2_mois", "3_mois", "6_mois", "1_an"];
const OUVERTURES: &[&str] = &["tous", "interafricain", "hors_afrique"];
const CHARGES: &[&str] = &["billet_avion", "hebergement", "frais_subsistance"];
const TYPES_STRUCTURE: &[&str] = &["association", "entreprise", "service_public"];

/// Les sept réactions positives du fil comptent comme « J'aime ».
const POSITIFS_SQL: &str = "('jaime', 'jadore', 'fierte', 'rire', 'emerveille', 'tendresse', 'bravo')";

const TEXTE_COURT: usize = 120;
const TEXTE_LONG: usize = 4000;
const COMMENTAIRE_MAX: usize = 240;
const MESSAGE_MAX: usize = 2000;
const LISTE_MAX: usize = 15;
/// Photo de la fiche : data URL d'un JPEG 264 × 264 (quelques dizaines de Ko).
const PHOTO_MAX: usize = 4_000_000;

// Limites par 24 heures et par membre.
const ANNONCES_PAR_JOUR: i64 = 5;
const PROPOSITIONS_PAR_JOUR: i64 = 20;
const COMMENTAIRES_PAR_JOUR: i64 = 30;
const SIGNALEMENTS_PAR_JOUR: i64 = 20;

const LIEN_ESPACE: &str = "/afrodiapertise/espace";

// ── Petits outils ───────────────────────────────────────────────────────────

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn cree(data: Value) -> HttpResponse {
    HttpResponse::Created().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn invalide(texte: &str) -> ApiErreur {
    ApiErreur::Validation(texte.to_string())
}

/// Une ligne propre, bornée : vide refusé si `requis`.
fn court(valeur: &str, max: usize, requis: Option<&str>) -> Result<String, ApiErreur> {
    let t = ligne(valeur);
    if t.is_empty() {
        if let Some(message) = requis {
            return Err(invalide(message));
        }
    }
    if t.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{max} caractères au plus.")));
    }
    Ok(t)
}

fn long(valeur: &str, min: usize, message: &str) -> Result<String, ApiErreur> {
    let t = paragraphe(valeur);
    if t.chars().count() < min {
        return Err(invalide(message));
    }
    if t.chars().count() > TEXTE_LONG {
        return Err(ApiErreur::Validation(format!("{TEXTE_LONG} caractères au plus.")));
    }
    Ok(t)
}

fn dans(liste: &[&str], valeur: &str) -> bool {
    liste.contains(&valeur)
}

/// Garde les valeurs connues, sans doublon.
fn codes(valeurs: &[String], liste: &[&str]) -> Vec<String> {
    let mut sortie: Vec<String> = Vec::new();
    for v in valeurs {
        let v = v.trim();
        if dans(liste, v) && !sortie.iter().any(|x| x == v) {
            sortie.push(v.to_string());
        }
    }
    sortie
}

/// Des textes libres (langues, expertises) : propres, sans doublon, bornés.
fn textes(valeurs: &[String], max: usize, longueur: usize) -> Vec<String> {
    let mut sortie: Vec<String> = Vec::new();
    for v in valeurs {
        let v: String = ligne(v).chars().take(longueur).collect();
        if !v.is_empty() && !sortie.contains(&v) && sortie.len() < max {
            sortie.push(v);
        }
    }
    sortie
}

/// Un nombre envoyé comme nombre ou comme texte (« 12 »).
fn entier(valeur: &Value) -> Option<i64> {
    match valeur {
        Value::Number(n) => n.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn date(valeur: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(valeur.trim(), "%Y-%m-%d").ok()
}

fn nom_complet(alias: &str) -> String {
    format!("btrim(coalesce({alias}.prenom, '') || ' ' || coalesce({alias}.nom, ''))")
}

/// `ARRAY['ia', 'sante', …]` : les codes de domaine, pour SQL.
fn tableau_sql(liste: &[&str]) -> String {
    format!("ARRAY[{}]::text[]", liste.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", "))
}

// ── Qui écrit ───────────────────────────────────────────────────────────────

/// Membre connecté au compte actif.
async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail.".into()));
    }
    Ok(uid)
}

/// Administrateur, ou permission `expertise.valider` ou `programme.modifier`.
/// Même règle que la page (`app/pages/afrodiapertise/[...chemin].vue`).
async fn peut_verifier(pool: &PgPool, uid: Uuid) -> Result<bool, ApiErreur> {
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.slug FROM iam.role r JOIN iam.utilisateur_role ur ON r.id = ur.role_id WHERE ur.utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    if est_role_administrateur(&roles) {
        return Ok(true);
    }
    Ok(charger_permissions(pool, uid).await?.iter().any(|p| {
        let tout = p.type_ressource == "*";
        (tout || p.type_ressource == "expertise") && (p.action == "*" || p.action == "valider")
            || (tout || p.type_ressource == "programme") && (p.action == "*" || p.action == "modifier")
    }))
}

async fn compter_du_jour(pool: &PgPool, table: &str, colonne: &str, uid: Uuid) -> Result<i64, ApiErreur> {
    // `table` et `colonne` sont des constantes de ce fichier.
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE {colonne} = $1 AND created_at > NOW() - INTERVAL '24 hours'");
    Ok(sqlx::query_scalar(&sql).bind(uid).fetch_one(pool).await?)
}

async fn bloques(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.blocage
          WHERE (bloqueur_id = $1 AND bloque_id = $2) OR (bloqueur_id = $2 AND bloque_id = $1))",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await?)
}

// ── Les fiches, telles que la page les lit ──────────────────────────────────
// Construites par la base. `$1` : le lecteur (NULL pour un visiteur), qui
// reconnaît ses commentaires (`mien`).

fn json_commentaires(genre: &str, fiche: &str) -> String {
    format!(
        "(SELECT COALESCE(jsonb_agg(jsonb_build_object(
                'id', c.id, 'auteur', {nom}, 'photo', COALESCE(a.photo_url, ''), 'texte', c.texte,
                'le', to_char(c.created_at, 'YYYY-MM-DD'), 'mien', COALESCE(c.auteur_id = $1::uuid, FALSE)
            ) ORDER BY c.created_at DESC), '[]'::jsonb)
           FROM exchange.commentaire_fiche c JOIN iam.utilisateur a ON a.id = c.auteur_id
          WHERE c.genre = '{genre}' AND c.fiche_id = {fiche} AND c.deleted_at IS NULL AND a.deleted_at IS NULL)",
        nom = nom_complet("a")
    )
}

fn json_aimes(type_objet: &str, objet: &str) -> String {
    format!(
        "(SELECT COUNT(*) FROM social.reaction r
           WHERE r.type_objet = '{type_objet}' AND r.objet_id = {objet} AND r.animal IN {POSITIFS_SQL})"
    )
}

/// Un expert : `e` = `iam.expertise`, `u` = son compte.
fn json_expert() -> String {
    format!(
        "jsonb_build_object(
            'id', u.id, 'nom', {nom},
            'photo', COALESCE(NULLIF(e.photo_url, ''), NULLIF(u.photo_url, ''), ''),
            'metier', COALESCE(NULLIF(btrim(e.metier), ''), NULLIF(btrim(u.fonction), ''), ''),
            'lien', COALESCE(e.lien, CASE u.lien_afrique WHEN 'resident_afrique' THEN 'continent'
                                                         WHEN 'ami_afrique' THEN 'ami' ELSE u.lien_afrique END, ''),
            'residence', COALESCE(e.residence, exchange.nom_pays_page(u.pays_residence_id), ''),
            'ville', COALESCE(e.ville, u.ville, ''),
            'origine', COALESCE(e.origine, exchange.nom_pays_page(u.pays_origine_id), ''),
            'naissance', COALESCE(e.naissance, exchange.nom_pays_page(u.pays_naissance_id), ''),
            'domaine', e.domaine::text, 'domaineAutre', COALESCE(e.domaine_autre, ''),
            'annees', e.nb_annees_experience,
            'situations', to_jsonb(e.situations_professionnelles::text[]),
            'objectifs', to_jsonb(e.objectifs::text[]),
            'temps', to_jsonb(e.temps),
            'cadres', to_jsonb(CASE WHEN cardinality(e.cadres) = 0 THEN ARRAY['volontariat'] ELSE e.cadres END),
            'pays', to_jsonb(e.pays_aide), 'langues', to_jsonb(e.langues),
            'specialites', to_jsonb(e.specialites), 'realisations', to_jsonb(e.realisations),
            'phrase', COALESCE(e.phrase, ''), 'bio', e.biographie,
            'linkedin', COALESCE(e.linkedin_url, ''), 'portfolio', COALESCE(e.portfolio, ''),
            'missions', (SELECT COALESCE(jsonb_agg(jsonb_build_object(
                    'titre', p.titre, 'pays', exchange.nom_pays_page(p.pays_id),
                    'annee', EXTRACT(YEAR FROM p.date_debut)::int,
                    'note', (SELECT n.note FROM iam.note_expertise n WHERE n.expertise_id = e.id AND n.auteur_id = p.cree_par)
                ) ORDER BY p.date_debut DESC), '[]'::jsonb)
                FROM exchange.proposition pr JOIN exchange.programme p ON p.id = pr.programme_id
               WHERE pr.auteur_id = u.id AND pr.statut = 'retenue' AND p.deleted_at IS NULL
                 AND exchange.fin_programme(p.date_debut, p.date_fin, p.duree::text) < CURRENT_DATE),
            'aimes', {aimes},
            'commentable', e.commentable,
            'commentaires', {commentaires})",
        nom = nom_complet("u"),
        aimes = json_aimes("profil", "u.id"),
        commentaires = json_commentaires("expert", "u.id"),
    )
}

/// Une offre d'emploi : `o` = `exchange.offre_emploi`.
fn json_emploi() -> String {
    format!(
        "jsonb_build_object(
            'id', o.id, 'titre', o.titre, 'texte', o.texte, 'effet', COALESCE(o.effet, ''),
            'structure', o.structure, 'type', o.type_structure,
            'pays', exchange.nom_pays_page(o.pays_id), 'ville', o.ville,
            'domaine', o.domaine, 'domaineAutre', COALESCE(o.domaine_autre, ''), 'langues', to_jsonb(o.langues),
            'temps', o.temps, 'cadre', o.cadre, 'lieu', o.lieu,
            'jours', CURRENT_DATE - COALESCE(o.valide_at, o.created_at)::date, 'urgent', o.urgent,
            'contrat', o.contrat, 'niveau', o.niveau, 'pris', o.salaire,
            'limite', to_char(o.date_limite, 'YYYY-MM-DD'),
            'aimes', {aimes}, 'commentable', o.commentable, 'commentaires', {commentaires})",
        aimes = json_aimes("offre_emploi", "o.id"),
        commentaires = json_commentaires("emploi", "o.id"),
    )
}

/// Un congé : `p` = `exchange.programme`, `org` = son auteur, `ds` = l'ancien
/// domaine (`shared.domaine_secteur`), pour les congés publiés avant la page.
fn json_conge() -> String {
    format!(
        "jsonb_build_object(
            'id', p.id, 'titre', p.titre,
            'texte', btrim(regexp_replace(regexp_replace(p.description, '<br\\s*/?>|</p>', E'\\n', 'gi'), '<[^>]+>', '', 'g')),
            'effet', COALESCE(p.effet, ''),
            'structure', COALESCE(NULLIF(btrim(p.structure), ''), {org}),
            'type', COALESCE(p.type_organisation::text, 'association'),
            'pays', exchange.nom_pays_page(p.pays_id), 'ville', COALESCE(p.ville, ''),
            'domaine', COALESCE(p.domaine_code,
                CASE ds.slug WHEN 'infrastructure' THEN 'immobilier' WHEN 'technologie-innovation' THEN 'informatique'
                             WHEN 'developpement-localites' THEN 'localites'
                             ELSE CASE WHEN ds.slug = ANY({domaines}) THEN ds.slug END END, 'autre'),
            'domaineAutre', COALESCE(NULLIF(p.domaine_libre, ''), ds.nom, ''),
            'langues', to_jsonb(CASE WHEN cardinality(p.langues) > 0 THEN p.langues
                ELSE array_remove(ARRAY(SELECT btrim(x) FROM unnest(string_to_array(COALESCE(p.langues_requises, ''), ',')) x), '') END),
            'temps', 'mois', 'cadre', COALESCE(p.cadre, 'volontariat'), 'lieu', 'place',
            'jours', CURRENT_DATE - COALESCE(p.valide_at, p.created_at)::date, 'urgent', p.urgent,
            'duree', CASE p.duree::text WHEN '1_semaine' THEN '2_semaines' ELSE p.duree::text END,
            'debutLe', to_char(p.date_debut, 'YYYY-MM-DD'), 'places', COALESCE(p.nombre_places, 1),
            'ouvert', COALESCE(p.ouvert, CASE WHEN p.interafricain THEN 'interafricain' ELSE 'hors_afrique' END),
            'charge', to_jsonb(array_remove(ARRAY[
                CASE WHEN p.prise_en_charge_billet THEN 'billet_avion' END,
                CASE WHEN p.prise_en_charge_hebergement THEN 'hebergement' END,
                CASE WHEN p.prise_en_charge_subsistance THEN 'frais_subsistance' END], NULL)),
            'aimes', {aimes}, 'commentable', p.commentable, 'commentaires', {commentaires})",
        org = nom_complet("org"),
        domaines = tableau_sql(DOMAINES),
        aimes = json_aimes("programme_sabbatique", "p.id"),
        commentaires = json_commentaires("conge", "p.id"),
    )
}

const FROM_EXPERT: &str = "FROM iam.expertise e JOIN iam.utilisateur u ON u.id = e.utilisateur_id
    WHERE e.deleted_at IS NULL AND u.deleted_at IS NULL";
const FROM_EMPLOI: &str = "FROM exchange.offre_emploi o WHERE o.deleted_at IS NULL";
const FROM_CONGE: &str = "FROM exchange.programme p
    LEFT JOIN iam.utilisateur org ON org.id = p.cree_par
    LEFT JOIN shared.domaine_secteur ds ON ds.id = p.domaine_id
    WHERE p.deleted_at IS NULL";

/// Statut d'un congé, dans les mots de la page.
const STATUT_CONGE: &str = "CASE p.etat::text WHEN 'en_attente_validation' THEN 'attente' WHEN 'brouillon' THEN 'attente'
    WHEN 'refuse' THEN 'refuse' WHEN 'suspendu' THEN 'refuse' WHEN 'annule' THEN 'refuse' ELSE 'publie' END";
const STATUT_EXPERT: &str = "CASE e.statut::text WHEN 'valide' THEN 'publie' WHEN 'refuse' THEN 'refuse' ELSE 'attente' END";

/// Une liste JSON : `SELECT <objet> AS o, <tri> AS d …`.
async fn liste(pool: &PgPool, sous_requete: &str, uid: Option<Uuid>) -> Result<Value, ApiErreur> {
    let sql = format!("SELECT COALESCE(jsonb_agg(t.o ORDER BY t.d DESC), '[]'::jsonb) FROM ({sous_requete}) t");
    Ok(sqlx::query_scalar::<_, Value>(&sql).bind(uid).fetch_one(pool).await?)
}

// ── Lire ────────────────────────────────────────────────────────────────────

/// Ce qui est publié : experts vérifiés, offres ouvertes, congés à venir. Une
/// annonce pourvue ou passée n'est plus servie.
pub async fn lire_public(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req);
    let experts = liste(
        pool.get_ref(),
        &format!("SELECT {} AS o, COALESCE(e.date_validation, e.created_at) AS d {FROM_EXPERT}
                    AND e.statut::text = 'valide' AND u.etat::text = 'actif'", json_expert()),
        uid,
    )
    .await?;
    let emplois = liste(
        pool.get_ref(),
        &format!("SELECT {} AS o, COALESCE(o.valide_at, o.created_at) AS d {FROM_EMPLOI}
                    AND o.statut = 'publie' AND o.retenu_id IS NULL AND o.date_limite >= CURRENT_DATE", json_emploi()),
        uid,
    )
    .await?;
    let conges = liste(
        pool.get_ref(),
        &format!("SELECT {} AS o, COALESCE(p.valide_at, p.created_at) AS d {FROM_CONGE}
                    AND p.etat::text = 'publie' AND p.candidat_retenu_id IS NULL AND p.date_debut >= CURRENT_DATE", json_conge()),
        uid,
    )
    .await?;
    let mut besoins = emplois.as_array().cloned().unwrap_or_default();
    besoins.extend(conges.as_array().cloned().unwrap_or_default());
    Ok(ok(json!({ "experts": experts, "besoins": besoins })))
}

/// Les candidats d'une annonce : la fiche d'expert publiée si elle existe,
/// sinon le compte (la page mène alors à `/profil/{id}`).
fn json_candidats(colonne: &str, fiche: &str) -> String {
    format!(
        "(SELECT COALESCE(jsonb_agg(CASE WHEN ce.id IS NOT NULL
                THEN jsonb_build_object('id', cu.id, 'nom', {nom}, 'photo', COALESCE(NULLIF(ce.photo_url, ''), cu.photo_url, ''))
                ELSE jsonb_build_object('id', pr.id, 'nom', {nom}, 'photo', COALESCE(cu.photo_url, ''), 'profil', '/profil/' || cu.id)
              END ORDER BY pr.created_at), '[]'::jsonb)
           FROM exchange.proposition pr JOIN iam.utilisateur cu ON cu.id = pr.auteur_id
           LEFT JOIN iam.expertise ce ON ce.utilisateur_id = cu.id AND ce.deleted_at IS NULL AND ce.statut::text = 'valide'
          WHERE pr.{colonne} = {fiche} AND pr.statut <> 'ecartee' AND cu.deleted_at IS NULL)",
        nom = nom_complet("cu")
    )
}

/// Ma fiche, mes annonces, mes propositions, mes sauvegardes et réactions ;
/// pour l'équipe, ce qui attend sa vérification.
pub async fn lire_moi(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let moi = Some(uid);

    let expert: Option<Value> = sqlx::query_scalar(&format!(
        "SELECT {} || jsonb_build_object('statut', {STATUT_EXPERT}, 'cv', COALESCE(e.cv_url, ''))
           {FROM_EXPERT} AND e.utilisateur_id = $1 LIMIT 1",
        json_expert()
    ))
    .bind(uid)
    .fetch_optional(pool)
    .await?;

    let emplois = liste(
        pool,
        &format!(
            "SELECT {} || jsonb_build_object('statut', o.statut,
                    'retenu', (SELECT {r} FROM iam.utilisateur r WHERE r.id = o.retenu_id),
                    'candidats', {c}) AS o, o.created_at AS d
               {FROM_EMPLOI} AND o.cree_par = $1",
            json_emploi(),
            r = nom_complet("r"),
            c = json_candidats("offre_id", "o.id"),
        ),
        moi,
    )
    .await?;
    let conges = liste(
        pool,
        &format!(
            "SELECT {} || jsonb_build_object('statut', {STATUT_CONGE},
                    'retenu', (SELECT {r} FROM iam.utilisateur r WHERE r.id = p.candidat_retenu_id),
                    'candidats', {c}) AS o, p.created_at AS d
               {FROM_CONGE} AND p.cree_par = $1",
            json_conge(),
            r = nom_complet("r"),
            c = json_candidats("programme_id", "p.id"),
        ),
        moi,
    )
    .await?;
    let mut besoins = emplois.as_array().cloned().unwrap_or_default();
    besoins.extend(conges.as_array().cloned().unwrap_or_default());

    // L'étape se calcule : retenue, puis les dates du congé.
    let propositions = liste(
        pool,
        &format!(
            "SELECT jsonb_build_object(
                    'id', pr.id,
                    'genre', CASE WHEN pr.expertise_id IS NOT NULL THEN 'expert' ELSE 'besoin' END,
                    'besoin', COALESCE(pr.offre_id, pr.programme_id), 'expert', e.utilisateur_id,
                    'formule', CASE WHEN pr.offre_id IS NOT NULL THEN 'Travail'
                                    WHEN pr.programme_id IS NOT NULL THEN 'Congés sabbatiques' ELSE 'Message' END,
                    'titre', COALESCE(o.titre, p.titre, 'Message à ' || {eu}),
                    'avec', COALESCE(o.structure, NULLIF(btrim(p.structure), ''), CASE WHEN p.id IS NOT NULL THEN {org} END,
                                     NULLIF(btrim(e.metier), ''), NULLIF(btrim(eu.fonction), ''), ''),
                    'message', pr.message,
                    'date', (EXTRACT(EPOCH FROM pr.created_at) * 1000)::bigint,
                    'etape', CASE WHEN pr.statut <> 'retenue' THEN 0
                                  WHEN pr.programme_id IS NULL THEN 1
                                  WHEN CURRENT_DATE < p.date_debut THEN 1
                                  WHEN CURRENT_DATE <= exchange.fin_programme(p.date_debut, p.date_fin, p.duree::text) THEN 2
                                  ELSE 3 END,
                    'bilan', CASE WHEN pr.bilan_at IS NOT NULL
                                  THEN jsonb_build_object('fait', pr.bilan_fait, 'reste', COALESCE(pr.bilan_reste, '')) END
                ) AS o, pr.created_at AS d
               FROM exchange.proposition pr
               LEFT JOIN exchange.offre_emploi o ON o.id = pr.offre_id
               LEFT JOIN exchange.programme p ON p.id = pr.programme_id
               LEFT JOIN iam.utilisateur org ON org.id = p.cree_par
               LEFT JOIN iam.expertise e ON e.id = pr.expertise_id
               LEFT JOIN iam.utilisateur eu ON eu.id = e.utilisateur_id
              WHERE pr.auteur_id = $1",
            eu = nom_complet("eu"),
            org = nom_complet("org"),
        ),
        moi,
    )
    .await?;

    let gardes: Vec<String> =
        sqlx::query_scalar("SELECT fiche_id::text FROM exchange.garde WHERE membre_id = $1 ORDER BY created_at DESC")
            .bind(uid)
            .fetch_all(pool)
            .await?;

    // `{ fiche: 'aime' | 'non' }` ; un expert est réagi sur son profil, dont
    // l'identifiant est celui de sa fiche.
    let lignes: Vec<(String, String)> = sqlx::query_as(&format!(
        "SELECT r.objet_id::text, r.animal FROM social.reaction r
          WHERE r.membre_id = $1 AND r.type_objet IN ('profil', 'offre_emploi', 'programme_sabbatique')
            AND (r.animal IN {POSITIFS_SQL} OR r.animal = 'pasaime')"
    ))
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let reactions: serde_json::Map<String, Value> = lignes
        .into_iter()
        .map(|(id, animal)| (id, json!(if animal == reaction::SECRET { "non" } else { "aime" })))
        .collect();

    let mut donnees = json!({
        "expert": expert,
        "besoins": besoins,
        "propositions": propositions,
        "gardes": gardes,
        "reactions": reactions,
    });

    if peut_verifier(pool, uid).await? {
        let attente = json!({ "statut": "attente" });
        let experts = liste(
            pool,
            &format!("SELECT jsonb_build_object('type', 'Expert', 'fiche', {} || '{attente}'::jsonb) AS o, e.created_at AS d
                        {FROM_EXPERT} AND e.statut::text = 'en_attente' AND $1::uuid IS NOT NULL", json_expert()),
            moi,
        )
        .await?;
        let emplois = liste(
            pool,
            &format!("SELECT jsonb_build_object('type', 'Annonce', 'fiche', {} || '{attente}'::jsonb) AS o, o.created_at AS d
                        {FROM_EMPLOI} AND o.statut = 'attente' AND $1::uuid IS NOT NULL", json_emploi()),
            moi,
        )
        .await?;
        let conges = liste(
            pool,
            &format!("SELECT jsonb_build_object('type', 'Annonce', 'fiche', {} || '{attente}'::jsonb) AS o, p.created_at AS d
                        {FROM_CONGE} AND p.etat::text = 'en_attente_validation' AND $1::uuid IS NOT NULL", json_conge()),
            moi,
        )
        .await?;
        let mut a_verifier = experts.as_array().cloned().unwrap_or_default();
        a_verifier.extend(emplois.as_array().cloned().unwrap_or_default());
        a_verifier.extend(conges.as_array().cloned().unwrap_or_default());
        donnees["aVerifier"] = Value::Array(a_verifier);
    }

    Ok(ok(donnees))
}

// ── Ma fiche d'expert ───────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct FicheExpert {
    pub lien: String,
    pub residence: String,
    pub ville: String,
    pub origine: String,
    pub naissance: String,
    pub langues: Vec<String>,
    pub domaine: String,
    pub domaine_autre: String,
    pub metier: String,
    pub specialites: Vec<String>,
    pub annees: Value,
    pub situations: Vec<String>,
    pub bio: String,
    pub temps: Vec<String>,
    pub pays: Vec<String>,
    pub objectifs: Vec<String>,
    pub phrase: String,
    pub realisations: Vec<String>,
    pub linkedin: String,
    pub portfolio: String,
    pub cv: String,
    pub photo: String,
    pub commentable: bool,
    pub accord: bool,
}

/// Les pays d'Afrique de la page, reconnus par la base (`exchange.pays_page`).
async fn pays_afrique(pool: &PgPool) -> Result<Vec<String>, ApiErreur> {
    Ok(sqlx::query_scalar("SELECT nom FROM exchange.pays_page").fetch_all(pool).await?)
}

/// Photo de la fiche (data URL) : réencodée en JPEG 264 × 264 sans métadonnée,
/// rangée sous `uploads/photos-experts/`. Autre chose qu'une data URL : `None`
/// (la fiche garde sa photo, ou prend celle du compte).
fn ranger_photo(upload_dir: &str, valeur: &str) -> Result<Option<String>, ApiErreur> {
    let Some(donnees) = valeur
        .strip_prefix("data:image/")
        .and_then(|reste| reste.split_once(";base64,"))
        .map(|(_, d)| d)
    else {
        return Ok(None);
    };
    if donnees.len() > PHOTO_MAX * 4 / 3 + 4 {
        return Err(invalide("Choisissez une image JPEG ou PNG de moins de 4 Mo."));
    }
    let illisible = || invalide("Cette image ne s’ouvre pas. Essayez-en une autre.");
    let octets = base64::engine::general_purpose::STANDARD.decode(donnees).map_err(|_| illisible())?;
    let image = image_validation::image_profil(&octets, 264, 264).map_err(|e| ApiErreur::Validation(e.message()))?;
    let dossier = format!("{upload_dir}/photos-experts");
    std::fs::create_dir_all(&dossier).map_err(|e| ApiErreur::Upload(format!("Dossier des photos inaccessible : {e}")))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    std::fs::write(format!("{dossier}/{nom}"), image).map_err(|e| ApiErreur::Upload(format!("Photo non enregistrée : {e}")))?;
    Ok(Some(format!("/uploads/photos-experts/{nom}")))
}

/// Crée ou remplace ma fiche ; elle repart en vérification.
pub async fn enregistrer_expert(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    corps: web::Json<FicheExpert>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let f = corps.into_inner();
    let afrique = pays_afrique(pool).await?;

    // Étape 1 : profil
    let lien = f.lien.trim().to_string();
    if !dans(LIENS_AFRIQUE, &lien) {
        return Err(invalide("Choisissez votre lien avec l’Afrique."));
    }
    let residence = court(&f.residence, 80, Some("Indiquez votre pays de résidence."))?;
    if lien == "continent" && !afrique.contains(&residence) {
        return Err(invalide("Indiquez votre pays de résidence en Afrique."));
    }
    let ville = court(&f.ville, TEXTE_COURT, Some("Indiquez votre ville."))?;
    let origine = if lien == "afrodescendant" || lien == "ami" { String::new() } else { court(&f.origine, 80, None)? };
    let naissance = court(&f.naissance, 80, None)?;
    if lien == "afrodescendant" && naissance.is_empty() {
        return Err(invalide("Indiquez votre pays de naissance."));
    }
    let langues = textes(&f.langues, 12, 40);
    if langues.is_empty() {
        return Err(invalide("Choisissez au moins une langue."));
    }

    // Étape 2 : expertise
    let domaine = f.domaine.trim().to_string();
    if domaine != "autre" && !dans(DOMAINES, &domaine) {
        return Err(invalide("Choisissez un domaine."));
    }
    let domaine_autre = if domaine == "autre" {
        Some(court(&f.domaine_autre, TEXTE_COURT, Some("Précisez le domaine."))?)
    } else {
        None
    };
    let metier = court(&f.metier, TEXTE_COURT, Some("Indiquez votre métier."))?;
    let specialites = textes(&f.specialites, LISTE_MAX, TEXTE_COURT);

    // Étape 3 : parcours
    let annees = entier(&f.annees).filter(|a| (0..=70).contains(a)).ok_or_else(|| invalide("Indiquez vos années d’expérience."))?;
    let situations = codes(&f.situations, SITUATIONS);
    if situations.is_empty() {
        return Err(invalide("Choisissez votre situation."));
    }
    let bio = long(&f.bio, 10, "Écrivez quelques mots dans votre biographie.")?;
    let realisations = textes(&f.realisations, LISTE_MAX, 300);

    // Étape 4 : offre
    let temps = codes(&f.temps, TEMPS);
    if temps.is_empty() {
        return Err(invalide("Choisissez au moins un temps."));
    }
    let pays: Vec<String> = textes(&f.pays, 54, 80).into_iter().filter(|p| afrique.contains(p)).collect();
    if pays.is_empty() {
        return Err(invalide("Choisissez au moins un pays."));
    }
    let objectifs_connus: Vec<&str> = OBJECTIFS.iter().map(|(o, _)| *o).collect();
    let objectifs = codes(&f.objectifs, &objectifs_connus);
    if objectifs.is_empty() {
        return Err(invalide("Choisissez au moins un objectif."));
    }
    let mut cadres: Vec<String> = Vec::new();
    for o in &objectifs {
        if let Some((_, c)) = OBJECTIFS.iter().find(|(x, _)| x == o) {
            if !c.is_empty() && !cadres.iter().any(|x| x == c) {
                cadres.push(c.to_string());
            }
        }
    }
    if cadres.is_empty() {
        cadres.push("volontariat".into());
    }

    // Étape 5 : références
    let phrase = court(&f.phrase, 240, None)?;
    if phrase.chars().count() < 10 {
        return Err(invalide("Écrivez une phrase de 10 caractères au moins."));
    }
    let linkedin = court(&f.linkedin, 255, None)?;
    if !linkedin.is_empty() && !est_linkedin(&linkedin) {
        return Err(invalide("Le lien LinkedIn doit commencer par https://www.linkedin.com/"));
    }
    let portfolio = court(&f.portfolio, 500, None)?;
    if !portfolio.is_empty() && !(portfolio.starts_with("https://") && portfolio.len() > 12 && !portfolio.contains(' ')) {
        return Err(invalide("Le lien du portfolio doit commencer par https://"));
    }
    if !f.accord {
        return Err(invalide("Acceptez la charte pour continuer."));
    }
    // Seule l'adresse rendue par la route du CV est acceptée.
    let cv = f.cv.trim();
    let cv = cv
        .strip_prefix("/uploads/cv-experts/")
        .filter(|nom| nom.ends_with(".pdf") && !nom.contains('/') && !nom.contains(".."))
        .map(|_| cv.to_string());

    let photo = ranger_photo(upload_dir.get_ref(), &f.photo)?;

    let mut tx = pool.begin().await?;
    let existante: Option<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, cv_url FROM iam.expertise WHERE utilisateur_id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(uid)
    .fetch_optional(&mut *tx)
    .await?;

    let id: Uuid = match existante {
        Some((id, cv_avant)) => {
            sqlx::query(
                "UPDATE iam.expertise SET
                    domaine = $2::iam.domaine_expertise, domaine_autre = $3, biographie = $4, nb_annees_experience = $5,
                    portfolio = NULLIF($6, ''), linkedin_url = NULLIF($7, ''), cv_url = $8,
                    specialites = $9, objectifs = $10::iam.objectif_expertise[], realisations = $11,
                    situations_professionnelles = $12::iam.situation_professionnelle[],
                    metier = $13, lien = $14, residence = $15, ville = $16, origine = NULLIF($17, ''),
                    naissance = NULLIF($18, ''), langues = $19, temps = $20, pays_aide = $21, cadres = $22,
                    phrase = $23, photo_url = COALESCE($24, photo_url), commentable = $25, charte_acceptee_at = NOW(),
                    statut = 'en_attente', valide_par = NULL, date_validation = NULL, commentaire_admin = NULL,
                    updated_at = NOW()
                  WHERE id = $1",
            )
            .bind(id)
            .bind(&domaine)
            .bind(&domaine_autre)
            .bind(&bio)
            .bind(annees as i32)
            .bind(&portfolio)
            .bind(&linkedin)
            .bind(cv.or(cv_avant))
            .bind(&specialites)
            .bind(&objectifs)
            .bind(&realisations)
            .bind(&situations)
            .bind(&metier)
            .bind(&lien)
            .bind(&residence)
            .bind(&ville)
            .bind(&origine)
            .bind(&naissance)
            .bind(&langues)
            .bind(&temps)
            .bind(&pays)
            .bind(&cadres)
            .bind(&phrase)
            .bind(&photo)
            .bind(f.commentable)
            .execute(&mut *tx)
            .await?;
            id
        }
        None => {
            sqlx::query_scalar(
                "INSERT INTO iam.expertise
                    (utilisateur_id, domaine, domaine_autre, biographie, nb_annees_experience, portfolio, linkedin_url,
                     cv_url, specialites, objectifs, realisations, situations_professionnelles, metier, lien, residence,
                     ville, origine, naissance, langues, temps, pays_aide, cadres, phrase, photo_url, commentable,
                     charte_acceptee_at, statut)
                 VALUES ($1, $2::iam.domaine_expertise, $3, $4, $5, NULLIF($6, ''), NULLIF($7, ''), $8, $9,
                         $10::iam.objectif_expertise[], $11, $12::iam.situation_professionnelle[], $13, $14, $15, $16,
                         NULLIF($17, ''), NULLIF($18, ''), $19, $20, $21, $22, $23, $24, $25, NOW(), 'en_attente')
                 RETURNING id",
            )
            .bind(uid)
            .bind(&domaine)
            .bind(&domaine_autre)
            .bind(&bio)
            .bind(annees as i32)
            .bind(&portfolio)
            .bind(&linkedin)
            .bind(&cv)
            .bind(&specialites)
            .bind(&objectifs)
            .bind(&realisations)
            .bind(&situations)
            .bind(&metier)
            .bind(&lien)
            .bind(&residence)
            .bind(&ville)
            .bind(&origine)
            .bind(&naissance)
            .bind(&langues)
            .bind(&temps)
            .bind(&pays)
            .bind(&cadres)
            .bind(&phrase)
            .bind(&photo)
            .bind(f.commentable)
            .fetch_one(&mut *tx)
            .await?
        }
    };

    // Le compte reçoit aussi le lien avec l'Afrique et les pays connus du site.
    // Un afrodescendant dont le pays de naissance est inconnu du site garde
    // son lien d'avant (la base exige ce pays pour lui).
    let lien_compte = match lien.as_str() {
        "continent" => "resident_afrique",
        "ami" => "ami_afrique",
        autre => autre,
    };
    sqlx::query(
        "UPDATE iam.utilisateur SET
            pays_residence_id = COALESCE(exchange.pays_id_de_nom($2), pays_residence_id),
            pays_origine_id = COALESCE(exchange.pays_id_de_nom(NULLIF($3, '')), pays_origine_id),
            pays_naissance_id = COALESCE(exchange.pays_id_de_nom(NULLIF($4, '')), pays_naissance_id),
            ville = $5,
            lien_afrique = CASE WHEN $6 = 'afrodescendant'
                                 AND COALESCE(exchange.pays_id_de_nom(NULLIF($4, '')), pays_naissance_id) IS NULL
                                THEN lien_afrique ELSE $6 END,
            updated_at = NOW()
          WHERE id = $1",
    )
    .bind(uid)
    .bind(&residence)
    .bind(&origine)
    .bind(&naissance)
    .bind(&ville)
    .bind(lien_compte)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    audit::log_action(
        pool, Some(uid), "UPDATE", "iam", "expertise", Some(id), None,
        Some(json!({ "source": "afrodiapertise", "domaine": domaine })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    // La photo n'est pas rendue : la page garde l'image choisie, déjà affichée.
    Ok(cree(json!({ "id": uid, "statut": "attente" })))
}

fn est_linkedin(lien: &str) -> bool {
    let Some(reste) = lien.strip_prefix("https://") else { return false };
    let hote = reste.split('/').next().unwrap_or("").to_ascii_lowercase();
    reste.contains('/') && (hote == "linkedin.com" || (hote.ends_with(".linkedin.com") && hote[..hote.len() - 13].chars().all(|c| c.is_ascii_lowercase())))
}

// ── Publier une annonce ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct FicheBesoin {
    pub titre: String,
    pub texte: String,
    pub effet: String,
    pub structure: String,
    #[serde(rename = "type")]
    pub type_structure: String,
    pub pays: String,
    pub ville: String,
    pub domaine: String,
    pub domaine_autre: String,
    pub langues: Vec<String>,
    pub temps: String,
    pub contrat: String,
    pub niveau: String,
    pub limite: String,
    pub lieu: String,
    pub cadre: String,
    pub duree: String,
    pub debut_le: String,
    pub places: Value,
    pub ouvert: String,
    pub charge: Vec<String>,
    pub pris: String,
    pub commentable: bool,
    pub accord: bool,
    pub honnete: bool,
}

/// Une offre d'emploi (`temps` ≠ `mois`) ou un congé (`temps` = `mois`), en vérification.
pub async fn publier_besoin(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<FicheBesoin>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let f = corps.into_inner();
    let aujourdhui = Utc::now().date_naive();

    let deja = compter_du_jour(pool, "exchange.offre_emploi", "cree_par", uid).await?
        + compter_du_jour(pool, "exchange.programme", "cree_par", uid).await?;
    if deja >= ANNONCES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez publié beaucoup d’annonces aujourd’hui. Réessayez demain.".into()));
    }

    // Étape 1 : le besoin
    let domaine = f.domaine.trim().to_string();
    if domaine != "autre" && !dans(DOMAINES, &domaine) {
        return Err(invalide("Choisissez un domaine."));
    }
    let domaine_autre = if domaine == "autre" {
        Some(court(&f.domaine_autre, TEXTE_COURT, Some("Précisez le domaine."))?)
    } else {
        None
    };
    let titre = court(&f.titre, 160, None)?;
    if titre.chars().count() < 8 {
        return Err(invalide("Donnez un titre clair."));
    }
    let texte = long(&f.texte, 20, "Décrivez le besoin en une ou deux phrases.")?;
    let effet = paragraphe(&f.effet);
    if effet.chars().count() > TEXTE_LONG {
        return Err(ApiErreur::Validation(format!("{TEXTE_LONG} caractères au plus.")));
    }
    let langues = textes(&f.langues, 12, 40);

    // Étape 3 : la structure
    let structure = court(&f.structure, 200, Some("Indiquez votre structure."))?;
    let type_structure = f.type_structure.trim().to_string();
    if !dans(TYPES_STRUCTURE, &type_structure) {
        return Err(invalide("Choisissez le type de structure."));
    }
    let pays = f.pays.trim().to_string();
    let pays_id: Option<Uuid> = if pays_afrique(pool).await?.contains(&pays) {
        sqlx::query_scalar("SELECT exchange.pays_id_de_nom($1)").bind(&pays).fetch_one(pool).await?
    } else {
        None
    };
    let pays_id = pays_id.ok_or_else(|| invalide("Choisissez le pays."))?;
    let ville = court(&f.ville, TEXTE_COURT, Some("Indiquez la ville."))?;
    if !f.accord {
        return Err(invalide("Acceptez la charte pour continuer."));
    }
    if !f.honnete {
        return Err(invalide("Certifiez que votre annonce n’est pas une arnaque."));
    }

    let id: Uuid = if f.temps.trim() == "mois" {
        // Étape 2 : un congé
        let duree = f.duree.trim().to_string();
        if !dans(DUREES, &duree) {
            return Err(invalide("Choisissez la durée."));
        }
        let debut = date(&f.debut_le).filter(|d| *d > aujourdhui).ok_or_else(|| invalide("Choisissez une date de départ à venir."))?;
        let places = entier(&f.places).filter(|p| (1..=50).contains(p)).ok_or_else(|| invalide("Indiquez le nombre de places."))?;
        let cadre = f.cadre.trim().to_string();
        if !dans(CADRES, &cadre) {
            return Err(invalide("Choisissez le cadre."));
        }
        let ouvert = if dans(OUVERTURES, f.ouvert.trim()) { f.ouvert.trim().to_string() } else { "tous".to_string() };
        let charge = codes(&f.charge, CHARGES);
        sqlx::query_scalar(
            "INSERT INTO exchange.programme
                (titre, description, pays_id, ville, duree, date_debut, nombre_places, langues_requises, langues,
                 etat, cree_par, type_organisation, structure, domaine_code, domaine_libre, effet, cadre, ouvert,
                 interafricain, prise_en_charge_billet, prise_en_charge_hebergement, prise_en_charge_subsistance,
                 commentable, charte_acceptee_at, honnetete_certifiee_at)
             VALUES ($1, $2, $3, $4, $5::exchange.duree_programme, $6, $7, NULLIF($8, ''), $9,
                     'en_attente_validation', $10, $11::exchange.type_organisation_soumettante, $12, $13, $14,
                     NULLIF($15, ''), $16, $17, $17 <> 'hors_afrique', $18, $19, $20, $21, NOW(), NOW())
             RETURNING id",
        )
        .bind(&titre)
        .bind(&texte)
        .bind(pays_id)
        .bind(&ville)
        .bind(&duree)
        .bind(debut)
        .bind(places as i32)
        .bind(langues.join(", "))
        .bind(&langues)
        .bind(uid)
        .bind(&type_structure)
        .bind(&structure)
        .bind(&domaine)
        .bind(&domaine_autre)
        .bind(&effet)
        .bind(&cadre)
        .bind(&ouvert)
        .bind(charge.iter().any(|c| c == "billet_avion"))
        .bind(charge.iter().any(|c| c == "hebergement"))
        .bind(charge.iter().any(|c| c == "frais_subsistance"))
        .bind(f.commentable)
        .fetch_one(pool)
        .await?
    } else {
        // Étape 2 : une offre d'emploi ; le contrat donne le temps et le cadre.
        let (contrat, temps, cadre) = CONTRATS
            .iter()
            .find(|(c, _, _)| *c == f.contrat.trim())
            .copied()
            .ok_or_else(|| invalide("Choisissez le contrat."))?;
        let lieu = f.lieu.trim().to_string();
        if !dans(LIEUX, &lieu) {
            return Err(invalide("À distance ou sur place ?"));
        }
        let niveau = f.niveau.trim().to_string();
        if !dans(NIVEAUX, &niveau) {
            return Err(invalide("Choisissez l’expérience."));
        }
        let salaire = court(&f.pris, TEXTE_COURT, Some("Indiquez le salaire."))?;
        let limite = date(&f.limite)
            .filter(|d| *d > aujourdhui && *d <= aujourdhui + chrono::Duration::days(366))
            .ok_or_else(|| invalide("Choisissez une date limite à venir."))?;
        sqlx::query_scalar(
            "INSERT INTO exchange.offre_emploi
                (titre, texte, effet, structure, type_structure, pays_id, ville, domaine, domaine_autre, langues,
                 contrat, niveau, lieu, temps, cadre, salaire, date_limite, commentable, cree_par,
                 charte_acceptee_at, honnetete_certifiee_at)
             VALUES ($1, $2, NULLIF($3, ''), $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19,
                     NOW(), NOW())
             RETURNING id",
        )
        .bind(&titre)
        .bind(&texte)
        .bind(&effet)
        .bind(&structure)
        .bind(&type_structure)
        .bind(pays_id)
        .bind(&ville)
        .bind(&domaine)
        .bind(&domaine_autre)
        .bind(&langues)
        .bind(contrat)
        .bind(&niveau)
        .bind(&lieu)
        .bind(temps)
        .bind(cadre)
        .bind(&salaire)
        .bind(limite)
        .bind(f.commentable)
        .bind(uid)
        .fetch_one(pool)
        .await?
    };

    audit::log_action(
        pool, Some(uid), "CREATE", "exchange", if f.temps.trim() == "mois" { "programme" } else { "offre_emploi" },
        Some(id), None, Some(json!({ "source": "afrodiapertise", "titre": titre })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    Ok(cree(json!({ "id": id, "statut": "attente", "jours": 0 })))
}

// ── Une annonce, et ce qu'on en sait ────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Emploi,
    Conge,
}

struct Annonce {
    genre: Genre,
    auteur: Uuid,
    titre: String,
    /// Publiée, ni pourvue ni passée.
    ouverte: bool,
    publiee: bool,
    commentable: bool,
    /// Congé : pour qui il est ouvert.
    ouvert_a: String,
}

async fn annonce(pool: &PgPool, id: Uuid) -> Result<Option<Annonce>, ApiErreur> {
    let emploi: Option<(Uuid, String, bool, bool, bool)> = sqlx::query_as(
        "SELECT cree_par, titre, statut = 'publie',
                statut = 'publie' AND retenu_id IS NULL AND date_limite >= CURRENT_DATE, commentable
           FROM exchange.offre_emploi WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if let Some((auteur, titre, publiee, ouverte, commentable)) = emploi {
        return Ok(Some(Annonce { genre: Genre::Emploi, auteur, titre, ouverte, publiee, commentable, ouvert_a: "tous".into() }));
    }
    let conge: Option<(Uuid, String, bool, bool, bool, String)> = sqlx::query_as(
        "SELECT cree_par, titre, etat::text = 'publie',
                etat::text = 'publie' AND candidat_retenu_id IS NULL AND date_debut >= CURRENT_DATE, commentable,
                COALESCE(ouvert, CASE WHEN interafricain THEN 'interafricain' ELSE 'hors_afrique' END)
           FROM exchange.programme WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(conge.map(|(auteur, titre, publiee, ouverte, commentable, ouvert_a)| Annonce {
        genre: Genre::Conge, auteur, titre, ouverte, publiee, commentable, ouvert_a,
    }))
}

/// Un expert vérifié, désigné par son compte (l'identifiant de sa fiche dans la
/// page, comme dans les anciennes adresses `/experts/{id}`) : `(sa fiche, son
/// nom, commentable)`.
async fn expert_publie(pool: &PgPool, compte: Uuid) -> Result<Option<(Uuid, String, bool)>, ApiErreur> {
    Ok(sqlx::query_as(&format!(
        "SELECT e.id, {}, e.commentable {FROM_EXPERT} AND u.id = $1 AND e.statut::text = 'valide' AND u.etat::text = 'actif'",
        nom_complet("u")
    ))
    .bind(compte)
    .fetch_optional(pool)
    .await?)
}

/// Ouvre (ou reprend) la conversation entre deux membres et y dépose le
/// message, sans exiger l'amitié : comme un contact d'annonce du marché, on
/// écrit à une structure ou à un expert qu'on ne connaît pas encore. Une fois
/// la conversation ouverte, les deux peuvent se répondre.
async fn ecrire(pool: &PgPool, sse: &RegistreSse, moi: Uuid, destinataire: Uuid, texte: &str) -> Result<Uuid, ApiErreur> {
    let (a, b) = paire_canonique(moi, destinataire);
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO social.conversation (utilisateur_a_id, utilisateur_b_id) VALUES ($1, $2)
         ON CONFLICT (utilisateur_a_id, utilisateur_b_id) DO UPDATE SET dernier_message_at = NOW()
         RETURNING id",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await?;
    let (message_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO social.message (conversation_id, expediteur_id, contenu) VALUES ($1, $2, $3) RETURNING id, created_at",
    )
    .bind(conversation)
    .bind(moi)
    .bind(texte)
    .fetch_one(pool)
    .await?;
    sqlx::query("UPDATE social.conversation SET dernier_message_at = NOW() WHERE id = $1")
        .bind(conversation)
        .execute(pool)
        .await?;
    let message = MessageResponse {
        id: message_id,
        expediteur_id: moi,
        contenu: Some(texte.to_string()),
        created_at,
        ..Default::default()
    };
    let evt = evt_message(conversation, &message);
    sse.publier(destinataire, &evt);
    sse.publier(moi, &evt);
    Ok(conversation)
}

// ── Candidater, écrire à un expert ──────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct NouvelleProposition {
    pub genre: String,
    pub besoin: String,
    pub expert: String,
    pub message: String,
    pub situation: String,
    pub vit: String,
}

pub async fn proposer(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    corps: web::Json<NouvelleProposition>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let p = corps.into_inner();
    if compter_du_jour(pool, "exchange.proposition", "auteur_id", uid).await? >= PROPOSITIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez envoyé beaucoup de messages aujourd’hui. Réessayez demain.".into()));
    }
    let message = paragraphe(&p.message);
    if message.chars().count() < 10 {
        return Err(invalide("Écrivez quelques mots pour vous présenter."));
    }
    if message.chars().count() > MESSAGE_MAX {
        return Err(ApiErreur::Validation(format!("{MESSAGE_MAX} caractères au plus.")));
    }
    let introuvable = || ApiErreur::NonTrouve("Cette fiche n’est plus disponible.".into());
    let deja = || ApiErreur::Conflit("Vous avez déjà écrit pour cette fiche. Retrouvez-la dans Mon espace.".into());

    let (id, destinataire, titre, notif) = if p.genre == "expert" {
        let compte = Uuid::parse_str(p.expert.trim()).map_err(|_| introuvable())?;
        let (expertise, _, _) = expert_publie(pool, compte).await?.ok_or_else(introuvable)?;
        if compte == uid {
            return Err(invalide("C’est votre propre fiche."));
        }
        if bloques(pool, uid, compte).await? {
            return Err(ApiErreur::AccesInterdit("Échange impossible avec ce membre.".into()));
        }
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO exchange.proposition (auteur_id, expertise_id, message) VALUES ($1, $2, $3)
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(uid)
        .bind(expertise)
        .bind(&message)
        .fetch_optional(pool)
        .await?;
        (id.ok_or_else(deja)?, compte, String::new(), "afrodiapertise.message")
    } else {
        let besoin = Uuid::parse_str(p.besoin.trim()).map_err(|_| introuvable())?;
        let a = annonce(pool, besoin).await?.filter(|a| a.ouverte).ok_or_else(introuvable)?;
        if a.auteur == uid {
            return Err(invalide("C’est votre propre annonce."));
        }
        if bloques(pool, uid, a.auteur).await? {
            return Err(ApiErreur::AccesInterdit("Échange impossible avec ce membre.".into()));
        }
        let (situation, vit) = if a.genre == Genre::Conge {
            let vit = p.vit.trim().to_string();
            if !dans(&["interafricain", "hors_afrique"], &vit) {
                return Err(invalide("Indiquez où vous vivez."));
            }
            if a.ouvert_a != "tous" && a.ouvert_a != vit {
                return Err(ApiErreur::Validation(format!(
                    "Cet échange est réservé à ceux qui vivent {}",
                    if a.ouvert_a == "interafricain" { "en Afrique." } else { "hors d’Afrique." }
                )));
            }
            let situation = p.situation.trim().to_string();
            if !dans(SITUATIONS, &situation) {
                return Err(invalide("Indiquez votre situation."));
            }
            (Some(situation), Some(vit))
        } else {
            (None, None)
        };
        let colonne = if a.genre == Genre::Emploi { "offre_id" } else { "programme_id" };
        let id: Option<Uuid> = sqlx::query_scalar(&format!(
            "INSERT INTO exchange.proposition (auteur_id, {colonne}, message, situation, vit) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT DO NOTHING RETURNING id"
        ))
        .bind(uid)
        .bind(besoin)
        .bind(&message)
        .bind(&situation)
        .bind(&vit)
        .fetch_optional(pool)
        .await?;
        (id.ok_or_else(deja)?, a.auteur, a.titre, "afrodiapertise.candidature")
    };

    // Le message part aussi dans la messagerie : on peut se répondre.
    let entete = if titre.is_empty() {
        "Afrodiapertise · message".to_string()
    } else {
        format!("Afrodiapertise · candidature à « {titre} »")
    };
    let conversation = ecrire(pool, sse.get_ref(), uid, destinataire, &format!("{entete}\n\n{message}")).await?;
    sqlx::query("UPDATE exchange.proposition SET conversation_id = $2 WHERE id = $1")
        .bind(id)
        .bind(conversation)
        .execute(pool)
        .await?;

    let nom: String = sqlx::query_scalar(&format!("SELECT {} FROM iam.utilisateur u WHERE u.id = $1", nom_complet("u")))
        .bind(uid)
        .fetch_one(pool)
        .await?;
    let texte = if titre.is_empty() {
        format!("{nom} vous a écrit depuis votre fiche d’expert.")
    } else {
        format!("{nom} a candidaté à « {titre} ».")
    };
    notification::creer_notification_de(pool, destinataire, uid, notif, &texte, Some(LIEN_ESPACE)).await;

    Ok(cree(json!({ "id": id, "etape": 0 })))
}

/// Retirer ma proposition, tant qu'elle n'est pas acceptée.
pub async fn retirer_proposition(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let fait = sqlx::query("DELETE FROM exchange.proposition WHERE id = $1 AND auteur_id = $2 AND statut <> 'retenue'")
        .bind(chemin.into_inner())
        .bind(uid)
        .execute(pool.get_ref())
        .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Cette proposition ne peut plus être retirée.".into()));
    }
    Ok(ok(json!({})))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Bilan {
    pub fait: String,
    pub reste: String,
}

/// Mon bilan, une fois le congé terminé : il ouvre l'attestation.
pub async fn ecrire_bilan(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Bilan>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let fait = long(&corps.fait, 10, "Dites en une phrase ce que vous avez fait.")?;
    let reste = paragraphe(&corps.reste);
    if reste.chars().count() > TEXTE_LONG {
        return Err(ApiErreur::Validation(format!("{TEXTE_LONG} caractères au plus.")));
    }
    let ecrit = sqlx::query(
        "UPDATE exchange.proposition pr SET bilan_fait = $3, bilan_reste = NULLIF($4, ''), bilan_at = NOW(), updated_at = NOW()
           FROM exchange.programme p
          WHERE pr.id = $1 AND pr.auteur_id = $2 AND pr.statut = 'retenue' AND p.id = pr.programme_id
            AND exchange.fin_programme(p.date_debut, p.date_fin, p.duree::text) < CURRENT_DATE",
    )
    .bind(chemin.into_inner())
    .bind(uid)
    .bind(&fait)
    .bind(&reste)
    .execute(pool.get_ref())
    .await?;
    if ecrit.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Le bilan s’écrit une fois l’échange terminé.".into()));
    }
    Ok(ok(json!({ "fait": fait, "reste": reste })))
}

#[derive(Debug, Deserialize)]
pub struct Retenir {
    pub expert: String,
}

/// L'auteur d'une annonce retient un candidat : l'annonce est pourvue, les
/// autres candidatures sont écartées.
pub async fn retenir(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Retenir>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let besoin = chemin.into_inner();
    let a = annonce(pool, besoin).await?.filter(|a| a.auteur == uid).ok_or_else(|| ApiErreur::NonTrouve("Annonce introuvable.".into()))?;
    if !a.ouverte {
        return Err(invalide("Cette annonce n’attend plus de candidat."));
    }
    // Le candidat : son compte (sa fiche d'expert), ou sa proposition (sans fiche publiée).
    let cible = Uuid::parse_str(corps.expert.trim()).map_err(|_| invalide("Candidat introuvable."))?;
    let colonne = if a.genre == Genre::Emploi { "offre_id" } else { "programme_id" };
    let mut tx = pool.begin().await?;
    let retenu: Option<(Uuid, Uuid)> = sqlx::query_as(&format!(
        "UPDATE exchange.proposition SET statut = 'retenue', retenue_at = NOW(), updated_at = NOW()
          WHERE id = (SELECT pr.id FROM exchange.proposition pr
                       WHERE pr.{colonne} = $1 AND pr.statut = 'envoyee'
                         AND (pr.id = $2 OR pr.auteur_id = $2)
                       LIMIT 1)
          RETURNING id, auteur_id"
    ))
    .bind(besoin)
    .bind(cible)
    .fetch_optional(&mut *tx)
    .await?;
    let (proposition, candidat) = retenu.ok_or_else(|| invalide("Ce candidat n’a pas proposé sa candidature."))?;
    sqlx::query(&format!(
        "UPDATE exchange.proposition SET statut = 'ecartee', updated_at = NOW() WHERE {colonne} = $1 AND id <> $2 AND statut = 'envoyee'"
    ))
    .bind(besoin)
    .bind(proposition)
    .execute(&mut *tx)
    .await?;
    let sql = if a.genre == Genre::Emploi {
        "UPDATE exchange.offre_emploi SET retenu_id = $2, retenu_at = NOW(), updated_at = NOW() WHERE id = $1"
    } else {
        "UPDATE exchange.programme SET candidat_retenu_id = $2, candidat_retenu_at = NOW(), updated_at = NOW() WHERE id = $1"
    };
    sqlx::query(sql).bind(besoin).bind(candidat).execute(&mut *tx).await?;
    tx.commit().await?;

    notification::creer_notification_de(
        pool, candidat, uid, "afrodiapertise.retenu",
        &format!("Votre candidature à « {} » est acceptée.", a.titre), Some(LIEN_ESPACE),
    )
    .await;
    Ok(ok(json!({})))
}

// ── Mettre de côté ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Garde {
    pub actif: bool,
}

pub async fn garder(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Garde>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    if corps.actif {
        annonce(pool, id).await?.filter(|a| a.publiee).ok_or_else(|| ApiErreur::NonTrouve("Annonce introuvable.".into()))?;
        sqlx::query("INSERT INTO exchange.garde (membre_id, fiche_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(uid)
            .bind(id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query("DELETE FROM exchange.garde WHERE membre_id = $1 AND fiche_id = $2")
            .bind(uid)
            .bind(id)
            .execute(pool)
            .await?;
    }
    Ok(ok(json!({})))
}

// ── Réactions, commentaires ─────────────────────────────────────────────────

/// La fiche visée par `/{experts|besoins}/{id}` : `(type de réaction, objet
/// réagi, genre de commentaire, auteur de la fiche, commentable)`.
struct Cible {
    type_reaction: &'static str,
    objet: Uuid,
    genre_commentaire: &'static str,
    auteur: Uuid,
    commentable: bool,
}

async fn cible(pool: &PgPool, dossier: &str, id: Uuid) -> Result<Cible, ApiErreur> {
    let introuvable = || ApiErreur::NonTrouve("Cette fiche n’est plus disponible.".into());
    match dossier {
        "experts" => {
            let (_, _, commentable) = expert_publie(pool, id).await?.ok_or_else(introuvable)?;
            Ok(Cible { type_reaction: "profil", objet: id, genre_commentaire: "expert", auteur: id, commentable })
        }
        "besoins" => {
            let a = annonce(pool, id).await?.filter(|a| a.publiee).ok_or_else(introuvable)?;
            let (type_reaction, genre_commentaire) =
                if a.genre == Genre::Emploi { ("offre_emploi", "emploi") } else { ("programme_sabbatique", "conge") };
            Ok(Cible { type_reaction, objet: id, genre_commentaire, auteur: a.auteur, commentable: a.commentable })
        }
        _ => Err(introuvable()),
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Reaction {
    pub reaction: String,
}

/// « J'aime », « Je n'aime pas » ou rien. « Je n'aime pas » n'est jamais
/// affiché en nombre : il sert à l'équipe.
pub async fn reagir(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, Uuid)>,
    corps: web::Json<Reaction>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let (dossier, id) = chemin.into_inner();
    let c = cible(pool, &dossier, id).await?;
    let animal = match corps.reaction.trim() {
        "aime" => "jaime",
        "non" => reaction::SECRET,
        "" => {
            sqlx::query("DELETE FROM social.reaction WHERE type_objet = $1 AND objet_id = $2 AND membre_id = $3")
                .bind(c.type_reaction)
                .bind(c.objet)
                .bind(uid)
                .execute(pool)
                .await?;
            return Ok(ok(json!({})));
        }
        _ => return Err(invalide("Réaction inconnue.")),
    };
    sqlx::query(
        "INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal) VALUES ($1, $2, $3, $4)
         ON CONFLICT (type_objet, objet_id, membre_id) DO UPDATE SET animal = EXCLUDED.animal, updated_at = NOW()",
    )
    .bind(c.type_reaction)
    .bind(c.objet)
    .bind(uid)
    .bind(animal)
    .execute(pool)
    .await?;
    // Comme les réactions du fil : un « J'aime » crédite l'auteur, une fois.
    if reaction::est_positif(animal) {
        if let Some(auteur) = engagement::resoudre_beneficiaire(pool, c.type_reaction, c.objet).await {
            engagement::crediter_jaime(pool, c.type_reaction, c.objet, auteur, uid).await;
        }
    }
    Ok(ok(json!({})))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Commentaire {
    pub texte: String,
}

pub async fn commenter(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, Uuid)>,
    corps: web::Json<Commentaire>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let (dossier, id) = chemin.into_inner();
    let c = cible(pool, &dossier, id).await?;
    if !c.commentable {
        return Err(ApiErreur::AccesInterdit("Les commentaires sont fermés sur cette fiche.".into()));
    }
    let texte = court(&corps.texte, COMMENTAIRE_MAX, Some("Écrivez votre commentaire."))?;
    if compter_du_jour(pool, "exchange.commentaire_fiche", "auteur_id", uid).await? >= COMMENTAIRES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup commenté aujourd’hui. Réessayez demain.".into()));
    }
    if c.auteur != uid && bloques(pool, uid, c.auteur).await? {
        return Err(ApiErreur::AccesInterdit("Échange impossible avec ce membre.".into()));
    }
    let nouvel: Uuid = sqlx::query_scalar(
        "INSERT INTO exchange.commentaire_fiche (genre, fiche_id, auteur_id, texte) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(c.genre_commentaire)
    .bind(id)
    .bind(uid)
    .bind(&texte)
    .fetch_one(pool)
    .await?;
    if c.auteur != uid {
        notification::creer_notification_de(
            pool, c.auteur, uid, "afrodiapertise.commentaire", "Nouveau commentaire sur votre fiche Afrodiapertise.",
            Some(&format!("/afrodiapertise/{}/{id}", if dossier == "experts" { "expert" } else { "besoin" })),
        )
        .await;
    }
    Ok(cree(json!({ "id": nouvel, "le": Utc::now().format("%Y-%m-%d").to_string() })))
}

/// L'auteur du commentaire, le responsable de la fiche ou l'équipe.
pub async fn retirer_commentaire(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let (dossier, fiche, commentaire) = chemin.into_inner();
    let auteur_commentaire: Option<Uuid> = sqlx::query_scalar(
        "SELECT auteur_id FROM exchange.commentaire_fiche WHERE id = $1 AND fiche_id = $2 AND deleted_at IS NULL",
    )
    .bind(commentaire)
    .bind(fiche)
    .fetch_optional(pool)
    .await?;
    let auteur_commentaire = auteur_commentaire.ok_or_else(|| ApiErreur::NonTrouve("Commentaire introuvable.".into()))?;
    let responsable = match cible(pool, &dossier, fiche).await {
        Ok(c) => c.auteur == uid,
        Err(_) => false,
    };
    if auteur_commentaire != uid && !responsable && !peut_verifier(pool, uid).await? {
        return Err(ApiErreur::AccesInterdit("Seul son auteur peut retirer ce commentaire.".into()));
    }
    sqlx::query("UPDATE exchange.commentaire_fiche SET deleted_at = NOW() WHERE id = $1")
        .bind(commentaire)
        .execute(pool)
        .await?;
    Ok(ok(json!({})))
}

// ── Signaler ────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Signalement {
    pub genre: String,
    pub id: String,
    pub raison: String,
    pub texte: String,
}

pub async fn signaler(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<Signalement>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let s = corps.into_inner();
    if !dans(&["besoin", "expert", "commentaire"], s.genre.trim()) {
        return Err(invalide("Que voulez-vous signaler ?"));
    }
    let fiche = Uuid::parse_str(s.id.trim()).map_err(|_| ApiErreur::NonTrouve("Fiche introuvable.".into()))?;
    let raison = court(&s.raison, 80, Some("Choisissez une raison."))?;
    let texte = paragraphe(&s.texte).chars().take(1000).collect::<String>();
    if compter_du_jour(pool, "exchange.signalement_fiche", "auteur_id", uid).await? >= SIGNALEMENTS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez fait beaucoup de signalements aujourd’hui.".into()));
    }
    sqlx::query(
        "INSERT INTO exchange.signalement_fiche (genre, fiche_id, auteur_id, raison, texte)
         VALUES ($1, $2, $3, $4, NULLIF($5, ''))
         ON CONFLICT (genre, fiche_id, auteur_id) DO UPDATE SET raison = EXCLUDED.raison, texte = EXCLUDED.texte,
                etat = 'nouveau', created_at = NOW()",
    )
    .bind(s.genre.trim())
    .bind(fiche)
    .bind(uid)
    .bind(&raison)
    .bind(&texte)
    .execute(pool)
    .await?;
    Ok(cree(json!({})))
}

// ── Vérifier (l'équipe) ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Statut {
    pub statut: String,
}

pub async fn decider(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, Uuid)>,
    corps: web::Json<Statut>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    if !peut_verifier(pool, uid).await? {
        return Err(ApiErreur::AccesInterdit("Réservé à l'équipe de vérification.".into()));
    }
    let (dossier, id) = chemin.into_inner();
    let statut = corps.statut.trim();
    if !dans(&["publie", "refuse", "attente"], statut) {
        return Err(invalide("Statut inconnu."));
    }
    let introuvable = || ApiErreur::NonTrouve("Fiche introuvable.".into());

    let (auteur, titre, table): (Uuid, String, &str) = match dossier.as_str() {
        "experts" => {
            let valeur = match statut { "publie" => "valide", "refuse" => "refuse", _ => "en_attente" };
            let auteur: Option<Uuid> = sqlx::query_scalar(
                "UPDATE iam.expertise SET statut = $2::iam.statut_expertise,
                        valide_par = CASE WHEN $2 = 'en_attente' THEN NULL ELSE $3 END,
                        date_validation = CASE WHEN $2 = 'en_attente' THEN NULL ELSE NOW() END, updated_at = NOW()
                  WHERE utilisateur_id = $1 AND deleted_at IS NULL RETURNING utilisateur_id",
            )
            .bind(id)
            .bind(valeur)
            .bind(uid)
            .fetch_optional(pool)
            .await?;
            (auteur.ok_or_else(introuvable)?, "Votre fiche d’expert".to_string(), "expertise")
        }
        "besoins" => {
            let emploi: Option<(Uuid, String)> = sqlx::query_as(
                "UPDATE exchange.offre_emploi SET statut = $2,
                        valide_par = CASE WHEN $2 = 'attente' THEN NULL ELSE $3 END,
                        valide_at = CASE WHEN $2 = 'publie' THEN NOW() ELSE valide_at END, updated_at = NOW()
                  WHERE id = $1 AND deleted_at IS NULL RETURNING cree_par, titre",
            )
            .bind(id)
            .bind(statut)
            .bind(uid)
            .fetch_optional(pool)
            .await?;
            match emploi {
                Some((auteur, titre)) => (auteur, format!("Votre annonce « {titre} »"), "offre_emploi"),
                None => {
                    let valeur = match statut { "publie" => "publie", "refuse" => "refuse", _ => "en_attente_validation" };
                    let conge: Option<(Uuid, String)> = sqlx::query_as(
                        "UPDATE exchange.programme SET etat = $2::exchange.etat_programme,
                                valide_par = CASE WHEN $2 = 'en_attente_validation' THEN NULL ELSE $3 END,
                                valide_at = CASE WHEN $2 = 'publie' THEN NOW() ELSE valide_at END, updated_at = NOW()
                          WHERE id = $1 AND deleted_at IS NULL RETURNING cree_par, titre",
                    )
                    .bind(id)
                    .bind(valeur)
                    .bind(uid)
                    .fetch_optional(pool)
                    .await?;
                    let (auteur, titre) = conge.ok_or_else(introuvable)?;
                    (auteur, format!("Votre annonce « {titre} »"), "programme")
                }
            }
        }
        _ => return Err(introuvable()),
    };

    if statut != "attente" {
        let texte = if statut == "publie" { format!("{titre} est publiée.") } else { format!("{titre} doit être corrigée.") };
        notification::creer_notification(pool, auteur, "afrodiapertise.verification", &texte, Some(LIEN_ESPACE)).await;
    }
    audit::log_action(
        pool, Some(uid), "UPDATE", if table == "expertise" { "iam" } else { "exchange" }, table, Some(id), None,
        Some(json!({ "source": "afrodiapertise", "statut": statut })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(json!({})))
}

// ── Les signalements (l'équipe, écran `/admin/afrodiapertise/signalements`) ──

async fn exiger_verificateur(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = membre_actif(pool, req).await?;
    if !peut_verifier(pool, uid).await? {
        return Err(ApiErreur::AccesInterdit("Réservé à l'équipe de vérification.".into()));
    }
    Ok(uid)
}

/// Les signalements, les nouveaux d'abord, avec de quoi retrouver la fiche.
pub async fn lister_signalements(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    exiger_verificateur(pool.get_ref(), &req).await?;
    let lignes: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(x ORDER BY (x->>'etat') = 'traite', x->>'le' DESC), '[]'::jsonb) FROM (
           SELECT jsonb_build_object(
                'id', s.id, 'genre', s.genre, 'fiche', s.fiche_id, 'raison', s.raison, 'texte', COALESCE(s.texte, ''),
                'etat', s.etat, 'le', to_char(s.created_at, 'YYYY-MM-DD HH24:MI'), 'auteur', {a},
                -- Ce qui est signalé, et où le voir.
                'titre', COALESCE(o.titre, p.titre, {eu}, c.texte, ''),
                'lien', CASE WHEN e.id IS NOT NULL THEN '/afrodiapertise/expert/' || e.utilisateur_id
                             WHEN o.id IS NOT NULL OR p.id IS NOT NULL THEN '/afrodiapertise/besoin/' || s.fiche_id
                             WHEN c.id IS NOT NULL THEN '/afrodiapertise/' || CASE c.genre WHEN 'expert' THEN 'expert/' ELSE 'besoin/' END || c.fiche_id
                        END,
                'retire', c.deleted_at IS NOT NULL) AS x
             FROM exchange.signalement_fiche s
             JOIN iam.utilisateur a ON a.id = s.auteur_id
             LEFT JOIN exchange.offre_emploi o ON s.genre = 'besoin' AND o.id = s.fiche_id
             LEFT JOIN exchange.programme p ON s.genre = 'besoin' AND p.id = s.fiche_id
             LEFT JOIN iam.expertise e ON s.genre = 'expert' AND e.utilisateur_id = s.fiche_id AND e.deleted_at IS NULL
             LEFT JOIN iam.utilisateur eu ON eu.id = e.utilisateur_id
             LEFT JOIN exchange.commentaire_fiche c ON s.genre = 'commentaire' AND c.id = s.fiche_id
            ORDER BY s.created_at DESC LIMIT 500) t",
        a = nom_complet("a"),
        eu = nom_complet("eu"),
    ))
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(lignes))
}

#[derive(Debug, Deserialize)]
pub struct TraiterSignalement {
    /// Retirer aussi le commentaire signalé.
    #[serde(default)]
    pub retirer: bool,
}

/// Le signalement est traité ; un commentaire peut être retiré du même geste.
pub async fn traiter_signalement(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<TraiterSignalement>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = exiger_verificateur(pool.get_ref(), &req).await?;
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let signale: Option<(String, Uuid)> =
        sqlx::query_as("UPDATE exchange.signalement_fiche SET etat = 'traite' WHERE id = $1 RETURNING genre, fiche_id")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let (genre, fiche) = signale.ok_or_else(|| ApiErreur::NonTrouve("Signalement introuvable.".into()))?;
    if corps.retirer && genre == "commentaire" {
        sqlx::query("UPDATE exchange.commentaire_fiche SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
            .bind(fiche)
            .execute(pool)
            .await?;
        // Les autres signalements du même commentaire sont traités avec lui.
        sqlx::query("UPDATE exchange.signalement_fiche SET etat = 'traite' WHERE genre = 'commentaire' AND fiche_id = $1")
            .bind(fiche)
            .execute(pool)
            .await?;
    }
    audit::log_action(
        pool, Some(uid), "UPDATE", "exchange", "signalement_fiche", Some(id), None,
        Some(json!({ "retirer": corps.retirer })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(json!({})))
}
