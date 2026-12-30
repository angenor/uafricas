//! Autour d'un avis public : reconnaître, dire « c'est moi », taguer, suivre,
//! signaler, demander le retrait. Une piste n'est lue que par l'auteur.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::models::notification;
use crate::models::retrouve_amis::*;
use crate::services::afroconnect::{self as regles, AVIS_VISIBLE};
use crate::services::messagerie_directe::{bloques, ecrire};
use crate::services::messagerie_sse::RegistreSse;
use crate::services::audit;
use crate::ApiResponse;

use super::commun::*;

const ESSAIS_PAR_JOUR: i64 = 5;
const REPONSES_PAR_JOUR: i64 = 10;
const TAGS_PAR_JOUR: i64 = 10;

/// Un avis que tout le monde peut lire, et qui n'est pas le mien.
struct Cible {
    id: Uuid,
    auteur: Uuid,
    nom: String,
    reponse_hachee: Option<String>,
}

async fn cible(pool: &PgPool, slug: &str, moi: Uuid) -> Result<Cible, ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct L {
        id: Uuid,
        auteur_id: Uuid,
        titre: Option<String>,
        prenom_recherche: Option<String>,
        surnom: Option<String>,
        nom_recherche: String,
        reponse_hachee: Option<String>,
    }
    let l: L = sqlx::query_as(&format!(
        "SELECT a.id, a.auteur_id, a.titre, a.prenom_recherche, a.surnom, a.nom_recherche, a.reponse_hachee
           FROM retrouve_amis.avis_recherche a WHERE a.slug = $1 AND {AVIS_VISIBLE}"
    ))
    .bind(slug)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Avis non disponible.".into()))?;
    if l.auteur_id == moi {
        return Err(ApiErreur::AccesInterdit("C’est votre propre avis.".into()));
    }
    Ok(Cible {
        nom: regles::nom_public(l.titre.as_deref(), l.prenom_recherche.as_deref(), l.surnom.as_deref(), &l.nom_recherche),
        id: l.id,
        auteur: l.auteur_id,
        reponse_hachee: l.reponse_hachee,
    })
}

/// Deux personnes que l'une des deux a séparées : blocage du site, ou refus passé.
pub(super) async fn separes(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, ApiErreur> {
    Ok(bloques(pool, a, b).await?
        || sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM retrouve_amis.blacklist WHERE utilisateur_a_id = LEAST($1, $2) AND utilisateur_b_id = GREATEST($1, $2))",
        )
        .bind(a)
        .bind(b)
        .fetch_one(pool)
        .await?)
}

/// La question secrète : cinq essais par avis et par 24 h. Le verrou empêche
/// d'en jouer plusieurs à la fois. Rien ne dit en quoi la réponse est fausse.
pub(super) async fn verifier_secret(pool: &PgPool, secret: &str, avis: Uuid, moi: Uuid, gardee: &str, reponse: &str) -> Result<(), ApiErreur> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text || $2::text, 0))")
        .bind(avis)
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    let faits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM retrouve_amis.essai_secret WHERE avis_id = $1 AND membre_id = $2 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(avis)
    .bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    if faits >= ESSAIS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez utilisé vos cinq essais. Revenez demain.".into()));
    }
    if regles::reponse_juste(secret, avis, gardee, reponse) {
        return Ok(());
    }
    sqlx::query("INSERT INTO retrouve_amis.essai_secret (avis_id, membre_id) VALUES ($1, $2)")
        .bind(avis)
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    let reste = ESSAIS_PAR_JOUR - faits - 1;
    refus(&match reste {
        0 => "Ce n’est pas la réponse attendue. Revenez demain pour un nouvel essai.".to_string(),
        1 => "Ce n’est pas la réponse attendue. Il vous reste un essai.".to_string(),
        n => format!("Ce n’est pas la réponse attendue. Il vous reste {n} essais."),
    })
}

