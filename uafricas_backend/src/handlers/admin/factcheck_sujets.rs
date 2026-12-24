//! Back-office d'Afrofactcheck (migration 97), sous `/api/admin/factcheck-sujets` :
//!
//!   GET  /?file=relecture|a_verifier|verifies&q=&page=
//!   PUT  /{id}             corriger la fiche (réponse, source, verdict…)
//!   POST /{id}/accepter    un sujet de membre paraît
//!   POST /{id}/refuser     avec un motif, que le membre lit
//!   POST /{id}/verifier    un jeu de la liste devient jouable
//!   POST /{id}/retirer     un jeu jouable repart en vérification
//!
//! L'agent ne valide jamais seul un sujet orange ou rouge : la décision passe
//! ici, et elle est journalisée.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::paragraphe;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::audit;
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::factcheck::PAGE;
use crate::{verifier_permission, ApiResponse};

const PAR_PAGE: i64 = 25;

fn ok(data: Value) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

async fn journaliser(pool: &PgPool, req: &HttpRequest, admin: Uuid, action: &str, id: Uuid, apres: Value) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(admin), action, "governance", "factcheck", Some(id), None, Some(apres), ip.as_deref(), ua.as_deref()).await;
}

#[derive(Deserialize)]
pub struct Filtre {
    file: Option<String>,
    q: Option<String>,
    page: Option<i64>,
}

pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>, q: web::Query<Filtre>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let file = match q.file.as_deref() {
        Some("a_verifier") => "f.origine = 'africans' AND f.etat = 'brouillon'",
        Some("verifies") => "f.origine = 'africans' AND f.etat = 'publie'",
        _ => "f.origine = 'membre' AND f.relecture = 'en_attente'",
    };
    let page = q.page.unwrap_or(1).clamp(1, 1000);
    let motif = q.q.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(|t| format!("%{}%", t.to_lowercase()));
    let v: Value = sqlx::query_scalar(&format!(
        "WITH l AS (SELECT f.* FROM governance.factcheck f
                     WHERE f.deleted_at IS NULL AND {file} AND ($1::TEXT IS NULL OR LOWER(f.contenu) LIKE $1))
         SELECT jsonb_build_object('total', (SELECT COUNT(*) FROM l), 'page', $2, 'par_page', {PAR_PAGE},
            'sujets', COALESCE((SELECT jsonb_agg(jsonb_build_object(
                'id', x.id, 'code', x.code, 'origine', x.origine, 'phrase', x.contenu, 'portee', x.portee, 'theme', x.theme,
                'pays', x.pays_iso, 'verdict', x.verdict, 'reponse', x.reponse, 'detail', x.detail,
                'source_nom', x.source_nom, 'source_lien', x.source_lien, 'source_a_remplacer', x.source_a_remplacer,
                'morceaux', x.morceaux, 'morceau_faux', x.morceau_faux, 'mot_juste', x.mot_juste, 'facon', x.facon, 'cible', x.cible,
                'controle', x.controle, 'controle_detail', x.controle_detail, 'verifie_le', x.verifie_le, 'cree_le', x.created_at,
                'auteur', (SELECT btrim(u.prenom || ' ' || u.nom) FROM iam.utilisateur u WHERE u.id = x.cree_par AND x.origine = 'membre'),
                'proche', (SELECT p.contenu FROM governance.factcheck p WHERE p.id::TEXT = x.controle_detail->>'proche'))
                ORDER BY x.created_at, x.code)
              FROM (SELECT * FROM l ORDER BY created_at, code LIMIT {PAR_PAGE} OFFSET ($2 - 1) * {PAR_PAGE}) x), '[]'))"
    ))
    .bind(motif)
    .bind(page)
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct Fiche {
    phrase: String,
    verdict: String,
    reponse: String,
    detail: Option<String>,
    source_nom: Option<String>,
    source_lien: Option<String>,
}

