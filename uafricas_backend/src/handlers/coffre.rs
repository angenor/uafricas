//! Coffre-fort familial (migration 59, demande d'Issa du 2026-12-03).
//!
//! Un membre crée un coffre et y invite des proches parmi ses amis : lecteur
//! (consulte) ou contributeur (consulte et dépose). Rien n'y est jamais public :
//! un coffre dont on n'est pas membre répond « introuvable », sans dire qu'il
//! existe. Chaque consultation, dépôt ou retrait est noté au journal, que le
//! propriétaire relit. Les fichiers sont chiffrés (`services::coffre`).

use std::collections::HashMap;

use actix_multipart::Multipart;
use actix_web::http::header;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::models::coffre::*;
use crate::services::coffre as chiffrement;
use crate::ApiResponse;

const RAYONS: [&str; 3] = ["photo", "histoire", "papier"];

/// Coffres qu'un membre peut créer.
const COFFRES_MAX: i64 = 5;
/// Membres d'un coffre, propriétaire compris.
const MEMBRES_MAX: i64 = 20;

pub(super) fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Coffre introuvable.".into())
}

/// Le membre connecté, à condition que son compte soit actif : un jeton encore
/// valide d'un compte suspendu n'ouvre pas un coffre.
///
/// S'il a posé un code à 6 chiffres, il l'a aussi entré (migration 103).
pub(super) async fn membre_actif(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = membre_connecte(pool, req).await?;
    super::coffre_acces::verrou(pool, req, uid).await?;
    Ok(uid)
}

pub(super) async fn membre_connecte(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let uid = extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".into()))?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL AND etat = 'actif')",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte inactif.".into()));
    }
    Ok(uid)
}

#[derive(PartialEq, PartialOrd, Clone, Copy)]
pub(super) enum Role {
    Lecteur,
    Contributeur,
    Proprietaire,
}

impl Role {
    fn depuis(s: &str) -> Option<Role> {
        match s {
            "lecteur" => Some(Role::Lecteur),
            "contributeur" => Some(Role::Contributeur),
            "proprietaire" => Some(Role::Proprietaire),
            _ => None,
        }
    }
}

/// Rôle de `uid` dans le coffre ; « introuvable » s'il n'en est pas membre.
async fn role(pool: &PgPool, coffre_id: Uuid, uid: Uuid) -> Result<Role, ApiErreur> {
    let r: Option<String> = sqlx::query_scalar(
        "SELECT role FROM coffre.membre WHERE coffre_id = $1 AND utilisateur_id = $2",
    )
    .bind(coffre_id)
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    r.as_deref().and_then(Role::depuis).ok_or_else(introuvable)
}

pub(super) async fn exiger(pool: &PgPool, coffre_id: Uuid, uid: Uuid, minimum: Role) -> Result<Role, ApiErreur> {
    let r = role(pool, coffre_id, uid).await?;
    if r < minimum {
        return Err(ApiErreur::AccesInterdit(match minimum {
            Role::Proprietaire => "Seul le propriétaire du coffre peut le faire.".into(),
            _ => "Votre rôle dans ce coffre ne le permet pas.".into(),
        }));
    }
    Ok(r)
}

