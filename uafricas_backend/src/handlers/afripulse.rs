// ════════════════════════════════════════════════════════════════════════════
// Afripulse, la nouvelle page (maquette de l'équipe design, migration 77)
//
// La page (`uafricas_frontend/app/afripulse/`) porte elle-même le contenu des
// fiches ; ces routes gardent ce que les membres y ajoutent. Réponse
// `{ success, data, error }`, dates en millisecondes, codes de pays ISO2 en
// minuscules. Le serveur fixe lui-même identifiants, statuts, coche verte,
// auteur, dates, points, prix, début et fin : il ne croit jamais le navigateur.
//
//   GET    /api/afripulse                          public : ce qui est publié, prix
//   GET    /api/afripulse/fiches                   public : lieux, plats, personnalités des fiches pays
//   GET    /api/afripulse/moi                      membre ; `aRelire` pour l'équipe
//   PUT    /api/afripulse/moi/{genre}/{valeur}     visites, reves, tampons, aimes, rappels
//   DELETE /api/afripulse/moi/{genre}/{valeur}
//   POST   /api/afripulse/moi/voyages              circuit gardé (id du navigateur)
//   DELETE /api/afripulse/moi/voyages/{id}
//   PUT    /api/afripulse/reactions/{pays}/{rubrique}/{id}   { avis: 'aime' | 'non' | null }
//   POST   /api/afripulse/retours                  appréciation, publiée aussitôt
//   DELETE /api/afripulse/retours/{id}             son auteur ou l'équipe
//   POST   /api/afripulse/contributions            en attente de relecture
//   PUT    /api/afripulse/contributions/{id}/statut   équipe
//   POST   /api/afripulse/avis                     en attente de relecture
//   PUT    /api/afripulse/avis/{id}/statut         équipe
//   POST   /api/afripulse/promotions               auteur d'une activité publiée
//   PUT    /api/afripulse/promotions/{id}/statut   équipe ; « active » lance 7 jours
//   PUT    /api/afripulse/tarifs                   équipe
//
// L'équipe : administrateurs, permissions `fiche_pays.moderer` (migration 68) ou
// `fiche_pays.gerer`. Ses envois en attente forment la file `afripulse_envois`.
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::middleware::admin::{charger_permissions, est_role_administrateur};
use crate::models::notification;
use crate::services::{audit, engagement, image_validation};
use crate::ApiResponse;

/// Les 54 pays qui ont une fiche dans la page (le Sahara occidental est dessiné
/// sur la carte, sans fiche : décision du 17/12/2026).
const PAYS: &[&str] = &[
    "ao", "bf", "bi", "bj", "bw", "cd", "cf", "cg", "ci", "cm", "cv", "dj", "dz", "eg", "er", "et",
    "ga", "gh", "gm", "gn", "gq", "gw", "ke", "km", "lr", "ls", "ly", "ma", "mg", "ml", "mr", "mu",
    "mw", "mz", "na", "ne", "ng", "rw", "sc", "sd", "sl", "sn", "so", "ss", "st", "sz", "td", "tg",
    "tn", "tz", "ug", "za", "zm", "zw",
];

/// Profils qui exercent une activité : l'équipe peut la contrôler (coche verte),
/// ils peuvent payer une mise en avant, et ne gagnent pas de points.
const PROFILS_ACTIVITE: &[&str] = &["hote", "office", "agence"];
const PROFILS: &[&str] = &["citoyen", "diaspora", "voyageur", "hote", "office", "agence"];

/// Rubriques des réactions et des appréciations : celles de la page.
const RUBRIQUES_CLE: &[&str] = &[
    "sites", "plats", "gens", "memoires", "savoirs", "infos", "secteurs", "fetes", "adresses", "circuits",
];

/// Critères de l'avis « Vos idées pour mieux accueillir ».
const CRITERES: &[&str] = &["arrivee", "securite", "proprete", "transports", "prix"];

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Texte,
    Long,
    Choix,
    Position,
    Photo,
}
use Genre::*;

