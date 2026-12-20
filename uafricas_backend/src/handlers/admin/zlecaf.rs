//! Back-office AfroZmarket (migration 56) : vérification des acteurs inscrits,
//! filières de chaque pays.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::zlecaf_referent::{decider_acteur, trancher_revendication};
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

/// Même règle que pour un référent : voir `zlecaf_referent::decider_acteur`.
async fn decider(
    admin: &AdminUtilisateur,
    pool: &PgPool,
    req: &HttpRequest,
    id: Uuid,
    etat: &str,
    motif: Option<String>,
) -> Result<HttpResponse, ApiErreur> {
    Ok(ok(decider_acteur(pool, admin.id, req, id, etat, motif).await?))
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

// ═══ Lancement pays par pays, référents, revendications (migration 67) ═══════

async fn pays_par_iso(pool: &PgPool, iso2: &str) -> Result<(Uuid, String), ApiErreur> {
    sqlx::query_as(
        "SELECT id, nom FROM shared.pays WHERE upper(code_iso2) = $1 AND continent = 'Afrique'",
    )
    .bind(iso2.trim().to_uppercase())
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Pays introuvable".into()))
}

// ─── GET /api/admin/zlecaf/lancement ─────────────────────────────────────────
pub async fn lister_lancement(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "voir");
    let mut lignes = sqlx::query_as::<_, LancementAdminResponse>(
        "SELECT p.id, p.nom, upper(p.code_iso2) AS code_iso2,
                COALESCE(lp.etat, 'bientot') AS lancement, lp.ouvert_at,
                (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
                 WHERE a.pays_id = p.id AND a.etat = 'publie' AND a.deleted_at IS NULL) AS nb_publies,
                (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
                 WHERE a.pays_id = p.id AND a.etat = 'en_attente' AND a.deleted_at IS NULL) AS nb_en_attente,
                (SELECT COUNT(*) FROM marketplace.revendication_acteur rv
                 JOIN marketplace.acteur_zlecaf a ON a.id = rv.acteur_id
                 WHERE a.pays_id = p.id AND rv.etat = 'en_attente') AS nb_revendications,
                COALESCE((
                    SELECT json_agg(json_build_object(
                        'id', r.id, 'utilisateur_id', u.id,
                        'nom', btrim(concat_ws(' ', u.prenom, u.nom)),
                        'email', u.email, 'depuis', r.created_at) ORDER BY r.created_at)
                    FROM marketplace.referent_pays r
                    JOIN iam.utilisateur u ON u.id = r.utilisateur_id
                    WHERE r.pays_id = p.id AND r.retire_at IS NULL
                ), '[]'::json)::text AS referents_json
         FROM shared.pays p
         LEFT JOIN marketplace.lancement_pays lp ON lp.pays_id = p.id
         WHERE p.continent = 'Afrique' AND p.actif = TRUE AND p.code_iso2 IS NOT NULL
         ORDER BY (COALESCE(lp.etat, 'bientot') = 'ouvert') DESC, p.nom",
    )
    .fetch_all(pool.get_ref())
    .await?;
    for l in &mut lignes {
        l.referents = serde_json::from_str(&l.referents_json).unwrap_or_default();
    }
    Ok(ok(lignes))
}

// ─── PUT /api/admin/zlecaf/lancement/{iso2} ──────────────────────────────────
pub async fn changer_lancement(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
    body: web::Json<LancementSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    if !["ouvert", "bientot"].contains(&body.etat.as_str()) {
        return Err(ApiErreur::Validation("État invalide.".into()));
    }
    let (pays_id, nom) = pays_par_iso(pool.get_ref(), &chemin).await?;
    // La date d'ouverture est gardée si le pays est refermé puis rouvert.
    sqlx::query(
        "INSERT INTO marketplace.lancement_pays (pays_id, etat, ouvert_at)
         VALUES ($1, $2, CASE WHEN $2 = 'ouvert' THEN NOW() END)
         ON CONFLICT (pays_id) DO UPDATE SET
            etat = EXCLUDED.etat,
            ouvert_at = COALESCE(marketplace.lancement_pays.ouvert_at, EXCLUDED.ouvert_at),
            updated_at = NOW()",
    )
    .bind(pays_id)
    .bind(&body.etat)
    .execute(pool.get_ref())
    .await?;
    audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        "UPDATE",
        "marketplace",
        "lancement_pays",
        Some(pays_id),
        None,
        Some(serde_json::json!({ "pays": nom, "etat": body.etat })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(serde_json::json!({ "pays_id": pays_id, "etat": body.etat })))
}

