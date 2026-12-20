// ════════════════════════════════════════════════════════════════════════════
// AfroLang, la nouvelle page (maquette de l'équipe design, migration 78)
//
// La page (`uafricas_frontend/app/afrolang/`) ne parle au serveur que par
// `services.js`, sous `/api/afrolang/espace` : les routes historiques de
// `/api/afrolang` (salles, sessions LiveKit, lexique…) gardent leurs adresses.
// Réponse `{ success, data, error }`, dates en millisecondes.
//
// ÉTAPE 1 de la note du 18/12/2026 : lire.
//
//   GET    /api/afrolang/espace                  public : salles publiques réelles, chiffres, mots validés
//   GET    /api/afrolang/espace/moi              membre : langues suivies, perles du collier
//   GET    /api/afrolang/espace/noms/{nom}       public : un nom (ancien nom du site compris) → ses langues
//   PUT    /api/afrolang/espace/moi/{liste}/{code}   suivis, perles
//   DELETE /api/afrolang/espace/moi/{liste}/{code}
//   *      /api/afrolang/espace/…                tout le reste (mots, ressources, voix, salles,
//                                                alliances, Académie) : 503 « ouvre bientôt »,
//                                                que la page affiche et annule.
//
// Une langue n'a de salle publique que si une salle existante lui est rattachée
// (seed 028) ; entrer y ouvre la visioconférence actuelle (`/afrolang/session/{id}`).
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::ApiResponse;

/// Les cent mots du dictionnaire de tous, dans l'ordre de `CENT`
/// (`app/afrolang/dictionnaire.js`) : un mot validé du lexique dont la
/// signification est l'un d'eux compte dans la jauge de sa langue.
const CENT: &[&str] = &[
    "eau", "feu", "terre", "soleil", "lune", "étoile", "pluie", "vent", "rivière", "mer",
    "montagne", "forêt", "arbre", "feuille", "racine", "pierre", "chemin", "mère", "père", "enfant",
    "grand-mère", "grand-père", "frère", "sœur", "femme", "homme", "ami", "tête", "œil", "oreille",
    "bouche", "dent", "langue (parole)", "main", "pied", "cœur", "sang", "maison", "porte", "village",
    "marché", "champ", "pain", "riz", "mil", "maïs", "manioc", "sel", "lait", "viande",
    "poisson", "œuf", "vache", "chèvre", "poule", "chien", "lion", "éléphant", "oiseau", "serpent",
    "un", "deux", "trois", "quatre", "cinq", "dix", "aujourd'hui", "demain", "hier", "matin",
    "nuit", "année", "manger", "boire", "dormir", "marcher", "parler", "écouter", "voir", "aimer",
    "donner", "rire", "chanter", "danser", "travailler", "venir", "partir", "grand", "petit", "bon",
    "beau", "noir", "blanc", "rouge", "oui", "non", "merci", "paix", "tambour", "nom",
];

/// Confirmations qui font un mot sûr (`CONFIRME`, `dictionnaire.js`). Un mot du
/// lexique a été validé par la modération (migration 70) : il passe pour confirmé.
const CONFIRME: i64 = 3;

/// Listes personnelles ouvertes à l'étape 1 (migration 78, `espace_liste`).
/// La page envoie `collier` sous le nom `perles`.
const LISTES: &[&str] = &["suivis", "perles"];
/// Listes de la maquette qui attendent l'étape 2 (places, demandes à traiter).
const LISTES_A_VENIR: &[&str] = &["reservations", "aides", "mentorats"];
const LISTE_MAX: i64 = 2_500;

const BIENTOT: &str = "Cette action d'AfroLang ouvre bientôt. Merci de votre patience.";

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Membre connecté au compte actif.
async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()))?;
    let actif: Option<bool> = sqlx::query_scalar(
        "SELECT TRUE FROM iam.utilisateur
          WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL",
    )
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    if actif.is_none() {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail.".into()));
    }
    Ok(uid)
}

/// Un code de l'inventaire : ISO 639-3 ou glottocode (lettres minuscules et chiffres).
async fn verifier_code(pool: &PgPool, code: &str) -> Result<String, ApiErreur> {
    let code = code.trim();
    if code.is_empty() || code.len() > 12 || !code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) {
        return Err(ApiErreur::Validation("Langue introuvable.".into()));
    }
    let existe: Option<String> = sqlx::query_scalar("SELECT code FROM afrolang.langue WHERE code = $1")
        .bind(code)
        .fetch_optional(pool)
        .await?;
    existe.ok_or_else(|| ApiErreur::Validation("Langue introuvable.".into()))
}

// ── Lire ────────────────────────────────────────────────────────────────────