/// `(champ, genre, obligatoire)`
type Champ = (&'static str, Genre, bool);

/// Rubriques et champs, repris de `RUBRIQUES` (`app/afripulse/reference.js`).
/// À garder alignés : un champ absent d'ici est ignoré à l'envoi.
/// `(id, points après relecture, réservée aux profils d'activité, champs)`
const RUBRIQUES: &[(&str, i16, bool, &[Champ])] = &[
    ("sites", 20, false, &[
        ("nom", Texte, true), ("genre", Choix, true), ("ville", Texte, true), ("gestionnaire", Texte, false),
        ("horaires", Texte, false), ("acces", Texte, false), ("site", Texte, false), ("position", Position, false),
        ("photo", Photo, false), ("texte", Long, true), ("conseil", Long, false),
    ]),
    ("plats", 20, false, &[
        ("nom", Texte, true), ("ou", Texte, true), ("ingredients", Long, false), ("etapes", Long, false),
        ("texte", Long, true), ("photo", Photo, false),
    ]),
    ("gens", 15, false, &[
        ("nom", Texte, true), ("genre", Choix, true), ("annees", Texte, false), ("lien", Texte, false),
        ("texte", Long, true), ("photo", Photo, false),
    ]),
    ("memoires", 20, false, &[
        ("nom", Texte, true), ("ville", Texte, true), ("acces", Texte, false), ("position", Position, false),
        ("texte", Long, true), ("photo", Photo, false),
    ]),
    ("savoirs", 20, false, &[
        ("nom", Texte, true), ("genre", Choix, true), ("ville", Texte, true), ("contact", Texte, false),
        ("texte", Long, true), ("photo", Photo, false),
    ]),
    ("infos", 10, false, &[
        ("nom", Choix, true), ("source", Texte, false), ("texte", Long, true), ("exemple", Long, false),
    ]),
    ("secteurs", 15, false, &[
        ("genre", Choix, true), ("nom", Texte, true), ("ville", Texte, false), ("source", Texte, false),
        ("texte", Long, true), ("contact", Long, false),
    ]),
    ("fetes", 15, false, &[
        ("nom", Texte, true), ("genre", Choix, true), ("ville", Texte, true), ("mois", Choix, true),
        ("quand", Texte, false), ("prix", Texte, false), ("contact", Texte, false), ("photo", Photo, false),
        ("texte", Long, true),
    ]),
    ("adresses", 15, true, &[
        ("nom", Texte, true), ("genre", Choix, true), ("ville", Texte, true), ("gestionnaire", Texte, false),
        ("prix", Choix, false), ("horaires", Texte, false), ("telephone", Texte, false), ("courriel", Texte, false),
        ("site", Texte, false), ("position", Position, false), ("registre", Texte, false), ("photo", Photo, false),
        ("texte", Long, true),
    ]),
    ("circuits", 25, true, &[
        ("nom", Texte, true), ("jours", Texte, true), ("ville", Texte, false), ("gestionnaire", Texte, true),
        ("prix", Texte, false), ("telephone", Texte, false), ("courriel", Texte, false), ("site", Texte, false),
        ("registre", Texte, false), ("photo", Photo, false), ("etapes", Long, true), ("texte", Long, true),
    ]),
];

/// Points d'une correction (la rubrique compte pour un ajout).
const POINTS_CORRECTION: i16 = 5;
/// Chaque champ facultatif rempli ajoute 2 points.
const POINTS_PAR_CHAMP: i16 = 2;

const TEXTE_MAX: usize = 200;
const LONG_MAX: usize = 4000;
const CHOIX_MAX: usize = 100;
const LIEN_MAX: usize = 500;
/// Photo reçue en base64 (900 px, WebP) : 3 Mo décodés au plus.
const PHOTO_MAX: usize = 3 * 1024 * 1024;

const CONTRIBUTIONS_PAR_JOUR: i64 = 20;
const AVIS_PAR_JOUR: i64 = 10;
const RETOURS_PAR_JOUR: i64 = 30;
const VOYAGES_MAX: i64 = 50;
const MARQUES_MAX: i64 = 500;

/// Une semaine de mise en avant.
const SEMAINE: &str = "7 days";
const LIEN_PASSEPORT: &str = "/afripulse/passeport";

// ── Petits outils ───────────────────────────────────────────────────────────

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn cree(data: Value) -> HttpResponse {
    HttpResponse::Created().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Une ligne : espaces réduits, caractères de contrôle retirés.
pub(crate) fn ligne(texte: &str) -> String {
    texte
        .split_whitespace()
        .map(|m| m.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|m| !m.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Plusieurs lignes (ingrédients, étapes) : retours à la ligne gardés, au plus
/// une ligne vide de suite.
pub(crate) fn paragraphe(texte: &str) -> String {
    let lignes: Vec<String> = texte.replace("\r\n", "\n").split('\n').map(ligne).collect();
    let mut sortie: Vec<String> = Vec::new();
    for l in lignes {
        if l.is_empty() && sortie.last().is_none_or(|p| p.is_empty()) {
            continue;
        }
        sortie.push(l);
    }
    while sortie.last().is_some_and(|l| l.is_empty()) {
        sortie.pop();
    }
    sortie.join("\n")
}

fn borner(nom: &str, texte: &str, max: usize) -> Result<(), ApiErreur> {
    if texte.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{nom} : {max} caractères au plus.")));
    }
    Ok(())
}

fn est_lien(texte: &str) -> bool {
    texte.starts_with("https://") || texte.starts_with("http://")
}

fn verifier_pays(code: &str) -> Result<String, ApiErreur> {
    let code = code.trim().to_lowercase();
    if PAYS.contains(&code.as_str()) {
        Ok(code)
    } else {
        Err(ApiErreur::Validation("Choisissez un pays d'Afrique.".into()))
    }
}

/// Identifiant d'un lieu, d'un plat, d'une fête… : le nom en slug, ou un UUID.
fn identifiant_valide(id: &str) -> bool {
    !id.is_empty() && id.len() <= 120 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `pays/rubrique/id`, chaque morceau contrôlé.
fn cle_valide(pays: &str, rubrique: &str, id: &str) -> Result<String, ApiErreur> {
    let pays = verifier_pays(pays)?;
    if !RUBRIQUES_CLE.contains(&rubrique) || !identifiant_valide(id) {
        return Err(ApiErreur::Validation("Élément introuvable.".into()));
    }
    Ok(format!("{pays}/{rubrique}/{id}"))
}

/// Millisecondes depuis 1970, comme les dates de la page.
fn ms(colonne: &str) -> String {
    format!("(EXTRACT(EPOCH FROM {colonne}) * 1000)::bigint")
}

/// Membre connecté au compte actif, avec le prénom qui signe ses envois.
async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<(Uuid, String), ApiErreur> {
    let uid = extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let prenom: Option<String> = sqlx::query_scalar(
        "SELECT COALESCE(NULLIF(btrim(prenom), ''), nom) FROM iam.utilisateur
          WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL",
    )
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    let prenom = prenom.ok_or_else(|| {
        ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail.".into())
    })?;
    Ok((uid, ligne(&prenom).chars().take(120).collect()))
}

/// Administrateur, ou permission `fiche_pays.moderer` ou `fiche_pays.gerer`
/// (comme la file « contributions » du back-office). Même règle que la page
/// (`app/pages/afripulse/[...chemin].vue`).
async fn peut_relire(pool: &PgPool, uid: Uuid) -> Result<bool, ApiErreur> {
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.slug FROM iam.role r JOIN iam.utilisateur_role ur ON r.id = ur.role_id
          WHERE ur.utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    if est_role_administrateur(&roles) {
        return Ok(true);
    }
    Ok(charger_permissions(pool, uid).await?.iter().any(|p| {
        (p.type_ressource == "*" || p.type_ressource == "fiche_pays")
            && (p.action == "*" || p.action == "moderer" || p.action == "gerer")
    }))
}

async fn exiger_relecteur(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let (uid, _) = membre_actif(pool, req).await?;
    if !peut_relire(pool, uid).await? {
        return Err(ApiErreur::AccesInterdit("Réservé à l'équipe de relecture.".into()));
    }
    Ok(uid)
}

/// Une liste JSON construite par la base : `SELECT … AS o, … AS d`.
async fn liste(pool: &PgPool, sous_requete: &str, uid: Option<Uuid>) -> Result<Value, ApiErreur> {
    let sql = format!("SELECT COALESCE(jsonb_agg(t.o ORDER BY t.d DESC), '[]'::jsonb) FROM ({sous_requete}) t");
    let requete = sqlx::query_scalar::<_, Value>(&sql);
    let requete = match uid {
        Some(u) => requete.bind(u),
        None => requete,
    };
    Ok(requete.fetch_one(pool).await?)
}

fn json_contribution(valeurs: &str) -> String {
    format!(
        "jsonb_build_object('id', c.id, 'pays', c.pays, 'rubrique', c.rubrique, 'cible', c.cible,
            'valeurs', {valeurs}, 'points', c.points, 'statut', c.statut, 'verifie', c.verifie,
            'date', {date}, 'auteur', c.auteur, 'profil', c.profil)",
        date = ms("c.created_at")
    )
}

fn json_avis() -> String {
    format!(
        "jsonb_build_object('id', a.id, 'pays', a.pays, 'auteur', a.auteur, 'vit', a.vit,
            'note', a.note::float8, 'criteres', a.criteres, 'propositions', a.propositions,
            'texte', a.texte, 'statut', a.statut, 'date', {date})",
        date = ms("a.created_at")
    )
}

fn json_retour() -> String {
    format!(
        "jsonb_build_object('id', r.id, 'cle', r.cle, 'note', r.note, 'texte', r.texte,
            'auteur', r.auteur, 'date', {date})",
        date = ms("r.created_at")
    )
}

/// `FROM afripulse_promotion p JOIN afripulse_contribution c`
fn json_promotion() -> String {
    format!(
        "jsonb_build_object('id', p.id, 'publication', p.contribution_id, 'nom', c.valeurs->>'nom',
            'pays', c.pays, 'profil', c.profil, 'auteur', c.auteur, 'formule', p.formule,
            'prix', p.prix::float8, 'devise', p.devise, 'statut', p.statut, 'date', {date},
            'debut', {debut}, 'fin', {fin})",
        date = ms("p.created_at"),
        debut = ms("p.debut"),
        fin = ms("p.fin")
    )
}

