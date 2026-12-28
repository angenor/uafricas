//! Ideaforces au back-office (migration 100), sous `/api/admin/ideaforces` :
//!
//!   GET|POST   /rendez-vous            concours de la semaine, consultations du mois
//!   PUT|DELETE /rendez-vous/{id}
//!   GET        /documents              notes, alertes et études parues
//!                                      (ajout et retrait : `/api/ideaforces/documents`)
//!   GET        /signalements           contenus signalés ou cachés
//!   POST       /contenus/{type}/{id}   cacher ou remettre un commentaire, un avis, une contribution
//!                                      (une idée : `/api/ideaforces/idees/{id}/cacher`)
//!   GET        /recompenses            offres des sponsors
//!   POST       /recompenses/{id}/retirer
//!
//! Lire demande `gouvernance.voir`, agir `gouvernance.modifier`.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::ligne;
use crate::handlers::ideaforces::{RendezVous, RDV_COLONNES};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::audit;
use crate::services::ideaforces::{periode, LISTES, PAGE};
use crate::{verifier_permission, ApiResponse};

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn invalide(texte: &str) -> ApiErreur {
    ApiErreur::Validation(texte.to_string())
}

async fn journal(pool: &PgPool, req: &HttpRequest, admin: Uuid, action: &str, table: &str, id: Uuid, etat: Option<Value>) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(admin), action, "governance", table, Some(id), None, etat, ip.as_deref(), ua.as_deref()).await;
}

pub async fn lister_rendez_vous(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let lignes: Vec<RendezVous> =
        sqlx::query_as(&format!("SELECT {RDV_COLONNES} FROM governance.ideaforces_rendez_vous ORDER BY debut DESC, genre LIMIT 100"))
            .fetch_all(pool.get_ref())
            .await?;
    let participations: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT r.id, (SELECT COUNT(*) FROM governance.ideaforces_avis a WHERE a.rendez_vous_id = r.id)
                    + (SELECT COUNT(*) FROM governance.idea_force i WHERE i.rendez_vous_id = r.id AND i.deleted_at IS NULL)
           FROM governance.ideaforces_rendez_vous r",
    )
    .fetch_all(pool.get_ref())
    .await?;
    let aujourdhui = Utc::now().date_naive();
    Ok(ok(lignes
        .into_iter()
        .map(|r| {
            let etat = if r.debut > aujourdhui { "a_venir" } else if r.fin < aujourdhui { "termine" } else { "en_cours" };
            json!({ "id": r.id, "genre": r.genre, "question": r.question, "theme": r.theme, "sujet": r.sujet, "choix": r.choix,
                    "favorables": r.favorables, "debut": r.debut, "fin": r.fin, "suite": r.suite, "etat": etat,
                    "participations": participations.iter().find(|p| p.0 == r.id).map_or(0, |p| p.1) })
        })
        .collect()))
}

#[derive(Deserialize)]
pub struct RendezVousRequete {
    genre: String,
    question: String,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    sujet: String,
    #[serde(default)]
    choix: Vec<String>,
    #[serde(default)]
    favorables: Vec<String>,
    /// Un jour de la semaine, ou du mois : la période en est déduite.
    jour: NaiveDate,
    #[serde(default)]
    suite: String,
}

struct Valide {
    question: String,
    theme: String,
    sujet: Option<String>,
    choix: Vec<String>,
    favorables: Vec<String>,
    debut: NaiveDate,
    fin: NaiveDate,
    suite: Option<String>,
}