pub async fn modifier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Fiche>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = id.into_inner();
    let phrase = crate::handlers::humantech::ligne(&corps.phrase);
    if !(10..=200).contains(&phrase.chars().count()) {
        return Err(ApiErreur::Validation("La phrase doit faire entre 10 et 200 caractères.".into()));
    }
    if !matches!(corps.verdict.as_str(), "vrai" | "faux" | "partiellement_vrai") {
        return Err(ApiErreur::Validation("Verdict inconnu.".into()));
    }
    let lien = corps.source_lien.as_deref().map(str::trim).filter(|l| !l.is_empty());
    if lien.is_some_and(|l| !lien_https_valide(l)) {
        return Err(ApiErreur::Validation("Le lien de la source doit commencer par https://.".into()));
    }
    // « Le mot qui ment » ne vaut que pour la phrase exacte et un verdict faux.
    let n = sqlx::query(
        "UPDATE governance.factcheck SET
                morceaux = CASE WHEN contenu = $2 AND $3 = 'faux' THEN morceaux END,
                morceau_faux = CASE WHEN contenu = $2 AND $3 = 'faux' THEN morceau_faux END,
                mot_juste = CASE WHEN contenu = $2 AND $3 = 'faux' THEN mot_juste END,
                contenu = $2, verdict = $3, reponse = $4, detail = $5, source_nom = $6, source_lien = $7,
                source_a_remplacer = source_a_remplacer AND source_lien IS NOT DISTINCT FROM $7,
                verifie_par = CASE WHEN origine = 'africans' THEN $8 ELSE verifie_par END,
                search_vector = to_tsvector('french', $2), updated_at = NOW()
          WHERE id = $1 AND origine IN ('africans', 'membre') AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(&phrase)
    .bind(&corps.verdict)
    .bind(paragraphe(&corps.reponse))
    .bind(corps.detail.as_deref().map(paragraphe).filter(|d| !d.is_empty()))
    .bind(corps.source_nom.as_deref().map(paragraphe).filter(|d| !d.is_empty()))
    .bind(lien)
    .bind(admin.id)
    .execute(pool.get_ref())
    .await
    .map_err(|_| ApiErreur::Validation("Un jeu publié garde une réponse et une source en https://.".into()))?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Sujet introuvable.".into()));
    }
    journaliser(pool.get_ref(), &req, admin.id, "UPDATE", id, json!({ "verdict": corps.verdict, "phrase": phrase })).await;
    ok(json!({ "id": id }))
}

pub async fn accepter(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE governance.factcheck SET etat = 'publie', relecture = 'acceptee', motif_refus = NULL, verifie_le = NOW(), verifie_par = $2,
                vote_ouvert_le = CASE WHEN facon = 'vote' THEN NOW() END,
                vote_ferme_le = CASE WHEN facon = 'vote' THEN NOW() + INTERVAL '24 hours' END, updated_at = NOW()
          WHERE id = $1 AND origine = 'membre' AND relecture = 'en_attente' AND cree_par <> $2 AND deleted_at IS NULL
          RETURNING cree_par",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(pool)
    .await?;
    // Personne ne valide son propre sujet.
    let auteur = auteur.ok_or_else(|| ApiErreur::Conflit("Ce sujet n’attend plus de décision, ou il est le vôtre.".into()))?;
    let lien = format!("{PAGE}?sujet={id}");
    notification::creer_notification(pool, auteur, "jeu.factcheck_sujet", "Votre sujet Afrofactcheck est vérifié et publié.", Some(&lien)).await;
    journaliser(pool, &req, admin.id, "VALIDATION", id, json!({ "etat": "publie" })).await;
    ok(json!({ "id": id }))
}

#[derive(Deserialize)]
pub struct Refus {
    motif: String,
}

pub async fn refuser(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Refus>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let motif = paragraphe(&corps.motif);
    if !(5..=400).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation("Donnez un motif de 5 à 400 caractères.".into()));
    }
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE governance.factcheck SET etat = 'brouillon', relecture = 'refusee', motif_refus = $2, updated_at = NOW()
          WHERE id = $1 AND origine = 'membre' AND relecture = 'en_attente' AND deleted_at IS NULL RETURNING cree_par",
    )
    .bind(id)
    .bind(&motif)
    .fetch_optional(pool)
    .await?;
    let auteur = auteur.ok_or_else(|| ApiErreur::Conflit("Ce sujet n’attend plus de décision.".into()))?;
    let lien = format!("{PAGE}?sujet={id}");
    notification::creer_notification(pool, auteur, "jeu.factcheck_sujet", &format!("Votre sujet Afrofactcheck n’est pas publié : {motif}"), Some(&lien)).await;
    journaliser(pool, &req, admin.id, "REFUS", id, json!({ "motif": motif })).await;
    ok(json!({ "id": id }))
}

pub async fn verifier(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = id.into_inner();
    let n = sqlx::query(
        "UPDATE governance.factcheck SET etat = 'publie', verifie_le = NOW(), verifie_par = $2, updated_at = NOW()
          WHERE id = $1 AND origine = 'africans' AND etat = 'brouillon' AND deleted_at IS NULL AND NOT source_a_remplacer
            AND verdict IN ('vrai', 'faux', 'partiellement_vrai') AND btrim(COALESCE(reponse, '')) <> '' AND source_lien ~ '^https://'",
    )
    .bind(id)
    .bind(admin.id)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Validation("Il manque une réponse, un verdict, ou une source sûre en https:// (celle d’origine est à remplacer).".into()));
    }
    journaliser(pool.get_ref(), &req, admin.id, "VALIDATION", id, json!({ "etat": "publie" })).await;
    ok(json!({ "id": id }))
}

pub async fn retirer(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = id.into_inner();
    let n = sqlx::query(
        "UPDATE governance.factcheck SET etat = 'brouillon', verifie_le = NULL, verifie_par = $2, updated_at = NOW()
          WHERE id = $1 AND origine = 'africans' AND etat = 'publie' AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(admin.id)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("Ce jeu n’est pas publié.".into()));
    }
    journaliser(pool.get_ref(), &req, admin.id, "RETRAIT", id, json!({ "etat": "brouillon" })).await;
    ok(json!({ "id": id }))
}
