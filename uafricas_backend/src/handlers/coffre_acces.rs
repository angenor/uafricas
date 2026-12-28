//! Coffre familial, ce qui le ferme et ce qui le prête (migration 103) :
//!
//!   GET    /api/coffres/code                  ai-je un code ? des essais restent-ils ?
//!   POST   /api/coffres/code                  { code } premier code, ou { code, mot_de_passe } pour le changer
//!   POST   /api/coffres/ouvrir                { code } → un jeton d'ouverture de 30 minutes
//!   GET    /api/coffres/acces                 les accès reçus, encore ouverts
//!   POST   /api/coffres/acces/entrer          { code } reçu d'un proche
//!   GET|POST /api/coffres/acces/{id}/documents
//!   GET    /api/coffres/acces/{id}/documents/{doc}/fichier
//!   GET|POST /api/coffres/{id}/acces, DELETE /api/coffres/{id}/acces/{acces}
//!   GET    /api/coffres/{id}/corbeille, POST /api/coffres/{id}/documents/{doc}/{restaurer|accepter}
//!
//! Aucun code n'est gardé en clair : bcrypt pour celui du membre, une empreinte
//! liée au serveur pour ceux qu'on donne. Couper un accès agit à la requête suivante.

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::sync::LazyLock;
use uuid::Uuid;

use super::coffre::{deposer_dans, exiger, membre_actif, membre_connecte, noter, ok, servir, Role, COLONNES_DOCUMENT, JOINTURES_DOCUMENT};
use crate::errors::ApiErreur;
use crate::models::coffre::DocumentCoffre;
use crate::models::notification;
use crate::services::{coffre as chiffrement, publication};

pub const ENTETE: &str = "x-coffre-ouverture";
const OUVERT_S: i64 = 30 * 60;
const ESSAIS_MAX: i16 = 5;
/// Codes donnés et encore ouverts, par coffre.
const ACCES_MAX: i64 = 30;
/// Jours en corbeille avant l'effacement.
const CORBEILLE_JOURS: i32 = 30;

fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

// ── Le code du membre ───────────────────────────────────────────────────────

/// Le coffre d'un membre qui a posé un code reste fermé sans jeton d'ouverture.
pub(super) async fn verrou(pool: &PgPool, req: &HttpRequest, uid: Uuid) -> Result<(), ApiErreur> {
    let version: Option<Uuid> = sqlx::query_scalar("SELECT version FROM coffre.code_membre WHERE utilisateur_id = $1").bind(uid).fetch_optional(pool).await?;
    let Some(version) = version else { return Ok(()) };
    let ouvert = req
        .headers()
        .get(ENTETE)
        .and_then(|v| v.to_str().ok())
        .and_then(|j| j.split_once('.'))
        .and_then(|(exp, sig)| Some((exp.parse::<i64>().ok()?, sig)))
        .is_some_and(|(exp, sig)| publication::signature_valide("coffre", version, "ouverture", uid, exp, sig));
    if ouvert { Ok(()) } else { Err(ApiErreur::AccesInterdit("COFFRE_FERME".into())) }
}

fn jeton(version: Uuid, uid: Uuid) -> Value {
    let exp = Utc::now().timestamp() + OUVERT_S;
    json!({ "jeton": format!("{exp}.{}", publication::signer("coffre", version, "ouverture", uid, exp)), "expire": exp })
}

pub async fn etat_code(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let l: Option<Option<DateTime<Utc>>> =
        sqlx::query_scalar("SELECT bloque_jusqua FROM coffre.code_membre WHERE utilisateur_id = $1").bind(uid).fetch_optional(pool.get_ref()).await?;
    // Porte fermée, on ne montre que des nombres.
    let n: (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE d.rayon = 'photo'), COUNT(*) FILTER (WHERE d.rayon = 'histoire'), COUNT(*) FILTER (WHERE d.rayon = 'papier')
           FROM coffre.document d JOIN coffre.membre m ON m.coffre_id = d.coffre_id AND m.utilisateur_id = $1
          WHERE d.supprime_le IS NULL AND NOT d.en_attente AND (d.acces = 'famille' OR d.depose_par = $1)",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(json!({
        "code": l.is_some(), "bloque_jusqua": l.flatten().filter(|t| *t > Utc::now()), "actif": chiffrement::actif(),
        "resume": { "photo": n.0, "histoire": n.1, "papier": n.2 },
    })))
}

