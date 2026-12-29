//! AfroZmarket : référents de pays et revendication des fiches publiques
//! (migration 67, étape 4 de la refonte).
//!
//! Un référent est un membre nommé par l'équipe pour un ou plusieurs pays.
//! Il tranche seul, comme l'équipe, mais seulement les fiches NATIONALES de
//! ses pays : les fiches continentales restent au back-office. Ses décisions
//! passent par les mêmes fonctions que celles de l'équipe (`decider_acteur`,
//! `trancher_revendication`) et sont journalisées dans l'audit.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::zlecaf::{charger_acteur, ecrire_complement, ecrire_filieres, valider_saisie};
use crate::models::notification::{creer_notification, marche};
use crate::models::zlecaf::*;
use crate::services::audit;
use crate::services::contacts_media::{normaliser_url, texte_non_vide};
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn exiger_utilisateur_id(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".to_string()))
}

fn motif_requis(motif: Option<&str>, texte: &str) -> Result<String, ApiErreur> {
    motif
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_string)
        .ok_or_else(|| ApiErreur::Validation(texte.into()))
}

// ─── Décisions partagées avec le back-office ─────────────────────────────────

/// Change l'état d'une fiche, journalise la décision et prévient l'auteur
/// quand ce n'est pas lui qui décide.
pub(crate) async fn decider_acteur(
    pool: &PgPool,
    decideur: Uuid,
    req: &HttpRequest,
    id: Uuid,
    etat: &str,
    motif: Option<String>,
) -> Result<ActeurResponse, ApiErreur> {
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
    .bind(decideur)
    .execute(pool)
    .await?;

    audit::log_action(
        pool,
        Some(decideur),
        "UPDATE",
        "marketplace",
        "acteur_zlecaf",
        Some(id),
        Some(serde_json::json!({ "etat": avant.etat })),
        Some(serde_json::json!({ "etat": etat, "motif": motif })),
        audit::extraire_ip(req).as_deref(),
        audit::extraire_user_agent(req).as_deref(),
    )
    .await;

    if avant.cree_par != decideur && avant.etat != etat {
        let message = match etat {
            "publie" => format!("Votre fiche « {} » est publiée dans l'annuaire AfroZmarket.", avant.nom),
            "refuse" => format!(
                "Votre fiche « {} » n'a pas été publiée : {}",
                avant.nom,
                motif.as_deref().unwrap_or("")
            ),
            _ => format!("Votre fiche « {} » est suspendue.", avant.nom),
        };
        creer_notification(
            pool,
            avant.cree_par,
            marche::FICHE_DECIDEE,
            &message,
            Some("/marche-africain/zlecaf/mes-fiches"),
        )
        .await;
    }

    Ok(charger_acteur(pool, id).await?.vers_reponse(true))
}

