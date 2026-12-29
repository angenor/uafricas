// ════════════════════════════════════════════════════════════════════════════
// AfroLang, la nouvelle page (maquette de l'équipe design, migration 78)
//
// La page (`uafricas_frontend/app/afrolang/`) ne parle au serveur que par
// `services.js`, sous `/api/afrolang/espace` : les routes historiques de
// `/api/afrolang` (salles, sessions LiveKit, lexique…) gardent leurs adresses.
// Réponse `{ success, data, error }`, dates en millisecondes.
//
// ÉTAPE 1 de la note du 18/12/2026 : lire. ÉTAPE 2 : se parler (migration 79).
//
//   GET    /api/afrolang/espace                  public : salles publiques réelles, rencontres à
//                                                venir, chiffres, mots validés
//   GET    /api/afrolang/espace/moi              membre : langues suivies, perles, mes rencontres,
//                                                mes places
//   GET    /api/afrolang/espace/noms/{nom}       public : un nom (ancien nom du site compris) → ses langues
//   PUT    /api/afrolang/espace/moi/{liste}/{id}     suivis, perles, reservations
//   DELETE /api/afrolang/espace/moi/{liste}/{id}
//   POST   /api/afrolang/espace/salles           membre : ouvrir une rencontre (code privé créé ici)
//   DELETE /api/afrolang/espace/salles/{id}      le guide l’annule
//   POST   /api/afrolang/espace/rencontres/code  membre : rejoindre avec un code (essais limités)
//   GET    /api/afrolang/espace/rencontres/{id}  public : une rencontre
//   POST   /api/afrolang/espace/rencontres/{id}/entrer   membre : jeton de la salle privée qui la porte
//   *      /api/afrolang/espace/…                tout le reste (mots, ressources, voix, alliances,
//                                                Académie) : 503 « ouvre bientôt », que la page
//                                                affiche et annule.
//
// Une langue n'a de salle publique que si une salle existante lui est rattachée
// (seed 028) ; entrer y ouvre la visioconférence actuelle (`/afrolang/session/{id}`).
// ════════════════════════════════════════════════════════════════════════════

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::jwt;
use crate::services::audit;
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
/// Places dans une rencontre (étape 2, migration 79) : la liste « reservations »
/// de la maquette porte l'identifiant d'une rencontre, pas un code de langue.
const RESERVATIONS: &str = "reservations";
/// Listes de la maquette qui attendent l'étape 3 (aider une langue, mentorat).
const LISTES_A_VENIR: &[&str] = &["aides", "mentorats"];
const LISTE_MAX: i64 = 2_500;