pub(super) async fn noter(
    pool: &PgPool,
    coffre_id: Uuid,
    document_id: Option<Uuid>,
    uid: Uuid,
    action: &str,
    detail: Option<&str>,
) {
    let detail = detail.map(|d| d.chars().take(255).collect::<String>());
    if let Err(e) = sqlx::query(
        "INSERT INTO coffre.journal (coffre_id, document_id, utilisateur_id, action, detail) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(coffre_id)
    .bind(document_id)
    .bind(uid)
    .bind(action)
    .bind(detail)
    .execute(pool)
    .await
    {
        log::error!("Journal du coffre : {e}");
    }
}

fn texte_propre(s: Option<&str>, max: usize) -> Option<String> {
    s.map(str::trim).filter(|t| !t.is_empty()).map(|t| t.chars().take(max).collect())
}

const COLONNES_RESUME: &str = "c.id, c.nom, c.description, m.role,
    TRIM(CONCAT(p.prenom, ' ', p.nom)) AS proprietaire_nom,
    (SELECT COUNT(*) FROM coffre.document d WHERE d.coffre_id = c.id AND d.supprime_le IS NULL AND NOT d.en_attente AND (d.acces = 'famille' OR d.depose_par = m.utilisateur_id)) AS nombre_documents,
    (SELECT COALESCE(SUM(d.taille), 0)::BIGINT FROM coffre.document d WHERE d.coffre_id = c.id) AS octets_utilises,
    (SELECT COUNT(*) FROM coffre.membre mm WHERE mm.coffre_id = c.id) AS nombre_membres,
    c.created_at";

// ─── Coffres ─────────────────────────────────────────────────────────────────

/// GET /api/coffres : les coffres dont je suis membre.
pub async fn mes_coffres(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let coffres: Vec<CoffreResume> = sqlx::query_as(&format!(
        "SELECT {COLONNES_RESUME}
         FROM coffre.membre m
         JOIN coffre.coffre c ON c.id = m.coffre_id
         JOIN iam.utilisateur p ON p.id = c.proprietaire_id
         WHERE m.utilisateur_id = $1
         ORDER BY (m.role = 'proprietaire') DESC, c.created_at DESC"
    ))
    .bind(uid)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "coffres": coffres, "actif": chiffrement::actif() })))
}

/// POST /api/coffres
pub async fn creer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    corps: web::Json<CreerCoffre>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    if !chiffrement::actif() {
        return Err(ApiErreur::Validation("Le coffre-fort n'est pas activé sur ce serveur.".into()));
    }
    let nom = texte_propre(Some(&corps.nom), 120).ok_or_else(|| ApiErreur::Validation("Donnez un nom au coffre.".into()))?;
    let description = texte_propre(corps.description.as_deref(), 1000);
    let deja: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM coffre.coffre WHERE proprietaire_id = $1")
        .bind(uid)
        .fetch_one(pool.get_ref())
        .await?;
    if deja >= COFFRES_MAX {
        return Err(ApiErreur::Validation(format!("{COFFRES_MAX} coffres au plus par membre.")));
    }
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO coffre.coffre (nom, description, proprietaire_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&nom)
    .bind(&description)
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO coffre.membre (coffre_id, utilisateur_id, role, ajoute_par) VALUES ($1, $2, 'proprietaire', $2)")
        .bind(id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    crate::services::audit::log_action(pool.get_ref(), Some(uid), "coffre_cree", "coffre", "coffre", Some(id), None, None, None, None).await;
    Ok(ok(serde_json::json!({ "id": id })))
}

/// GET /api/coffres/{id}
pub async fn detail(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    role(&pool, id, uid).await?;
    let coffre: CoffreResume = sqlx::query_as(&format!(
        "SELECT {COLONNES_RESUME}
         FROM coffre.membre m
         JOIN coffre.coffre c ON c.id = m.coffre_id
         JOIN iam.utilisateur p ON p.id = c.proprietaire_id
         WHERE m.coffre_id = $1 AND m.utilisateur_id = $2"
    ))
    .bind(id)
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    let membres: Vec<MembreCoffre> = sqlx::query_as(
        "SELECT m.utilisateur_id, u.prenom, u.nom, u.photo_url, m.role, m.created_at
         FROM coffre.membre m JOIN iam.utilisateur u ON u.id = m.utilisateur_id
         WHERE m.coffre_id = $1
         ORDER BY (m.role = 'proprietaire') DESC, m.created_at",
    )
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(CoffreDetail { coffre, quota_octets: chiffrement::QUOTA_COFFRE, membres }))
}

/// PATCH /api/coffres/{id} : nom et description (propriétaire).
pub async fn modifier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<CreerCoffre>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    let nom = texte_propre(Some(&corps.nom), 120).ok_or_else(|| ApiErreur::Validation("Donnez un nom au coffre.".into()))?;
    sqlx::query("UPDATE coffre.coffre SET nom = $2, description = $3, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(&nom)
        .bind(texte_propre(corps.description.as_deref(), 1000))
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "id": id })))
}