pub(super) fn refus<T>(m: &str) -> Result<T, ApiErreur> {
    Err(ApiErreur::Validation(m.into()))
}

/// Mot à deux, lu par une seule personne : 400 caractères.
pub(super) fn mot_prive(m: &str) -> String {
    m.trim().chars().take(400).collect()
}

#[derive(Serialize)]
struct Reponse {
    /// Seulement pour « C'est moi » : la rencontre à deux est ouverte.
    correspondance_id: Option<Uuid>,
}

/// POST /api/retrouve-amis/public/{slug}/repondre
/// « Je reconnais » et « J'ai un indice » : une piste, sans correspondance.
/// « C'est moi » : bonne réponse à la question, et c'est un premier oui.
pub async fn repondre_avis_public(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    jwt: web::Data<JwtConfig>,
    path: web::Path<String>,
    body: web::Json<ReponsePubliqueRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let d = body.into_inner();
    let avis = cible(&pool, &path, moi).await?;
    let cest_moi = d.type_reponse == "je_suis_cette_personne";
    if !cest_moi && !["je_la_connais", "jai_des_informations"].contains(&d.type_reponse.as_str()) {
        return refus("Type de réponse inconnu.");
    }
    let precision = d.precision.as_deref().filter(|p| ["contact", "sait_ou", "famille", "croit"].contains(p));
    let mot = mot_prive(&d.message);
    if d.type_reponse == "jai_des_informations" && mot.is_empty() {
        return refus("Écrivez votre indice.");
    }
    if separes(&pool, avis.auteur, moi).await? {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas répondre à cet avis.".into()));
    }
    let deja: Option<String> = sqlx::query_scalar(
        "SELECT type_reponse::text FROM retrouve_amis.reponse_publique WHERE avis_id = $1 AND repondeur_id = $2",
    )
    .bind(avis.id)
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?;
    if deja.as_deref() == Some("je_suis_cette_personne") {
        return Err(ApiErreur::Conflit("Vous avez déjà répondu. L’auteur de l’avis est prévenu.".into()));
    }
    let du_jour: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM retrouve_amis.reponse_publique WHERE repondeur_id = $1 AND created_at > NOW() - INTERVAL '1 day'",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if du_jour >= REPONSES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez répondu à dix avis aujourd’hui. Revenez demain.".into()));
    }
    if cest_moi && let Some(gardee) = &avis.reponse_hachee {
        verifier_secret(&pool, &jwt.secret, avis.id, moi, gardee, d.reponse.as_deref().unwrap_or_default()).await?;
    }
    let mut tx = pool.begin().await?;
    let correspondance_id: Option<Uuid> = if cest_moi {
        // Une correspondance trouvée toute seule reçoit ce oui, sinon elle naît avec lui.
        let mot_json = serde_json::json!({ "mot": mot });
        let ouverte: Option<Uuid> = sqlx::query_scalar(
            r#"UPDATE retrouve_amis.correspondance SET etat = CASE WHEN etat = 'acceptee_a' THEN 'mutuelle' ELSE 'acceptee_b' END::retrouve_amis.etat_correspondance,
                    accepte_par_b_at = NOW(), coordonnees_b = $3, details_score = details_score || '{"source": "reponse_publique"}'::jsonb
              WHERE avis_id = $1 AND cible_utilisateur_id = $2 AND etat IN ('en_attente', 'acceptee_a') RETURNING id"#,
        )
        .bind(avis.id)
        .bind(moi)
        .bind(&mot_json)
        .fetch_optional(&mut *tx)
        .await?;
        Some(match ouverte {
            Some(id) => id,
            None => {
                sqlx::query_scalar(
                    r#"INSERT INTO retrouve_amis.correspondance
                        (avis_id, type_cible, cible_utilisateur_id, score, details_score, etat, accepte_par_b_at, coordonnees_b, expire_at)
                     VALUES ($1, 'profil', $2, 100, '{"source": "reponse_publique"}', 'acceptee_b', NOW(), $3, NOW() + INTERVAL '180 days') RETURNING id"#,
                )
                .bind(avis.id)
                .bind(moi)
                .bind(&mot_json)
                .fetch_one(&mut *tx)
                .await?
            }
        })
    } else {
        None
    };
    // Une piste se corrige : la nouvelle remplace l'ancienne et redevient non lue.
    sqlx::query(
        "INSERT INTO retrouve_amis.reponse_publique (avis_id, repondeur_id, type_reponse, precision, message, correspondance_id)
         VALUES ($1, $2, $3::retrouve_amis.type_reponse_publique, $4, $5, $6)
         ON CONFLICT (avis_id, repondeur_id) DO UPDATE SET type_reponse = EXCLUDED.type_reponse, precision = EXCLUDED.precision,
            message = EXCLUDED.message, correspondance_id = EXCLUDED.correspondance_id, lu_at = NULL, created_at = NOW()",
    )
    .bind(avis.id)
    .bind(moi)
    .bind(&d.type_reponse)
    .bind(precision)
    .bind(&mot)
    .bind(correspondance_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let (message, lien) = match correspondance_id {
        Some(c) => (format!("Quelqu’un a répondu à votre question secrète : « {} »", avis.nom), format!("/retrouve-amis/correspondances/{c}")),
        None => (format!("Une piste pour votre avis « {} »", avis.nom), format!("/retrouve-amis/mes-recherches?avis={}", avis.id)),
    };
    notification::creer_notification(&pool, avis.auteur, "afroconnect.piste", &message, Some(&lien)).await;
    audit::log_action(
        pool.get_ref(), Some(moi), "INSERT", "retrouve_amis", "reponse_publique", Some(avis.id), None,
        Some(serde_json::json!({ "type_reponse": d.type_reponse })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(Reponse { correspondance_id }), error: None }))
}