/// Prix vide : pas en vente ; 0 : offert.
async fn lire_tarifs(pool: &PgPool) -> Result<Value, ApiErreur> {
    let tarifs: Option<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object(
                'avant', COALESCE(to_jsonb(avant::float8), '\"\"'::jsonb),
                'pub', COALESCE(to_jsonb(pub::float8), '\"\"'::jsonb),
                'devise', devise, 'payer', payer)
           FROM country_profile.afripulse_tarif WHERE id",
    )
    .fetch_optional(pool)
    .await?;
    Ok(tarifs.unwrap_or_else(|| json!({ "avant": "", "pub": "", "devise": "FCFA", "payer": "" })))
}

// ── Lire ────────────────────────────────────────────────────────────────────

/// GET /api/afripulse : ce qui est publié, pour tout le monde.
pub async fn lire_public(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    // Le numéro d'enregistrement d'une activité ne sort jamais vers le public.
    let contributions = liste(pool, &format!(
        "SELECT {o} AS o, c.created_at AS d FROM country_profile.afripulse_contribution c
          WHERE c.statut = 'publiee' ORDER BY c.created_at DESC LIMIT 3000",
        o = json_contribution("c.valeurs - 'registre'")
    ), None).await?;
    let avis = liste(pool, &format!(
        "SELECT {o} AS o, a.created_at AS d FROM country_profile.afripulse_avis a
          WHERE a.statut = 'publiee' ORDER BY a.created_at DESC LIMIT 2000",
        o = json_avis()
    ), None).await?;
    let commentaires = liste(pool, &format!(
        "SELECT {o} AS o, r.created_at AS d FROM country_profile.afripulse_retour r
          WHERE r.retire_at IS NULL ORDER BY r.created_at DESC LIMIT 3000",
        o = json_retour()
    ), None).await?;
    let promotions = liste(pool, &format!(
        "SELECT {o} AS o, p.debut AS d FROM country_profile.afripulse_promotion p
           JOIN country_profile.afripulse_contribution c ON c.id = p.contribution_id
          WHERE p.statut = 'active' AND p.fin > NOW() AND c.statut = 'publiee'",
        o = json_promotion()
    ), None).await?;

    Ok(ok(json!({
        "avis": avis,
        "contributions": contributions,
        "commentaires": commentaires,
        "promotions": promotions,
        "tarifs": lire_tarifs(pool).await?,
    })))
}

/// Lieux, plats et personnalités publiés des fiches pays, par code ISO2 en
/// minuscules. La page les fond dans le relevé de la maquette
/// (`app/utils/afripulseFiches.ts`) : une fiche corrigée au back-office y paraît.
/// Seuls les lieux emblématiques : les adresses privées passent par les contributions.
const SQL_FICHES: &str = r#"
SELECT COALESCE(jsonb_object_agg(f.code, jsonb_build_object(
  'sites', COALESCE((SELECT jsonb_agg(jsonb_build_object(
      'nom', s.nom, 'texte', s.description, 'ville', COALESCE(NULLIF(btrim(s.ville), ''), NULLIF(btrim(s.village), '')),
      'lat', s.latitude, 'lon', s.longitude, 'sousType', s.sous_type,
      'photo', COALESCE(NULLIF(s.image_url, ''), s.images[1]), 'credit', s.credit_photo, 'source', s.source_photo_url,
      'lien', s.site_web_url) ORDER BY s.created_at, s.nom)
    FROM country_profile.site_touristique s
    WHERE s.fiche_pays_id = f.id AND s.deleted_at IS NULL AND NOT s.suspendu AND s.categorie = 'emblematique'), '[]'::jsonb),
  'plats', COALESCE((SELECT jsonb_agg(jsonb_build_object(
      'nom', r.titre, 'texte', r.histoire, 'ou', r.territoires_consommation,
      'ingredients', to_jsonb(r.ingredients), 'etapes', to_jsonb(r.etapes_preparation),
      'photo', r.images[1], 'credit', r.credit_photo, 'source', r.source_photo_url) ORDER BY r.created_at, r.titre)
    FROM country_profile.recette_culinaire r
    WHERE r.fiche_pays_id = f.id AND r.deleted_at IS NULL AND NOT r.suspendu), '[]'::jsonb),
  'gens', COALESCE((SELECT jsonb_agg(jsonb_build_object(
      'nom', g.nom_complet, 'texte', g.biographie_courte, 'domaine', g.domaine,
      'naissance', g.annee_naissance, 'deces', g.annee_deces,
      'photo', g.portrait_url, 'credit', g.credit_photo, 'source', g.source_photo_url, 'lien', g.lien_reference) ORDER BY g.created_at, g.nom_complet)
    FROM country_profile.personnalite_connue g
    WHERE g.fiche_pays_id = f.id AND g.deleted_at IS NULL AND NOT g.suspendu), '[]'::jsonb)
)), '{}'::jsonb)
FROM (SELECT fp.id, lower(p.code_iso2) AS code
      FROM country_profile.fiche_pays fp JOIN shared.pays p ON p.id = fp.pays_id
      WHERE NOT COALESCE(fp.bloquee, FALSE) AND p.code_iso2 IS NOT NULL) f
"#;