/// DELETE /api/coffres/{id} : le coffre, ses documents et leurs fichiers.
pub async fn supprimer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    sqlx::query("DELETE FROM coffre.coffre WHERE id = $1").bind(id).execute(pool.get_ref()).await?;
    chiffrement::effacer_coffre(id);
    crate::services::audit::log_action(pool.get_ref(), Some(uid), "coffre_supprime", "coffre", "coffre", Some(id), None, None, None, None).await;
    Ok(ok(serde_json::json!({ "id": id })))
}

// ─── Documents ───────────────────────────────────────────────────────────────

pub(super) const COLONNES_DOCUMENT: &str = "d.id, d.coffre_id, d.titre, d.description, d.annee, d.nom_original, d.type_mime, d.taille,
    d.personne_id, TRIM(CONCAT(pe.prenoms, ' ', pe.nom)) AS personne_nom,
    d.depose_par, TRIM(CONCAT(u.prenom, ' ', u.nom)) AS depose_par_nom, d.created_at, d.acces, d.rayon, d.en_attente";

pub(super) const JOINTURES_DOCUMENT: &str = "LEFT JOIN arbre_genealogique.personnes pe ON pe.id = d.personne_id AND pe.deleted_at IS NULL
    LEFT JOIN iam.utilisateur u ON u.id = d.depose_par";

/// GET /api/coffres/{id}/documents
pub async fn documents(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    let r = role(&pool, id, uid).await?;
    let docs: Vec<DocumentCoffre> = sqlx::query_as(&format!(
        "SELECT {COLONNES_DOCUMENT} FROM coffre.document d {JOINTURES_DOCUMENT}
         WHERE d.coffre_id = $1 AND d.supprime_le IS NULL AND (d.acces = 'famille' OR d.depose_par = $2) AND (NOT d.en_attente OR $3)
         ORDER BY d.created_at DESC"
    ))
    .bind(id)
    .bind(uid)
    .bind(r == Role::Proprietaire)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(docs))
}

/// Personnes des arbres que `uid` possède ou sur lesquels il collabore.
const PERSONNES_ACCESSIBLES: &str = "SELECT DISTINCT p.id, p.nom, p.prenoms, p.naissance_annee
    FROM arbre_genealogique.personnes p
    JOIN arbre_genealogique.rattachements r ON r.personne_id = p.id AND r.deleted_at IS NULL
    JOIN arbre_genealogique.arbres a ON a.id = r.arbre_id AND a.deleted_at IS NULL
    WHERE p.deleted_at IS NULL
      AND (a.utilisateur_id = $1
           OR EXISTS (SELECT 1 FROM arbre_genealogique.collaborateurs c WHERE c.arbre_id = a.id AND c.utilisateur_id = $1))";

async fn personne_accessible(pool: &PgPool, uid: Uuid, personne_id: Uuid) -> Result<(), ApiErreur> {
    let ok: bool = sqlx::query_scalar(&format!("SELECT EXISTS ({PERSONNES_ACCESSIBLES} AND p.id = $2)"))
        .bind(uid)
        .bind(personne_id)
        .fetch_one(pool)
        .await?;
    if ok { Ok(()) } else { Err(ApiErreur::Validation("Cette personne n'est pas dans un de vos arbres.".into())) }
}

/// GET /api/coffres/personnes : les personnes auxquelles je peux rattacher un document.
pub async fn personnes_rattachables(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let personnes: Vec<PersonneRattachable> = sqlx::query_as(&format!("{PERSONNES_ACCESSIBLES} ORDER BY p.nom, p.prenoms LIMIT 500"))
        .bind(uid)
        .fetch_all(pool.get_ref())
        .await?;
    Ok(ok(personnes))
}