/// Accepte ou refuse une revendication. Acceptée, la fiche passe au
/// demandeur et devient une fiche d'inscription, vérifiée à cette date (le
/// lien avec l'organisation vient d'être contrôlé) ; les autres demandes en
/// cours sur la même fiche sont refusées avec un motif.
pub(crate) async fn trancher_revendication(
    pool: &PgPool,
    decideur: Uuid,
    req: &HttpRequest,
    id: Uuid,
    accepter: bool,
    motif: Option<String>,
) -> Result<RevendicationResponse, ApiErreur> {
    let mut tx = pool.begin().await?;
    let ligne: Option<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT acteur_id, demandeur_id, etat FROM marketplace.revendication_acteur
         WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (acteur_id, demandeur_id, etat) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Demande introuvable".into()))?;
    if etat != "en_attente" {
        return Err(ApiErreur::Validation("Cette demande a déjà été tranchée.".into()));
    }

    let nom_acteur: String =
        sqlx::query_scalar("SELECT nom FROM marketplace.acteur_zlecaf WHERE id = $1 FOR UPDATE")
            .bind(acteur_id)
            .fetch_one(&mut *tx)
            .await?;

    if accepter {
        sqlx::query(
            "UPDATE marketplace.acteur_zlecaf SET
                cree_par = $2, origine = 'inscription',
                valide_par = $3, valide_at = NOW(), updated_at = NOW()
             WHERE id = $1",
        )
        .bind(acteur_id)
        .bind(demandeur_id)
        .bind(decideur)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE marketplace.revendication_acteur SET
                etat = 'acceptee', decide_par = $2, decide_at = NOW()
             WHERE id = $1",
        )
        .bind(id)
        .bind(decideur)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE marketplace.revendication_acteur SET
                etat = 'refusee', decide_par = $2, decide_at = NOW(),
                motif_refus = 'La fiche a été confiée à un autre membre de l''organisation.'
             WHERE acteur_id = $1 AND etat = 'en_attente'",
        )
        .bind(acteur_id)
        .bind(decideur)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE marketplace.revendication_acteur SET
                etat = 'refusee', motif_refus = $3, decide_par = $2, decide_at = NOW()
             WHERE id = $1",
        )
        .bind(id)
        .bind(decideur)
        .bind(&motif)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    audit::log_action(
        pool,
        Some(decideur),
        "UPDATE",
        "marketplace",
        "revendication_acteur",
        Some(id),
        Some(serde_json::json!({ "etat": "en_attente" })),
        Some(serde_json::json!({
            "etat": if accepter { "acceptee" } else { "refusee" },
            "acteur_id": acteur_id,
            "motif": motif,
        })),
        audit::extraire_ip(req).as_deref(),
        audit::extraire_user_agent(req).as_deref(),
    )
    .await;

    let (type_notif, message) = if accepter {
        (
            marche::REVENDICATION_ACCEPTEE,
            format!("La fiche « {nom_acteur} » vous est confiée : vous pouvez la compléter."),
        )
    } else {
        (
            marche::REVENDICATION_REFUSEE,
            format!(
                "Votre demande pour la fiche « {nom_acteur} » n'a pas été acceptée : {}",
                motif.as_deref().unwrap_or("")
            ),
        )
    };
    creer_notification(pool, demandeur_id, type_notif, &message, Some("/marche-africain/zlecaf/mes-fiches")).await;

    charger_revendication(pool, id).await
}

pub(crate) async fn charger_revendication(
    pool: &PgPool,
    id: Uuid,
) -> Result<RevendicationResponse, ApiErreur> {
    sqlx::query_as::<_, RevendicationResponse>(&format!(
        "SELECT {REVENDICATION_COLONNES} FROM {REVENDICATION_FROM} WHERE r.id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Demande introuvable".into()))
}

// ─── Droits du référent ──────────────────────────────────────────────────────

/// Pays dont le membre est référent actif.
async fn pays_du_referent(pool: &PgPool, utilisateur_id: Uuid) -> Result<Vec<Uuid>, ApiErreur> {
    Ok(sqlx::query_scalar(
        "SELECT pays_id FROM marketplace.referent_pays
         WHERE utilisateur_id = $1 AND retire_at IS NULL",
    )
    .bind(utilisateur_id)
    .fetch_all(pool)
    .await?)
}

/// Le référent connecté et ses pays ; 403 s'il n'en a aucun.
async fn exiger_referent(pool: &PgPool, req: &HttpRequest) -> Result<(Uuid, Vec<Uuid>), ApiErreur> {
    let uid = exiger_utilisateur_id(req)?;
    let pays = pays_du_referent(pool, uid).await?;
    if pays.is_empty() {
        return Err(ApiErreur::AccesInterdit("Vous n'êtes référent d'aucun pays.".into()));
    }
    Ok((uid, pays))
}

/// Une fiche qu'un référent peut trancher : nationale, dans un de ses pays,
/// et pas la sienne (personne ne vérifie sa propre inscription).
async fn exiger_fiche_du_referent(
    pool: &PgPool,
    req: &HttpRequest,
    id: Uuid,
) -> Result<Uuid, ApiErreur> {
    let (uid, pays) = exiger_referent(pool, req).await?;
    let acteur = charger_acteur(pool, id).await?;
    match acteur.pays_id {
        Some(p) if pays.contains(&p) => {}
        _ => return Err(ApiErreur::AccesInterdit("Cette fiche n'est pas dans vos pays.".into())),
    }
    if acteur.cree_par == uid && acteur.origine == "inscription" {
        return Err(ApiErreur::AccesInterdit(
            "Votre propre fiche est vérifiée par un autre référent ou par l'équipe.".into(),
        ));
    }
    Ok(uid)
}

