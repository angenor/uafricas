//! Back-office des batailles photo (feature 016) : création, file de photos,
//! publication et suivi. Permission `jeu.gerer` ; chaque mutation est auditée
//! (principe VII). Toute lecture d'une bataille passe d'abord par
//! `resoudre_bataille`.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::jeu_bataille::*;
use crate::models::pagination::PaginatedResponse;
use crate::services::jeu_bataille::{self as batailles, PRESENTABLE_SQL};
use crate::services::{audit, image_validation};
use crate::{verifier_permission, ApiResponse};

const TYPES_SOURCE: [&str; 3] = ["recette_culinaire", "site_touristique", "personnalite_connue"];
const TAILLE_MAX_DEPOT: usize = 15 * 1024 * 1024;

#[allow(clippy::too_many_arguments)]
async fn auditer(
    pool: &PgPool,
    req: &HttpRequest,
    admin_id: Uuid,
    action: &str,
    table: &str,
    record_id: Option<Uuid>,
    avant: Option<serde_json::Value>,
    apres: Option<serde_json::Value>,
) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(
        pool, Some(admin_id), action, "jeu", table, record_id, avant, apres,
        ip.as_deref(), ua.as_deref(),
    )
    .await;
}

fn valider(body: &BatailleRequest) -> Result<(String, String, i16, Option<i16>), ApiErreur> {
    let titre = body.titre.trim().to_string();
    let question = body.question.trim().to_string();
    if titre.is_empty() || titre.chars().count() > 120 {
        return Err(ApiErreur::Validation("Le titre est obligatoire (120 caractères au plus)".into()));
    }
    if question.is_empty() || question.chars().count() > 160 {
        return Err(ApiErreur::Validation("La question est obligatoire (160 caractères au plus)".into()));
    }
    let duree = body.duree_manche_heures.unwrap_or(24);
    if !(6..=72).contains(&duree) {
        return Err(ApiErreur::Validation("Une manche dure de 6 à 72 heures".into()));
    }
    if body.projet_servi.is_some_and(|p| !(1..=10).contains(&p)) {
        return Err(ApiErreur::Validation("Projet inconnu : de 1 à 10".into()));
    }
    Ok((titre, question, duree, body.projet_servi))
}

fn valider_libelle(libelle: &str) -> Result<String, ApiErreur> {
    let l = libelle.trim().to_string();
    if l.is_empty() || l.chars().count() > 80 {
        return Err(ApiErreur::Validation("Le libellé est obligatoire (80 caractères au plus)".into()));
    }
    Ok(l)
}

async fn charger(pool: &PgPool, id: Uuid) -> Result<BatailleRow, ApiErreur> {
    let mut conn = pool.acquire().await?;
    batailles::charger_bataille(&mut conn, id)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Bataille introuvable".into()))
}