/// GET /api/coffres/personnes/{personne_id}/documents : pour l'arbre, les
/// documents rattachés à cette personne, dans les seuls coffres dont je suis membre.
pub async fn documents_personne(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let docs: Vec<DocumentCoffre> = sqlx::query_as(&format!(
        "SELECT {COLONNES_DOCUMENT} FROM coffre.document d {JOINTURES_DOCUMENT}
         JOIN coffre.membre m ON m.coffre_id = d.coffre_id AND m.utilisateur_id = $2
         WHERE d.personne_id = $1 AND d.supprime_le IS NULL AND NOT d.en_attente AND (d.acces = 'famille' OR d.depose_par = m.utilisateur_id) ORDER BY d.annee NULLS LAST, d.created_at DESC"
    ))
    .bind(chemin.into_inner())
    .bind(uid)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(docs))
}

struct Formulaire {
    textes: HashMap<String, String>,
    fichier: Option<(Vec<u8>, Option<String>)>,
}

/// Lit le formulaire de dépôt : textes courts et un seul fichier de 25 Mo au plus.
async fn lire_depot(mut payload: Multipart) -> Result<Formulaire, ApiErreur> {
    let mut f = Formulaire { textes: HashMap::new(), fichier: None };
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
        let cd = champ.content_disposition().cloned();
        let nom = cd.as_ref().and_then(|c| c.get_name().map(str::to_string)).unwrap_or_default();
        let nom_fichier = cd.as_ref().and_then(|c| c.get_filename().map(str::to_string));
        let est_fichier = nom_fichier.is_some();
        let limite = if est_fichier { chiffrement::TAILLE_MAX_FICHIER } else { 4000 };
        let mut octets = Vec::new();
        while let Some(morceau) = champ.next().await {
            let data = morceau.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
            if octets.len() + data.len() > limite {
                return Err(ApiErreur::Validation(if est_fichier {
                    "Fichier trop volumineux : 25 Mo au plus.".into()
                } else {
                    format!("Champ « {nom} » trop long.")
                }));
            }
            octets.extend_from_slice(&data);
        }
        if est_fichier {
            if nom == "fichier" && f.fichier.is_none() && !octets.is_empty() {
                f.fichier = Some((octets, nom_fichier));
            }
        } else if let Ok(t) = String::from_utf8(octets) {
            f.textes.insert(nom, t);
        }
    }
    Ok(f)
}

/// POST /api/coffres/{id}/documents (multipart : fichier, titre, description, annee, personne_id)
pub async fn deposer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let coffre_id = chemin.into_inner();
    exiger(&pool, coffre_id, uid, Role::Contributeur).await?;
    let document_id = deposer_dans(&pool, coffre_id, uid, payload, false).await?;
    Ok(ok(serde_json::json!({ "id": document_id })))
}