// ─── GET /api/zlecaf/referent/pays ───────────────────────────────────────────
/// Les pays du membre connecté ; liste vide s'il n'est pas référent (le front
/// s'en sert pour montrer ou non l'entrée « Espace référent »).
pub async fn mes_pays(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let uid = exiger_utilisateur_id(&req)?;
    let pays = sqlx::query_as::<_, PaysReferentResponse>(
        "SELECT p.id, p.nom, upper(p.code_iso2) AS code_iso2,
                COALESCE(lp.etat, 'bientot') AS lancement,
                (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
                 WHERE a.pays_id = p.id AND a.etat = 'en_attente' AND a.deleted_at IS NULL) AS nb_en_attente,
                (SELECT COUNT(*) FROM marketplace.revendication_acteur rv
                 JOIN marketplace.acteur_zlecaf a ON a.id = rv.acteur_id
                 WHERE a.pays_id = p.id AND rv.etat = 'en_attente') AS nb_revendications,
                (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
                 WHERE a.pays_id = p.id AND a.etat = 'publie' AND a.deleted_at IS NULL) AS nb_publies
         FROM marketplace.referent_pays r
         JOIN shared.pays p ON p.id = r.pays_id
         LEFT JOIN marketplace.lancement_pays lp ON lp.pays_id = p.id
         WHERE r.utilisateur_id = $1 AND r.retire_at IS NULL
         ORDER BY p.nom",
    )
    .bind(uid)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(pays))
}

// ─── GET /api/zlecaf/referent/acteurs?pays=&etat= ────────────────────────────
pub async fn lister_acteurs(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    query: web::Query<ReferentActeurQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let (_, pays) = exiger_referent(pool.get_ref(), &req).await?;
    let iso = query.pays.as_deref().map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty());
    let etat = query
        .etat
        .as_deref()
        .filter(|e| ["en_attente", "publie", "refuse", "suspendu"].contains(e));
    let lignes = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES} FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.deleted_at IS NULL AND a.pays_id = ANY($1)
           AND ($2::text IS NULL OR upper(p.code_iso2) = $2)
           AND ($3::text IS NULL OR a.etat = $3)
         ORDER BY (a.etat = 'en_attente') DESC,
                  CASE WHEN a.etat = 'en_attente' THEN a.updated_at END ASC,
                  a.nom
         LIMIT 300"
    ))
    .bind(&pays)
    .bind(iso)
    .bind(etat)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().map(|a| a.vers_reponse(true)).collect::<Vec<_>>()))
}

// ─── POST /api/zlecaf/referent/acteurs/{id}/{publier,refuser,suspendre} ─────
pub async fn publier_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let uid = exiger_fiche_du_referent(pool.get_ref(), &req, id).await?;
    Ok(ok(decider_acteur(pool.get_ref(), uid, &req, id, "publie", None).await?))
}

pub async fn refuser_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let uid = exiger_fiche_du_referent(pool.get_ref(), &req, id).await?;
    let motif = motif_requis(body.motif.as_deref(), "Indiquez le motif du refus : l'auteur le lira.")?;
    Ok(ok(decider_acteur(pool.get_ref(), uid, &req, id, "refuse", Some(motif)).await?))
}

pub async fn suspendre_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let uid = exiger_fiche_du_referent(pool.get_ref(), &req, id).await?;
    let motif = body.motif.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
    Ok(ok(decider_acteur(pool.get_ref(), uid, &req, id, "suspendu", motif).await?))
}