const BIENTOT: &str = "Cette action d'AfroLang ouvre bientôt. Merci de votre patience.";

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Membre connecté au compte actif.
pub async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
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
                                       WHERE actif AND archivee_at IS NULL AND deleted_at IS NULL
                                         AND NOT pour_rencontre)),
  jsonb_build_array('Rencontres prévues', (SELECT COUNT(*) FROM afrolang.rencontre
                                           WHERE annulee_at IS NULL AND debut_at > NOW())),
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
pub async fn lire_public(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    // La page envoie son jeton quand la personne est connectée : ses propres
    // rencontres lui viennent alors par /moi (`creees`), pas en double ici.
    let moi = extraire_utilisateur_id(&req);
    let mut salles: Value = sqlx::query_scalar(SQL_SALLES).fetch_one(pool).await?;
    let rencontres: Value = sqlx::query_scalar(SQL_RENCONTRES)
        .bind(moi)
        .bind(false)
        .fetch_one(pool)
        .await?;
    if let (Some(liste), Value::Array(r)) = (salles.as_array_mut(), rencontres) {
        liste.extend(r);
    }
    let mut membres: Value = sqlx::query_scalar(SQL_GUIDES).fetch_one(pool).await?;
    // `guide` des salles publiques : la plateforme elle-même.
    membres["afrolang"] = json!({ "nom": "AfroLang", "ville": "", "photo": "" });
    if let Some(uid) = moi {
        let fiche: Option<Value> = sqlx::query_scalar(SQL_MOI_MEMBRE).bind(uid).fetch_optional(pool).await?;
        if let Some(f) = fiche {
            membres["moi"] = f;
        }
    }
    let mots: Value = sqlx::query_scalar(SQL_MOTS)
        .bind(cent_normalises())
        .bind(CONFIRME as i32)
        .fetch_one(pool)
        .await?;
    let chiffres: Value = sqlx::query_scalar(SQL_CHIFFRES).fetch_one(pool).await?;
    Ok(ok(json!({
        "salles": salles,
        "membres": membres,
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
    // Mes rencontres (guide « moi ») et mes places dans celles qui ne sont pas finies.
    let creees: Value = sqlx::query_scalar(SQL_RENCONTRES)
        .bind(Some(uid))
        .bind(true)
        .fetch_one(pool)
        .await?;
    let reservees: Vec<String> = sqlx::query_scalar(
        "SELECT r.id::text FROM afrolang.reservation_rencontre x
           JOIN afrolang.rencontre r ON r.id = x.rencontre_id
          WHERE x.utilisateur_id = $1 AND r.annulee_at IS NULL
            AND r.debut_at + make_interval(mins => r.duree_minutes) > NOW()
          ORDER BY r.debut_at",
    )
    .bind(uid)
    .fetch_all(pool)
    .await?;
    Ok(ok(json!({
        "suivis": de("suivis"),
        "collier": de("perles"),
        "creees": creees,
        "reservees": reservees,
    })))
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
    if LISTES.contains(&liste) || liste == RESERVATIONS {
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
    if liste == RESERVATIONS {
        return reserver(pool, uid, &code).await;
    }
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
    if liste == RESERVATIONS {
        let id = Uuid::parse_str(code.trim())
            .map_err(|_| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
        sqlx::query(
            "DELETE FROM afrolang.reservation_rencontre WHERE rencontre_id = $1 AND utilisateur_id = $2",
        )
        .bind(id)
        .bind(uid)
        .execute(pool)
        .await?;
        return Ok(ok(json!({})));
    }
    sqlx::query("DELETE FROM afrolang.espace_liste WHERE utilisateur_id = $1 AND liste = $2 AND code = $3")
        .bind(uid)
        .bind(&liste)
        .bind(code.trim())
        .execute(pool)
        .await?;
    Ok(ok(json!({})))
}

// ── Rencontres à heure fixe (étape 2, migration 79) ─────────────────────────
//
// Une rencontre est ouverte par un membre, son guide. Elle se tient dans une
// salle privée créée pour elle, rattachée à la salle publique de sa langue :
// la visioconférence actuelle, dont le guide est le modérateur d'office. On y
// entre par `POST /rencontres/{id}/entrer`, qui rend le jeton d'accès de cette
// salle privée ; la page `/afrolang/rencontre/{id}` le garde et ouvre la salle.

/// Types : durée (note du 18/12, §5), places par défaut, places au plus, titre par défaut.
const TYPES: &[(&str, i32, i32, i32, &str)] = &[
    ("cours", 45, 20, 30, "Première leçon"),
    ("causerie", 20, 6, 6, "Saluer et se présenter"),
    ("atelier", 60, 12, 12, "Écrire ensemble"),
    ("pratique", 60, 15, 30, "Se retrouver pour parler"),
];
const A_VENIR_PAR_GUIDE: i64 = 6;
const OUVERTES_PAR_JOUR: i64 = 10;
/// Essais de code manqués tolérés en dix minutes, par personne.
const ESSAIS_PAR_10_MIN: i64 = 5;
/// Sans 0, O, 1, I : un code se dicte.
const ALPHABET_CODE: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const LONGUEUR_CODE: usize = 6;
/// On entre dans une rencontre dix minutes avant son heure.
const OUVERTURE_AVANT_MIN: i64 = 10;
/// Durée du jeton d'accès à la salle privée qui porte la rencontre.
const JETON_SECONDES: i64 = 4 * 3600;

/// Rencontres qui ne sont ni annulées ni finies. `$1` : la personne connectée
/// (ou NULL) ; `$2` : ses rencontres (guide « moi ») ou celles des autres.
/// Une rencontre privée n'est montrée qu'à son guide et à qui y a une place.
/// `pris` compte le guide et les places des autres : la maquette ajoute la
/// sienne (`LigneSalle`).
const SQL_RENCONTRES: &str = r#"
SELECT COALESCE(jsonb_agg(jsonb_build_object(
         'id', r.id::text, 'code', r.code, 'type', r.type, 'pour', r.pour, 'titre', r.titre,
         'guide', CASE WHEN r.guide_id = $1 THEN 'moi' ELSE 'm-' || r.guide_id::text END,
         'debut', (EXTRACT(EPOCH FROM r.debut_at) * 1000)::bigint,
         'dans', ROUND(EXTRACT(EPOCH FROM (r.debut_at - NOW())) / 60)::int,
         'duree', r.duree_minutes, 'places', r.places,
         'pris', 1 + (SELECT COUNT(*) FROM afrolang.reservation_rencontre x
                       WHERE x.rencontre_id = r.id AND x.utilisateur_id IS DISTINCT FROM $1)::int,
         'niveau', r.niveau, 'prive', r.prive, 'statut', 'publiee',
         'adresse', '/afrolang/rencontre/' || r.id::text
       ) ORDER BY r.debut_at), '[]'::jsonb)
  FROM afrolang.rencontre r
 WHERE r.annulee_at IS NULL
   AND r.debut_at + make_interval(mins => r.duree_minutes) > NOW()
   AND CASE WHEN $2 THEN r.guide_id = $1
            ELSE r.guide_id IS DISTINCT FROM $1
                 AND (NOT r.prive OR EXISTS (SELECT 1 FROM afrolang.reservation_rencontre x
                                              WHERE x.rencontre_id = r.id AND x.utilisateur_id = $1))
       END
"#;

/// Les guides des rencontres à venir, sous la clé `m-{id}` de `guide` :
/// prénom et initiale du nom, photo s'il y en a une.
const SQL_GUIDES: &str = r#"
SELECT COALESCE(jsonb_object_agg('m-' || u.id::text, jsonb_build_object(
         'nom', CASE WHEN NULLIF(btrim(u.prenom), '') IS NULL THEN u.nom
                     ELSE btrim(u.prenom) || ' ' || left(u.nom, 1) || '.' END,
         'ville', '', 'photo', COALESCE(u.photo_url, ''),
         'initiales', upper(left(COALESCE(NULLIF(btrim(u.prenom), ''), u.nom), 1) || left(u.nom, 1))
       )), '{}'::jsonb)
  FROM iam.utilisateur u
 WHERE u.id IN (SELECT guide_id FROM afrolang.rencontre
                 WHERE annulee_at IS NULL AND debut_at + make_interval(mins => duree_minutes) > NOW())
"#;

/// La personne connectée, pour la clé `moi` de la maquette (qui y met sinon un
/// exemple fictif).
const SQL_MOI_MEMBRE: &str = r#"
SELECT jsonb_build_object(
         'nom', COALESCE(NULLIF(btrim(prenom), ''), nom), 'ville', '',
         'photo', COALESCE(photo_url, ''),
         'initiales', upper(left(COALESCE(NULLIF(btrim(prenom), ''), nom), 1) || left(nom, 1)))
  FROM iam.utilisateur WHERE id = $1
"#;

/// Code d'une rencontre privée tel qu'il est gardé : SHA-256 du secret du
/// serveur et du code. Sans le secret, une copie de la base ne donne aucun code.
fn hacher_code(code: &str) -> Result<String, ApiErreur> {
    let secret = std::env::var("JWT_SECRET")
        .map_err(|_| ApiErreur::BaseDeDonnees("JWT_SECRET non configuré".into()))?;
    let mut h = Sha256::new();
    h.update(b"afrolang-rencontre:");
    h.update(secret.as_bytes());
    h.update(b":");
    h.update(code.as_bytes());
    Ok(format!("{:x}", h.finalize()))
}

/// Ce que la personne a tapé : lettres et chiffres, en majuscules.
fn normaliser_code(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

fn tirer(longueur: usize) -> String {
    let mut r = rand::thread_rng();
    (0..longueur).map(|_| ALPHABET_CODE[r.gen_range(0..ALPHABET_CODE.len())] as char).collect()
}

/// Un code qu'aucune rencontre en cours n'a déjà.
async fn nouveau_code(pool: &PgPool) -> Result<String, ApiErreur> {
    for _ in 0..8 {
        let code = tirer(LONGUEUR_CODE);
        let pris: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM afrolang.rencontre WHERE code_hash = $1)",
        )
        .bind(hacher_code(&code)?)
        .fetch_one(pool)
        .await?;
        if !pris {
            return Ok(code);
        }
    }
    Err(ApiErreur::Conflit("Réessayez dans un instant.".into()))
}

/// Administration de la plateforme ou modération d'AfroLang : entre dans toute
/// rencontre, à tout moment (note, §5 : « une personne de la modération peut
/// entrer à tout moment »).
async fn est_moderation(pool: &PgPool, uid: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur_role ur JOIN iam.role r ON r.id = ur.role_id
                        WHERE ur.utilisateur_id = $1 AND r.slug IN ('admin', 'super_admin'))
             OR EXISTS(SELECT 1 FROM iam.utilisateur_role ur
                         JOIN iam.role_permission rp ON rp.role_id = ur.role_id
                         JOIN iam.permission p ON p.id = rp.permission_id
                        WHERE ur.utilisateur_id = $1 AND p.slug = 'afrolang.moderer')",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?)
}

/// Réponse de `afrolang.reserver_place`, dite à la personne.
fn traduire_reservation(etat: &str) -> Result<(), ApiErreur> {
    match etat {
        "ok" | "deja" | "guide" => Ok(()),
        "complet" => Err(ApiErreur::Conflit("Plus de place libre dans cette rencontre.".into())),
        "terminee" => Err(ApiErreur::Validation("Cette rencontre est finie ou annulée.".into())),
        _ => Err(ApiErreur::NonTrouve("Rencontre introuvable.".into())),
    }
}

async fn prendre_place(pool: &PgPool, rencontre: Uuid, uid: Uuid) -> Result<(), ApiErreur> {
    let etat: String = sqlx::query_scalar("SELECT afrolang.reserver_place($1, $2)")
        .bind(rencontre)
        .bind(uid)
        .fetch_one(pool)
        .await?;
    traduire_reservation(&etat)
}

async fn a_une_place(pool: &PgPool, rencontre: Uuid, uid: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM afrolang.reservation_rencontre
                        WHERE rencontre_id = $1 AND utilisateur_id = $2)",
    )
    .bind(rencontre)
    .bind(uid)
    .fetch_one(pool)
    .await?)
}

/// PUT /moi/reservations/{id} : prendre une place. Une rencontre privée ne se
/// réserve qu'avec son code (`POST /rencontres/code`).
async fn reserver(pool: &PgPool, uid: Uuid, id: &str) -> Result<HttpResponse, ApiErreur> {
    let id = Uuid::parse_str(id.trim()).map_err(|_| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    let prive: Option<(bool, Uuid)> =
        sqlx::query_as("SELECT prive, guide_id FROM afrolang.rencontre WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let (prive, guide) = prive.ok_or_else(|| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    if prive && guide != uid && !a_une_place(pool, id, uid).await? {
        return Err(ApiErreur::AccesInterdit("Cette rencontre demande un code.".into()));
    }
    prendre_place(pool, id, uid).await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct NouvelleRencontre {
    code: String,
    #[serde(rename = "type")]
    genre: String,
    pour: Option<String>,
    titre: Option<String>,
    /// Heure de début, en millisecondes. Absente : maintenant.
    debut: Option<i64>,
    places: Option<i32>,
    niveau: Option<String>,
    #[serde(default)]
    prive: bool,
}

/// POST /api/afrolang/espace/salles : ouvrir une rencontre. Le serveur fixe le
/// guide, la durée, les places au plus et, pour une rencontre privée, le code,
/// qu'il ne rend qu'ici.
pub async fn creer_rencontre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<NouvelleRencontre>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let c = corps.into_inner();
    let code = verifier_code(pool, &c.code).await?;

    // L'ancien type « nid » est une leçon pour enfants (`contenus.js`).
    let (genre, pour_defaut) = if c.genre == "nid" {
        ("cours".to_string(), Some("enfants"))
    } else {
        (c.genre.trim().to_string(), None)
    };
    let (_, duree, places_defaut, places_max, titre_defaut) = TYPES
        .iter()
        .find(|t| t.0 == genre)
        .copied()
        .ok_or_else(|| ApiErreur::Validation("Type de rencontre inconnu.".into()))?;
    let pour: Option<String> = if genre == "cours" {
        let p = c.pour.as_deref().or(pour_defaut).unwrap_or("tous");
        Some(if ["adultes", "enfants", "tous"].contains(&p) { p } else { "tous" }.to_string())
    } else {
        None
    };
    // Une leçon pour enfants : le guide a une pièce d'identité vérifiée (migration 69).
    if pour.as_deref() == Some("enfants") {
        let verifie: bool = sqlx::query_scalar(
            "SELECT COALESCE(documents_verifie, FALSE) FROM iam.utilisateur WHERE id = $1",
        )
        .bind(uid)
        .fetch_one(pool)
        .await?;
        if !verifie {
            return Err(ApiErreur::AccesInterdit(
                "Une leçon pour enfants est menée par un compte dont la pièce d'identité est vérifiée. Déposez la vôtre dans Mon compte, onglet Sécurité.".into(),
            ));
        }
    }

    let titre: String = c
        .titre
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or(titre_defaut)
        .chars()
        .take(70)
        .collect();
    let niveau: String = c
        .niveau
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Tous niveaux")
        .chars()
        .take(40)
        .collect();
    let places = c.places.unwrap_or(places_defaut).clamp(2, places_max);

    // Heure : « Maintenant » part de l'horloge du téléphone, qui peut avancer ou
    // retarder ; une heure passée de moins d'une heure devient maintenant.
    let maintenant = Utc::now();
    let debut = match c.debut {
        Some(ms) => DateTime::<Utc>::from_timestamp_millis(ms)
            .ok_or_else(|| ApiErreur::Validation("Heure invalide.".into()))?,
        None => maintenant,
    };
    let debut = if debut < maintenant {
        if debut < maintenant - Duration::hours(1) {
            return Err(ApiErreur::Validation("Cette heure est passée.".into()));
        }
        maintenant
    } else {
        debut
    };
    if debut > maintenant + Duration::days(60) {
        return Err(ApiErreur::Validation(
            "Une rencontre se prévoit au plus deux mois à l'avance.".into(),
        ));
    }

    // La salle publique de la langue, qui accueille la salle privée de la rencontre.
    let salle_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM afrolang.salle
          WHERE langue_inventaire = $1 AND actif AND NOT suspendu AND deleted_at IS NULL
            AND desactivee_admin_at IS NULL
          ORDER BY (inventaire_cas = 'ok') DESC, created_at
          LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(pool)
    .await?;
    let salle_id = salle_id.ok_or_else(|| {
        ApiErreur::Validation(
            "Cette langue n'a pas encore de salle sur AfricanS : une rencontre ne peut pas encore s'y tenir.".into(),
        )
    })?;

    let (a_venir, du_jour): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE annulee_at IS NULL
                                   AND debut_at + make_interval(mins => duree_minutes) > NOW()),
                COUNT(*) FILTER (WHERE created_at > NOW() - interval '24 hours')
           FROM afrolang.rencontre WHERE guide_id = $1",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if a_venir >= A_VENIR_PAR_GUIDE {
        return Err(ApiErreur::LimiteAtteinte(
            "Vous menez déjà six rencontres à venir. Attendez la fin de l'une d'elles.".into(),
        ));
    }
    if du_jour >= OUVERTES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(
            "Dix rencontres ouvertes en un jour : revenez demain.".into(),
        ));
    }

    let code_secret = if c.prive { Some(nouveau_code(pool).await?) } else { None };
    let code_hash = code_secret.as_deref().map(hacher_code).transpose()?;
    // La salle privée exige un code : on lui en donne un que personne ne voit,
    // l'entrée passant par la rencontre.
    let cle_hash = bcrypt::hash(tirer(24), 10)
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("Erreur hachage : {}", e)))?;

    let mut tx = pool.begin().await?;
    let salle_privee_id: Uuid = sqlx::query_scalar(
        "INSERT INTO afrolang.salle_privee
            (salle_id, titre, code_acces_hash, max_participants, cree_par, pour_rencontre)
         VALUES ($1, $2, $3, $4, $5, TRUE)
         RETURNING id",
    )
    .bind(salle_id)
    .bind(&titre)
    .bind(&cle_hash)
    .bind(places + 5)
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO afrolang.rencontre
            (code, type, pour, titre, niveau, debut_at, duree_minutes, places, prive, code_hash,
             guide_id, salle_privee_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING id",
    )
    .bind(&code)
    .bind(&genre)
    .bind(&pour)
    .bind(&titre)
    .bind(&niveau)
    .bind(debut)
    .bind(duree)
    .bind(places)
    .bind(c.prive)
    .bind(&code_hash)
    .bind(uid)
    .bind(salle_privee_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    audit::log_action(
        pool,
        Some(uid),
        "ouvrir_rencontre",
        "afrolang",
        "rencontre",
        Some(id),
        None,
        Some(json!({ "code": code, "type": genre, "debut": debut, "places": places, "prive": c.prive })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    let dans = ((debut - maintenant).num_seconds() as f64 / 60.0).round() as i64;
    Ok(ok(json!({
        "id": id, "statut": "publiee", "code": code, "type": genre, "pour": pour, "titre": titre,
        "guide": "moi", "debut": debut.timestamp_millis(), "dans": dans, "duree": duree,
        "places": places, "pris": 1, "niveau": niveau, "prive": c.prive,
        "codeSecret": code_secret.unwrap_or_default(),
        "adresse": format!("/afrolang/rencontre/{}", id),
    })))
}

/// DELETE /api/afrolang/espace/salles/{id} : le guide annule sa rencontre. La
/// salle privée qui la portait est archivée ; rien n'est effacé.
pub async fn annuler_rencontre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let id = Uuid::parse_str(chemin.trim()).map_err(|_| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    let salle_privee: Option<Uuid> = sqlx::query_scalar(
        "UPDATE afrolang.rencontre SET annulee_at = NOW()
          WHERE id = $1 AND guide_id = $2 AND annulee_at IS NULL
          RETURNING salle_privee_id",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    let salle_privee = salle_privee.ok_or_else(|| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    sqlx::query(
        "UPDATE afrolang.salle_privee SET archivee_at = NOW(), updated_at = NOW()
          WHERE id = $1 AND archivee_at IS NULL",
    )
    .bind(salle_privee)
    .execute(pool)
    .await?;
    audit::log_action(
        pool,
        Some(uid),
        "annuler_rencontre",
        "afrolang",
        "rencontre",
        Some(id),
        None,
        None,
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct CorpsCode {
    code: String,
}

/// POST /api/afrolang/espace/rencontres/code : rejoindre une rencontre privée
/// avec son code. Cinq essais manqués en dix minutes, puis il faut attendre.
pub async fn rejoindre_par_code(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<CorpsCode>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let echecs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM afrolang.essai_code_rencontre
          WHERE utilisateur_id = $1 AND NOT succes AND tente_at > NOW() - interval '10 minutes'",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if echecs >= ESSAIS_PAR_10_MIN {
        return Err(ApiErreur::LimiteAtteinte("Trop d'essais. Réessayez dans dix minutes.".into()));
    }
    let code = normaliser_code(&corps.code);
    let trouve: Option<(Uuid, String, String)> = if code.len() == LONGUEUR_CODE {
        sqlx::query_as(
            "SELECT id, code, titre FROM afrolang.rencontre
              WHERE code_hash = $1 AND annulee_at IS NULL
                AND debut_at + make_interval(mins => duree_minutes) > NOW()",
        )
        .bind(hacher_code(&code)?)
        .fetch_optional(pool)
        .await?
    } else {
        None
    };
    sqlx::query("INSERT INTO afrolang.essai_code_rencontre (utilisateur_id, succes) VALUES ($1, $2)")
        .bind(uid)
        .bind(trouve.is_some())
        .execute(pool)
        .await?;
    let (id, langue, titre) =
        trouve.ok_or_else(|| ApiErreur::NonTrouve("Code inconnu, ou rencontre finie.".into()))?;
    prendre_place(pool, id, uid).await?;
    Ok(ok(json!({
        "id": id, "code": langue, "titre": titre,
        "adresse": format!("/afrolang/rencontre/{}", id),
    })))
}

/// GET /api/afrolang/espace/rencontres/{id} : ce que montre la page d'une
/// rencontre (lien partagé par le guide). Public.
pub async fn lire_rencontre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = extraire_utilisateur_id(&req);
    let id = Uuid::parse_str(chemin.trim()).map_err(|_| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    let fiche: Option<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object(
                  'id', r.id::text, 'code', r.code, 'langue', l.nom, 'type', r.type, 'pour', r.pour,
                  'titre', r.titre, 'niveau', r.niveau,
                  'debut', (EXTRACT(EPOCH FROM r.debut_at) * 1000)::bigint,
                  'duree', r.duree_minutes, 'places', r.places,
                  'pris', 1 + (SELECT COUNT(*) FROM afrolang.reservation_rencontre x
                                WHERE x.rencontre_id = r.id)::int,
                  'prive', r.prive, 'annulee', r.annulee_at IS NOT NULL,
                  'finie', r.debut_at + make_interval(mins => r.duree_minutes) <= NOW(),
                  'guide', CASE WHEN NULLIF(btrim(u.prenom), '') IS NULL THEN u.nom
                                ELSE btrim(u.prenom) || ' ' || left(u.nom, 1) || '.' END,
                  'guide_photo', COALESCE(u.photo_url, ''),
                  'suis_guide', COALESCE(r.guide_id = $2, FALSE),
                  'ma_place', EXISTS(SELECT 1 FROM afrolang.reservation_rencontre x
                                      WHERE x.rencontre_id = r.id AND x.utilisateur_id = $2))
           FROM afrolang.rencontre r
           JOIN afrolang.langue l ON l.code = r.code
           JOIN iam.utilisateur u ON u.id = r.guide_id
          WHERE r.id = $1",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    fiche
        .map(ok)
        .ok_or_else(|| ApiErreur::NonTrouve("Rencontre introuvable.".into()))
}

/// POST /api/afrolang/espace/rencontres/{id}/entrer : vérifie le droit d'entrer
/// et rend le jeton de la salle privée qui porte la rencontre. Le guide et la
/// modération entrent à tout moment ; les autres dix minutes avant l'heure,
/// avec leur place, ou en prenant une place libre d'une rencontre publique.
pub async fn entrer_rencontre(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let id = Uuid::parse_str(chemin.trim()).map_err(|_| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    type Ligne = (bool, Uuid, DateTime<Utc>, i32, Option<DateTime<Utc>>, Uuid);
    let ligne: Option<Ligne> = sqlx::query_as(
        "SELECT prive, guide_id, debut_at, duree_minutes, annulee_at, salle_privee_id
           FROM afrolang.rencontre WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let (prive, guide, debut, duree, annulee, salle_privee) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Rencontre introuvable.".into()))?;
    let maintenant = Utc::now();
    if annulee.is_some() || debut + Duration::minutes(duree as i64) <= maintenant {
        return Err(ApiErreur::Validation("Cette rencontre est finie ou annulée.".into()));
    }
    if uid != guide && !est_moderation(pool, uid).await? {
        if debut - Duration::minutes(OUVERTURE_AVANT_MIN) > maintenant {
            return Err(ApiErreur::Validation(
                "La rencontre ouvre dix minutes avant son heure. Votre place est gardée.".into(),
            ));
        }
        if !a_une_place(pool, id, uid).await? {
            if prive {
                return Err(ApiErreur::AccesInterdit("Cette rencontre demande un code.".into()));
            }
            prendre_place(pool, id, uid).await?;
        }
    }
    let (jeton, expire_at) = jwt::creer_acces_jeton_salle_privee(salle_privee, uid, JETON_SECONDES)?;
    Ok(ok(json!({ "salle_privee_id": salle_privee, "jeton": jeton, "expire_at": expire_at })))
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

/// POST /api/afrolang/espace/langues/{code}/salle : la salle publique d'une
/// langue de l'inventaire, ouverte au premier qui y entre (« toutes les salles
/// répondent », 21/12/2026). Une langue sans salle en reçoit une, rattachée à
/// elle seule : aucun groupe ethnique (une langue n'est pas un peuple), tenue
/// par le premier administrateur (`cree_par` ne donne aucun droit sur une salle
/// publique). Un verrou par langue empêche deux salles si deux personnes
/// entrent ensemble. Rend l'identifiant de la salle.
pub async fn ouvrir_salle_langue(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let code = chemin.trim().to_string();
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('afrolang-salle-langue:' || $1))")
        .bind(&code)
        .execute(&mut *tx)
        .await?;
    let nom: Option<String> = sqlx::query_scalar("SELECT nom FROM afrolang.langue WHERE code = $1")
        .bind(&code)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(nom) = nom else {
        return Err(ApiErreur::NonTrouve("Langue introuvable.".into()));
    };
    let existante: Option<(Uuid, bool)> = sqlx::query_as(
        "SELECT id, (actif AND NOT suspendu AND desactivee_admin_at IS NULL) FROM afrolang.salle
          WHERE langue_inventaire = $1 AND deleted_at IS NULL
          ORDER BY (actif AND NOT suspendu AND desactivee_admin_at IS NULL) DESC,
                   (inventaire_cas = 'ok') DESC, created_at
          LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((id, ouverte)) = existante {
        if !ouverte {
            return Err(ApiErreur::AccesInterdit("La salle de cette langue est fermée par la modération.".into()));
        }
        tx.commit().await?;
        return Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "id": id })), error: None }));
    }
    let tenue_par: Uuid = sqlx::query_scalar(
        "SELECT COALESCE((SELECT u.id FROM iam.utilisateur u
                            JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
                            JOIN iam.role r ON r.id = ur.role_id
                           WHERE r.slug IN ('admin', 'super_admin') AND u.deleted_at IS NULL
                           ORDER BY u.created_at LIMIT 1), $1)",
    )
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO afrolang.salle (titre, langue_cible, langue_code, cree_par, langue_inventaire, inventaire_cas)
         VALUES ($1, $2, $3, $4, $3, 'ok') RETURNING id",
    )
    .bind(format!("Salle {}", nom))
    .bind(&nom)
    .bind(&code)
    .bind(tenue_par)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    log::info!("AfroLang : salle publique {} ouverte pour la langue {}", id, code);
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({ "id": id })), error: None }))
}