/// Une piste, telle que l'auteur de l'avis la lit.
#[derive(Serialize, sqlx::FromRow)]
struct Piste {
    id: Uuid,
    type_reponse: String,
    precision: Option<String>,
    message: String,
    correspondance_id: Option<Uuid>,
    nouvelle: bool,
    prenom: String,
    membre_id: Uuid,
    photo_url: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
}

/// GET /api/retrouve-amis/avis/{id}/pistes : l'auteur seul. Les lire les marque lues.
pub async fn lister_pistes(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let mien: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM retrouve_amis.avis_recherche WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL)")
        .bind(id)
        .bind(moi)
        .fetch_one(pool.get_ref())
        .await?;
    if !mien {
        return Err(ApiErreur::NonTrouve("Avis introuvable.".into()));
    }
    let pistes: Vec<Piste> = sqlx::query_as(
        "SELECT r.id, r.type_reponse::text AS type_reponse, r.precision, r.message, r.correspondance_id, r.lu_at IS NULL AS nouvelle,
                u.prenom, u.id AS membre_id, u.photo_url, r.created_at
           FROM retrouve_amis.reponse_publique r JOIN iam.utilisateur u ON u.id = r.repondeur_id AND u.deleted_at IS NULL
          WHERE r.avis_id = $1
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $2 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $2))
          ORDER BY r.created_at DESC LIMIT 200",
    )
    .bind(id)
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    sqlx::query("UPDATE retrouve_amis.reponse_publique SET lu_at = NOW() WHERE avis_id = $1 AND lu_at IS NULL")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(pistes), error: None }))
}

#[derive(Deserialize)]
pub struct EcrirePiste {
    message: String,
}

