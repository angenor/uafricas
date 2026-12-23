//! Modération de Humantech (migration 96), sous `/api/admin` :
//!
//!   PUT    /bibliotheques-humaines/{id}/verification   marquer la fiche vérifiée
//!   DELETE /bibliotheques-humaines/{id}/verification   retirer la vérification
//!   GET    /humantech/recits?statut=                    récits à écouter
//!   POST   /humantech/recits/{id}/valider               publier dans Librafrica
//!   POST   /humantech/recits/{id}/refuser               refuser (motif ; fichier effacé)
//!   GET    /humantech/signalements                      demandes signalées
//!   POST   /humantech/demandes/{id}/garder              garder la demande
//!   POST   /humantech/demandes/{id}/retirer             retirer la demande
//!
//! Réservé aux administrateurs et à qui détient `bibliotheque_humaine.modifier`
//! (rôle « Modérateur Humantech »), comme la validation des fiches. Lire suffit
//! de `bibliotheque_humaine.voir`.
//!
//! Vérifier un profil (LISEZMOI, « Vérifier un profil ») : appel vidéo avec la
//! bibliothèque vivante elle-même, pièce d'identité montrée pendant l'appel et
//! JAMAIS enregistrée. Si un proche a fait l'inscription, l'aîné donne son
//! accord de vive voix. On garde seulement qui a vérifié, quand, et si l'accord
//! de l'aîné a été entendu.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::{adresse_signee, paragraphe, NOM_FICHE};
use crate::middleware::admin::{charger_permissions, est_role_administrateur, AdminUtilisateur};
use crate::models::notification;
use crate::services::{audit, humantech_recit};
use crate::{verifier_permission, ApiResponse};

fn ok(data: Value) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Même règle que les routes de ce fichier, pour un lecteur hors back-office
/// (fichier d'un récit en attente ouvert par une adresse signée).
pub async fn peut_moderer(pool: &PgPool, uid: Uuid) -> bool {
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.slug FROM iam.role r JOIN iam.utilisateur_role ur ON r.id = ur.role_id WHERE ur.utilisateur_id = $1",
    )
    .bind(uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    if est_role_administrateur(&roles) {
        return true;
    }
    charger_permissions(pool, uid).await.map(|ps| {
        ps.iter().any(|p| {
            (p.type_ressource == "*" || p.type_ressource == "bibliotheque_humaine") && (p.action == "*" || p.action == "modifier")
        })
    })
    .unwrap_or(false)
}

async fn journaliser(pool: &PgPool, req: &HttpRequest, admin: Uuid, action: &str, table: &str, id: Uuid, apres: Value) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(admin), action, "iam", table, Some(id), None, Some(apres), ip.as_deref(), ua.as_deref()).await;
}

/// Ce que la page Humantech a demandé à l'inscription, pour la fiche admin.
pub async fn fiche_humantech(pool: &PgPool, demande: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar::<_, Value>(&format!(
        "SELECT json_build_object(
                'nomAffiche', {NOM_FICHE}, 'inscritPour', d.inscrit_pour, 'nomPersonne', d.nom_personne,
                'profil', d.profil, 'situation', d.situation, 'pays', COALESCE(d.pays_nom, p.nom),
                'sujets', d.sujets, 'langues', d.langues, 'durees', d.durees, 'formats', d.formats,
                'photo', CASE WHEN d.inscrit_pour = 'proche' THEN d.photo_url ELSE COALESCE(d.photo_url, u.photo_url) END,
                'photoDuCompte', d.photo_du_compte, 'consentementLe', d.consentement_at,
                'sujetsNouveaux', ARRAY(SELECT s FROM unnest(d.sujets) s
                                         WHERE NOT EXISTS (SELECT 1 FROM iam.specialite_bibliotheque sb WHERE lower(sb.nom) = lower(s))),
                'verifiee', d.verifiee_le IS NOT NULL, 'verifieeLe', d.verifiee_le,
                'verifieePar', (SELECT btrim(v.prenom || ' ' || v.nom) FROM iam.utilisateur v WHERE v.id = d.verifiee_par),
                'accordAineEntendu', d.accord_aine_entendu)
           FROM iam.demande_biblio_humaine d
           JOIN iam.utilisateur u ON u.id = d.utilisateur_id
           LEFT JOIN shared.pays p ON p.id = d.pays_origine_id
          WHERE d.id = $1"
    ))
    .bind(demande)
    .fetch_optional(pool)
    .await?
    .unwrap_or(Value::Null))
}

// ── Vérification d'identité ─────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Verification {
    /// Fiche inscrite par un proche : l'aîné a-t-il donné son accord de vive voix ?
    pub accord_aine_entendu: bool,
}