async fn vue_admin(pool: &PgPool, id: Uuid) -> Result<BatailleAdmin, ApiErreur> {
    batailles::resoudre_bataille(pool, id).await?;
    let bataille = charger(pool, id).await?;
    let lignes: Vec<(Uuid, bool)> = sqlx::query_as(&format!(
        "SELECT p.id, {PRESENTABLE_SQL} FROM jeu.photo_bataille p
          WHERE p.bataille_id = $1 AND p.retiree_at IS NULL ORDER BY p.rang"
    ))
    .bind(id)
    .fetch_all(pool)
    .await?;
    let mut conn = pool.acquire().await?;
    let mut photos = Vec::with_capacity(lignes.len());
    for (pid, presentable) in lignes {
        if let Some(photo) = batailles::charger_photo(&mut conn, pid).await? {
            photos.push(PhotoAdmin { photo, presentable });
        }
    }
    let manche = batailles::manche_ouverte(&mut conn, id).await?;
    Ok(BatailleAdmin { bataille, photos, manche })
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// GET /api/admin/jeu/batailles
pub async fn lister(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<BataillesQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let page = query.page.unwrap_or(1).max(1);
    let par_page = query.par_page.unwrap_or(20).clamp(1, 100);
    let etat = query.etat.as_deref().filter(|e| !e.is_empty());
    let q = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()).map(|q| format!("%{q}%"));

    let filtre = "b.deleted_at IS NULL AND ($1::text IS NULL OR b.etat = $1)
                  AND ($2::text IS NULL OR b.titre ILIKE $2)";
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM jeu.bataille b WHERE {filtre}"))
        .bind(etat)
        .bind(&q)
        .fetch_one(pool.get_ref())
        .await?;
    let data = sqlx::query_as::<_, BatailleAdminListee>(&format!(
        "SELECT b.id, b.titre, b.etat, b.projet_servi,
                (SELECT COUNT(*) FROM jeu.photo_bataille p WHERE p.bataille_id = b.id AND p.retiree_at IS NULL) AS photos,
                m.numero AS manche_numero,
                (m.voix_tenant + m.voix_challenger)::bigint AS voix_manche,
                b.created_at
           FROM jeu.bataille b
           LEFT JOIN jeu.manche_bataille m ON m.bataille_id = b.id AND m.close_at IS NULL
          WHERE {filtre}
          ORDER BY b.updated_at DESC LIMIT $3 OFFSET $4"
    ))
    .bind(etat)
    .bind(&q)
    .bind(par_page)
    .bind((page - 1) * par_page)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(PaginatedResponse {
        data,
        total,
        page,
        par_page,
        total_pages: (total + par_page - 1) / par_page,
    }))
}

/// POST /api/admin/jeu/batailles : un brouillon.
pub async fn creer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<BatailleRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (titre, question, duree, projet) = valider(&body)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.bataille (titre, question, duree_manche_heures, projet_servi, cree_par)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(&titre)
    .bind(&question)
    .bind(duree)
    .bind(projet)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "BATAILLE_CREEE", "bataille", Some(id), None,
        Some(serde_json::json!({ "titre": titre, "question": question, "duree": duree, "projet": projet }))).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(vue_admin(pool.get_ref(), id).await?), error: None }))
}

/// GET /api/admin/jeu/batailles/{id}
pub async fn obtenir(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    Ok(ok(vue_admin(pool.get_ref(), chemin.into_inner()).await?))
}

/// PUT /api/admin/jeu/batailles/{id} : la durée prend effet à la manche suivante
/// (l'échéance de la manche ouverte est figée à son ouverture).
pub async fn modifier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<BatailleRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let avant = charger(pool.get_ref(), id).await?;
    let (titre, question, duree, projet) = valider(&body)?;
    sqlx::query(
        "UPDATE jeu.bataille SET titre = $2, question = $3, duree_manche_heures = $4,
                projet_servi = $5, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(&titre)
    .bind(&question)
    .bind(duree)
    .bind(projet)
    .execute(pool.get_ref())
    .await?;
    auditer(pool.get_ref(), &req, admin.id, "BATAILLE_MODIFIEE", "bataille", Some(id),
        Some(serde_json::json!({ "titre": avant.titre, "question": avant.question,
            "duree": avant.duree_manche_heures, "projet": avant.projet_servi })),
        Some(serde_json::json!({ "titre": titre, "question": question, "duree": duree, "projet": projet }))).await;
    Ok(ok(vue_admin(pool.get_ref(), id).await?))
}

/// DELETE /api/admin/jeu/batailles/{id} : suppression douce.
pub async fn supprimer(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    let avant = charger(pool.get_ref(), id).await?;
    sqlx::query("UPDATE jeu.bataille SET deleted_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    auditer(pool.get_ref(), &req, admin.id, "BATAILLE_SUPPRIMEE", "bataille", Some(id),
        Some(serde_json::json!({ "titre": avant.titre, "etat": avant.etat })), None).await;
    Ok(ok(serde_json::json!({ "id": id })))
}

