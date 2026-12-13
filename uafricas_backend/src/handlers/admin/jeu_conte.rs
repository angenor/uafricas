//! Back-office des Contes du terroir (feature 027, US3).
//!
//! Toute route exige `jeu.gerer`, sauf la relecture culturelle, qui exige
//! `conte.relire` (FR-036). Toute mutation est journalisée (FR-039).
//!
//! Toute écriture de CONTENU passe par `avant_ecriture_contenu` dans la même
//! transaction : refusée pendant la relecture, elle renvoie un conte approuvé
//! ou publié en relecture (FR-038). Si un chemin l'oubliait, l'empreinte de
//! relecture rattraperait l'oubli : un texte modifié n'est jamais servi.

use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use rand::seq::SliceRandom;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::admin::jeu_conte::*;
use crate::services::jeu_conte_relecture as relecture;
use crate::services::{audit, audio, image_validation};
use crate::{verifier_permission, ApiResponse};

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

async fn auditer(
    pool: &PgPool,
    req: &HttpRequest,
    admin_id: Uuid,
    action: &str,
    table: &str,
    record_id: Option<Uuid>,
    apres: Option<serde_json::Value>,
) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin_id), action, "jeu", table, record_id, None, apres, ip.as_deref(), ua.as_deref())
        .await;
}

/// Slug ASCII strict, conforme à `ck_conte_slug`.
fn vers_slug(texte: &str) -> String {
    let mut s = String::new();
    for c in texte.to_lowercase().chars() {
        let c = match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'ù' | 'û' | 'ü' => 'u',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ç' => 'c',
            'ɛ' => 'e',
            'ɔ' => 'o',
            autre => autre,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').to_string();
    if s.is_empty() { "conte".into() } else { s }
}

fn licence_valide(l: &Option<String>) -> Result<(), ApiErreur> {
    match l.as_deref() {
        None => Ok(()),
        Some(v) if LICENCES.contains(&v) => Ok(()),
        Some(_) => Err(ApiErreur::Validation(
            "Licence refusée : domaine public, CC0, CC BY, CC BY-SA ou cession de droits écrite seulement".into(),
        )),
    }
}

fn nettoyer(v: &Option<String>) -> Option<String> {
    v.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

async fn scene_du_conte(conn: &mut PgConnection, conte_id: Uuid, scene_id: Uuid) -> Result<(), ApiErreur> {
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.scene_conte WHERE id = $1 AND conte_id = $2 AND deleted_at IS NULL)",
    )
    .bind(scene_id)
    .bind(conte_id)
    .fetch_one(conn)
    .await?;
    if existe { Ok(()) } else { Err(ApiErreur::NonTrouve("Scène introuvable".into())) }
}

// ─── Lecture ─────────────────────────────────────────────────────────────────

const LISTE_SQL: &str = "
    SELECT c.id, c.slug, c.titre, c.peuple, c.etat, c.motif_retrait,
           (SELECT COUNT(*) FROM jeu.scene_conte s WHERE s.conte_id = c.id AND s.deleted_at IS NULL) AS nombre_scenes,
           jeu.conte_servable(c.id) AS servable,
           (c.etat IN ('approuve', 'publie') AND COALESCE(
               (SELECT r.empreinte FROM jeu.relecture_conte r
                 WHERE r.conte_id = c.id AND r.decision = 'approuve'
                 ORDER BY r.created_at DESC, r.id DESC LIMIT 1) <> jeu.empreinte_conte(c.id), TRUE)) AS a_relire,
           (SELECT COUNT(*) FROM jeu.signalement_conte sg WHERE sg.conte_id = c.id AND sg.traite_at IS NULL) AS signalements_ouverts,
           c.updated_at
      FROM jeu.conte c
     WHERE c.deleted_at IS NULL";

/// GET /api/admin/jeu/contes
pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, ConteAdminListe>(&format!("{LISTE_SQL} ORDER BY c.updated_at DESC"))
        .fetch_all(pool.get_ref())
        .await?;
    Ok(ok(liste))
}