/// GET /api/afripulse/fiches : public, gardé 5 minutes par le navigateur.
pub async fn lire_fiches(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let fiches: Value = sqlx::query_scalar(SQL_FICHES).fetch_one(pool.get_ref()).await?;
    Ok(HttpResponse::Ok()
        .insert_header((actix_web::http::header::CACHE_CONTROL, "public, max-age=300"))
        .json(ApiResponse { success: true, data: Some(fiches), error: None }))
}

/// GET /api/afripulse/moi : ce qui est à moi, quel que soit son statut ; pour
/// l'équipe, en plus, ce qui attend une décision.
pub async fn lire_moi(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (uid, _) = membre_actif(pool, &req).await?;

    let marques: Vec<(String, String)> = sqlx::query_as(
        "SELECT genre, valeur FROM country_profile.afripulse_marque
          WHERE utilisateur_id = $1 ORDER BY created_at",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let mut reponse = Map::new();
    for genre in ["visites", "reves", "tampons", "aimes", "rappels"] {
        let valeurs: Vec<&str> = marques.iter().filter(|(g, _)| g == genre).map(|(_, v)| v.as_str()).collect();
        reponse.insert(genre.into(), json!(valeurs));
    }

    reponse.insert("voyages".into(), liste(pool,
        "SELECT jsonb_build_object('id', v.id, 'jours', v.jours, 'mois', v.mois, 'pays', to_jsonb(v.pays)) AS o,
                v.created_at AS d
           FROM country_profile.afripulse_voyage v WHERE v.utilisateur_id = $1", Some(uid)).await?);

    let reactions: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_object_agg(cle, avis), '{}'::jsonb)
           FROM country_profile.afripulse_reaction WHERE utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    reponse.insert("reactions".into(), reactions);

    // Les miens : l'auteur relit son numéro d'enregistrement.
    reponse.insert("contributions".into(), liste(pool, &format!(
        "SELECT {o} AS o, c.created_at AS d FROM country_profile.afripulse_contribution c
          WHERE c.utilisateur_id = $1", o = json_contribution("c.valeurs")), Some(uid)).await?);
    reponse.insert("avis".into(), liste(pool, &format!(
        "SELECT {o} AS o, a.created_at AS d FROM country_profile.afripulse_avis a
          WHERE a.utilisateur_id = $1", o = json_avis()), Some(uid)).await?);
    reponse.insert("commentaires".into(), liste(pool, &format!(
        "SELECT {o} AS o, r.created_at AS d FROM country_profile.afripulse_retour r
          WHERE r.utilisateur_id = $1 AND r.retire_at IS NULL", o = json_retour()), Some(uid)).await?);
    reponse.insert("promotions".into(), liste(pool, &format!(
        "SELECT {o} AS o, p.created_at AS d FROM country_profile.afripulse_promotion p
           JOIN country_profile.afripulse_contribution c ON c.id = p.contribution_id
          WHERE p.utilisateur_id = $1", o = json_promotion()), Some(uid)).await?);

    if peut_relire(pool, uid).await? {
        let contributions = liste(pool, &format!(
            "SELECT {o} AS o, c.created_at AS d FROM country_profile.afripulse_contribution c
              WHERE c.statut = 'attente'", o = json_contribution("c.valeurs")), None).await?;
        let avis = liste(pool, &format!(
            "SELECT {o} AS o, a.created_at AS d FROM country_profile.afripulse_avis a
              WHERE a.statut = 'attente'", o = json_avis()), None).await?;
        let promotions = liste(pool, &format!(
            "SELECT {o} AS o, p.created_at AS d FROM country_profile.afripulse_promotion p
               JOIN country_profile.afripulse_contribution c ON c.id = p.contribution_id
              WHERE p.statut = 'attente'", o = json_promotion()), None).await?;
        reponse.insert("aRelire".into(), json!({
            "contributions": contributions, "avis": avis, "promotions": promotions,
        }));
    }

    Ok(ok(Value::Object(reponse)))
}

// ── Marques et voyages ──────────────────────────────────────────────────────

fn verifier_marque(genre: &str, valeur: &str) -> Result<String, ApiErreur> {
    match genre {
        "visites" | "reves" | "tampons" | "aimes" => verifier_pays(valeur),
        "rappels" if identifiant_valide(valeur) && valeur.len() <= 80 => Ok(valeur.to_string()),
        "rappels" => Err(ApiErreur::Validation("Fête introuvable.".into())),
        _ => Err(ApiErreur::NonTrouve("Liste inconnue.".into())),
    }
}

/// PUT /api/afripulse/moi/{genre}/{valeur}
pub async fn marquer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, String)>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(pool.get_ref(), &req).await?;
    let (genre, valeur) = chemin.into_inner();
    let valeur = verifier_marque(&genre, &valeur)?;
    let nombre: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM country_profile.afripulse_marque WHERE utilisateur_id = $1 AND genre = $2",
    )
    .bind(uid)
    .bind(&genre)
    .fetch_one(pool.get_ref())
    .await?;
    if nombre >= MARQUES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Cette liste est pleine.".into()));
    }
    sqlx::query(
        "INSERT INTO country_profile.afripulse_marque (utilisateur_id, genre, valeur)
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(uid)
    .bind(&genre)
    .bind(&valeur)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({})))
}

/// DELETE /api/afripulse/moi/{genre}/{valeur}
pub async fn demarquer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, String)>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(pool.get_ref(), &req).await?;
    let (genre, valeur) = chemin.into_inner();
    let valeur = verifier_marque(&genre, &valeur)?;
    sqlx::query(
        "DELETE FROM country_profile.afripulse_marque WHERE utilisateur_id = $1 AND genre = $2 AND valeur = $3",
    )
    .bind(uid)
    .bind(&genre)
    .bind(&valeur)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({})))
}

#[derive(Debug, Deserialize)]
pub struct VoyageRequete {
    pub id: String,
    pub jours: i64,
    pub mois: i64,
    pub pays: Vec<String>,
}

/// POST /api/afripulse/moi/voyages : l'identifiant donné par la page est gardé.
pub async fn garder_voyage(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<VoyageRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(pool.get_ref(), &req).await?;
    let v = corps.into_inner();
    let id = v.id.trim().to_string();
    if id.is_empty() || id.len() > 200 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(ApiErreur::Validation("Voyage illisible.".into()));
    }
    if !(1..=90).contains(&v.jours) || !(0..=11).contains(&v.mois) || v.pays.is_empty() || v.pays.len() > 10 {
        return Err(ApiErreur::Validation("Voyage illisible.".into()));
    }
    let pays = v.pays.iter().map(|p| verifier_pays(p)).collect::<Result<Vec<_>, _>>()?;
    let nombre: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM country_profile.afripulse_voyage WHERE utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    if nombre >= VOYAGES_MAX {
        return Err(ApiErreur::LimiteAtteinte(format!(
            "Votre passeport garde {VOYAGES_MAX} voyages : retirez-en un."
        )));
    }
    sqlx::query(
        "INSERT INTO country_profile.afripulse_voyage (utilisateur_id, id, jours, mois, pays)
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT (utilisateur_id, id) DO NOTHING",
    )
    .bind(uid)
    .bind(&id)
    .bind(v.jours as i16)
    .bind(v.mois as i16)
    .bind(&pays)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({ "id": id })))
}

/// DELETE /api/afripulse/moi/voyages/{id}
pub async fn oublier_voyage(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("DELETE FROM country_profile.afripulse_voyage WHERE utilisateur_id = $1 AND id = $2")
        .bind(uid)
        .bind(chemin.into_inner())
        .execute(pool.get_ref())
        .await?;
    Ok(ok(json!({})))
}

// ── Réactions et appréciations ──────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ReactionRequete {
    pub avis: Option<String>,
}

/// PUT /api/afripulse/reactions/{pays}/{rubrique}/{id} : `null` retire.
pub async fn reagir(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, String, String)>,
    corps: web::Json<ReactionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, _) = membre_actif(pool.get_ref(), &req).await?;
    let (pays, rubrique, id) = chemin.into_inner();
    let cle = cle_valide(&pays, &rubrique, &id)?;
    match corps.avis.as_deref() {
        None => {
            sqlx::query("DELETE FROM country_profile.afripulse_reaction WHERE utilisateur_id = $1 AND cle = $2")
                .bind(uid)
                .bind(&cle)
                .execute(pool.get_ref())
                .await?;
        }
        Some(avis @ ("aime" | "non")) => {
            sqlx::query(
                "INSERT INTO country_profile.afripulse_reaction (utilisateur_id, cle, avis) VALUES ($1, $2, $3)
                 ON CONFLICT (utilisateur_id, cle) DO UPDATE SET avis = EXCLUDED.avis, updated_at = NOW()",
            )
            .bind(uid)
            .bind(&cle)
            .bind(avis)
            .execute(pool.get_ref())
            .await?;
        }
        Some(_) => return Err(ApiErreur::Validation("Réaction inconnue.".into())),
    }
    Ok(ok(json!({})))
}

#[derive(Debug, Deserialize)]
pub struct RetourRequete {
    pub cle: String,
    #[serde(default)]
    pub note: i64,
    #[serde(default)]
    pub texte: String,
}

/// POST /api/afripulse/retours : publiée aussitôt, retirable ensuite.
pub async fn laisser_retour(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<RetourRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, auteur) = membre_actif(pool.get_ref(), &req).await?;
    let morceaux: Vec<&str> = corps.cle.split('/').collect();
    let [pays, rubrique, id] = morceaux.as_slice() else {
        return Err(ApiErreur::Validation("Élément introuvable.".into()));
    };
    let cle = cle_valide(pays, rubrique, id)?;
    if !(0..=5).contains(&corps.note) {
        return Err(ApiErreur::Validation("Une note de 1 à 5 étoiles.".into()));
    }
    let texte = paragraphe(&corps.texte);
    borner("Votre mot", &texte, 1000)?;
    if corps.note == 0 && texte.is_empty() {
        return Err(ApiErreur::Validation("Choisissez des étoiles ou écrivez un mot.".into()));
    }
    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM country_profile.afripulse_retour
          WHERE utilisateur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    if deja >= RETOURS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(format!(
            "{RETOURS_PAR_JOUR} appréciations par jour au plus : revenez demain."
        )));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO country_profile.afripulse_retour (utilisateur_id, cle, note, texte, auteur)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(uid)
    .bind(&cle)
    .bind(corps.note as i16)
    .bind(&texte)
    .bind(&auteur)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(cree(json!({ "id": id, "auteur": auteur })))
}

/// DELETE /api/afripulse/retours/{id} : son auteur, ou l'équipe.
pub async fn retirer_retour(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (uid, _) = membre_actif(pool, &req).await?;
    let id = chemin.into_inner();
    let equipe = peut_relire(pool, uid).await?;
    let retire = sqlx::query(
        "UPDATE country_profile.afripulse_retour SET retire_at = NOW(), retire_par = $2
          WHERE id = $1 AND retire_at IS NULL AND ($3 OR utilisateur_id = $2)",
    )
    .bind(id)
    .bind(uid)
    .bind(equipe)
    .execute(pool)
    .await?;
    if retire.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Appréciation introuvable.".into()));
    }
    if equipe {
        audit::log_action(pool, Some(uid), "afripulse_retour_retire", "country_profile", "afripulse_retour",
            Some(id), None, None, audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref()).await;
    }
    Ok(ok(json!({})))
}

// ── Contributions ───────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ContributionRequete {
    pub pays: String,
    pub rubrique: String,
    pub cible: Option<Value>,
    pub valeurs: Map<String, Value>,
    #[serde(default)]
    pub profil: String,
}

/// Photo envoyée par la page (data URL WebP) : décodée, réencodée en JPEG sans
/// métadonnée, rangée sous `uploads/afripulse/`. Rend son adresse publique.
fn ranger_photo(upload_dir: &str, valeur: &str) -> Result<String, ApiErreur> {
    if est_lien(valeur) {
        borner("Adresse de la photo", valeur, LIEN_MAX)?;
        return Ok(valeur.to_string());
    }
    let illisible = || ApiErreur::Validation("Cette image ne s'ouvre pas. Choisissez un JPG ou un PNG.".into());
    let donnees = valeur
        .strip_prefix("data:image/")
        .and_then(|reste| reste.split_once(";base64,"))
        .map(|(_, d)| d)
        .ok_or_else(illisible)?;
    if donnees.len() > PHOTO_MAX * 4 / 3 + 4 {
        return Err(ApiErreur::Validation("Photo trop lourde.".into()));
    }
    let octets = base64::engine::general_purpose::STANDARD.decode(donnees).map_err(|_| illisible())?;
    let (grande, _) = image_validation::photo_et_vignette(&octets)
        .map_err(|e| ApiErreur::Validation(e.message()))?;
    let dossier = format!("{upload_dir}/afripulse");
    std::fs::create_dir_all(&dossier)
        .map_err(|e| ApiErreur::Upload(format!("Dossier des photos inaccessible : {e}")))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    std::fs::write(format!("{dossier}/{nom}"), grande)
        .map_err(|e| ApiErreur::Upload(format!("Photo non enregistrée : {e}")))?;
    Ok(format!("/uploads/afripulse/{nom}"))
}

/// Retire une photo rangée par `ranger_photo` (envoi abandonné).
fn effacer_photo(upload_dir: &str, adresse: &str) {
    if let Some(nom) = adresse.strip_prefix("/uploads/afripulse/") {
        if !nom.contains('/') && !nom.contains("..") {
            let _ = std::fs::remove_file(format!("{upload_dir}/afripulse/{nom}"));
        }
    }
}

/// Contrôle les champs de la rubrique ; rend les valeurs propres et les points.
fn lire_valeurs(
    champs: &[Champ],
    recues: &Map<String, Value>,
) -> Result<(Map<String, Value>, i16, Option<String>), ApiErreur> {
    let mut valeurs = Map::new();
    let mut facultatifs = 0i16;
    let mut photo = None;
    for &(id, genre, requis) in champs {
        let brute = recues.get(id).and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }).unwrap_or_default();
        let propre = match genre {
            Long => paragraphe(&brute),
            Photo => brute.trim().to_string(),
            _ => ligne(&brute),
        };
        if propre.is_empty() {
            if requis {
                return Err(ApiErreur::Validation("Remplissez les champs obligatoires.".into()));
            }
            continue;
        }
        match genre {
            Texte => borner(id, &propre, if matches!(id, "site" | "lien" | "source") { LIEN_MAX } else { TEXTE_MAX })?,
            Long => borner(id, &propre, LONG_MAX)?,
            Choix => borner(id, &propre, CHOIX_MAX)?,
            Position => {
                let nombres: Vec<f64> = propre
                    .split([',', ';'])
                    .map(|n| n.trim().parse::<f64>())
                    .collect::<Result<_, _>>()
                    .map_err(|_| ApiErreur::Validation("Position : latitude, longitude.".into()))?;
                if nombres.len() != 2 || nombres[0].abs() > 90.0 || nombres[1].abs() > 180.0 {
                    return Err(ApiErreur::Validation("Position : latitude, longitude.".into()));
                }
            }
            Photo => {
                photo = Some(propre.clone());
            }
        }
        if matches!(id, "site" | "lien") && !est_lien(&propre) {
            return Err(ApiErreur::Validation("Un lien commence par https:// ou http://.".into()));
        }
        if id == "courriel" && (!propre.contains('@') || propre.contains(' ')) {
            return Err(ApiErreur::Validation("Adresse e-mail illisible.".into()));
        }
        if !requis {
            facultatifs += 1;
        }
        if genre != Photo {
            valeurs.insert(id.into(), Value::String(propre));
        }
    }
    Ok((valeurs, facultatifs * POINTS_PAR_CHAMP, photo))
}