async fn changer_etat(
    admin: &AdminUtilisateur,
    req: &HttpRequest,
    pool: &PgPool,
    id: Uuid,
    depuis: &[&str],
    vers: &str,
    action: &str,
) -> Result<HttpResponse, ApiErreur> {
    let avant = charger(pool, id).await?;
    if !depuis.contains(&avant.etat.as_str()) {
        return Err(ApiErreur::Conflit(format!("Impossible depuis l'état « {} »", avant.etat)));
    }
    if vers == "publiee" {
        let mut conn = pool.acquire().await?;
        if batailles::compter_presentables(&mut conn, id).await? < 2 {
            return Err(ApiErreur::Conflit(
                "Une bataille a besoin d'au moins deux photos présentables pour être publiée".into(),
            ));
        }
    }
    sqlx::query("UPDATE jeu.bataille SET etat = $2, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(vers)
        .execute(pool)
        .await?;
    auditer(pool, req, admin.id, action, "bataille", Some(id),
        Some(serde_json::json!({ "etat": avant.etat })), Some(serde_json::json!({ "etat": vers }))).await;
    Ok(ok(vue_admin(pool, id).await?))
}

/// POST /api/admin/jeu/batailles/{id}/publier
pub async fn publier(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    changer_etat(&admin, &req, pool.get_ref(), chemin.into_inner(), &["brouillon"], "publiee", "BATAILLE_PUBLIEE").await
}

/// POST /api/admin/jeu/batailles/{id}/suspendre
pub async fn suspendre(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    changer_etat(&admin, &req, pool.get_ref(), chemin.into_inner(), &["publiee"], "suspendue", "BATAILLE_SUSPENDUE").await
}

/// POST /api/admin/jeu/batailles/{id}/reprendre
pub async fn reprendre(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    changer_etat(&admin, &req, pool.get_ref(), chemin.into_inner(), &["suspendue"], "publiee", "BATAILLE_REPRISE").await
}

/// Insère une photo en fin de file. Une bataille terminée repasse publiée : la
/// nouvelle photo affrontera le champion (US2, scénario 5).
#[allow(clippy::too_many_arguments)]
async fn inserer_photo(
    pool: &PgPool,
    req: &HttpRequest,
    admin_id: Uuid,
    bataille_id: Uuid,
    libelle: &str,
    source: Option<(&str, Uuid)>,
    urls: (String, String),
) -> Result<HttpResponse, ApiErreur> {
    let mut tx = pool.begin().await?;
    let photo_id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.photo_bataille
            (bataille_id, libelle, type_source, source_id, image_url, vignette_url, rang)
         VALUES ($1, $2, $3, $4, $5, $6,
                 COALESCE((SELECT MAX(rang) FROM jeu.photo_bataille WHERE bataille_id = $1), 0) + 1)
         RETURNING id",
    )
    .bind(bataille_id)
    .bind(libelle)
    .bind(source.map(|s| s.0))
    .bind(source.map(|s| s.1))
    .bind(&urls.0)
    .bind(&urls.1)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE jeu.bataille SET etat = 'publiee', terminee_at = NULL, updated_at = NOW()
          WHERE id = $1 AND etat = 'terminee'",
    )
    .bind(bataille_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE jeu.bataille SET updated_at = NOW() WHERE id = $1")
        .bind(bataille_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    auditer(pool, req, admin_id, "PHOTO_BATAILLE_AJOUTEE", "photo_bataille", Some(photo_id), None,
        Some(serde_json::json!({ "bataille_id": bataille_id, "libelle": libelle,
            "type_source": source.map(|s| s.0), "source_id": source.map(|s| s.1), "image_url": urls.0 }))).await;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(vue_admin(pool, bataille_id).await?),
        error: None,
    }))
}