// ─── POST /api/admin/zlecaf/lancement/{iso2}/referents ───────────────────────
/// Nomme référent un membre ACTIF, désigné par son adresse e-mail.
pub async fn nommer_referent(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<String>,
    body: web::Json<ReferentSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let (pays_id, nom_pays) = pays_par_iso(pool.get_ref(), &chemin).await?;
    let email = body.email.trim().to_lowercase();
    let membre: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM iam.utilisateur
         WHERE lower(email) = $1 AND deleted_at IS NULL AND etat = 'actif'",
    )
    .bind(&email)
    .fetch_optional(pool.get_ref())
    .await?;
    let membre = membre.ok_or_else(|| {
        ApiErreur::Validation("Aucun membre actif n'a cette adresse : il doit d'abord s'inscrire.".into())
    })?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO marketplace.referent_pays (pays_id, utilisateur_id, nomme_par)
         VALUES ($1, $2, $3)
         ON CONFLICT (pays_id, utilisateur_id) WHERE retire_at IS NULL DO NOTHING
         RETURNING id",
    )
    .bind(pays_id)
    .bind(membre)
    .bind(admin.id)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some(id) = id else {
        return Err(ApiErreur::Validation("Ce membre est déjà référent de ce pays.".into()));
    };
    audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        "CREATE",
        "marketplace",
        "referent_pays",
        Some(id),
        None,
        Some(serde_json::json!({ "pays": nom_pays, "utilisateur_id": membre })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    crate::models::notification::creer_notification(
        pool.get_ref(),
        membre,
        crate::models::notification::marche::REFERENT_NOMME,
        &format!("Vous êtes référent AfroZmarket pour {nom_pays} : vous vérifiez les fiches de l'annuaire."),
        Some("/marche-africain/referent"),
    )
    .await;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id })),
        error: None,
    }))
}

// ─── DELETE /api/admin/zlecaf/referents/{id} ─────────────────────────────────
pub async fn retirer_referent(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let id = chemin.into_inner();
    let fait = sqlx::query(
        "UPDATE marketplace.referent_pays SET retire_at = NOW(), retire_par = $2
         WHERE id = $1 AND retire_at IS NULL",
    )
    .bind(id)
    .bind(admin.id)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if fait == 0 {
        return Err(ApiErreur::NonTrouve("Référent introuvable".into()));
    }
    audit::log_action(
        pool.get_ref(),
        Some(admin.id),
        "DELETE",
        "marketplace",
        "referent_pays",
        Some(id),
        None,
        None,
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(serde_json::json!({ "id": id })))
}

// ─── GET /api/admin/zlecaf/revendications?etat= ──────────────────────────────
pub async fn lister_revendications(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    query: web::Query<EtatQuery>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "voir");
    let etat = query.etat.as_deref().filter(|e| ["en_attente", "acceptee", "refusee"].contains(e));
    let lignes = sqlx::query_as::<_, RevendicationResponse>(&format!(
        "SELECT {REVENDICATION_COLONNES} FROM {REVENDICATION_FROM}
         WHERE ($1::text IS NULL OR r.etat = $1)
         ORDER BY (r.etat = 'en_attente') DESC, r.created_at DESC
         LIMIT 200"
    ))
    .bind(etat)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes))
}

// ─── POST /api/admin/zlecaf/revendications/{id}/{accepter,refuser} ───────────
pub async fn accepter_revendication(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    Ok(ok(trancher_revendication(pool.get_ref(), admin.id, &req, chemin.into_inner(), true, None).await?))
}

pub async fn refuser_revendication(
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
        .ok_or_else(|| ApiErreur::Validation("Indiquez le motif : le demandeur le lira.".into()))?
        .to_string();
    Ok(ok(trancher_revendication(pool.get_ref(), admin.id, &req, chemin.into_inner(), false, Some(motif)).await?))
}