pub async fn verifier(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Verification>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let (utilisateur, statut, pour): (Uuid, String, String) = sqlx::query_as(
        "SELECT utilisateur_id, statut::TEXT, inscrit_pour FROM iam.demande_biblio_humaine WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Fiche introuvable".into()))?;
    if statut != "valide" {
        return Err(ApiErreur::Validation("Validez d’abord la fiche : on ne vérifie qu’une fiche publiée.".into()));
    }
    if utilisateur == admin.id {
        return Err(ApiErreur::AccesInterdit("Un autre modérateur doit vérifier votre propre fiche.".into()));
    }
    // Sans objet quand la personne s'est inscrite elle-même : on garde FALSE.
    let accord = pour == "proche" && corps.accord_aine_entendu;
    if pour == "proche" && !accord {
        return Err(ApiErreur::Validation(
            "Cette fiche a été inscrite par un proche : l’aîné doit donner son accord de vive voix pendant l’appel.".into(),
        ));
    }
    sqlx::query(
        "UPDATE iam.demande_biblio_humaine
            SET verifiee_par = $2, verifiee_le = NOW(), accord_aine_entendu = $3, updated_at = NOW()
          WHERE id = $1",
    )
    .bind(id)
    .bind(admin.id)
    .bind(accord)
    .execute(pool)
    .await?;
    notification::creer_notification(
        pool,
        utilisateur,
        "humantech.verifiee",
        "Votre fiche de bibliothèque vivante est vérifiée : les rencontres en personne sont ouvertes.",
        Some("/bibliotheque/humaine"),
    )
    .await;
    journaliser(pool, &req, admin.id, "verifier", "demande_biblio_humaine", id, json!({ "accord_aine_entendu": accord })).await;
    Ok(ok(fiche_humantech(pool, id).await?))
}

pub async fn retirer_verification(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let fait = sqlx::query(
        "UPDATE iam.demande_biblio_humaine
            SET verifiee_par = NULL, verifiee_le = NULL, accord_aine_entendu = NULL, updated_at = NOW()
          WHERE id = $1 AND verifiee_le IS NOT NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if fait == 0 {
        return Err(ApiErreur::NonTrouve("Fiche introuvable ou non vérifiée".into()));
    }
    journaliser(pool, &req, admin.id, "retirer_verification", "demande_biblio_humaine", id, json!({ "verifiee": false })).await;
    Ok(ok(fiche_humantech(pool, id).await?))
}

// ── Récits ──────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct FiltreRecits {
    pub statut: Option<String>,
}

pub async fn lister_recits(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    q: web::Query<FiltreRecits>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "voir");
    let statut = q.statut.as_deref().filter(|s| matches!(*s, "en_attente" | "valide" | "refuse")).unwrap_or("en_attente");
    #[derive(sqlx::FromRow)]
    struct Ligne {
        id: Uuid,
        fichier: Option<String>,
        donnees: Value,
    }
    let lignes: Vec<Ligne> = sqlx::query_as(&format!(
        "SELECT r.id, r.fichier, json_build_object(
                'id', r.id, 'titre', r.titre, 'sujet', r.sujet, 'langue', r.langue, 'type', r.type,
                'duree', r.duree_s, 'mime', r.mime, 'poids', r.poids_octets, 'statut', r.statut,
                'motif', r.motif_refus, 'date', r.created_at, 'decideLe', r.decide_le,
                'auteurId', r.auteur_id,
                'auteur', btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')),
                'fiche', f.nom) AS donnees
           FROM iam.humantech_recit r
           JOIN iam.utilisateur u ON u.id = r.auteur_id
           LEFT JOIN LATERAL (
                SELECT {NOM_FICHE} AS nom FROM iam.demande_biblio_humaine d
                 WHERE d.utilisateur_id = r.auteur_id AND d.statut = 'valide' AND d.deleted_at IS NULL
                 ORDER BY d.traite_le DESC NULLS LAST LIMIT 1) f ON TRUE
          WHERE r.statut = $1 AND r.deleted_at IS NULL
          ORDER BY r.created_at {} LIMIT 200",
        if statut == "en_attente" { "ASC" } else { "DESC" }
    ))
    .bind(statut)
    .fetch_all(pool.get_ref())
    .await?;
    let recits: Vec<Value> = lignes
        .into_iter()
        .map(|l| {
            let mut v = l.donnees;
            // Adresse signée pour CE modérateur, 12 heures.
            v["adresse"] = l.fichier.map(|n| json!(adresse_signee(l.id, &n, admin.id))).unwrap_or(Value::Null);
            v
        })
        .collect();
    Ok(ok(Value::Array(recits)))
}

pub async fn valider_recit(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let (auteur, titre): (Uuid, String) = sqlx::query_as(
        "UPDATE iam.humantech_recit SET statut = 'valide', decide_par = $2, decide_le = NOW()
          WHERE id = $1 AND statut = 'en_attente' AND deleted_at IS NULL AND auteur_id <> $2
          RETURNING auteur_id, titre",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Récit introuvable, déjà tranché, ou le vôtre".into()))?;
    let texte = format!("Votre récit « {titre} » est gardé dans Librafrica.");
    notification::creer_notification(pool, auteur, "humantech.recit_valide", &texte, Some("/bibliotheque/numerique")).await;
    journaliser(pool, &req, admin.id, "valider", "humantech_recit", id, json!({ "statut": "valide" })).await;
    Ok(ok(json!({ "id": id, "statut": "valide" })))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Motif {
    pub motif: String,
}