#[derive(Deserialize)]
pub struct CorpsCode {
    code: String,
    mot_de_passe: Option<String>,
}

fn code_solide(c: &str) -> Result<(), ApiErreur> {
    if c.len() != 6 || !c.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalide("Le code doit avoir 6 chiffres."));
    }
    let b = c.as_bytes();
    let pas: Vec<i16> = b.windows(2).map(|w| i16::from(w[1]) - i16::from(w[0])).collect();
    if [0, 1, -1].iter().any(|p| pas.iter().all(|x| x == p)) {
        return Err(invalide("Ce code est trop facile à deviner."));
    }
    Ok(())
}

pub async fn poser_code(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CorpsCode>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    code_solide(&corps.code)?;
    let (deja, hache, bloque): (bool, String, bool) = sqlx::query_as(
        "SELECT c.utilisateur_id IS NOT NULL, u.mot_de_passe_hash, COALESCE(c.bloque_jusqua > NOW(), FALSE)
           FROM iam.utilisateur u LEFT JOIN coffre.code_membre c ON c.utilisateur_id = u.id WHERE u.id = $1",
    )
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    if deja {
        // Changer ou retrouver son code demande le mot de passe du compte.
        if bloque {
            return Err(ApiErreur::LimiteAtteinte("Trop d’essais. Attendez un quart d’heure.".into()));
        }
        let mdp = corps.mot_de_passe.clone().unwrap_or_default();
        let bon = web::block(move || bcrypt::verify(mdp, &hache).unwrap_or(false)).await.unwrap_or(false);
        if !bon {
            echec(&pool, uid).await?;
            return Err(invalide("Le mot de passe de votre compte n’est pas le bon."));
        }
    }
    let code = corps.code.clone();
    let empreinte = web::block(move || bcrypt::hash(code, 12))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| ApiErreur::BaseDeDonnees("Empreinte du code impossible".into()))?;
    let version: Uuid = sqlx::query_scalar(
        "INSERT INTO coffre.code_membre (utilisateur_id, empreinte) VALUES ($1, $2)
         ON CONFLICT (utilisateur_id) DO UPDATE SET empreinte = EXCLUDED.empreinte, version = gen_random_uuid(), essais = 0, bloque_jusqua = NULL, updated_at = NOW()
         RETURNING version",
    )
    .bind(uid)
    .bind(empreinte)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(jeton(version, uid)))
}

/// Un essai manqué ; le cinquième bloque un quart d'heure.
async fn echec(pool: &PgPool, uid: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE coffre.code_membre SET bloque_jusqua = CASE WHEN essais + 1 >= $2 THEN NOW() + INTERVAL '15 minutes' ELSE bloque_jusqua END,
                essais = CASE WHEN essais + 1 >= $2 THEN 0 ELSE essais + 1 END WHERE utilisateur_id = $1",
    )
    .bind(uid)
    .bind(ESSAIS_MAX)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn ouvrir(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CorpsCode>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    // L'essai est compté AVANT la vérification : des requêtes simultanées ne
    // donnent pas plus de cinq chances.
    let l: Option<(String, Uuid)> = sqlx::query_as(
        "UPDATE coffre.code_membre SET bloque_jusqua = CASE WHEN essais + 1 >= $2 THEN NOW() + INTERVAL '15 minutes' END,
                essais = CASE WHEN essais + 1 >= $2 THEN 0 ELSE essais + 1 END
          WHERE utilisateur_id = $1 AND (bloque_jusqua IS NULL OR bloque_jusqua <= NOW()) RETURNING empreinte, version",
    )
    .bind(uid)
    .bind(ESSAIS_MAX)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some((empreinte, version)) = l else {
        let existe: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM coffre.code_membre WHERE utilisateur_id = $1)").bind(uid).fetch_one(pool.get_ref()).await?;
        return Err(if existe { ApiErreur::LimiteAtteinte("Trop d’essais. Attendez un quart d’heure.".into()) } else { invalide("Choisissez d’abord votre code.") });
    };
    let code = corps.code.clone();
    let bon = web::block(move || bcrypt::verify(code, &empreinte).unwrap_or(false)).await.unwrap_or(false);
    if !bon {
        return Err(invalide("Ce code n’ouvre pas le coffre."));
    }
    sqlx::query("UPDATE coffre.code_membre SET essais = 0, bloque_jusqua = NULL WHERE utilisateur_id = $1").bind(uid).execute(pool.get_ref()).await?;
    Ok(ok(jeton(version, uid)))
}