/// POST /api/afripulse/contributions : en attente de relecture.
pub async fn proposer_contribution(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    corps: web::Json<ContributionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (uid, auteur) = membre_actif(pool, &req).await?;
    let c = corps.into_inner();
    let pays = verifier_pays(&c.pays)?;
    let &(rubrique, points_rubrique, reservee, champs) = RUBRIQUES
        .iter()
        .find(|r| r.0 == c.rubrique)
        .ok_or_else(|| ApiErreur::Validation("Choisissez ce que vous ajoutez.".into()))?;
    if !PROFILS.contains(&c.profil.as_str()) {
        return Err(ApiErreur::Validation("Dites qui vous êtes.".into()));
    }
    let activite = PROFILS_ACTIVITE.contains(&c.profil.as_str());
    if reservee && !activite {
        return Err(ApiErreur::Validation(
            "Une adresse ou un circuit se présente comme hôte, office de tourisme ou agence.".into(),
        ));
    }
    // Correction : l'élément visé, nommé ; sinon un ajout.
    let cible = match c.cible.as_ref().filter(|v| !v.is_null()) {
        None => None,
        Some(v) => {
            let id = v.get("id").and_then(Value::as_str).map(ligne).unwrap_or_default();
            let nom = v.get("nom").and_then(Value::as_str).map(ligne).unwrap_or_default();
            if id.is_empty() || id.len() > 120 || nom.is_empty() {
                return Err(ApiErreur::Validation("Élément à corriger introuvable.".into()));
            }
            borner("Nom", &nom, TEXTE_MAX)?;
            Some(json!({ "id": id, "nom": nom }))
        }
    };
    let (mut valeurs, bonus, photo) = lire_valeurs(champs, &c.valeurs)?;
    // Les profils d'activité ne gagnent pas de points (note de la maquette).
    let points = if activite { 0 } else { (if cible.is_some() { POINTS_CORRECTION } else { points_rubrique }) + bonus };

    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM country_profile.afripulse_contribution
          WHERE utilisateur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if deja >= CONTRIBUTIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(format!(
            "{CONTRIBUTIONS_PAR_JOUR} envois par jour au plus : revenez demain."
        )));
    }

    let photo = photo.map(|p| ranger_photo(upload_dir.get_ref(), &p)).transpose()?;
    if let Some(p) = &photo {
        valeurs.insert("photo".into(), Value::String(p.clone()));
    }
    let inseree = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO country_profile.afripulse_contribution
            (utilisateur_id, pays, rubrique, cible, valeurs, points, profil, auteur)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(uid)
    .bind(&pays)
    .bind(rubrique)
    .bind(&cible)
    .bind(Value::Object(valeurs.clone()))
    .bind(points)
    .bind(&c.profil)
    .bind(&auteur)
    .fetch_one(pool)
    .await;
    let id = match inseree {
        Ok(id) => id,
        Err(e) => {
            if let Some(p) = &photo {
                effacer_photo(upload_dir.get_ref(), p);
            }
            return Err(e.into());
        }
    };

    audit::log_action(pool, Some(uid), "CREATE", "country_profile", "afripulse_contribution", Some(id), None,
        Some(json!({ "pays": pays, "rubrique": rubrique })), audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref()).await;

    Ok(cree(json!({
        "id": id, "statut": "attente", "points": points, "auteur": auteur, "pays": pays,
        "cible": cible, "valeurs": valeurs, "verifie": false,
    })))
}