/// Présents réels d'une salle publique : participants d'une session en cours qui
/// n'ont pas quitté. Une langue a UNE salle publique : s'il en existait plusieurs
/// (doublons « Hausa » et « Haoussa »), la plus fréquentée, puis celle dont le nom
/// était déjà juste, puis la plus ancienne. Les autres restent ouvertes à leur adresse.
const SQL_SALLES: &str = r#"
WITH presents AS (
  SELECT s.salle_id, COUNT(DISTINCT sp.utilisateur_id)::int AS n
    FROM afrolang.session s
    JOIN afrolang.session_participant sp ON sp.session_id = s.id AND sp.quitte_at IS NULL
   WHERE s.etat = 'en_cours' AND s.salle_privee_id IS NULL AND s.salle_id IS NOT NULL
   GROUP BY s.salle_id
), publiques AS (
  SELECT DISTINCT ON (sa.langue_inventaire)
         sa.id, sa.langue_inventaire AS code, sa.titre, COALESCE(p.n, 0) AS pris
    FROM afrolang.salle sa
    LEFT JOIN presents p ON p.salle_id = sa.id
   WHERE sa.langue_inventaire IS NOT NULL AND sa.actif AND NOT sa.suspendu AND sa.deleted_at IS NULL
   ORDER BY sa.langue_inventaire, COALESCE(p.n, 0) DESC, (sa.inventaire_cas = 'ok') DESC, sa.created_at
)
SELECT COALESCE(jsonb_agg(jsonb_build_object(
         'id', id::text, 'code', code, 'type', 'pratique', 'titre', titre, 'guide', 'afrolang',
         'debut', (EXTRACT(EPOCH FROM NOW()) * 1000)::bigint, 'duree', 1440,
         'places', 5000, 'pris', pris, 'niveau', 'Tous niveaux', 'publique', TRUE,
         'adresse', '/afrolang/session/' || id::text
       ) ORDER BY pris DESC, code), '[]'::jsonb)
  FROM publiques
"#;

/// Mots validés du lexique (migration 70) dont la langue est un nom de
/// l'inventaire qui ne désigne qu'une langue. Signification parmi les cent mots :
/// `n` (rang) ; sinon `sens` en français.
const SQL_MOTS: &str = r#"
WITH codes AS (
  SELECT nom_norm, MIN(code) AS code FROM afrolang.nom_langue
   GROUP BY nom_norm HAVING COUNT(DISTINCT code) = 1
)
SELECT COALESCE(jsonb_agg(jsonb_build_object(
         'id', m.id::text, 'code', c.code, 'mot', m.mot, 'ou', '',
         'n', array_position($1::text[], m.signification_norm) - 1,
         'sens', CASE WHEN array_position($1::text[], m.signification_norm) IS NULL THEN m.signification END,
         'pont', CASE WHEN array_position($1::text[], m.signification_norm) IS NULL THEN 'fr' END,
         'ok', $2::int, 'statut', 'publiee'
       ) ORDER BY m.created_at), '[]'::jsonb)
  FROM afrolang.mot_lexique m
  JOIN codes c ON c.nom_norm = m.langue_norm
 WHERE m.etat = 'valide'
"#;

/// Chiffres de l'accueil, comptés ici. Une session compte si au moins deux
/// personnes y sont présentes (note du 18/12, §8).
const SQL_CHIFFRES: &str = r#"
WITH presents AS (
  SELECT s.id, COUNT(DISTINCT sp.utilisateur_id) AS n
    FROM afrolang.session s
    JOIN afrolang.session_participant sp ON sp.session_id = s.id AND sp.quitte_at IS NULL
   WHERE s.etat = 'en_cours'
   GROUP BY s.id
)
SELECT jsonb_build_array(
  jsonb_build_array('Langues avec une salle', (SELECT COUNT(DISTINCT langue_inventaire) FROM afrolang.salle
                                               WHERE langue_inventaire IS NOT NULL AND actif AND NOT suspendu AND deleted_at IS NULL)),
  jsonb_build_array('Salles privées', (SELECT COUNT(*) FROM afrolang.salle_privee
                                       WHERE actif AND archivee_at IS NULL AND deleted_at IS NULL)),
  jsonb_build_array('Sessions en cours', (SELECT COUNT(*) FROM presents WHERE n >= 2)),
  jsonb_build_array('Personnes en salle', (SELECT COALESCE(SUM(n), 0)::bigint FROM presents))
)
"#;

fn cent_normalises() -> Vec<String> {
    // Même normalisation que `afrolang.normaliser_terme` pour ces mots simples :
    // minuscules, apostrophe droite.
    CENT.iter().map(|m| m.to_lowercase().replace('’', "'")).collect()
}