// ── Donner un accès ─────────────────────────────────────────────────────────

const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
static POIVRE: LazyLock<String> = LazyLock::new(|| std::env::var("JWT_SECRET").unwrap_or_default());

fn empreinte_code(brut: &str) -> String {
    let net: String = brut.to_uppercase().chars().filter(char::is_ascii_alphanumeric).collect();
    chiffrement::empreinte(format!("coffre-acces:{net}:{}", *POIVRE).as_bytes())
}

#[derive(Deserialize)]
pub struct CorpsAcces {
    nom: String,
    #[serde(default)]
    ajouter: bool,
    /// Un seul document : c'est un prêt.
    document_id: Option<Uuid>,
    /// Les documents rattachés à une personne de l'arbre.
    personne_id: Option<Uuid>,
    /// Heures ; absent = jusqu'à ce qu'on coupe.
    heures: Option<i64>,
}

pub async fn donner(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, corps: web::Json<CorpsAcces>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = id.into_inner();
    // Un prêt : le propriétaire, ou la personne qui a déposé le document.
    let r = exiger(&pool, id, uid, if corps.document_id.is_some() { Role::Contributeur } else { Role::Proprietaire }).await?;
    let nom: String = corps.nom.trim().chars().take(40).collect();
    if nom.is_empty() {
        return Err(invalide("Dites pour qui est ce code."));
    }
    if corps.heures.is_some_and(|h| ![1, 48, 168, 720].contains(&h)) {
        return Err(invalide("Durée inconnue"));
    }
    if let Some(d) = corps.document_id {
        let permis: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM coffre.document WHERE id = $1 AND coffre_id = $2 AND supprime_le IS NULL AND NOT en_attente AND acces = 'famille' AND ($3 OR depose_par = $4))",
        )
        .bind(d)
        .bind(id)
        .bind(r == Role::Proprietaire)
        .bind(uid)
        .fetch_one(pool.get_ref())
        .await?;
        if !permis || corps.heures.is_none() || corps.ajouter {
            return Err(invalide("Ce document ne peut pas être prêté."));
        }
    }
    let actifs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM coffre.acces_code WHERE coffre_id = $1 AND coupe_le IS NULL AND (expire_at IS NULL OR expire_at > NOW())")
        .bind(id)
        .fetch_one(pool.get_ref())
        .await?;
    if actifs >= ACCES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Trente accès ouverts au plus. Coupez-en un.".into()));
    }
    let code: String = {
        let mut r = rand::thread_rng();
        (0..8).map(|_| ALPHABET[r.gen_range(0..ALPHABET.len())] as char).collect()
    };
    let expire = corps.heures.map(|h| Utc::now() + Duration::hours(h));
    let acces: Uuid = sqlx::query_scalar(
        "INSERT INTO coffre.acces_code (coffre_id, document_id, personne_id, nom, droit, empreinte, expire_at, cree_par) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(id)
    .bind(corps.document_id)
    .bind(corps.personne_id)
    .bind(&nom)
    .bind(if corps.ajouter { "ajouter" } else { "voir" })
    .bind(empreinte_code(&code))
    .bind(expire)
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    noter(&pool, id, corps.document_id, uid, "acces_cree", Some(&nom)).await;
    // Montré une seule fois : ensuite, seule l'empreinte reste.
    Ok(ok(json!({ "id": acces, "code": format!("{}-{}", &code[..4], &code[4..]), "expire_at": expire, "nom": nom })))
}