fn valider(r: &RendezVousRequete) -> Result<Valide, ApiErreur> {
    let question = ligne(&r.question);
    if !(5..=200).contains(&question.chars().count()) {
        return Err(invalide("Écrivez la question en 5 à 200 caractères."));
    }
    let suite = Some(ligne(&r.suite)).filter(|s| !s.is_empty());
    if suite.as_ref().is_some_and(|s| s.chars().count() > 120) {
        return Err(invalide("La suite donnée tient en 120 caractères."));
    }
    let (debut, fin) = periode(&r.genre, r.jour);
    if r.genre == "concours" {
        let d = LISTES.defi(&r.sujet).ok_or_else(|| invalide("Choisissez un défi de la liste."))?;
        return Ok(Valide { question, theme: d.theme.clone(), sujet: Some(d.titre.clone()), choix: vec![], favorables: vec![], debut, fin, suite });
    }
    if r.genre != "consultation" {
        return Err(invalide("Choisissez un concours ou une consultation."));
    }
    if LISTES.theme(&r.theme).is_none() {
        return Err(invalide("Choisissez un thème."));
    }
    let mut choix: Vec<String> = Vec::new();
    for c in r.choix.iter().map(|c| ligne(c)).filter(|c| !c.is_empty()) {
        if c.chars().count() > 60 {
            return Err(invalide("Une réponse tient en 60 caractères."));
        }
        if !choix.contains(&c) {
            choix.push(c);
        }
    }
    let favorables: Vec<String> = choix.iter().filter(|c| r.favorables.iter().any(|f| ligne(f) == **c)).cloned().collect();
    if !(2..=6).contains(&choix.len()) || favorables.is_empty() {
        return Err(invalide("Donnez 2 à 6 réponses, et dites lesquelles sont favorables."));
    }
    Ok(Valide { question, theme: r.theme.clone(), sujet: None, choix, favorables, debut, fin, suite })
}

fn deja_pris(e: sqlx::Error) -> ApiErreur {
    match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => ApiErreur::Conflit("Cette période a déjà le sien.".into()),
        _ => e.into(),
    }
}

pub async fn creer_rendez_vous(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    corps: web::Json<RendezVousRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let v = valider(&corps)?;
    if v.fin < Utc::now().date_naive() {
        return Err(invalide("Cette période est déjà passée."));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governance.ideaforces_rendez_vous (genre, question, theme, sujet, choix, favorables, debut, fin, suite, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(&corps.genre)
    .bind(&v.question)
    .bind(&v.theme)
    .bind(&v.sujet)
    .bind(&v.choix)
    .bind(&v.favorables)
    .bind(v.debut)
    .bind(v.fin)
    .bind(&v.suite)
    .bind(admin.id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(deja_pris)?;
    journal(pool.get_ref(), &req, admin.id, "CREATE", "ideaforces_rendez_vous", id, None).await;
    Ok(ok(json!({ "id": id })))
}

/// Dès qu'un membre a participé, seuls la question (faute de frappe) et la
/// suite donnée changent encore : on ne vote pas deux fois sur autre chose.
pub async fn modifier_rendez_vous(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
    corps: web::Json<RendezVousRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let v = valider(&corps)?;
    let mut tx = pool.begin().await?;
    let avant: RendezVous =
        sqlx::query_as(&format!("SELECT {RDV_COLONNES} FROM governance.ideaforces_rendez_vous WHERE id = $1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Ce rendez-vous n’existe plus.".into()))?;
    if avant.genre != corps.genre {
        return Err(invalide("Un concours ne devient pas une consultation."));
    }
    let fond_change = avant.theme != v.theme || avant.sujet != v.sujet || avant.choix != v.choix || avant.favorables != v.favorables || avant.debut != v.debut;
    if fond_change && participe(&mut tx, id).await? {
        return Err(ApiErreur::Conflit("Des membres ont déjà participé : seules la question et la suite donnée se modifient.".into()));
    }
    sqlx::query(
        "UPDATE governance.ideaforces_rendez_vous SET question = $2, theme = $3, sujet = $4, choix = $5, favorables = $6,
                debut = $7, fin = $8, suite = $9 WHERE id = $1",
    )
    .bind(id)
    .bind(&v.question)
    .bind(&v.theme)
    .bind(&v.sujet)
    .bind(&v.choix)
    .bind(&v.favorables)
    .bind(v.debut)
    .bind(v.fin)
    .bind(&v.suite)
    .execute(&mut *tx)
    .await
    .map_err(deja_pris)?;
    tx.commit().await?;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "ideaforces_rendez_vous", id, None).await;
    Ok(ok(json!({})))
}

async fn participe(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, id: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM governance.ideaforces_avis WHERE rendez_vous_id = $1)
             OR EXISTS(SELECT 1 FROM governance.idea_force WHERE rendez_vous_id = $1)
             OR EXISTS(SELECT 1 FROM governance.ideaforces_sponsor WHERE rendez_vous_id = $1)",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?)
}

pub async fn supprimer_rendez_vous(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT 1 FROM governance.ideaforces_rendez_vous WHERE id = $1 FOR UPDATE").bind(id).execute(&mut *tx).await?;
    if participe(&mut tx, id).await? {
        return Err(ApiErreur::Conflit("Des membres ont déjà participé : il ne se supprime plus.".into()));
    }
    let fait = sqlx::query("DELETE FROM governance.ideaforces_rendez_vous WHERE id = $1").bind(id).execute(&mut *tx).await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Ce rendez-vous n’existe plus.".into()));
    }
    tx.commit().await?;
    journal(pool.get_ref(), &req, admin.id, "DELETE", "ideaforces_rendez_vous", id, None).await;
    Ok(ok(json!({})))
}