/// POST /api/retrouve-amis/pistes/{id}/ecrire : l'auteur répond à qui lui a
/// laissé une piste. La conversation s'ouvre dans la messagerie.
pub async fn ecrire_a_la_piste(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    path: web::Path<Uuid>,
    body: web::Json<EcrirePiste>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let mot = mot_prive(&body.message);
    if mot.is_empty() {
        return refus("Écrivez votre message.");
    }
    let autre: Uuid = sqlx::query_scalar(
        "SELECT r.repondeur_id FROM retrouve_amis.reponse_publique r JOIN retrouve_amis.avis_recherche a ON a.id = r.avis_id
          WHERE r.id = $1 AND a.auteur_id = $2 AND a.deleted_at IS NULL",
    )
    .bind(path.into_inner())
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Piste introuvable.".into()))?;
    if separes(&pool, moi, autre).await? {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas écrire à cette personne.".into()));
    }
    ecrire(&pool, &sse, moi, autre, &mot).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "membre_id": autre })), error: None }))
}

#[derive(Deserialize)]
pub struct Taguer {
    ami_id: Uuid,
    #[serde(default)]
    mot: String,
}

/// POST /api/retrouve-amis/public/{slug}/taguer
/// L'ami reçoit l'avis dans sa messagerie. Aucun nom ne paraît nulle part.
pub async fn taguer(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    path: web::Path<String>,
    body: web::Json<Taguer>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    // Son propre avis se partage aussi : la règle « pas le mien » ne vaut pas ici.
    let (avis_id, auteur, slug): (Uuid, Uuid, String) = sqlx::query_as(&format!(
        "SELECT a.id, a.auteur_id, a.slug FROM retrouve_amis.avis_recherche a WHERE a.slug = $1 AND {AVIS_VISIBLE}"
    ))
    .bind(path.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Avis non disponible.".into()))?;
    let ami = body.ami_id;
    let amis: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.amitie WHERE utilisateur_a_id = LEAST($1, $2) AND utilisateur_b_id = GREATEST($1, $2))",
    )
    .bind(moi)
    .bind(ami)
    .fetch_one(pool.get_ref())
    .await?;
    // Même réponse pour un blocage et pour une amitié absente : rien à deviner.
    if !amis || bloques(&pool, moi, ami).await? {
        return Err(ApiErreur::AccesInterdit("Choisissez une personne de vos amis.".into()));
    }
    let du_jour: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.avis_tag WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '1 day'")
        .bind(moi)
        .fetch_one(pool.get_ref())
        .await?;
    if du_jour >= TAGS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez tagué dix personnes aujourd’hui. Revenez demain.".into()));
    }
    // L'ami qui a bloqué l'auteur de l'avis ne reçoit rien de lui.
    if bloques(&pool, auteur, ami).await? {
        return Err(ApiErreur::AccesInterdit("Choisissez une personne de vos amis.".into()));
    }
    let neuf = sqlx::query("INSERT INTO retrouve_amis.avis_tag (avis_id, membre_id, ami_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(avis_id)
        .bind(moi)
        .bind(ami)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if neuf == 0 {
        return Err(ApiErreur::Conflit("Vous lui avez déjà envoyé cet avis.".into()));
    }
    let mot: String = body.mot.trim().chars().take(300).collect();
    let texte = format!("{}{}/retrouve-amis/public/{slug}", mot, if mot.is_empty() { "" } else { "\n" });
    ecrire(&pool, &sse, moi, ami, &texte).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "envoye": true })), error: None }))
}

/// PUT|DELETE /api/retrouve-amis/public/{slug}/suivi
pub async fn suivre(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let avis = cible(&pool, &path, moi).await?;
    let suivi = req.method() == actix_web::http::Method::PUT;
    let sql = if suivi {
        "INSERT INTO retrouve_amis.avis_suivi (avis_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM retrouve_amis.avis_suivi WHERE avis_id = $1 AND membre_id = $2"
    };
    sqlx::query(sql).bind(avis.id).bind(moi).execute(pool.get_ref()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "suivi": suivi })), error: None }))
}