pub async fn donnes(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = id.into_inner();
    let r = exiger(&pool, id, uid, Role::Contributeur).await?;
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', a.id, 'nom', a.nom, 'droit', a.droit, 'expire_at', a.expire_at, 'le', a.created_at,
                    'document', d.titre, 'personne', btrim(CONCAT_WS(' ', p.prenoms, p.nom)), 'ouvert_le', a.ouvert_le,
                    'compte', btrim(CONCAT_WS(' ', u.prenom, u.nom))) ORDER BY a.created_at DESC), '[]')
           FROM coffre.acces_code a LEFT JOIN coffre.document d ON d.id = a.document_id
           LEFT JOIN arbre_genealogique.personnes p ON p.id = a.personne_id LEFT JOIN iam.utilisateur u ON u.id = a.utilisateur_id
          WHERE a.coffre_id = $1 AND a.coupe_le IS NULL AND (a.expire_at IS NULL OR a.expire_at > NOW()) AND ($2 OR a.cree_par = $3)",
    )
    .bind(id)
    .bind(r == Role::Proprietaire)
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(l))
}

pub async fn couper(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (id, acces) = chemin.into_inner();
    let r = exiger(&pool, id, uid, Role::Contributeur).await?;
    let nom: Option<String> =
        sqlx::query_scalar("UPDATE coffre.acces_code SET coupe_le = NOW() WHERE id = $1 AND coffre_id = $2 AND coupe_le IS NULL AND ($3 OR cree_par = $4) RETURNING nom")
            .bind(acces)
            .bind(id)
            .bind(r == Role::Proprietaire)
            .bind(uid)
            .fetch_optional(pool.get_ref())
            .await?;
    let nom = nom.ok_or_else(|| ApiErreur::NonTrouve("Accès introuvable.".into()))?;
    noter(&pool, id, None, uid, "acces_coupe", Some(&nom)).await;
    Ok(ok(json!({})))
}

// ── Entrer avec un code reçu ────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct Acces {
    id: Uuid,
    coffre_id: Uuid,
    document_id: Option<Uuid>,
    personne_id: Option<Uuid>,
    nom: String,
    droit: String,
    expire_at: Option<DateTime<Utc>>,
    coffre_nom: String,
    cree_par: Uuid,
    par: Option<String>,
}

const ACCES_SQL: &str = "SELECT a.id, a.coffre_id, a.document_id, a.personne_id, a.nom, a.droit, a.expire_at, a.cree_par, c.nom AS coffre_nom, u.prenom AS par
    FROM coffre.acces_code a JOIN coffre.coffre c ON c.id = a.coffre_id JOIN iam.utilisateur u ON u.id = a.cree_par
    WHERE a.coupe_le IS NULL AND (a.expire_at IS NULL OR a.expire_at > NOW()) AND a.utilisateur_id = $1";

impl Acces {
    fn json(&self) -> Value {
        json!({ "id": self.id, "nom": self.nom, "droit": self.droit, "expire_at": self.expire_at, "coffre": self.coffre_nom, "par": self.par, "pret": self.document_id.is_some() })
    }
}

/// Un accès reçu, relu à chaque requête : coupé ou expiré, il n'existe plus.
async fn acces_de(pool: &PgPool, uid: Uuid, id: Uuid) -> Result<Acces, ApiErreur> {
    sqlx::query_as(&format!("{ACCES_SQL} AND a.id = $2"))
        .bind(uid)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Ce code ne marche pas, ou l’accès a été coupé.".into()))
}

pub async fn recus(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let l: Vec<Acces> = sqlx::query_as(&format!("{ACCES_SQL} ORDER BY a.created_at DESC")).bind(uid).fetch_all(pool.get_ref()).await?;
    Ok(ok(l.iter().map(Acces::json).collect::<Vec<_>>()))
}