/// POST /api/admin/jeu/batailles/{id}/photos : JSON (photo d'une fiche) ou
/// multipart (`fichier` + `libelle`).
pub async fn ajouter_photo(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    chemin: web::Path<Uuid>,
    payload: web::Payload,
) -> Result<HttpResponse, ApiErreur> {
    use futures_util::StreamExt;
    verifier_permission!(admin, "jeu", "gerer");
    let bataille_id = chemin.into_inner();
    charger(pool.get_ref(), bataille_id).await?;

    let type_contenu = req
        .headers()
        .get(actix_web::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    if type_contenu.starts_with("multipart/form-data") {
        let mut multipart = actix_multipart::Multipart::new(req.headers(), payload);
        let mut libelle = String::new();
        let mut octets: Vec<u8> = Vec::new();
        while let Some(item) = multipart.next().await {
            let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Champ multipart invalide : {e}")))?;
            let nom = champ.content_disposition().and_then(|cd| cd.get_name()).unwrap_or("").to_string();
            let mut contenu = Vec::new();
            while let Some(morceau) = champ.next().await {
                let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
                if contenu.len() + morceau.len() > TAILLE_MAX_DEPOT {
                    return Err(ApiErreur::Validation("Fichier trop lourd : 15 Mo au plus".into()));
                }
                contenu.extend_from_slice(&morceau);
            }
            match nom.as_str() {
                "libelle" => libelle = String::from_utf8_lossy(&contenu).to_string(),
                "fichier" => octets = contenu,
                _ => {}
            }
        }
        let libelle = valider_libelle(&libelle)?;
        if octets.is_empty() {
            return Err(ApiErreur::Validation("Aucun fichier reçu".into()));
        }
        let (grand, vignette) =
            image_validation::photo_et_vignette(&octets).map_err(|e| ApiErreur::Validation(e.message()))?;
        let urls = batailles::enregistrer_fichiers(upload_dir.get_ref(), &grand, &vignette)?;
        return inserer_photo(pool.get_ref(), &req, admin.id, bataille_id, &libelle, None, urls).await;
    }

    // JSON : photo reprise d'une fiche.
    let mut corps = web::BytesMut::new();
    let mut payload = payload;
    while let Some(morceau) = payload.next().await {
        let morceau = morceau.map_err(|e| ApiErreur::Validation(format!("Corps illisible : {e}")))?;
        if corps.len() + morceau.len() > 64 * 1024 {
            return Err(ApiErreur::Validation("Corps trop long".into()));
        }
        corps.extend_from_slice(&morceau);
    }
    let body: AjoutPhotoSourceRequest = serde_json::from_slice(&corps)
        .map_err(|e| ApiErreur::Validation(format!("Requête invalide : {e}")))?;
    if !TYPES_SOURCE.contains(&body.type_source.as_str()) {
        return Err(ApiErreur::Validation("Type de source inconnu".into()));
    }
    let libelle = valider_libelle(&body.libelle)?;
    let visible: Option<bool> = sqlx::query_scalar(
        "SELECT visible FROM jeu.v_source WHERE type_source = $1 AND source_id = $2",
    )
    .bind(&body.type_source)
    .bind(body.source_id)
    .fetch_optional(pool.get_ref())
    .await?;
    if visible != Some(true) {
        return Err(ApiErreur::Validation("Cette fiche n'est pas publiée".into()));
    }
    let urls =
        batailles::copier_photo_source(pool.get_ref(), upload_dir.get_ref(), &body.type_source, body.source_id)
            .await?;
    inserer_photo(pool.get_ref(), &req, admin.id, bataille_id, &libelle,
        Some((body.type_source.as_str(), body.source_id)), urls).await
}

/// PUT /api/admin/jeu/batailles/{id}/photos/ordre : seules les photos qui n'ont
/// pas encore concouru se réordonnent ; les autres gardent leur rang.
pub async fn reordonner(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    body: web::Json<OrdreRequest>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let bataille_id = chemin.into_inner();
    let libres: Vec<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, rang FROM jeu.photo_bataille
          WHERE bataille_id = $1 AND NOT a_concouru AND retiree_at IS NULL ORDER BY rang",
    )
    .bind(bataille_id)
    .fetch_all(pool.get_ref())
    .await?;
    let mut ids_libres: Vec<Uuid> = libres.iter().map(|l| l.0).collect();
    let mut demande = body.ids.clone();
    ids_libres.sort();
    demande.sort();
    if ids_libres != demande {
        return Err(ApiErreur::Validation(
            "L'ordre doit reprendre exactement les photos qui n'ont pas encore concouru".into(),
        ));
    }
    // Les rangs disponibles sont redistribués dans l'ordre demandé ; l'unicité
    // `(bataille_id, rang)` est différée à la fin de la transaction.
    let rangs: Vec<i32> = libres.iter().map(|l| l.1).collect();
    let mut tx = pool.begin().await?;
    for (photo_id, rang) in body.ids.iter().zip(rangs) {
        sqlx::query("UPDATE jeu.photo_bataille SET rang = $2 WHERE id = $1")
            .bind(photo_id)
            .bind(rang)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    auditer(pool.get_ref(), &req, admin.id, "FILE_BATAILLE_REORDONNEE", "bataille", Some(bataille_id), None,
        Some(serde_json::json!({ "ordre": body.ids }))).await;
    Ok(ok(vue_admin(pool.get_ref(), bataille_id).await?))
}

/// DELETE /api/admin/jeu/batailles/{id}/photos/{photo_id} : retrait. Si la
/// photo est en lice, la résolution annule la manche (FR-014).
pub async fn retirer_photo(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (bataille_id, photo_id) = chemin.into_inner();
    let fait = sqlx::query(
        "UPDATE jeu.photo_bataille SET retiree_at = NOW()
          WHERE id = $1 AND bataille_id = $2 AND retiree_at IS NULL",
    )
    .bind(photo_id)
    .bind(bataille_id)
    .execute(pool.get_ref())
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Photo introuvable".into()));
    }
    auditer(pool.get_ref(), &req, admin.id, "PHOTO_BATAILLE_RETIREE", "photo_bataille", Some(photo_id),
        None, Some(serde_json::json!({ "bataille_id": bataille_id }))).await;
    Ok(ok(vue_admin(pool.get_ref(), bataille_id).await?))
}