/// POST /api/retrouve-amis/public/{slug}/signaler
/// Signaler un avis depuis la page publique (connexion requise)
/// Auto-suspension si >= 3 signalements distincts
pub async fn signaler_avis_public(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
    body: web::Json<SignalerPublicRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = membre_actif(&pool, &req).await?;
    let slug = path.into_inner();
    let data = body.into_inner();

    // Verifier que l'avis existe, est public et actif
    let avis: Option<(Uuid, Uuid, String, bool)> = sqlx::query_as(
        "SELECT id, auteur_id, etat::text, est_public
         FROM retrouve_amis.avis_recherche
         WHERE slug = $1 AND deleted_at IS NULL"
    )
    .bind(&slug)
    .fetch_optional(pool.get_ref())
    .await?;

    let (avis_id, auteur_id, etat, est_public) = avis
        .ok_or_else(|| ApiErreur::NonTrouve("Avis non trouve ou non disponible".into()))?;

    if !est_public || etat != "actif" {
        return Err(ApiErreur::NonTrouve("Avis non disponible".into()));
    }

    // Le signaleur ne peut pas etre l'auteur
    if auteur_id == utilisateur_id {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas signaler votre propre avis".into()));
    }

    // Valider le motif
    let motifs_valides = ["contenu_abusif", "usurpation_identite", "harcelement", "autre"];
    if !motifs_valides.contains(&data.motif.as_str()) {
        return Err(ApiErreur::Validation("Motif de signalement invalide".into()));
    }

    // Inserer le signalement avec source = 'page_publique'
    let signalement_id: (Uuid,) = sqlx::query_as(
        "INSERT INTO retrouve_amis.signalement (avis_id, signale_par, motif, description, source)
         VALUES ($1, $2, $3::retrouve_amis.motif_signalement, $4, 'page_publique'::retrouve_amis.source_signalement)
         RETURNING id"
    )
    .bind(avis_id)
    .bind(utilisateur_id)
    .bind(&data.motif)
    .bind(&data.description)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        if e.to_string().contains("idx_signalement_unique") {
            ApiErreur::Conflit("Vous avez déjà signalé cet avis.".into())
        } else {
            ApiErreur::BaseDeDonnees(e.to_string())
        }
    })?;

    // Compter les signalements distincts et auto-suspendre si >= 3
    let nb_signalements: (i64,) = sqlx::query_as(
        "SELECT COUNT(DISTINCT signale_par) FROM retrouve_amis.signalement WHERE avis_id = $1"
    )
    .bind(avis_id)
    .fetch_one(pool.get_ref())
    .await?;

    if nb_signalements.0 >= 3 {
        sqlx::query(
            "UPDATE retrouve_amis.avis_recherche SET etat = 'suspendu'::retrouve_amis.etat_avis, updated_at = NOW()
             WHERE id = $1 AND etat = 'actif'"
        )
        .bind(avis_id)
        .execute(pool.get_ref())
        .await?;

        // Notifier l'auteur de la suspension
        sqlx::query(
            "INSERT INTO retrouve_amis.notification_retrouve
             (utilisateur_id, type) VALUES ($1, 'avis_suspendu'::retrouve_amis.type_notification)"
        )
        .bind(auteur_id)
        .execute(pool.get_ref())
        .await?;
    }

    // Audit
    audit::log_action(
        pool.get_ref(),
        Some(utilisateur_id),
        "INSERT",
        "retrouve_amis",
        "signalement",
        Some(signalement_id.0),
        None,
        Some(serde_json::json!({
            "avis_id": avis_id,
            "motif": &data.motif,
            "source": "page_publique",
            "auto_suspension": nb_signalements.0 >= 3
        })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    ).await;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({"id": signalement_id.0})),
        error: None,
    }))
}

// ════════════════════════════════════════════════════════════════════════════
// DEMANDE DE RETRAIT
// ════════════════════════════════════════════════════════════════════════════