async fn charger(conn: &mut PgConnection, id: Uuid) -> Result<ConteAdmin, ApiErreur> {
    let conte = sqlx::query_as::<_, ConteAdminRow>(&format!(
        "SELECT {CONTE_ADMIN_COLONNES} FROM jeu.conte c WHERE c.id = $1 AND c.deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))?;

    let pays = sqlx::query_as::<_, PaysAdmin>(
        "SELECT cp.pays_id, UPPER(p.code_iso2) AS iso, p.nom, cp.principal
           FROM jeu.conte_pays cp JOIN shared.pays p ON p.id = cp.pays_id
          WHERE cp.conte_id = $1 ORDER BY cp.principal DESC, p.nom",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;

    let lignes = sqlx::query_as::<_, SceneAdminRow>(&format!(
        "SELECT {SCENE_ADMIN_COLONNES} FROM jeu.scene_conte s
          WHERE s.conte_id = $1 AND s.deleted_at IS NULL ORDER BY s.ordre"
    ))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut scenes = Vec::new();
    for scene in lignes {
        let fragments = sqlx::query_as::<_, FragmentAdmin>(
            "SELECT moment, texte, texte_langue, audio_url, audio_langue_url, credit_voix, licence_voix
               FROM jeu.fragment_conte WHERE scene_id = $1 ORDER BY ordre",
        )
        .bind(scene.id)
        .fetch_all(&mut *conn)
        .await?;
        let personnages = sqlx::query_as::<_, PlacementAdmin>(
            "SELECT sp.personnage_id, pe.nom, pe.silhouette_url, pe.largeur, pe.hauteur,
                    sp.u, sp.v, sp.echelle, sp.miroir
               FROM jeu.scene_personnage sp JOIN jeu.personnage_conte pe ON pe.id = sp.personnage_id
              WHERE sp.scene_id = $1 ORDER BY sp.u",
        )
        .bind(scene.id)
        .fetch_all(&mut *conn)
        .await?;
        let pari = sqlx::query_as::<_, (String, Vec<String>, i16)>(
            "SELECT question, suites, bonne_suite FROM jeu.pari_conte WHERE scene_id = $1",
        )
        .bind(scene.id)
        .fetch_optional(&mut *conn)
        .await?
        .map(|(question, suites, vraie)| PariAdmin { question, suites, vraie });
        let details = sqlx::query_as::<_, DetailAdmin>(
            "SELECT libelle, indice, indice_renforce, explication, u, v, tolerance
               FROM jeu.detail_conte WHERE scene_id = $1 ORDER BY ordre, id",
        )
        .bind(scene.id)
        .fetch_all(&mut *conn)
        .await?;
        scenes.push(SceneAdmin { scene, fragments, personnages, pari, details });
    }

    let variantes_lignes: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT id, peuple, resume, source FROM jeu.variante_conte WHERE conte_id = $1 ORDER BY ordre, id",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let mut variantes = Vec::new();
    for (vid, peuple, resume, source) in variantes_lignes {
        let pays_ids: Vec<Uuid> = sqlx::query_scalar("SELECT pays_id FROM jeu.variante_pays WHERE variante_id = $1")
            .bind(vid)
            .fetch_all(&mut *conn)
            .await?;
        variantes.push(VarianteAdmin { peuple, resume, source, pays_ids });
    }

    let epreuves = sqlx::query_as::<_, EpreuveConte>(&format!(
        "SELECT ep.id, ep.origine, ep.forme, ep.etat, ep.enonce,
                ep.id IN (SELECT e.id {serv}) AS servable
           FROM jeu.epreuve ep
          WHERE (ep.type_source = 'conte' AND ep.source_id = $1)
             OR ep.id IN (SELECT ce.epreuve_id FROM jeu.conte_epreuve ce WHERE ce.conte_id = $1)
          ORDER BY ep.origine, ep.forme NULLS LAST, ep.created_at",
        serv = crate::services::jeu::SERVABLE_CONTE_SQL
    ))
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;

    let relectures = sqlx::query_as::<_, RelectureAdmin>(
        "SELECT id, relecteur_nom, qualite, decision, motif, empreinte, created_at
           FROM jeu.relecture_conte WHERE conte_id = $1 ORDER BY created_at DESC",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;

    let (servable, a_relire): (bool, bool) = sqlx::query_as(
        "SELECT jeu.conte_servable($1),
                ($2 IN ('approuve', 'publie') AND COALESCE(
                    (SELECT r.empreinte FROM jeu.relecture_conte r
                      WHERE r.conte_id = $1 AND r.decision = 'approuve'
                      ORDER BY r.created_at DESC, r.id DESC LIMIT 1) <> jeu.empreinte_conte($1), TRUE))",
    )
    .bind(id)
    .bind(&conte.etat)
    .fetch_one(&mut *conn)
    .await?;

    Ok(ConteAdmin { conte, pays, scenes, variantes, epreuves, relectures, servable, a_relire })
}

/// GET /api/admin/jeu/contes/{id}
pub async fn obtenir(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    if !admin.a_permission("jeu", "gerer") && !admin.a_permission("conte", "relire") {
        return Err(ApiErreur::AccesInterdit("Permission requise: gerer jeu".into()));
    }
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, chemin.into_inner()).await?))
}

// ─── Conte : création, champs, pays ──────────────────────────────────────────

/// POST /api/admin/jeu/contes
pub async fn creer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    corps: web::Json<CreerConte>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let titre = corps.titre.trim();
    if titre.is_empty() {
        return Err(ApiErreur::Validation("Le titre est obligatoire".into()));
    }
    let base = vers_slug(corps.slug.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(titre));
    let slug = crate::handlers::media_emission::slug_unique(pool.get_ref(), "jeu.conte", &base).await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO jeu.conte (slug, titre, cree_par) VALUES ($1, $2, $3) RETURNING id")
        .bind(&slug)
        .bind(titre)
        .bind(admin.id)
        .fetch_one(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_CREE", "conte", Some(id), Some(serde_json::json!({ "titre": titre, "slug": slug }))).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id, "slug": slug })), error: None }))
}

/// PUT /api/admin/jeu/contes/{id}
pub async fn modifier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<ModifierConte>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let c = corps.into_inner();
    if c.titre.trim().is_empty() {
        return Err(ApiErreur::Validation("Le titre est obligatoire".into()));
    }
    licence_valide(&c.licence_texte)?;
    if let Some(t) = c.type_source.as_deref() {
        if !["collecte_orale", "archive", "reecriture"].contains(&t) {
            return Err(ApiErreur::Validation("Type de source : collecte orale, archive ou réécriture".into()));
        }
    }
    if let Some(r) = c.region.as_deref() {
        if !["ouest", "centre", "est", "nord", "australe"].contains(&r) {
            return Err(ApiErreur::Validation("Région inconnue".into()));
        }
    }
    if !(1..=60).contains(&c.duree_minutes) {
        return Err(ApiErreur::Validation("Durée : de 1 à 60 minutes".into()));
    }
    let leurres: Vec<String> = c.morales_leurres.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if leurres.len() > 3 {
        return Err(ApiErreur::Validation("Trois fausses morales au plus".into()));
    }
    let slug = vers_slug(&c.slug);
    let pris: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM jeu.conte WHERE slug = $1 AND id <> $2 AND deleted_at IS NULL)")
        .bind(&slug)
        .bind(id)
        .fetch_one(pool.get_ref())
        .await?;
    if pris {
        return Err(ApiErreur::Conflit("Ce slug est déjà pris par un autre conte".into()));
    }

    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    sqlx::query(
        "UPDATE jeu.conte SET
            titre = $2, slug = $3, accroche = $4, duree_minutes = $5, couverture_url = $6, vignette_url = $7,
            morale = $8, morales_leurres = $9, proverbe_id = $10, peuple = $11, langue = $12, region = $13,
            type_source = $14, references_sources = $15, auteur_reecriture = $16, conteur = $17,
            collecteur = $18, date_collecte = $19, consentement_atteste = $20, licence_texte = $21,
            contexte_recit = $22, formule_ouverture = $23, formule_ouverture_langue = $24,
            formule_cloture = $25, formule_cloture_langue = $26, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(c.titre.trim())
    .bind(&slug)
    .bind(nettoyer(&c.accroche))
    .bind(c.duree_minutes)
    .bind(nettoyer(&c.couverture_url))
    .bind(nettoyer(&c.vignette_url).or_else(|| nettoyer(&c.couverture_url)))
    .bind(nettoyer(&c.morale))
    .bind(&leurres)
    .bind(c.proverbe_id)
    .bind(nettoyer(&c.peuple))
    .bind(nettoyer(&c.langue))
    .bind(&c.region)
    .bind(&c.type_source)
    .bind(nettoyer(&c.references_sources))
    .bind(nettoyer(&c.auteur_reecriture))
    .bind(nettoyer(&c.conteur))
    .bind(nettoyer(&c.collecteur))
    .bind(c.date_collecte)
    .bind(c.consentement_atteste)
    .bind(&c.licence_texte)
    .bind(nettoyer(&c.contexte_recit))
    .bind(nettoyer(&c.formule_ouverture))
    .bind(nettoyer(&c.formule_ouverture_langue))
    .bind(nettoyer(&c.formule_cloture))
    .bind(nettoyer(&c.formule_cloture_langue))
    .execute(&mut *tx)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(d) if d.constraint().is_some() => ApiErreur::Validation(format!(
            "Le conte ne respecte pas la règle « {} » : complétez sa provenance",
            d.constraint().unwrap_or_default()
        )),
        autre => autre.into(),
    })?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "conte", Some(id), Some(serde_json::json!({ "objet": "conte" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT /api/admin/jeu/contes/{id}/pays — remplacement intégral.
pub async fn definir_pays(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<Vec<PaysCorps>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    if corps.iter().filter(|p| p.principal).count() > 1 {
        return Err(ApiErreur::Validation("Un seul pays principal".into()));
    }
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    sqlx::query("DELETE FROM jeu.conte_pays WHERE conte_id = $1").bind(id).execute(&mut *tx).await?;
    for p in corps.iter() {
        sqlx::query("INSERT INTO jeu.conte_pays (conte_id, pays_id, principal) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
            .bind(id)
            .bind(p.pays_id)
            .bind(p.principal)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "conte", Some(id), Some(serde_json::json!({ "objet": "pays" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

// ─── Scènes ──────────────────────────────────────────────────────────────────

/// Budget de poids d'une scène (R6, revu à la recette) : 200 Ko de couches
/// s'affichent en 5 s environ en « Slow 3G » (50 Ko/s, 400 ms d'aller-retour).
pub const POIDS_MAX_SCENE: i32 = 200 * 1024;

/// Poids des couches hébergées sous `uploads/jeu/contes/`.
fn poids_couches(upload_dir: &str, urls: &[&Option<String>]) -> i32 {
    urls.iter()
        .filter_map(|u| u.as_deref())
        .filter_map(|u| u.strip_prefix("/uploads/"))
        .filter(|r| !r.contains(".."))
        .filter_map(|r| std::fs::metadata(format!("{upload_dir}/{r}")).ok())
        .map(|m| m.len() as i32)
        .sum()
}

fn verifier_scene(s: &SceneCorps) -> Result<(), ApiErreur> {
    if s.titre.trim().is_empty() || s.texte_alternatif.trim().is_empty() {
        return Err(ApiErreur::Validation("Titre et texte de remplacement obligatoires".into()));
    }
    licence_valide(&s.licence)
}

/// POST /api/admin/jeu/contes/{id}/scenes
pub async fn creer_scene(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<Uuid>,
    corps: web::Json<SceneCorps>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    verifier_scene(&corps)?;
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    let nombre: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.scene_conte WHERE conte_id = $1 AND deleted_at IS NULL")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if nombre >= 8 {
        return Err(ApiErreur::Conflit("Huit scènes au plus".into()));
    }
    let poids = poids_couches(&upload_dir, &[&corps.fond_url, &corps.milieu_url, &corps.avant_url]);
    let sid: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.scene_conte
            (conte_id, ordre, titre, texte_alternatif, fond_url, milieu_url, avant_url, largeur, hauteur,
             credit_auteur, licence, credit_source_url, poids_octets, savez_vous, savez_vous_mot, savez_vous_traduction)
         VALUES ($1, (SELECT COALESCE(MAX(ordre), 0) + 1 FROM jeu.scene_conte WHERE conte_id = $1 AND deleted_at IS NULL),
                 $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         RETURNING id",
    )
    .bind(id)
    .bind(corps.titre.trim())
    .bind(corps.texte_alternatif.trim())
    .bind(nettoyer(&corps.fond_url))
    .bind(nettoyer(&corps.milieu_url))
    .bind(nettoyer(&corps.avant_url))
    .bind(corps.largeur.unwrap_or(2400))
    .bind(corps.hauteur.unwrap_or(800))
    .bind(nettoyer(&corps.credit_auteur))
    .bind(&corps.licence)
    .bind(nettoyer(&corps.credit_source_url))
    .bind(poids)
    .bind(nettoyer(&corps.savez_vous))
    .bind(nettoyer(&corps.savez_vous_mot))
    .bind(nettoyer(&corps.savez_vous_traduction))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "scene_creee" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(serde_json::json!({ "scene_id": sid, "alerte_poids": poids > POIDS_MAX_SCENE, "conte": charger(&mut conn, id).await? })))
}

/// PUT /api/admin/jeu/contes/{id}/scenes/{sid}
pub async fn modifier_scene(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<SceneCorps>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    verifier_scene(&corps)?;
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    let poids = poids_couches(&upload_dir, &[&corps.fond_url, &corps.milieu_url, &corps.avant_url]);
    sqlx::query(
        "UPDATE jeu.scene_conte SET titre = $2, texte_alternatif = $3, fond_url = $4, milieu_url = $5, avant_url = $6,
                largeur = COALESCE($7, largeur), hauteur = COALESCE($8, hauteur), credit_auteur = $9, licence = $10,
                credit_source_url = $11, poids_octets = $12, savez_vous = $13, savez_vous_mot = $14,
                savez_vous_traduction = $15, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(sid)
    .bind(corps.titre.trim())
    .bind(corps.texte_alternatif.trim())
    .bind(nettoyer(&corps.fond_url))
    .bind(nettoyer(&corps.milieu_url))
    .bind(nettoyer(&corps.avant_url))
    .bind(corps.largeur)
    .bind(corps.hauteur)
    .bind(nettoyer(&corps.credit_auteur))
    .bind(&corps.licence)
    .bind(nettoyer(&corps.credit_source_url))
    .bind(poids)
    .bind(nettoyer(&corps.savez_vous))
    .bind(nettoyer(&corps.savez_vous_mot))
    .bind(nettoyer(&corps.savez_vous_traduction))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "scene" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(serde_json::json!({ "alerte_poids": poids > POIDS_MAX_SCENE, "conte": charger(&mut conn, id).await? })))
}

/// DELETE /api/admin/jeu/contes/{id}/scenes/{sid} — suppression douce, puis
/// renumérotation des scènes restantes.
pub async fn supprimer_scene(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query("UPDATE jeu.scene_conte SET deleted_at = NOW(), ordre = 0 - ordre WHERE id = $1")
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    renumeroter(&mut tx, id, None).await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "scene_supprimee" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// Réécrit les rangs 1…n des scènes vivantes, dans l'ordre donné ou l'ordre
/// actuel. Passe par des rangs négatifs pour ne jamais heurter l'index unique.
async fn renumeroter(conn: &mut PgConnection, conte_id: Uuid, ordre: Option<&[Uuid]>) -> Result<(), ApiErreur> {
    let actuelles: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM jeu.scene_conte WHERE conte_id = $1 AND deleted_at IS NULL ORDER BY ordre",
    )
    .bind(conte_id)
    .fetch_all(&mut *conn)
    .await?;
    let cible: Vec<Uuid> = match ordre {
        Some(o) => {
            let mut a = actuelles.clone();
            let mut b = o.to_vec();
            a.sort();
            b.sort();
            if a != b {
                return Err(ApiErreur::Validation("L'ordre doit citer chaque scène une fois".into()));
            }
            o.to_vec()
        }
        None => actuelles,
    };
    // Les supprimées gardent un rang négatif distinct : hors de l'index (WHERE deleted_at IS NULL).
    sqlx::query("UPDATE jeu.scene_conte SET ordre = -1000 - ordre WHERE conte_id = $1 AND deleted_at IS NULL")
        .bind(conte_id)
        .execute(&mut *conn)
        .await?;
    for (i, sid) in cible.iter().enumerate() {
        sqlx::query("UPDATE jeu.scene_conte SET ordre = $2 WHERE id = $1")
            .bind(sid)
            .bind((i + 1) as i16)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// PUT /api/admin/jeu/contes/{id}/scenes/ordre — `[sid, …]`.
pub async fn ordonner_scenes(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<Vec<Uuid>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    renumeroter(&mut tx, id, Some(&corps)).await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "conte", Some(id), Some(serde_json::json!({ "objet": "ordre_scenes" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT …/scenes/{sid}/fragments — remplacement intégral, dans l'ordre.
pub async fn definir_fragments(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<Vec<FragmentAdmin>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    for f in corps.iter() {
        if f.texte.trim().is_empty() {
            return Err(ApiErreur::Validation("Chaque fragment a un texte".into()));
        }
        if !["avant_pari", "apres_pari"].contains(&f.moment.as_str()) {
            return Err(ApiErreur::Validation("Moment : avant_pari ou apres_pari".into()));
        }
        licence_valide(&f.licence_voix)?;
        let avec_voix = nettoyer(&f.audio_url).is_some() || nettoyer(&f.audio_langue_url).is_some();
        if avec_voix && (nettoyer(&f.credit_voix).is_none() || f.licence_voix.is_none()) {
            return Err(ApiErreur::Validation("Une voix enregistrée porte son crédit et sa licence".into()));
        }
    }
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query("DELETE FROM jeu.fragment_conte WHERE scene_id = $1").bind(sid).execute(&mut *tx).await?;
    for (i, f) in corps.iter().enumerate() {
        sqlx::query(
            "INSERT INTO jeu.fragment_conte
                (scene_id, ordre, moment, texte, texte_langue, audio_url, audio_langue_url, credit_voix, licence_voix)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(sid)
        .bind((i + 1) as i16)
        .bind(&f.moment)
        .bind(f.texte.trim())
        .bind(nettoyer(&f.texte_langue))
        .bind(nettoyer(&f.audio_url))
        .bind(nettoyer(&f.audio_langue_url))
        .bind(nettoyer(&f.credit_voix))
        .bind(&f.licence_voix)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "fragments" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT …/scenes/{sid}/personnages — remplacement intégral des placements.
pub async fn definir_placements(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<Vec<PlacementCorps>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    for p in corps.iter() {
        if !(0.0..=1.0).contains(&p.u) || !(0.0..=1.0).contains(&p.v) || !(0.2..=3.0).contains(&p.echelle) {
            return Err(ApiErreur::Validation("Position hors de la scène ou échelle hors de 0,2–3".into()));
        }
    }
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query("DELETE FROM jeu.scene_personnage WHERE scene_id = $1").bind(sid).execute(&mut *tx).await?;
    for p in corps.iter() {
        sqlx::query(
            "INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle, miroir)
             SELECT $1, pe.id, $3, $4, $5, $6 FROM jeu.personnage_conte pe WHERE pe.id = $2 AND pe.deleted_at IS NULL
             ON CONFLICT (scene_id, personnage_id) DO UPDATE SET u = EXCLUDED.u, v = EXCLUDED.v,
                 echelle = EXCLUDED.echelle, miroir = EXCLUDED.miroir",
        )
        .bind(sid)
        .bind(p.personnage_id)
        .bind(p.u)
        .bind(p.v)
        .bind(p.echelle)
        .bind(p.miroir)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "personnages" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT …/scenes/{sid}/pari — le serveur MÉLANGE les suites avant de les
/// stocker : l'ordre de saisie ne trahit jamais la vraie (R4).
pub async fn definir_pari(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<PariCorps>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    let suites: Vec<String> = corps.suites.iter().map(|s| s.trim().to_string()).collect();
    if corps.question.trim().is_empty() || !(2..=4).contains(&suites.len()) || suites.iter().any(|s| s.is_empty()) {
        return Err(ApiErreur::Validation("Une question et 2 à 4 suites non vides".into()));
    }
    if corps.vraie < 1 || corps.vraie as usize > suites.len() {
        return Err(ApiErreur::Validation("Indiquez laquelle des suites est la vraie".into()));
    }
    let vraie = suites[(corps.vraie - 1) as usize].clone();
    let mut melangees = suites.clone();
    melangees.shuffle(&mut rand::thread_rng());
    let rang = melangees.iter().position(|s| *s == vraie).unwrap_or(0) as i16 + 1;

    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query(
        "INSERT INTO jeu.pari_conte (scene_id, question, suites, bonne_suite) VALUES ($1, $2, $3, $4)
         ON CONFLICT (scene_id) DO UPDATE SET question = EXCLUDED.question, suites = EXCLUDED.suites,
             bonne_suite = EXCLUDED.bonne_suite",
    )
    .bind(sid)
    .bind(corps.question.trim())
    .bind(&melangees)
    .bind(rang)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "pari" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// DELETE …/scenes/{sid}/pari
pub async fn supprimer_pari(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query("DELETE FROM jeu.pari_conte WHERE scene_id = $1").bind(sid).execute(&mut *tx).await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "pari_supprime" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT …/scenes/{sid}/details — remplacement intégral, 3 au plus (FR-012).
pub async fn definir_details(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
    corps: web::Json<Vec<DetailAdmin>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (id, sid) = chemin.into_inner();
    if corps.len() > 3 {
        return Err(ApiErreur::Validation("Trois détails cachés au plus par scène".into()));
    }
    for d in corps.iter() {
        if d.libelle.trim().is_empty() || d.indice.trim().is_empty() || d.explication.trim().is_empty() {
            return Err(ApiErreur::Validation("Chaque détail a un libellé, un indice et une explication".into()));
        }
        if !(0.0..=1.0).contains(&d.u) || !(0.0..=1.0).contains(&d.v) || !(1.0..=20.0).contains(&d.tolerance) {
            return Err(ApiErreur::Validation("Position hors de la scène ou tolérance hors de 1–20 %".into()));
        }
    }
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    scene_du_conte(&mut tx, id, sid).await?;
    sqlx::query("DELETE FROM jeu.detail_conte WHERE scene_id = $1").bind(sid).execute(&mut *tx).await?;
    for (i, d) in corps.iter().enumerate() {
        sqlx::query(
            "INSERT INTO jeu.detail_conte (scene_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(sid)
        .bind((i + 1) as i16)
        .bind(d.libelle.trim())
        .bind(d.indice.trim())
        .bind(nettoyer(&d.indice_renforce))
        .bind(d.explication.trim())
        .bind(d.u)
        .bind(d.v)
        .bind(d.tolerance)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "scene_conte", Some(sid), Some(serde_json::json!({ "conte_id": id, "objet": "details" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT /api/admin/jeu/contes/{id}/variantes — remplacement intégral.
pub async fn definir_variantes(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<Vec<VarianteAdmin>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    for v in corps.iter() {
        if v.peuple.trim().is_empty() || v.resume.trim().is_empty() || v.source.trim().is_empty() {
            return Err(ApiErreur::Validation("Chaque variante a un peuple, un résumé et une source".into()));
        }
    }
    let mut tx = pool.begin().await?;
    relecture::avant_ecriture_contenu(&mut tx, id).await?;
    sqlx::query("DELETE FROM jeu.variante_conte WHERE conte_id = $1").bind(id).execute(&mut *tx).await?;
    for (i, v) in corps.iter().enumerate() {
        let vid: Uuid = sqlx::query_scalar(
            "INSERT INTO jeu.variante_conte (conte_id, ordre, peuple, resume, source) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(id)
        .bind((i + 1) as i16)
        .bind(v.peuple.trim())
        .bind(v.resume.trim())
        .bind(v.source.trim())
        .fetch_one(&mut *tx)
        .await?;
        for p in &v.pays_ids {
            sqlx::query("INSERT INTO jeu.variante_pays (variante_id, pays_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(vid)
                .bind(p)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "conte", Some(id), Some(serde_json::json!({ "objet": "variantes" }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// PUT /api/admin/jeu/contes/{id}/epreuves — épreuves saisies liées au quiz.
/// Le quiz n'est pas relu : lier une épreuve ne renvoie pas le conte en relecture.
pub async fn definir_epreuves(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<Vec<Uuid>>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    relecture::etat_verrouille(&mut tx, id).await?;
    sqlx::query("DELETE FROM jeu.conte_epreuve WHERE conte_id = $1").bind(id).execute(&mut *tx).await?;
    for (i, e) in corps.iter().enumerate() {
        sqlx::query(
            "INSERT INTO jeu.conte_epreuve (conte_id, epreuve_id, ordre)
             SELECT $1, e.id, $3 FROM jeu.epreuve e WHERE e.id = $2 ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(e)
        .bind((i + 1) as i16)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_MODIFIE", "conte", Some(id), Some(serde_json::json!({ "objet": "epreuves", "nombre": corps.len() }))).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

// ─── Cycle : soumettre, publier, retirer, supprimer ──────────────────────────

/// POST /api/admin/jeu/contes/{id}/soumettre
pub async fn soumettre(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    match relecture::soumettre(&mut tx, id).await? {
        Ok(()) => {
            tx.commit().await?;
            auditer(pool.get_ref(), &req, admin.id, "CONTE_SOUMIS", "conte", Some(id), None).await;
            let mut conn = pool.acquire().await?;
            Ok(ok(charger(&mut conn, id).await?))
        }
        Err(manques) => Ok(HttpResponse::BadRequest().json(ApiResponse {
            success: false,
            data: Some(serde_json::json!({ "manques": manques })),
            error: Some("Le conte n'est pas prêt pour la relecture : complétez les champs signalés".into()),
        })),
    }
}

/// POST /api/admin/jeu/contes/{id}/publier
pub async fn publier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    relecture::publier(&mut tx, id).await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_PUBLIE", "conte", Some(id), None).await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// POST /api/admin/jeu/contes/{id}/retirer
pub async fn retirer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<Uuid>,
    corps: web::Json<RetraitCorps>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let supprimes = relecture::retirer(&mut tx, id, &corps.motif, &upload_dir).await?;
    tx.commit().await?;
    auditer(
        pool.get_ref(), &req, admin.id, "CONTE_RETIRE", "conte", Some(id),
        Some(serde_json::json!({ "motif": corps.motif, "texte": corps.texte, "voix_supprimees": supprimes })),
    )
    .await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// DELETE /api/admin/jeu/contes/{id} — brouillon seulement, suppression douce.
pub async fn supprimer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let (etat, _) = relecture::etat_verrouille(&mut tx, id).await?;
    if etat != "brouillon" {
        return Err(ApiErreur::Conflit("Seul un brouillon se supprime ; un conte publié se retire".into()));
    }
    sqlx::query("UPDATE jeu.conte SET deleted_at = NOW() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "CONTE_SUPPRIME", "conte", Some(id), None).await;
    Ok(ok(serde_json::json!({ "supprime": true })))
}

// ─── Médias ──────────────────────────────────────────────────────────────────

/// POST /api/admin/jeu/contes/medias (multipart : `nature`, `fichier`).
///
/// `fond`, `couche`, `silhouette`, `couverture` : réencodés (aucune
/// métadonnée), WebP sans perte avec transparence pour les couches et
/// silhouettes. `audio` : MP3 reconnu par sa signature, recopié sans
/// métadonnées par ffmpeg. Toujours sous un nom opaque (R5, R6).
pub async fn deposer_media(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    mut payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");

    let mut nature: Option<String> = None;
    let mut octets: Vec<u8> = Vec::new();
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
        let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
        let mut contenu: Vec<u8> = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
            if contenu.len() + morceau.len() > image_validation::TAILLE_MAX_MEDIA_CONTE {
                return Err(ApiErreur::Validation("Fichier trop lourd : 15 Mo au plus".into()));
            }
            contenu.extend_from_slice(&morceau);
        }
        match nom.as_str() {
            "nature" => nature = Some(String::from_utf8_lossy(&contenu).trim().to_string()),
            "fichier" => octets = contenu,
            _ => {}
        }
    }
    if octets.is_empty() {
        return Err(ApiErreur::Validation("Aucun fichier reçu".into()));
    }

    let dossier = format!("{}/jeu/contes", upload_dir.get_ref());
    std::fs::create_dir_all(&dossier).map_err(|e| ApiErreur::Upload(format!("Impossible de créer le répertoire : {e}")))?;
    let nature = nature.unwrap_or_default();
    let base = Uuid::new_v4();

    let mut vignette_url: Option<String> = None;
    let (url, largeur, hauteur, poids) = match nature.as_str() {
        "fond" | "couche" | "silhouette" => {
            let m = match nature.as_str() {
                "fond" => image_validation::fond_conte(&octets),
                "couche" => image_validation::couche_conte(&octets),
                _ => image_validation::silhouette_conte(&octets),
            }
            .map_err(|e| ApiErreur::Validation(e.message()))?;
            let nom = format!("{base}.{}", m.extension);
            std::fs::write(format!("{dossier}/{nom}"), &m.octets)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier : {e}")))?;
            (format!("/uploads/jeu/contes/{nom}"), Some(m.largeur), Some(m.hauteur), m.octets.len())
        }
        "couverture" => {
            let (grand, vignette) =
                image_validation::photo_et_vignette(&octets).map_err(|e| ApiErreur::Validation(e.message()))?;
            std::fs::write(format!("{dossier}/{base}.jpg"), &grand)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire le fichier : {e}")))?;
            std::fs::write(format!("{dossier}/{base}-v.jpg"), &vignette)
                .map_err(|e| ApiErreur::Upload(format!("Impossible d'écrire la vignette : {e}")))?;
            vignette_url = Some(format!("/uploads/jeu/contes/{base}-v.jpg"));
            (format!("/uploads/jeu/contes/{base}.jpg"), None, None, grand.len())
        }
        "audio" => {
            if crate::handlers::admin::jeu::format_audio(&octets) != Some("mp3") {
                return Err(ApiErreur::Validation("Seul le MP3 est accepté pour la voix du conteur".into()));
            }
            if octets.len() > audio::TAILLE_MAX_FRAGMENT {
                return Err(ApiErreur::Validation("Enregistrement trop lourd : 1,5 Mo au plus par fragment".into()));
            }
            let source = std::env::temp_dir().join(format!("conte-{base}.mp3"));
            std::fs::write(&source, &octets).map_err(|e| ApiErreur::Upload(format!("Écriture temporaire impossible : {e}")))?;
            let cible = std::path::PathBuf::from(format!("{dossier}/{base}.mp3"));
            let resultat = {
                let (s, c) = (source.clone(), cible.clone());
                web::block(move || audio::nettoyer_mp3(&s, &c))
                    .await
                    .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement interrompu : {e}")))?
            };
            let _ = std::fs::remove_file(&source);
            resultat?;
            let poids = std::fs::metadata(&cible).map(|m| m.len() as usize).unwrap_or(0);
            (format!("/uploads/jeu/contes/{base}.mp3"), None, None, poids)
        }
        _ => return Err(ApiErreur::Validation("Nature attendue : fond, couche, silhouette, couverture ou audio".into())),
    };

    auditer(
        pool.get_ref(), &req, admin.id, "MEDIA_CONTE_TELEVERSE", "conte", None,
        Some(serde_json::json!({ "nature": nature, "url": url, "octets": poids })),
    )
    .await;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({
            "url": url, "vignette_url": vignette_url, "largeur": largeur, "hauteur": hauteur, "octets": poids
        })),
        error: None,
    }))
}

// ─── Répertoire des personnages ──────────────────────────────────────────────

/// GET /api/admin/jeu/contes/personnages
pub async fn lister_personnages(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, PersonnageAdmin>(
        "SELECT id, slug, nom, nom_langue, langue, trait, symbolique, tradition, silhouette_url, largeur, hauteur,
                credit_auteur, licence, credit_source_url
           FROM jeu.personnage_conte WHERE deleted_at IS NULL ORDER BY nom",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

fn verifier_personnage(p: &PersonnageAdmin) -> Result<(), ApiErreur> {
    if p.nom.trim().is_empty() || p.trait_.trim().is_empty() || p.symbolique.trim().is_empty() {
        return Err(ApiErreur::Validation("Nom, trait et symbolique obligatoires".into()));
    }
    licence_valide(&p.licence)?;
    if nettoyer(&p.silhouette_url).is_some() && (nettoyer(&p.credit_auteur).is_none() || p.licence.is_none()) {
        return Err(ApiErreur::Validation("Une silhouette porte son crédit et sa licence".into()));
    }
    Ok(())
}

/// POST /api/admin/jeu/contes/personnages
pub async fn creer_personnage(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    corps: web::Json<PersonnageAdmin>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    verifier_personnage(&corps)?;
    let base = vers_slug(corps.slug.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(&corps.nom));
    let slug = crate::handlers::media_emission::slug_unique(pool.get_ref(), "jeu.personnage_conte", &base).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.personnage_conte
            (slug, nom, nom_langue, langue, trait, symbolique, tradition, silhouette_url, largeur, hauteur,
             credit_auteur, licence, credit_source_url)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) RETURNING id",
    )
    .bind(&slug)
    .bind(corps.nom.trim())
    .bind(nettoyer(&corps.nom_langue))
    .bind(nettoyer(&corps.langue))
    .bind(corps.trait_.trim())
    .bind(corps.symbolique.trim())
    .bind(nettoyer(&corps.tradition))
    .bind(nettoyer(&corps.silhouette_url))
    .bind(corps.largeur)
    .bind(corps.hauteur)
    .bind(nettoyer(&corps.credit_auteur))
    .bind(&corps.licence)
    .bind(nettoyer(&corps.credit_source_url))
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "PERSONNAGE_CONTE_MODIFIE", "personnage_conte", Some(id), Some(serde_json::json!({ "cree": corps.nom }))).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id, "slug": slug })), error: None }))
}

/// PUT /api/admin/jeu/contes/personnages/{pid}
///
/// La fiche n'est pas relue avec le conte (elle ne le raconte pas) ; changer
/// le nom ou le trait renvoie toutefois en revue les épreuves « paires » qui
/// les portent, par l'empreinte de dérivation (R7).
pub async fn modifier_personnage(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<PersonnageAdmin>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let pid = chemin.into_inner();
    verifier_personnage(&corps)?;
    let n = sqlx::query(
        "UPDATE jeu.personnage_conte SET nom = $2, nom_langue = $3, langue = $4, trait = $5, symbolique = $6,
                tradition = $7, silhouette_url = $8, largeur = $9, hauteur = $10, credit_auteur = $11,
                licence = $12, credit_source_url = $13, updated_at = NOW()
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(pid)
    .bind(corps.nom.trim())
    .bind(nettoyer(&corps.nom_langue))
    .bind(nettoyer(&corps.langue))
    .bind(corps.trait_.trim())
    .bind(corps.symbolique.trim())
    .bind(nettoyer(&corps.tradition))
    .bind(nettoyer(&corps.silhouette_url))
    .bind(corps.largeur)
    .bind(corps.hauteur)
    .bind(nettoyer(&corps.credit_auteur))
    .bind(&corps.licence)
    .bind(nettoyer(&corps.credit_source_url))
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Personnage introuvable".into()));
    }
    auditer(pool.get_ref(), &req, admin.id, "PERSONNAGE_CONTE_MODIFIE", "personnage_conte", Some(pid), Some(serde_json::json!({ "nom": corps.nom }))).await;
    Ok(ok(serde_json::json!({ "id": pid })))
}

// ─── Relecture culturelle (permission conte.relire) ──────────────────────────

/// GET /api/admin/jeu/contes/relecture — la file des contes en relecture.
pub async fn file_relecture(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "conte", "relire");
    let liste = sqlx::query_as::<_, ConteAdminListe>(&format!(
        "{LISTE_SQL} AND c.etat = 'en_relecture' ORDER BY c.updated_at"
    ))
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

async fn decider(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: Uuid,
    corps: DecisionRelecture,
    approuve: bool,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "conte", "relire");
    let nom = format!("{} {}", admin.prenom, admin.nom).trim().to_string();
    let mut tx = pool.begin().await?;
    relecture::decider(
        &mut tx, id, admin.id, &nom, &corps.qualite, approuve, corps.motif.as_deref(), corps.atteste_non_sacre,
    )
    .await?;
    tx.commit().await?;
    auditer(
        pool.get_ref(), &req, admin.id, if approuve { "CONTE_APPROUVE" } else { "CONTE_RENVOYE" }, "conte", Some(id),
        Some(serde_json::json!({ "qualite": corps.qualite, "motif": corps.motif })),
    )
    .await;
    let mut conn = pool.acquire().await?;
    Ok(ok(charger(&mut conn, id).await?))
}

/// POST /api/admin/jeu/contes/{id}/approuver
pub async fn approuver(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionRelecture>,
) -> Result<HttpResponse, ApiErreur> {
    decider(admin, req, pool, chemin.into_inner(), corps.into_inner(), true).await
}

/// POST /api/admin/jeu/contes/{id}/renvoyer
pub async fn renvoyer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionRelecture>,
) -> Result<HttpResponse, ApiErreur> {
    decider(admin, req, pool, chemin.into_inner(), corps.into_inner(), false).await
}

// ─── Signalements ────────────────────────────────────────────────────────────

/// GET /api/admin/jeu/contes/signalements
pub async fn lister_signalements(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let liste = sqlx::query_as::<_, SignalementConteAdmin>(
        "SELECT sg.id, sg.conte_id, c.titre AS conte_titre, c.slug AS conte_slug, sg.motif, sg.texte,
                TRIM(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')) AS membre, sg.created_at, sg.traite_at
           FROM jeu.signalement_conte sg
           JOIN jeu.conte c ON c.id = sg.conte_id
           JOIN iam.utilisateur u ON u.id = sg.utilisateur_id
          ORDER BY sg.traite_at IS NOT NULL, sg.created_at DESC",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}

/// POST /api/admin/jeu/contes/signalements/{id}/traiter
pub async fn traiter_signalement(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    sqlx::query("UPDATE jeu.signalement_conte SET traite_at = NOW(), traite_par = $2 WHERE id = $1 AND traite_at IS NULL")
        .bind(id)
        .bind(admin.id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "SIGNALEMENT_CONTE_TRAITE", "signalement_conte", Some(id), None).await;
    Ok(ok(serde_json::json!({ "traite": true })))
}