/// GET /api/admin/jeu/batailles/{id}/suivi
pub async fn suivi(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let id = chemin.into_inner();
    batailles::resoudre_bataille(pool.get_ref(), id).await?;
    charger(pool.get_ref(), id).await?;
    let mut conn = pool.acquire().await?;
    let manche = batailles::manche_ouverte(&mut conn, id).await?;
    drop(conn);
    let (comptees, ecartees): (i64, i64) = match &manche {
        Some(m) => sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE comptee), COUNT(*) FILTER (WHERE NOT comptee)
               FROM jeu.voix_bataille WHERE manche_id = $1",
        )
        .bind(m.id)
        .fetch_one(pool.get_ref())
        .await?,
        None => (0, 0),
    };
    Ok(ok(SuiviBataille {
        manche,
        voix_comptees: comptees,
        voix_ecartees: ecartees,
        classement: batailles::classement(pool.get_ref(), id).await?,
        historique: batailles::historique(pool.get_ref(), id, 500).await?,
    }))
}

/// GET /api/admin/jeu/batailles/sources?type=…&q= : photos de fiches
/// publiées, hébergées sur la plateforme (seules copiables, voir
/// `copier_photo_source`).
pub async fn sources(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<SourcesQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");
    let (table, alias, libelle, image) = match query.type_source.as_str() {
        "recette_culinaire" => ("country_profile.recette_culinaire", "rc", "rc.titre", "rc.images[1]"),
        "site_touristique" => (
            "country_profile.site_touristique", "st", "st.nom",
            "COALESCE(NULLIF(st.image_url, ''), st.images[1])",
        ),
        "personnalite_connue" => ("country_profile.personnalite_connue", "pc", "pc.nom_complet", "pc.portrait_url"),
        _ => return Err(ApiErreur::Validation("Type de source inconnu".into())),
    };
    let q = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty()).map(|q| format!("%{q}%"));
    let liste = sqlx::query_as::<_, SourcePhoto>(&format!(
        "SELECT $1::text AS type_source, {alias}.id AS source_id, {libelle} AS libelle,
                pa.nom AS pays, {image} AS image_url
           FROM {table} {alias}
           JOIN jeu.v_source s ON s.type_source = $1 AND s.source_id = {alias}.id AND s.visible
           JOIN country_profile.fiche_pays fp ON fp.id = {alias}.fiche_pays_id
           JOIN shared.pays pa ON pa.id = fp.pays_id
          WHERE {image} LIKE '/uploads/%'
            AND ($2::text IS NULL OR {libelle} ILIKE $2 OR pa.nom ILIKE $2)
          ORDER BY pa.nom, {libelle} LIMIT 30"
    ))
    .bind(&query.type_source)
    .bind(&q)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(liste))
}