pub async fn refuser_recit(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Motif>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let motif = paragraphe(&corps.motif);
    if !(5..=1000).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation("Dites en une phrase pourquoi le récit n’est pas retenu.".into()));
    }
    // Refusé : le fichier est effacé, la ligne garde le motif.
    let (auteur, titre, fichier): (Uuid, String, Option<String>) = sqlx::query_as(
        "UPDATE iam.humantech_recit r SET statut = 'refuse', motif_refus = $3, decide_par = $2, decide_le = NOW(), fichier = NULL
           FROM iam.humantech_recit avant
          WHERE r.id = $1 AND avant.id = r.id AND r.statut IN ('en_attente', 'valide') AND r.deleted_at IS NULL
          RETURNING r.auteur_id, r.titre, avant.fichier",
    )
    .bind(id)
    .bind(admin.id)
    .bind(&motif)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Récit introuvable ou déjà refusé".into()))?;
    if let Some(nom) = fichier {
        humantech_recit::effacer(&nom);
    }
    let texte = format!("Votre récit « {titre} » n’est pas retenu : {motif}");
    notification::creer_notification(pool, auteur, "humantech.recit_refuse", &texte, Some("/bibliotheque/humaine/enregistrer")).await;
    journaliser(pool, &req, admin.id, "refuser", "humantech_recit", id, json!({ "statut": "refuse", "motif": motif })).await;
    Ok(ok(json!({ "id": id, "statut": "refuse" })))
}

// ── Signalements des demandes ───────────────────────────────────────────────

pub async fn lister_signalements(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "voir");
    let lignes: Vec<Value> = sqlx::query_scalar(
        "SELECT json_build_object(
                'id', d.id, 'categorie', d.categorie, 'sujet', d.sujet, 'question', d.question, 'etat', d.etat,
                'auteurId', d.auteur_id, 'auteur', btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')),
                'date', d.created_at, 'nombre', s.nombre, 'premier', s.premier, 'motifs', s.motifs)
           FROM iam.humantech_demande d
           JOIN iam.utilisateur u ON u.id = d.auteur_id
           JOIN LATERAL (
                SELECT COUNT(*) AS nombre, MIN(created_at) AS premier,
                       json_object_agg(motif, n) AS motifs
                  FROM (SELECT motif, COUNT(*) AS n, MIN(created_at) AS created_at
                          FROM iam.humantech_signalement
                         WHERE demande_id = d.id AND traite_le IS NULL GROUP BY motif) m) s ON s.nombre > 0
          WHERE d.deleted_at IS NULL AND d.etat <> 'retiree'
          ORDER BY s.premier",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(Value::Array(lignes)))
}

pub async fn garder_demande(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let mut tx = pool.begin().await?;
    let fait = sqlx::query(
        "UPDATE iam.humantech_demande SET etat = 'publiee', decide_par = $2, decide_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND etat IN ('publiee', 'suspendue') AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(admin.id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if fait == 0 {
        return Err(ApiErreur::NonTrouve("Demande introuvable ou retirée".into()));
    }
    sqlx::query("UPDATE iam.humantech_signalement SET traite_le = NOW() WHERE demande_id = $1 AND traite_le IS NULL")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    journaliser(pool, &req, admin.id, "garder", "humantech_demande", id, json!({ "etat": "publiee" })).await;
    Ok(ok(json!({ "id": id, "etat": "publiee" })))
}

pub async fn retirer_demande(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<Motif>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "bibliotheque_humaine", "modifier");
    let pool = pool.get_ref();
    let id = chemin.into_inner();
    let motif = paragraphe(&corps.motif);
    if !(5..=1000).contains(&motif.chars().count()) {
        return Err(ApiErreur::Validation("Dites en une phrase pourquoi la demande est retirée.".into()));
    }
    let mut tx = pool.begin().await?;
    let (auteur, sujet): (Uuid, String) = sqlx::query_as(
        "UPDATE iam.humantech_demande SET etat = 'retiree', decide_par = $2, decide_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND etat <> 'retiree' AND deleted_at IS NULL RETURNING auteur_id, sujet",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Demande introuvable ou déjà retirée".into()))?;
    sqlx::query("UPDATE iam.humantech_signalement SET traite_le = NOW() WHERE demande_id = $1 AND traite_le IS NULL")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    let texte = format!("Votre demande « {sujet} » a été retirée de Humantech : {motif}");
    notification::creer_notification(pool, auteur, "humantech.demande_retiree", &texte, Some("/bibliotheque/humaine/annuaire/demandes")).await;
    journaliser(pool, &req, admin.id, "retirer", "humantech_demande", id, json!({ "etat": "retiree", "motif": motif })).await;
    Ok(ok(json!({ "id": id, "etat": "retiree" })))
}