pub async fn entrer(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<CorpsCode>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('coffre-essai:' || $1::text, 0))").bind(uid).execute(&mut *tx).await?;
    let essais: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM coffre.essai_code WHERE utilisateur_id = $1 AND created_at > NOW() - INTERVAL '15 minutes'")
        .bind(uid)
        .fetch_one(&mut *tx)
        .await?;
    if essais >= i64::from(ESSAIS_MAX) {
        return Err(ApiErreur::LimiteAtteinte("Trop d’essais. Attendez un quart d’heure.".into()));
    }
    let l: Option<(Uuid, Uuid, bool)> = sqlx::query_as(
        "UPDATE coffre.acces_code a SET utilisateur_id = $2, ouvert_le = COALESCE(ouvert_le, NOW())
           FROM (SELECT id, ouvert_le IS NULL AS premier FROM coffre.acces_code WHERE empreinte = $1 FOR UPDATE) x
          WHERE a.id = x.id AND a.coupe_le IS NULL AND (a.expire_at IS NULL OR a.expire_at > NOW()) AND (a.utilisateur_id IS NULL OR a.utilisateur_id = $2)
          RETURNING a.id, a.coffre_id, x.premier",
    )
    .bind(empreinte_code(&corps.code))
    .bind(uid)
    .fetch_optional(&mut *tx)
    .await?;
    if l.is_none() {
        sqlx::query("INSERT INTO coffre.essai_code (utilisateur_id) VALUES ($1)").bind(uid).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let (id, coffre, premier) = l.ok_or_else(|| invalide("Ce code ne marche pas, ou l’accès a été coupé."))?;
    let a = acces_de(&pool, uid, id).await?;
    if premier {
        noter(&pool, coffre, a.document_id, uid, "acces_ouvert", Some(&a.nom)).await;
        notification::creer_notification(&pool, a.cree_par, "coffre_acces", &format!("Le code donné à {} vient de servir pour la première fois.", a.nom), Some("/codi-moi/coffre")).await;
    }
    Ok(ok(a.json()))
}

/// Ce que l'invité voit : jamais un document « Moi seul », ni en attente.
const PARTAGE: &str = "d.coffre_id = $1 AND d.supprime_le IS NULL AND NOT d.en_attente AND d.acces = 'famille'
    AND ($2::uuid IS NULL OR d.id = $2) AND ($3::uuid IS NULL OR d.personne_id = $3)";

pub async fn documents_invite(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let a = acces_de(&pool, uid, id.into_inner()).await?;
    let docs: Vec<DocumentCoffre> =
        sqlx::query_as(&format!("SELECT {COLONNES_DOCUMENT} FROM coffre.document d {JOINTURES_DOCUMENT} WHERE {PARTAGE} ORDER BY d.annee NULLS LAST, d.created_at DESC"))
            .bind(a.coffre_id)
            .bind(a.document_id)
            .bind(a.personne_id)
            .fetch_all(pool.get_ref())
            .await?;
    Ok(ok(json!({ "acces": a.json(), "documents": docs })))
}

pub async fn fichier_invite(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let (id, doc) = chemin.into_inner();
    let a = acces_de(&pool, uid, id).await?;
    let permis: bool = sqlx::query_scalar(&format!("SELECT EXISTS(SELECT 1 FROM coffre.document d WHERE {PARTAGE} AND d.id = $4)"))
        .bind(a.coffre_id)
        .bind(a.document_id)
        .bind(a.personne_id)
        .bind(doc)
        .fetch_one(pool.get_ref())
        .await?;
    if !permis {
        return Err(ApiErreur::NonTrouve("Document introuvable.".into()));
    }
    servir(&pool, a.coffre_id, doc, uid).await
}