/// Dépôt d'un membre du coffre, ou proposition d'un proche invité par code
/// (`propose`) : elle attend alors l'accord du propriétaire.
pub(super) async fn deposer_dans(pool: &PgPool, coffre_id: Uuid, uid: Uuid, payload: Multipart, propose: bool) -> Result<Uuid, ApiErreur> {
    let f = lire_depot(payload).await?;
    let (octets, nom_original) = f.fichier.ok_or_else(|| ApiErreur::Validation("Joignez un fichier.".into()))?;
    let type_mime = chiffrement::type_reconnu(&octets)
        .ok_or_else(|| ApiErreur::Validation("Formats acceptés : PDF, JPEG, PNG ou WebP.".into()))?;
    let acces = if !propose && f.textes.get("acces").is_some_and(|a| a == "moi") { "moi" } else { "famille" };
    let rayon = f.textes.get("rayon").map(String::as_str).filter(|r| RAYONS.contains(r)).unwrap_or(if type_mime == "application/pdf" { "papier" } else { "photo" });
    let titre = texte_propre(f.textes.get("titre").map(String::as_str), 200)
        .ok_or_else(|| ApiErreur::Validation("Donnez un titre au document.".into()))?;
    let description = texte_propre(f.textes.get("description").map(String::as_str), 2000);
    let annee: Option<i16> = match texte_propre(f.textes.get("annee").map(String::as_str), 6) {
        Some(a) => Some(a.parse().ok().filter(|v| (1000..=2100).contains(v))
            .ok_or_else(|| ApiErreur::Validation("Année invalide.".into()))?),
        None => None,
    };
    let personne_id: Option<Uuid> = match texte_propre(f.textes.get("personne_id").map(String::as_str), 40) {
        Some(p) => Some(Uuid::parse_str(&p).map_err(|_| ApiErreur::Validation("Personne invalide.".into()))?),
        None => None,
    };
    let personne_id = personne_id.filter(|_| !propose);
    if let Some(p) = personne_id {
        personne_accessible(pool, uid, p).await?;
    }
    let nom_original = nom_original.map(|n| sanitize_filename::sanitize(n).chars().take(255).collect::<String>());

    let document_id = Uuid::new_v4();
    let empreinte = chiffrement::empreinte(&octets);
    let taille = octets.len() as i64;

    // Le quota se vérifie sous le verrou du coffre : deux dépôts simultanés ne le dépassent pas.
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT id FROM coffre.coffre WHERE id = $1 FOR UPDATE")
        .bind(coffre_id)
        .execute(&mut *tx)
        .await?;
    let utilise: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(taille), 0)::BIGINT FROM coffre.document WHERE coffre_id = $1")
        .bind(coffre_id)
        .fetch_one(&mut *tx)
        .await?;
    if utilise + taille > chiffrement::QUOTA_COFFRE {
        return Err(ApiErreur::Validation("Le coffre est plein : 500 Mo au plus.".into()));
    }
    let cle_chiffree = chiffrement::deposer(coffre_id, document_id, &octets)?;
    let insere = sqlx::query(
        "INSERT INTO coffre.document (id, coffre_id, titre, description, annee, nom_original, type_mime, taille, cle_chiffree, empreinte, personne_id, depose_par, acces, rayon, en_attente)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(document_id)
    .bind(coffre_id)
    .bind(&titre)
    .bind(&description)
    .bind(annee)
    .bind(&nom_original)
    .bind(type_mime)
    .bind(taille)
    .bind(&cle_chiffree)
    .bind(&empreinte)
    .bind(personne_id)
    .bind(uid)
    .bind(acces)
    .bind(rayon)
    .bind(propose)
    .execute(&mut *tx)
    .await;
    if let Err(e) = insere {
        chiffrement::effacer(coffre_id, document_id);
        return Err(e.into());
    }
    if let Err(e) = tx.commit().await {
        chiffrement::effacer(coffre_id, document_id);
        return Err(e.into());
    }
    noter(pool, coffre_id, Some(document_id), uid, "depot", Some(&titre)).await;
    Ok(document_id)
}

#[derive(sqlx::FromRow)]
struct DocumentChiffre {
    titre: String,
    type_mime: String,
    nom_original: Option<String>,
    cle_chiffree: Vec<u8>,
    empreinte: String,
    depose_par: Uuid,
}

async fn document_du_coffre(pool: &PgPool, coffre_id: Uuid, document_id: Uuid, uid: Uuid) -> Result<DocumentChiffre, ApiErreur> {
    sqlx::query_as(
        "SELECT titre, type_mime, nom_original, cle_chiffree, empreinte, depose_par
         FROM coffre.document WHERE id = $1 AND coffre_id = $2 AND supprime_le IS NULL AND (acces = 'famille' OR depose_par = $3)",
    )
    .bind(document_id)
    .bind(coffre_id)
    .bind(uid)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Document introuvable.".into()))
}

/// GET /api/coffres/{id}/documents/{doc}/fichier : le fichier déchiffré.
/// Jamais mis en cache, toujours en pièce jointe : le site l'affiche depuis un
/// objet local, aucune adresse ne permet de le rouvrir sans être membre.
pub async fn fichier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (coffre_id, document_id) = chemin.into_inner();
    let r = role(&pool, coffre_id, uid).await?;
    let attend: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM coffre.document WHERE id = $1 AND en_attente)").bind(document_id).fetch_one(pool.get_ref()).await?;
    if attend && r != Role::Proprietaire {
        return Err(ApiErreur::NonTrouve("Document introuvable.".into()));
    }
    servir(&pool, coffre_id, document_id, uid).await
}