/// POST /api/retrouve-amis/public/{slug}/demande-retrait
/// Demander le retrait d'un avis (suspension immediate)
pub async fn demander_retrait(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
    body: web::Json<DemandeRetraitRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = membre_actif(&pool, &req).await?;
    let slug = path.into_inner();
    let data = body.into_inner();

    // Verifier que l'avis existe et est public
    let avis: Option<(Uuid, Uuid, String, bool)> = sqlx::query_as(
        "SELECT id, auteur_id, etat::text, est_public
         FROM retrouve_amis.avis_recherche
         WHERE slug = $1 AND deleted_at IS NULL"
    )
    .bind(&slug)
    .fetch_optional(pool.get_ref())
    .await?;

    let (avis_id, auteur_id, _etat, est_public) = avis
        .ok_or_else(|| ApiErreur::NonTrouve("Avis non trouve ou non disponible".into()))?;

    if !est_public {
        return Err(ApiErreur::NonTrouve("Avis non disponible".into()));
    }

    // Le demandeur ne peut pas etre l'auteur
    if auteur_id == utilisateur_id {
        return Err(ApiErreur::AccesInterdit(
            "C’est votre avis : vous pouvez le refermer vous-même.".into(),
        ));
    }

    // Valider le motif
    if data.motif.trim().is_empty() {
        return Err(ApiErreur::Validation("Le motif est obligatoire".into()));
    }

    // Inserer la demande de retrait
    let demande_id: (Uuid,) = sqlx::query_as(
        "INSERT INTO retrouve_amis.demande_retrait (avis_id, demandeur_id, motif)
         VALUES ($1, $2, $3)
         RETURNING id"
    )
    .bind(avis_id)
    .bind(utilisateur_id)
    .bind(&data.motif)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        if e.to_string().contains("idx_demande_retrait_unique") || e.to_string().contains("demande_retrait_avis_id_demandeur_id_key") {
            ApiErreur::Conflit("Votre demande est déjà à l’étude.".into())
        } else {
            ApiErreur::BaseDeDonnees(e.to_string())
        }
    })?;

    // Suspension immediate de l'avis
    sqlx::query(
        "UPDATE retrouve_amis.avis_recherche SET etat = 'suspendu'::retrouve_amis.etat_avis, updated_at = NOW()
         WHERE id = $1"
    )
    .bind(avis_id)
    .execute(pool.get_ref())
    .await?;

    // Notifier l'auteur
    sqlx::query(
        "INSERT INTO retrouve_amis.notification_retrouve
         (utilisateur_id, type) VALUES ($1, 'demande_retrait'::retrouve_amis.type_notification)"
    )
    .bind(auteur_id)
    .execute(pool.get_ref())
    .await?;

    // Notifier les administrateurs
    let admins: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT DISTINCT u.id
         FROM iam.utilisateur u
         JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
         JOIN iam.role r ON r.id = ur.role_id
         WHERE r.nom = 'admin' AND u.deleted_at IS NULL"
    )
    .fetch_all(pool.get_ref())
    .await?;

    for (admin_id,) in &admins {
        sqlx::query(
            "INSERT INTO retrouve_amis.notification_retrouve
             (utilisateur_id, type) VALUES ($1, 'demande_retrait'::retrouve_amis.type_notification)"
        )
        .bind(admin_id)
        .execute(pool.get_ref())
        .await?;
    }

    // Audit
    audit::log_action(
        pool.get_ref(),
        Some(utilisateur_id),
        "INSERT",
        "retrouve_amis",
        "demande_retrait",
        Some(demande_id.0),
        None,
        Some(serde_json::json!({
            "avis_id": avis_id,
            "suspension_immediate": true
        })),
        audit::extraire_ip(&req).as_deref(),
        audit::extraire_user_agent(&req).as_deref(),
    ).await;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(DemandeRetraitResponse {
            id: demande_id.0,
            message: "L’avis est masqué. L’équipe examine votre demande.".to_string(),
        }),
        error: None,
    }))
}