pub async fn deposer_invite(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_connecte(&pool, &req).await?;
    let a = acces_de(&pool, uid, id.into_inner()).await?;
    if a.droit != "ajouter" {
        return Err(ApiErreur::AccesInterdit("Cet accès permet de voir, pas d’ajouter.".into()));
    }
    let en_attente: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM coffre.document WHERE coffre_id = $1 AND en_attente AND depose_par = $2 AND supprime_le IS NULL")
        .bind(a.coffre_id)
        .bind(uid)
        .fetch_one(pool.get_ref())
        .await?;
    if en_attente >= 20 {
        return Err(ApiErreur::LimiteAtteinte("Vingt photos attendent déjà la famille.".into()));
    }
    let doc = deposer_dans(&pool, a.coffre_id, uid, payload, true).await?;
    notification::creer_notification(&pool, a.cree_par, "coffre_acces", &format!("{} propose un document pour votre coffre. À vous de le ranger.", a.nom), Some("/codi-moi/coffre")).await;
    Ok(ok(json!({ "id": doc })))
}

// ── Corbeille, propositions ─────────────────────────────────────────────────

pub async fn corbeille(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = id.into_inner();
    let r = exiger(&pool, id, uid, Role::Contributeur).await?;
    let l: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', id, 'titre', titre, 'supprime_le', supprime_le, 'efface_le', supprime_le + make_interval(days => $4)) ORDER BY supprime_le DESC), '[]')
           FROM coffre.document WHERE coffre_id = $1 AND supprime_le IS NOT NULL AND (depose_par = $2 OR ($3 AND acces = 'famille'))",
    )
    .bind(id)
    .bind(uid)
    .bind(r == Role::Proprietaire)
    .bind(CORBEILLE_JOURS)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(l))
}

pub async fn reprendre(req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<(Uuid, Uuid, String)>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (id, doc, quoi) = chemin.into_inner();
    let accepter = quoi == "accepter";
    let r = exiger(&pool, id, uid, if accepter { Role::Proprietaire } else { Role::Contributeur }).await?;
    let sql = if accepter {
        "UPDATE coffre.document SET en_attente = FALSE WHERE id = $1 AND coffre_id = $2 AND en_attente AND supprime_le IS NULL AND ($3 OR depose_par = $4) RETURNING titre"
    } else {
        "UPDATE coffre.document SET supprime_le = NULL WHERE id = $1 AND coffre_id = $2 AND supprime_le IS NOT NULL AND (depose_par = $4 OR ($3 AND acces = 'famille')) RETURNING titre"
    };
    let titre: Option<String> = sqlx::query_scalar(sql).bind(doc).bind(id).bind(r == Role::Proprietaire).bind(uid).fetch_optional(pool.get_ref()).await?;
    let titre = titre.ok_or_else(|| ApiErreur::NonTrouve("Document introuvable.".into()))?;
    noter(&pool, id, Some(doc), uid, if accepter { "depot" } else { "restauration" }, Some(&titre)).await;
    Ok(ok(json!({})))
}

/// Toutes les six heures : la corbeille de plus de 30 jours est effacée du disque.
pub fn demarrer_purge(pool: PgPool) {
    tokio::spawn(async move {
        let mut t = tokio::time::interval(std::time::Duration::from_secs(6 * 3600));
        loop {
            t.tick().await;
            match sqlx::query_as::<_, (Uuid, Uuid)>("DELETE FROM coffre.document WHERE supprime_le < NOW() - make_interval(days => $1) RETURNING coffre_id, id")
                .bind(CORBEILLE_JOURS)
                .fetch_all(&pool)
                .await
            {
                Ok(l) => l.into_iter().for_each(|(c, d)| chiffrement::effacer(c, d)),
                Err(e) => log::error!("Purge de la corbeille du coffre : {e}"),
            }
            let _ = sqlx::query("DELETE FROM coffre.essai_code WHERE created_at < NOW() - INTERVAL '1 day'").execute(&pool).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_trop_simples_refuses() {
        for c in ["000000", "123456", "654321", "12345", "12a456"] {
            assert!(code_solide(c).is_err(), "{c}");
        }
        assert!(code_solide("402917").is_ok());
    }

    #[test]
    fn empreinte_ignore_la_mise_en_forme() {
        assert_eq!(empreinte_code("abcd-2345"), empreinte_code("ABCD2345"));
        assert_ne!(empreinte_code("ABCD2345"), empreinte_code("ABCD2346"));
    }
}