/// Le droit de lire est déjà vérifié par l'appelant.
pub(super) async fn servir(pool: &PgPool, coffre_id: Uuid, document_id: Uuid, uid: Uuid) -> Result<HttpResponse, ApiErreur> {
    let doc = document_du_coffre(pool, coffre_id, document_id, uid).await?;
    let clair = chiffrement::lire(coffre_id, document_id, &doc.cle_chiffree, &doc.empreinte)?;
    // Une consultation par membre et par document toutes les 10 minutes suffit au journal.
    let _ = sqlx::query(
        "INSERT INTO coffre.journal (coffre_id, document_id, utilisateur_id, action, detail)
         SELECT $1, $2, $3, 'consultation', LEFT($4, 255)
         WHERE NOT EXISTS (SELECT 1 FROM coffre.journal WHERE document_id = $2 AND utilisateur_id = $3
                           AND action = 'consultation' AND created_at > NOW() - INTERVAL '10 minutes')",
    )
    .bind(coffre_id)
    .bind(document_id)
    .bind(uid)
    .bind(&doc.titre)
    .execute(pool)
    .await;
    let nom = doc.nom_original.unwrap_or_else(|| "document".into()).replace(['"', '\\'], "");
    Ok(HttpResponse::Ok()
        .content_type(doc.type_mime)
        .insert_header((header::CACHE_CONTROL, "private, no-store"))
        .insert_header(("X-Content-Type-Options", "nosniff"))
        .insert_header(("Content-Security-Policy", "default-src 'none'; sandbox"))
        .insert_header((header::CONTENT_DISPOSITION, format!("attachment; filename=\"{nom}\"")))
        .body(clair))
}

/// PATCH /api/coffres/{id}/documents/{doc} : titre, description, année, personne.
/// Le déposant ou le propriétaire.
pub async fn modifier_document(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<ModifierDocument>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (coffre_id, document_id) = chemin.into_inner();
    let r = exiger(&pool, coffre_id, uid, Role::Contributeur).await?;
    let doc = document_du_coffre(&pool, coffre_id, document_id, uid).await?;
    if r != Role::Proprietaire && doc.depose_par != uid {
        return Err(ApiErreur::AccesInterdit("Seul le déposant ou le propriétaire peut le modifier.".into()));
    }
    if let Some(p) = corps.personne_id {
        personne_accessible(&pool, uid, p).await?;
    }
    if corps.acces.as_deref().is_some_and(|a| !["moi", "famille"].contains(&a) || doc.depose_par != uid) {
        return Err(ApiErreur::AccesInterdit("Seule la personne qui l'a déposé choisit qui le voit.".into()));
    }
    if corps.rayon.as_deref().is_some_and(|r| !RAYONS.contains(&r)) {
        return Err(ApiErreur::Validation("Rayon inconnu.".into()));
    }
    if let Some(a) = corps.annee {
        if !(1000..=2100).contains(&a) {
            return Err(ApiErreur::Validation("Année invalide.".into()));
        }
    }
    let titre = match &corps.titre {
        Some(t) => Some(texte_propre(Some(t), 200).ok_or_else(|| ApiErreur::Validation("Le titre ne peut pas être vide.".into()))?),
        None => None,
    };
    sqlx::query(
        "UPDATE coffre.document SET
            titre = COALESCE($3, titre),
            description = CASE WHEN $4::BOOLEAN THEN $5 ELSE description END,
            annee = COALESCE($6, annee),
            personne_id = CASE WHEN $7::BOOLEAN THEN NULL ELSE COALESCE($8, personne_id) END,
            acces = COALESCE($9, acces), rayon = COALESCE($10, rayon)
         WHERE id = $1 AND coffre_id = $2",
    )
    .bind(document_id)
    .bind(coffre_id)
    .bind(&titre)
    .bind(corps.description.is_some())
    .bind(texte_propre(corps.description.as_deref(), 2000))
    .bind(corps.annee)
    .bind(corps.detacher_personne)
    .bind(corps.personne_id)
    .bind(&corps.acces)
    .bind(&corps.rayon)
    .execute(pool.get_ref())
    .await?;
    noter(&pool, coffre_id, Some(document_id), uid, "modification", Some(titre.as_deref().unwrap_or(&doc.titre))).await;
    Ok(ok(serde_json::json!({ "id": document_id })))
}