// ─── POST /api/zlecaf/referent/acteurs ───────────────────────────────────────
/// Fiche publique relevée par le référent : publiée d'emblée, sa source
/// citée, revendicable ensuite par l'organisation.
pub async fn creer_fiche_publique(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<FichePubliqueSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    let (uid, pays) = exiger_referent(pool.get_ref(), &req).await?;
    let saisie = &body.acteur;
    if saisie.portee != "national" || !saisie.pays_id.is_some_and(|p| pays.contains(&p)) {
        return Err(ApiErreur::Validation(
            "Une fiche publique se rattache à l'un de vos pays.".into(),
        ));
    }
    valider_saisie(pool.get_ref(), saisie).await?;
    let source = normaliser_url(Some(body.source_url.as_str()))
        .filter(|u| u.starts_with("http"))
        .ok_or_else(|| {
            ApiErreur::Validation("Citez la page officielle d'où viennent ces informations.".into())
        })?;

    let mut tx = pool.begin().await?;
    let resultat = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO marketplace.acteur_zlecaf
            (type_acteur, nom, description, portee, pays_id, ville, adresse,
             telephone, email, site_web, cree_par, origine, source_url,
             etat, valide_par, valide_at)
         VALUES ($1, $2, $3, 'national', $4, $5, $6, $7, $8, $9, $10, 'publique', $11,
                 'publie', $10, NOW())
         RETURNING id",
    )
    .bind(&saisie.type_acteur)
    .bind(saisie.nom.trim())
    .bind(saisie.description.trim())
    .bind(saisie.pays_id)
    .bind(texte_non_vide(saisie.ville.as_deref()))
    .bind(texte_non_vide(saisie.adresse.as_deref()))
    .bind(texte_non_vide(saisie.telephone.as_deref()))
    .bind(texte_non_vide(saisie.email.as_deref()))
    .bind(normaliser_url(saisie.site_web.as_deref()))
    .bind(uid)
    .bind(&source)
    .fetch_one(&mut *tx)
    .await;
    let id = match resultat {
        Ok(id) => id,
        Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("23505") => {
            return Err(ApiErreur::Validation(
                "Une fiche publique de ce type porte déjà ce nom dans ce pays.".into(),
            ));
        }
        Err(e) => return Err(e.into()),
    };
    ecrire_filieres(&mut tx, id, &saisie.filieres).await?;
    ecrire_complement(&mut tx, id, &saisie).await?;
    tx.commit().await?;

    audit::log_action(
        pool.get_ref(),
        Some(uid),
        "CREATE",
        "marketplace",
        "acteur_zlecaf",
        Some(id),
        None,
        Some(serde_json::json!({ "origine": "publique", "source_url": source, "par": "referent" })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    )
    .await;

    let acteur = charger_acteur(pool.get_ref(), id).await?;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(acteur.vers_reponse(true)),
        error: None,
    }))
}

// ─── GET /api/zlecaf/referent/revendications?etat= ───────────────────────────
pub async fn lister_revendications(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    query: web::Query<EtatQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let (_, pays) = exiger_referent(pool.get_ref(), &req).await?;
    let etat = query.etat.as_deref().filter(|e| ["en_attente", "acceptee", "refusee"].contains(e));
    let lignes = sqlx::query_as::<_, RevendicationResponse>(&format!(
        "SELECT {REVENDICATION_COLONNES} FROM {REVENDICATION_FROM}
         WHERE a.pays_id = ANY($1) AND ($2::text IS NULL OR r.etat = $2)
         ORDER BY (r.etat = 'en_attente') DESC, r.created_at
         LIMIT 200"
    ))
    .bind(&pays)
    .bind(etat)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes))
}

/// Le référent tranche une revendication d'une fiche de ses pays, sauf la sienne.
async fn exiger_revendication_du_referent(
    pool: &PgPool,
    req: &HttpRequest,
    id: Uuid,
) -> Result<Uuid, ApiErreur> {
    let (uid, pays) = exiger_referent(pool, req).await?;
    let r = charger_revendication(pool, id).await?;
    let pays_acteur: Option<Uuid> =
        sqlx::query_scalar("SELECT pays_id FROM marketplace.acteur_zlecaf WHERE id = $1")
            .bind(r.acteur_id)
            .fetch_one(pool)
            .await?;
    if !pays_acteur.is_some_and(|p| pays.contains(&p)) {
        return Err(ApiErreur::AccesInterdit("Cette fiche n'est pas dans vos pays.".into()));
    }
    if r.demandeur_id == uid {
        return Err(ApiErreur::AccesInterdit(
            "Votre propre demande est tranchée par un autre référent ou par l'équipe.".into(),
        ));
    }
    Ok(uid)
}

// ─── POST /api/zlecaf/referent/revendications/{id}/{accepter,refuser} ────────
pub async fn accepter_revendication(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let uid = exiger_revendication_du_referent(pool.get_ref(), &req, id).await?;
    Ok(ok(trancher_revendication(pool.get_ref(), uid, &req, id, true, None).await?))
}

pub async fn refuser_revendication(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<MotifBody>,
) -> Result<HttpResponse, ApiErreur> {
    let id = chemin.into_inner();
    let uid = exiger_revendication_du_referent(pool.get_ref(), &req, id).await?;
    let motif = motif_requis(body.motif.as_deref(), "Indiquez le motif : le demandeur le lira.")?;
    Ok(ok(trancher_revendication(pool.get_ref(), uid, &req, id, false, Some(motif)).await?))
}