#[derive(Debug, Deserialize)]
pub struct DecisionRequete {
    pub statut: String,
    #[serde(default)]
    pub verifie: bool,
}

/// PUT /api/afripulse/contributions/{id}/statut : publier (et vérifier) ou refuser.
pub async fn decider_contribution(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let relecteur = exiger_relecteur(pool, &req).await?;
    let id = chemin.into_inner();
    let statut = match corps.statut.as_str() {
        s @ ("publiee" | "refusee") => s,
        _ => return Err(ApiErreur::Validation("Décision inconnue.".into())),
    };
    // La coche verte ne vaut que pour une activité publiée.
    let avant: Option<(Option<Uuid>, String, String, String, i16)> = sqlx::query_as(
        "UPDATE country_profile.afripulse_contribution c
            SET statut = $2, verifie = ($2 = 'publiee' AND $3 AND profil IN ('hote', 'office', 'agence')),
                decide_par = $4, decide_at = NOW()
           FROM (SELECT id, statut AS ancien FROM country_profile.afripulse_contribution WHERE id = $1 FOR UPDATE) a
          WHERE c.id = a.id
      RETURNING c.utilisateur_id, a.ancien, c.profil, COALESCE(c.valeurs->>'nom', ''), c.points",
    )
    .bind(id)
    .bind(statut)
    .bind(corps.verifie)
    .bind(relecteur)
    .fetch_optional(pool)
    .await?;
    let (auteur_id, ancien, profil, nom, points) =
        avant.ok_or_else(|| ApiErreur::NonTrouve("Envoi introuvable.".into()))?;

    if let Some(auteur_id) = auteur_id.filter(|_| ancien != statut) {
        if statut == "publiee" {
            // Même action que les autres modules : compte pour les badges.
            if !PROFILS_ACTIVITE.contains(&profil.as_str()) {
                engagement::attribuer(pool, auteur_id, "contribution_validee", Some("afripulse"), Some(id),
                    &format!("contribution_validee:afripulse:{id}")).await;
            }
            let gain = if points > 0 { format!(" (+{points} points)") } else { String::new() };
            notification::creer_notification(pool, auteur_id, "afripulse.contribution_publiee",
                &format!("Afripulse : « {nom} » est publié{gain}."), Some(LIEN_PASSEPORT)).await;
        } else {
            notification::creer_notification(pool, auteur_id, "afripulse.contribution_refusee",
                &format!("Afripulse : « {nom} » n'a pas été retenu par la relecture."), Some(LIEN_PASSEPORT)).await;
        }
    }
    audit::log_action(pool, Some(relecteur), "UPDATE", "country_profile", "afripulse_contribution", Some(id),
        Some(json!({ "statut": ancien })), Some(json!({ "statut": statut, "verifie": corps.verifie })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref()).await;

    Ok(ok(json!({ "statut": statut })))
}

// ── Avis ────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct AvisRequete {
    pub pays: String,
    #[serde(default)]
    pub vit: String,
    pub criteres: Map<String, Value>,
    #[serde(default)]
    pub propositions: Map<String, Value>,
}