/// GET /api/afrolang/espace : ce qui est public. Membres, ressources, mentors et
/// titres restent vides tant que l'étape 2 ne les ouvre pas (la maquette n'en a
/// que de fictifs, à ne pas importer).
pub async fn lire_public(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let salles: Value = sqlx::query_scalar(SQL_SALLES).fetch_one(pool).await?;
    let mots: Value = sqlx::query_scalar(SQL_MOTS)
        .bind(cent_normalises())
        .bind(CONFIRME as i32)
        .fetch_one(pool)
        .await?;
    let chiffres: Value = sqlx::query_scalar(SQL_CHIFFRES).fetch_one(pool).await?;
    Ok(ok(json!({
        "salles": salles,
        // `guide` des salles publiques : la plateforme elle-même.
        "membres": { "afrolang": { "nom": "AfroLang", "ville": "", "photo": "" } },
        "mots": mots,
        "ressources": [],
        "mentors": [],
        "chiffres": chiffres,
        "titres": [],
    })))
}

/// GET /api/afrolang/espace/moi
pub async fn lire_moi(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let lignes: Vec<(String, String)> = sqlx::query_as(
        "SELECT liste, code FROM afrolang.espace_liste WHERE utilisateur_id = $1 ORDER BY created_at",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    let de = |liste: &str| -> Vec<String> {
        lignes.iter().filter(|(l, _)| l == liste).map(|(_, c)| c.clone()).collect()
    };
    Ok(ok(json!({ "suivis": de("suivis"), "collier": de("perles") })))
}

/// GET /api/afrolang/espace/noms/{nom} : un ancien nom du site (« Hausa »), un
/// autre nom ou un code mène à ses langues. `cas` dit pourquoi un nom en donne
/// plusieurs (groupe, ambigu) ou aucune (peuple, lieu).
pub async fn resoudre_nom(pool: web::Data<PgPool>, nom: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let nom = nom.into_inner();
    let nom = nom.trim();
    if nom.is_empty() || nom.chars().count() > 160 {
        return Err(ApiErreur::NonTrouve("Langue introuvable.".into()));
    }
    let decision: Option<(String, Vec<String>, String)> = sqlx::query_as(
        "SELECT cas, codes::text[], decision FROM afrolang.correspondance_nom
          WHERE nom_norm = afrolang.normaliser_terme($1) LIMIT 1",
    )
    .bind(nom)
    .fetch_optional(pool)
    .await?;
    if let Some((cas, codes, decision)) = decision {
        return Ok(ok(json!({ "cas": cas, "codes": codes, "decision": decision })));
    }
    let codes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT code FROM afrolang.nom_langue
          WHERE nom_norm = afrolang.normaliser_terme($1) OR code = lower($1)
          ORDER BY code",
    )
    .bind(nom)
    .fetch_all(pool)
    .await?;
    if codes.is_empty() {
        return Err(ApiErreur::NonTrouve("Langue introuvable.".into()));
    }
    let cas = if codes.len() == 1 { "ok" } else { "ambigu" };
    Ok(ok(json!({ "cas": cas, "codes": codes, "decision": "" })))
}

// ── Listes personnelles ─────────────────────────────────────────────────────

fn verifier_liste(liste: &str) -> Result<(), ApiErreur> {
    if LISTES.contains(&liste) {
        Ok(())
    } else if LISTES_A_VENIR.contains(&liste) {
        Err(ApiErreur::Validation(BIENTOT.into()))
    } else {
        Err(ApiErreur::NonTrouve("Liste inconnue.".into()))
    }
}

/// PUT /api/afrolang/espace/moi/{liste}/{code}
pub async fn marquer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, String)>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (liste, code) = chemin.into_inner();
    verifier_liste(&liste)?;
    let uid = membre_actif(pool, &req).await?;
    let code = verifier_code(pool, &code).await?;
    let nombre: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM afrolang.espace_liste WHERE utilisateur_id = $1 AND liste = $2",
    )
    .bind(uid)
    .bind(&liste)
    .fetch_one(pool)
    .await?;
    if nombre >= LISTE_MAX {
        return Err(ApiErreur::LimiteAtteinte("Cette liste est pleine.".into()));
    }
    sqlx::query(
        "INSERT INTO afrolang.espace_liste (utilisateur_id, liste, code)
         VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(uid)
    .bind(&liste)
    .bind(&code)
    .execute(pool)
    .await?;
    Ok(ok(json!({})))
}

/// DELETE /api/afrolang/espace/moi/{liste}/{code}
pub async fn demarquer(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<(String, String)>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (liste, code) = chemin.into_inner();
    verifier_liste(&liste)?;
    let uid = membre_actif(pool, &req).await?;
    sqlx::query("DELETE FROM afrolang.espace_liste WHERE utilisateur_id = $1 AND liste = $2 AND code = $3")
        .bind(uid)
        .bind(&liste)
        .bind(code.trim())
        .execute(pool)
        .await?;
    Ok(ok(json!({})))
}

// ── Ce qui n'est pas encore ouvert ──────────────────────────────────────────

/// Toute autre adresse sous `/api/afrolang/espace` : la page affiche le message
/// et annule le geste. Rien n'est enregistré.
pub async fn pas_encore() -> HttpResponse {
    HttpResponse::ServiceUnavailable().json(ApiResponse::<()> {
        success: false,
        data: None,
        error: Some(BIENTOT.to_string()),
    })
}