/// DELETE /api/coffres/{id}/documents/{doc} : le déposant ou le propriétaire.
/// Trente jours en corbeille, puis le fichier chiffré est effacé du disque.
pub async fn supprimer_document(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (coffre_id, document_id) = chemin.into_inner();
    let r = exiger(&pool, coffre_id, uid, Role::Contributeur).await?;
    let doc = document_du_coffre(&pool, coffre_id, document_id, uid).await?;
    if r != Role::Proprietaire && doc.depose_par != uid {
        return Err(ApiErreur::AccesInterdit("Seul le déposant ou le propriétaire peut le retirer.".into()));
    }
    sqlx::query("UPDATE coffre.document SET supprime_le = NOW() WHERE id = $1").bind(document_id).execute(pool.get_ref()).await?;
    noter(&pool, coffre_id, None, uid, "suppression", Some(&doc.titre)).await;
    Ok(ok(serde_json::json!({ "id": document_id })))
}

// ─── Membres ─────────────────────────────────────────────────────────────────

/// GET /api/coffres/{id}/amis : mes amis pas encore membres (propriétaire).
pub async fn amis_invitables(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    let amis: Vec<AmiInvitable> = sqlx::query_as(
        "SELECT u.id AS utilisateur_id, u.prenom, u.nom, u.photo_url
         FROM social.amitie a
         JOIN iam.utilisateur u ON u.id = CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END
         WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1)
           AND u.deleted_at IS NULL AND u.etat = 'actif'
           AND NOT EXISTS (SELECT 1 FROM coffre.membre m WHERE m.coffre_id = $2 AND m.utilisateur_id = u.id)
         ORDER BY u.prenom, u.nom",
    )
    .bind(uid)
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(amis))
}

fn role_invitable(r: &str) -> Result<&'static str, ApiErreur> {
    match r {
        "lecteur" => Ok("lecteur"),
        "contributeur" => Ok("contributeur"),
        _ => Err(ApiErreur::Validation("Rôle : lecteur ou contributeur.".into())),
    }
}

/// POST /api/coffres/{id}/membres : inviter un ami (propriétaire).
pub async fn inviter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<InviterMembre>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    let role_choisi = role_invitable(&corps.role)?;
    let invite = corps.utilisateur_id;
    let ami: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM social.amitie a JOIN iam.utilisateur u ON u.id = $2
                        WHERE u.deleted_at IS NULL AND u.etat = 'actif'
                          AND ((a.utilisateur_a_id = $1 AND a.utilisateur_b_id = $2)
                            OR (a.utilisateur_a_id = $2 AND a.utilisateur_b_id = $1)))",
    )
    .bind(uid)
    .bind(invite)
    .fetch_one(pool.get_ref())
    .await?;
    if !ami {
        return Err(ApiErreur::Validation("On n'invite dans un coffre que ses amis.".into()));
    }
    let nombre: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM coffre.membre WHERE coffre_id = $1")
        .bind(id)
        .fetch_one(pool.get_ref())
        .await?;
    if nombre >= MEMBRES_MAX {
        return Err(ApiErreur::Validation(format!("{MEMBRES_MAX} membres au plus par coffre.")));
    }
    let ajoute = sqlx::query(
        "INSERT INTO coffre.membre (coffre_id, utilisateur_id, role, ajoute_par) VALUES ($1, $2, $3, $4)
         ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(invite)
    .bind(role_choisi)
    .bind(uid)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if ajoute == 0 {
        return Err(ApiErreur::Conflit("Ce membre fait déjà partie du coffre.".into()));
    }
    let (nom_coffre, nom_invitant): (String, String) = sqlx::query_as(
        "SELECT c.nom, TRIM(CONCAT(u.prenom, ' ', u.nom)) FROM coffre.coffre c JOIN iam.utilisateur u ON u.id = $2 WHERE c.id = $1",
    )
    .bind(id)
    .bind(uid)
    .fetch_one(pool.get_ref())
    .await?;
    let _ = sqlx::query(
        "INSERT INTO arbre_genealogique.notifications (destinataire_id, type, message, lien_action) VALUES ($1, 'coffre_invitation', $2, $3)",
    )
    .bind(invite)
    .bind(format!("{nom_invitant} vous a ouvert son coffre familial « {nom_coffre} »."))
    .bind(format!("/codi-moi/coffre/{id}"))
    .execute(pool.get_ref())
    .await;
    noter(&pool, id, None, uid, "invitation", Some(&format!("{} ({role_choisi})", nom_membre(&pool, invite).await))).await;
    crate::services::audit::log_action(pool.get_ref(), Some(uid), "coffre_membre_ajoute", "coffre", "membre", Some(id), None, Some(serde_json::json!({ "utilisateur_id": invite, "role": role_choisi })), None, None).await;
    Ok(ok(serde_json::json!({ "utilisateur_id": invite, "role": role_choisi })))
}