/// POST /api/afripulse/avis : « Vos idées pour mieux accueillir », relues.
pub async fn donner_avis(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<AvisRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (uid, auteur) = membre_actif(pool, &req).await?;
    let a = corps.into_inner();
    let pays = verifier_pays(&a.pays)?;
    let vit = ligne(&a.vit);
    borner("Pays de résidence", &vit, 80)?;

    let mut criteres = Map::new();
    for (id, v) in &a.criteres {
        let note = v.as_i64().filter(|n| (1..=5).contains(n));
        match (CRITERES.contains(&id.as_str()), note) {
            (true, Some(n)) => {
                criteres.insert(id.clone(), json!(n));
            }
            _ => return Err(ApiErreur::Validation("Une note de 1 à 5 pour chaque point.".into())),
        }
    }
    if criteres.is_empty() {
        return Err(ApiErreur::Validation("Notez au moins un point.".into()));
    }
    let mut propositions = Map::new();
    for id in CRITERES {
        let texte = a.propositions.get(*id).and_then(Value::as_str).map(paragraphe).unwrap_or_default();
        if !texte.is_empty() {
            borner("Votre idée", &texte, 500)?;
            propositions.insert((*id).into(), Value::String(texte));
        }
    }
    let note = criteres.values().filter_map(Value::as_f64).sum::<f64>() / criteres.len() as f64;
    let texte = propositions.values().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");

    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM country_profile.afripulse_avis
          WHERE utilisateur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if deja >= AVIS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(format!("{AVIS_PAR_JOUR} avis par jour au plus : revenez demain.")));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO country_profile.afripulse_avis (utilisateur_id, pays, auteur, vit, note, criteres, propositions, texte)
         VALUES ($1, $2, $3, $4, $5::numeric(3,2), $6, $7, $8) RETURNING id",
    )
    .bind(uid)
    .bind(&pays)
    .bind(&auteur)
    .bind(&vit)
    .bind(note)
    .bind(Value::Object(criteres))
    .bind(Value::Object(propositions))
    .bind(&texte)
    .fetch_one(pool)
    .await?;
    Ok(cree(json!({ "id": id, "statut": "attente", "auteur": auteur, "note": note, "texte": texte })))
}

/// PUT /api/afripulse/avis/{id}/statut
pub async fn decider_avis(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let relecteur = exiger_relecteur(pool, &req).await?;
    let id = chemin.into_inner();
    let statut = match corps.statut.as_str() {
        s @ ("publiee" | "refusee") => s,
        _ => return Err(ApiErreur::Validation("Décision inconnue.".into())),
    };
    let fait = sqlx::query(
        "UPDATE country_profile.afripulse_avis SET statut = $2, decide_par = $3, decide_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(statut)
    .bind(relecteur)
    .execute(pool)
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Avis introuvable.".into()));
    }
    audit::log_action(pool, Some(relecteur), "UPDATE", "country_profile", "afripulse_avis", Some(id), None,
        Some(json!({ "statut": statut })), audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref()).await;
    Ok(ok(json!({ "statut": statut })))
}

// ── Mises en avant ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PromotionRequete {
    pub publication: Uuid,
    pub formule: String,
}

