//! Back-office AfroZMarket (migration 56) : vérification des acteurs inscrits,
//! filières de chaque pays.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::zlecaf::charger_acteur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::zlecaf::*;
use crate::services::audit;
use crate::verifier_permission;
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn slugifier(nom: &str) -> String {
    let mut s = String::new();
    for c in nom.to_lowercase().chars() {
        let c = match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'ù' | 'û' | 'ü' => 'u',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ç' => 'c',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    s.trim_end_matches('-').chars().take(60).collect()
}

// ─── GET /api/admin/zlecaf/acteurs?etat= ─────────────────────────────────────
pub async fn lister_acteurs(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<AdminActeurQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "voir");
    let etat = query
        .etat
        .as_deref()
        .filter(|e| ["en_attente", "publie", "refuse", "suspendu"].contains(e));
    let page = query.page.unwrap_or(1).max(1);
    let par_page = query.par_page.unwrap_or(20).clamp(1, 100);

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
         WHERE a.deleted_at IS NULL AND ($1::text IS NULL OR a.etat = $1)",
    )
    .bind(etat)
    .fetch_one(pool.get_ref())
    .await?;

    // La file d'attente se lit de la plus ancienne à la plus récente.
    let lignes = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES} FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.deleted_at IS NULL AND ($1::text IS NULL OR a.etat = $1)
         ORDER BY (a.etat = 'en_attente') DESC,
                  CASE WHEN a.etat = 'en_attente' THEN a.updated_at END ASC,
                  a.updated_at DESC
         LIMIT $2 OFFSET $3"
    ))
    .bind(etat)
    .bind(par_page)
    .bind((page - 1) * par_page)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(ActeurListeResponse {
        acteurs: lignes.into_iter().map(|a| a.vers_reponse(true)).collect(),
        total,
        page,
        par_page,
    }))
}

/// Change l'état d'un acteur et journalise la décision.
async fn decider(
    admin: &AdminUtilisateur,
    pool: &PgPool,
    req: &HttpRequest,
    id: Uuid,
    etat: &str,
    motif: Option<String>,
) -> Result<HttpResponse, ApiErreur> {
    let avant = charger_acteur(pool, id).await?;
    sqlx::query(
        "UPDATE marketplace.acteur_zlecaf SET
            etat = $2, motif_refus = $3,
            valide_par = CASE WHEN $2 = 'publie' THEN $4 ELSE valide_par END,
            valide_at  = CASE WHEN $2 = 'publie' THEN NOW() ELSE valide_at END,
            updated_at = NOW()
         WHERE id = $1",
    )
    .bind(id)
    .bind(etat)
    .bind(&motif)
    .bind(admin.id)
    .execute(pool)
    .await?;

    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(
        pool,
        Some(admin.id),
        "UPDATE",
        "marketplace",
        "acteur_zlecaf",
        Some(id),
        Some(serde_json::json!({ "etat": avant.etat })),
        Some(serde_json::json!({ "etat": etat, "motif": motif })),
        ip.as_deref(),
        ua.as_deref(),
    )
    .await;

    let acteur = charger_acteur(pool, id).await?;
    Ok(ok(acteur.vers_reponse(true)))
}

// ─── POST /api/admin/zlecaf/acteurs/{id}/publier ─────────────────────────────
pub async fn publier_acteur(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    decider(&admin, pool.get_ref(), &req, chemin.into_inner(), "publie", None).await
}

// ─── POST /api/admin/zlecaf/acteurs/{id}/refuser ─────────────────────────────
pub async fn refuser_acteur(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let motif = body
        .motif
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .ok_or_else(|| ApiErreur::Validation("Indiquez le motif du refus : l'auteur le lira.".into()))?
        .to_string();
    decider(&admin, pool.get_ref(), &req, chemin.into_inner(), "refuse", Some(motif)).await
}