pub async fn lister_documents(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let lignes: Vec<(Uuid, Option<String>, String, String, Option<String>, Option<String>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, pays::TEXT, type, titre, pour, lien, created_at FROM governance.ideaforces_document
          WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT 300",
    )
    .fetch_all(pool.get_ref())
    .await?;
    let suivis: Vec<(String, i64)> =
        sqlx::query_as("SELECT titre, COUNT(*) FROM governance.ideaforces_suivi GROUP BY titre").fetch_all(pool.get_ref()).await?;
    Ok(ok(json!({
        "documents": lignes.into_iter().map(|(id, pays, genre, titre, pour, lien, date)| json!({
            "id": id, "pays": pays.map(|c| LISTES.nom_pays(Some(&c), Some(&c))), "type": genre, "titre": titre,
            "pour": pour, "lien": lien, "date": date })).collect::<Vec<_>>(),
        "etudes": LISTES.etudes.iter().map(|e| json!({
            "titre": e, "suivis": suivis.iter().find(|s| &s.0 == e).map_or(0, |s| s.1) })).collect::<Vec<_>>(),
    })))
}

/// Tout ce qui a été signalé ou caché, le plus signalé d'abord. Le nombre de
/// signalements ne sort que d'ici.
pub async fn lister_signalements(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let lignes: Vec<(Value,)> = sqlx::query_as(
        "WITH contenus AS (
            SELECT 'idee' AS genre, i.id, i.id AS idee_id, i.titre AS texte, i.cree_par AS auteur_id, i.etat = 'suspendu' AS cache,
                   i.cachee_par, i.signalements_depuis AS depuis, i.created_at
              FROM governance.idea_force i WHERE i.deleted_at IS NULL
            UNION ALL SELECT 'commentaire', c.id, c.idee_id, c.texte, c.membre_id, c.cache, NULL, NULL, c.created_at
              FROM governance.ideaforces_commentaire c
            UNION ALL SELECT 'avis', a.id, NULL, a.texte, a.membre_id, a.cache, NULL, NULL, a.created_at
              FROM governance.ideaforces_avis a
            UNION ALL SELECT 'contribution', b.id, NULL, b.texte, b.membre_id, b.cache, NULL, NULL, b.created_at
              FROM governance.ideaforces_contribution b),
         comptes AS (
            SELECT c.genre, c.id, COUNT(s.id) AS nombre, MAX(s.created_at) AS dernier,
                   COALESCE(array_agg(DISTINCT s.motif) FILTER (WHERE s.id IS NOT NULL), '{}') AS motifs
              FROM contenus c JOIN governance.ideaforces_signalement s ON s.cible_type = c.genre AND s.cible_id = c.id
               AND s.created_at > COALESCE(c.depuis, '-infinity') GROUP BY c.genre, c.id)
         SELECT jsonb_build_object('genre', c.genre, 'id', c.id, 'idee', c.idee_id, 'texte', c.texte, 'cache', c.cache,
                    'cacheePar', c.cachee_par, 'auteur', btrim(u.prenom || ' ' || u.nom), 'auteurId', u.id,
                    'nombre', COALESCE(n.nombre, 0), 'motifs', COALESCE(n.motifs, '{}'), 'date', c.created_at)
           FROM contenus c JOIN iam.utilisateur u ON u.id = c.auteur_id LEFT JOIN comptes n ON n.genre = c.genre AND n.id = c.id
          WHERE c.cache OR n.nombre > 0
          ORDER BY COALESCE(n.nombre, 0) DESC, c.created_at DESC LIMIT 200",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().map(|l| l.0).collect()))
}