/// POST /api/afripulse/promotions : l'auteur d'une activité publiée demande une
/// semaine. Le prix est celui en vigueur, lu ici.
pub async fn demander_promotion(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<PromotionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (uid, _) = membre_actif(pool, &req).await?;
    let formule = match corps.formule.as_str() {
        f @ ("avant" | "pub") => f,
        _ => return Err(ApiErreur::Validation("Formule inconnue.".into())),
    };
    let publication: Option<(String, String)> = sqlx::query_as(
        "SELECT statut, profil FROM country_profile.afripulse_contribution WHERE id = $1 AND utilisateur_id = $2",
    )
    .bind(corps.publication)
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    let (statut, profil) = publication
        .ok_or_else(|| ApiErreur::NonTrouve("Seul l'auteur d'une publication peut la mettre en avant.".into()))?;
    if statut != "publiee" {
        return Err(ApiErreur::Validation("La publication doit d'abord être relue et publiée.".into()));
    }
    if !PROFILS_ACTIVITE.contains(&profil.as_str()) {
        return Err(ApiErreur::Validation(
            "Les mises en avant sont réservées aux hôtes, offices de tourisme et agences.".into(),
        ));
    }
    let tarif: Option<(Option<f64>, String)> = sqlx::query_as(&format!(
        "SELECT {formule}::float8, devise FROM country_profile.afripulse_tarif WHERE id"
    ))
    .fetch_optional(pool)
    .await?;
    let (prix, devise) = match tarif {
        Some((Some(prix), devise)) => (prix, devise),
        _ => return Err(ApiErreur::Validation("Cette formule n'est pas encore en vente.".into())),
    };
    let en_cours: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM country_profile.afripulse_promotion
                        WHERE contribution_id = $1 AND (statut = 'attente' OR (statut = 'active' AND fin > NOW())))",
    )
    .bind(corps.publication)
    .fetch_one(pool)
    .await?;
    if en_cours {
        return Err(ApiErreur::Conflit("Une mise en avant est déjà demandée ou en cours.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO country_profile.afripulse_promotion (contribution_id, utilisateur_id, formule, prix, devise)
         VALUES ($1, $2, $3, $4::numeric(12,2), $5) RETURNING id",
    )
    .bind(corps.publication)
    .bind(uid)
    .bind(formule)
    .bind(prix)
    .bind(&devise)
    .fetch_one(pool)
    .await?;
    Ok(cree(json!({ "id": id, "prix": prix, "devise": devise, "statut": "attente" })))
}

#[derive(Debug, Deserialize)]
pub struct StatutPromotionRequete {
    pub statut: String,
}

/// PUT /api/afripulse/promotions/{id}/statut : « active » lance la semaine
/// (paiement reçu), « refusee » refuse ou arrête.
pub async fn regler_promotion(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<StatutPromotionRequete>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let relecteur = exiger_relecteur(pool, &req).await?;
    let id = chemin.into_inner();
    let ligne_modifiee: Option<(Option<i64>, Option<i64>, Option<Uuid>)> = match corps.statut.as_str() {
        "active" => sqlx::query_as(&format!(
            "UPDATE country_profile.afripulse_promotion p
                SET statut = 'active', debut = NOW(), fin = NOW() + INTERVAL '{SEMAINE}', decide_par = $2
               FROM country_profile.afripulse_contribution c
              WHERE p.id = $1 AND p.statut = 'attente' AND c.id = p.contribution_id AND c.statut = 'publiee'
          RETURNING {debut}, {fin}, p.utilisateur_id",
            debut = ms("p.debut"),
            fin = ms("p.fin")
        ))
        .bind(id)
        .bind(relecteur)
        .fetch_optional(pool)
        .await?,
        "refusee" => sqlx::query_as(&format!(
            "UPDATE country_profile.afripulse_promotion p
                SET statut = 'refusee', fin = CASE WHEN statut = 'active' THEN LEAST(fin, NOW()) ELSE fin END,
                    decide_par = $2
              WHERE p.id = $1 AND p.statut IN ('attente', 'active')
          RETURNING {debut}, {fin}, p.utilisateur_id",
            debut = ms("p.debut"),
            fin = ms("p.fin")
        ))
        .bind(id)
        .bind(relecteur)
        .fetch_optional(pool)
        .await?,
        _ => return Err(ApiErreur::Validation("Décision inconnue.".into())),
    };
    let (debut, fin, auteur_id) = ligne_modifiee.ok_or_else(|| {
        ApiErreur::NonTrouve("Mise en avant introuvable, déjà décidée, ou publication retirée.".into())
    })?;
    if let (Some(auteur_id), "active") = (auteur_id, corps.statut.as_str()) {
        notification::creer_notification(pool, auteur_id, "afripulse.promotion_active",
            "Afripulse : votre mise en avant est lancée pour une semaine.", Some(LIEN_PASSEPORT)).await;
    }
    audit::log_action(pool, Some(relecteur), "UPDATE", "country_profile", "afripulse_promotion", Some(id), None,
        Some(json!({ "statut": corps.statut })), audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref()).await;
    Ok(ok(json!({ "statut": corps.statut, "debut": debut, "fin": fin })))
}

/// PUT /api/afripulse/tarifs : prix d'une semaine. Vide : pas en vente ; 0 : offert.
pub async fn regler_tarifs(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<Map<String, Value>>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let relecteur = exiger_relecteur(pool, &req).await?;
    let prix = |cle: &str| -> Result<Option<f64>, ApiErreur> {
        match corps.get(cle) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
            Some(Value::Number(n)) => n
                .as_f64()
                .filter(|v| *v >= 0.0 && *v < 1e10)
                .map(Some)
                .ok_or_else(|| ApiErreur::Validation("Écrivez un nombre, par exemple 5000.".into())),
            _ => Err(ApiErreur::Validation("Écrivez un nombre, par exemple 5000.".into())),
        }
    };
    let (avant, publicite) = (prix("avant")?, prix("pub")?);
    let devise = ligne(corps.get("devise").and_then(Value::as_str).unwrap_or("FCFA"));
    let devise = if devise.is_empty() { "FCFA".to_string() } else { devise };
    borner("Devise", &devise, 10)?;
    let payer = paragraphe(corps.get("payer").and_then(Value::as_str).unwrap_or(""));
    borner("Comment payer", &payer, 500)?;

    sqlx::query(
        "INSERT INTO country_profile.afripulse_tarif (id, avant, pub, devise, payer, modifie_par, updated_at)
         VALUES (TRUE, $1::numeric(12,2), $2::numeric(12,2), $3, $4, $5, NOW())
         ON CONFLICT (id) DO UPDATE SET avant = EXCLUDED.avant, pub = EXCLUDED.pub, devise = EXCLUDED.devise,
                payer = EXCLUDED.payer, modifie_par = EXCLUDED.modifie_par, updated_at = NOW()",
    )
    .bind(avant)
    .bind(publicite)
    .bind(&devise)
    .bind(&payer)
    .bind(relecteur)
    .execute(pool)
    .await?;
    audit::log_action(pool, Some(relecteur), "UPDATE", "country_profile", "afripulse_tarif", None, None,
        Some(json!({ "avant": avant, "pub": publicite, "devise": devise })), audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref()).await;
    Ok(ok(lire_tarifs(pool).await?))
}