// ─── POST /api/admin/zlecaf/acteurs/{id}/suspendre ───────────────────────────
pub async fn suspendre_acteur(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let motif = body.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
    decider(&admin, pool.get_ref(), &req, chemin.into_inner(), "suspendu", motif).await
}

// ─── GET /api/admin/zlecaf/pays ──────────────────────────────────────────────
pub async fn lister_pays(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "voir");
    let pays = sqlx::query_as::<_, AdminPaysFilieresResponse>(
        "SELECT p.id, p.nom, upper(p.code_iso2) AS code_iso2,
                (SELECT COUNT(*) FROM marketplace.filiere_pays fp WHERE fp.pays_id = p.id) AS nb_filieres
         FROM shared.pays p
         WHERE p.continent = 'Afrique' AND p.actif = TRUE AND p.code_iso2 IS NOT NULL
         ORDER BY p.nom",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(pays))
}

// ─── PUT /api/admin/zlecaf/pays/{iso2}/filieres ──────────────────────────────
/// Remplace les filières d'un pays ; la position dans la liste donne le rang.
pub async fn remplacer_filieres_pays(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
    body: web::Json<FilieresPaysBody>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let iso2 = chemin.into_inner().trim().to_uppercase();
    let pays_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM shared.pays WHERE upper(code_iso2) = $1 AND continent = 'Afrique'",
    )
    .bind(&iso2)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Pays introuvable".into()))?;

    if body.filieres.len() > MAX_FILIERES_PAYS {
        return Err(ApiErreur::Validation("Dix filières au plus par pays.".into()));
    }
    let ids: Vec<Uuid> = body.filieres.iter().map(|f| f.filiere_id).collect();
    let distincts: std::collections::HashSet<_> = ids.iter().collect();
    if distincts.len() != ids.len() {
        return Err(ApiErreur::Validation("Une filière apparaît deux fois.".into()));
    }

    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM marketplace.filiere_pays WHERE pays_id = $1")
        .bind(pays_id)
        .execute(&mut *tx)
        .await?;
    for (i, f) in body.filieres.iter().enumerate() {
        let precision = f
            .precision
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(300).collect::<String>());
        sqlx::query(
            "INSERT INTO marketplace.filiere_pays (pays_id, filiere_id, rang, precision)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(pays_id)
        .bind(f.filiere_id)
        .bind((i + 1) as i16)
        .bind(precision)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiErreur::Validation("Filière inconnue.".into()))?;
    }
    tx.commit().await?;

    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        "UPDATE",
        "marketplace",
        "filiere_pays",
        Some(pays_id),
        None,
        Some(serde_json::json!({ "filieres": ids })),
        ip.as_deref(),
        ua.as_deref(),
    )
    .await;

    Ok(ok(serde_json::json!({ "pays": iso2, "nb_filieres": ids.len() })))
}

// ─── POST /api/admin/zlecaf/filieres ─────────────────────────────────────────
pub async fn creer_filiere(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    body: web::Json<NouvelleFiliere>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let nom = body.nom.trim();
    if nom.is_empty() || nom.chars().count() > 100 {
        return Err(ApiErreur::Validation("Le nom est requis (100 caractères au plus).".into()));
    }
    if !["agriculture", "mines", "energie", "peche_elevage", "industrie", "services"]
        .contains(&body.famille.as_str())
    {
        return Err(ApiErreur::Validation("Famille invalide.".into()));
    }
    let slug = slugifier(nom);
    if slug.is_empty() {
        return Err(ApiErreur::Validation("Nom invalide.".into()));
    }
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO marketplace.filiere (slug, nom, famille) VALUES ($1, $2, $3)
         ON CONFLICT (slug) DO NOTHING RETURNING id",
    )
    .bind(&slug)
    .bind(nom)
    .bind(&body.famille)
    .fetch_optional(pool.get_ref())
    .await?;
    let id = id.ok_or_else(|| ApiErreur::Conflit("Cette filière existe déjà.".into()))?;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id, "slug": slug, "nom": nom, "famille": body.famille })),
        error: None,
    }))
}