#[derive(Deserialize)]
pub struct CacherRequete {
    cacher: bool,
}

pub async fn cacher_contenu(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<(String, Uuid)>,
    corps: web::Json<CacherRequete>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (genre, id) = chemin.into_inner();
    let table = match genre.as_str() {
        "commentaire" => "ideaforces_commentaire",
        "avis" => "ideaforces_avis",
        "contribution" => "ideaforces_contribution",
        _ => return Err(invalide("Contenu inconnu.")),
    };
    let mut tx = pool.begin().await?;
    let fait = sqlx::query(&format!("UPDATE governance.{table} SET cache = $2 WHERE id = $1"))
        .bind(id)
        .bind(corps.cacher)
        .execute(&mut *tx)
        .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Ce contenu n’existe plus.".into()));
    }
    if !corps.cacher {
        // Remis en ligne : les anciens signalements ne comptent plus.
        sqlx::query("DELETE FROM governance.ideaforces_signalement WHERE cible_type = $1 AND cible_id = $2")
            .bind(&genre)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", table, id, Some(json!({ "cacher": corps.cacher }))).await;
    Ok(ok(json!({})))
}

pub async fn lister_recompenses(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let lignes: Vec<(Value,)> = sqlx::query_as(
        "SELECT jsonb_build_object('id', s.id, 'sponsor', s.sponsor, 'lot', s.lot, 'cible', s.cible, 'etat', s.etat,
                    'membre', btrim(m.prenom || ' ' || m.nom), 'membreId', m.id, 'voteFin', s.vote_fin, 'echeance', s.echeance,
                    'gagnant', CASE WHEN g.id IS NOT NULL THEN btrim(g.prenom || ' ' || g.nom) END, 'gagnantId', g.id)
           FROM governance.ideaforces_sponsor s JOIN iam.utilisateur m ON m.id = s.membre_id
           LEFT JOIN iam.utilisateur g ON g.id = s.gagnant_id
          ORDER BY s.created_at DESC LIMIT 200",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().map(|l| l.0).collect()))
}

/// Retirer une annonce douteuse : son auteur ne peut plus en proposer.
pub async fn retirer_recompense(
    req: HttpRequest,
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let id = chemin.into_inner();
    let (membre, lot): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.ideaforces_sponsor SET etat = 'retire' WHERE id = $1 AND etat = 'promis' RETURNING membre_id, lot",
    )
    .bind(id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette annonce est déjà close.".into()))?;
    notification::creer_notification(
        pool.get_ref(),
        membre,
        "ideaforces.recompense_retiree",
        &format!("L’équipe d’AfricanS a retiré votre annonce « {lot} »."),
        Some(&format!("{PAGE}/recompenses")),
    )
    .await;
    journal(pool.get_ref(), &req, admin.id, "UPDATE", "ideaforces_sponsor", id, Some(json!({ "etat": "retire" }))).await;
    Ok(ok(json!({})))
}