async fn nom_membre(pool: &PgPool, uid: Uuid) -> String {
    sqlx::query_scalar("SELECT TRIM(CONCAT(prenom, ' ', nom)) FROM iam.utilisateur WHERE id = $1")
        .bind(uid)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// PATCH /api/coffres/{id}/membres/{uid} : changer le rôle (propriétaire).
pub async fn changer_role(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<ChangerRole>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (id, cible) = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    let nouveau = role_invitable(&corps.role)?;
    let n = sqlx::query("UPDATE coffre.membre SET role = $3 WHERE coffre_id = $1 AND utilisateur_id = $2 AND role <> 'proprietaire'")
        .bind(id)
        .bind(cible)
        .bind(nouveau)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Membre introuvable.".into()));
    }
    noter(&pool, id, None, uid, "role", Some(&format!("{} ({nouveau})", nom_membre(&pool, cible).await))).await;
    Ok(ok(serde_json::json!({ "utilisateur_id": cible, "role": nouveau })))
}

/// DELETE /api/coffres/{id}/membres/{uid} : le propriétaire retire un membre,
/// ou un membre quitte le coffre. Le propriétaire ne se retire pas : il
/// supprime le coffre.
pub async fn retirer_membre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let (id, cible) = chemin.into_inner();
    let r = role(&pool, id, uid).await?;
    if cible != uid && r != Role::Proprietaire {
        return Err(ApiErreur::AccesInterdit("Seul le propriétaire du coffre peut le faire.".into()));
    }
    let nom = nom_membre(&pool, cible).await;
    let n = sqlx::query("DELETE FROM coffre.membre WHERE coffre_id = $1 AND utilisateur_id = $2 AND role <> 'proprietaire'")
        .bind(id)
        .bind(cible)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Validation("Le propriétaire ne quitte pas son coffre : il peut le supprimer.".into()));
    }
    noter(&pool, id, None, uid, if cible == uid { "depart" } else { "retrait" }, Some(&nom)).await;
    crate::services::audit::log_action(pool.get_ref(), Some(uid), "coffre_membre_retire", "coffre", "membre", Some(id), Some(serde_json::json!({ "utilisateur_id": cible })), None, None, None).await;
    Ok(ok(serde_json::json!({ "utilisateur_id": cible })))
}

/// GET /api/coffres/{id}/journal : les 200 dernières entrées (propriétaire).
pub async fn journal(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(&pool, &req).await?;
    let id = chemin.into_inner();
    exiger(&pool, id, uid, Role::Proprietaire).await?;
    let entrees: Vec<EntreeJournal> = sqlx::query_as(
        "SELECT j.id, j.action, j.detail, j.utilisateur_id, TRIM(CONCAT(u.prenom, ' ', u.nom)) AS utilisateur_nom, j.created_at
         FROM coffre.journal j LEFT JOIN iam.utilisateur u ON u.id = j.utilisateur_id
         WHERE j.coffre_id = $1 ORDER BY j.created_at DESC LIMIT 200",
    )
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(entrees))
}
