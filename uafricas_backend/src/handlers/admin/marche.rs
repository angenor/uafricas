//! Back-office d'AfroZmarket v2 (migration 120) : comptes suspendus, tiers
//! vérificateurs, seconds contrôles, opérateurs de paiement, données à relire,
//! questions au desk et alertes. Lire : « marketplace.voir » ; décider :
//! « marketplace.modifier ».

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::marche::{court, invalide, membre_sql, noter_second, ok, pays_afrique, AvisSaisie, SECOND_SQL};
use crate::handlers::marche_activites::lire_desk;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification::creer_notification;
use crate::services::audit;
use crate::services::evenement_rappels::lien_https_valide;
use crate::verifier_permission;

async fn noter(pool: &PgPool, admin: &AdminUtilisateur, req: &HttpRequest, action: &str, table: &str, id: Option<Uuid>, detail: Value) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(admin.id), action, "marketplace", table, id, None, Some(detail), ip.as_deref(), ua.as_deref()).await;
}

/// GET /api/admin/zlecaf/marche : tout ce que l'écran « Confiance » montre.
pub async fn tableau(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "voir");
    let pool = pool.get_ref();
    let mut v: Value = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object(
            'comptes', (SELECT COALESCE(jsonb_agg({} || jsonb_build_object('courriel', u.email, 'etat', c.etat, 'suspendu_le', c.suspendu_le, 'reponse', c.reponse,
                            'annonces', (SELECT COUNT(*) FROM marketplace.annonce a WHERE a.cree_par = u.id AND a.suspendue_avec_compte AND a.deleted_at IS NULL),
                            'signalements', (SELECT COALESCE(jsonb_object_agg(z.motif, z.n), '{{}}') FROM (SELECT s.motif, COUNT(*) AS n FROM marketplace.signalement_membre s
                                              WHERE s.signale_id = u.id AND s.ecarte_le IS NULL GROUP BY s.motif) z)) ORDER BY c.etat = 'exclu', c.suspendu_le), '[]')
                          FROM marketplace.compte_membre c JOIN iam.utilisateur u ON u.id = c.utilisateur_id WHERE c.etat <> 'actif'),
            'verificateurs', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', v.id, 'genre', v.genre, 'organisme', v.organisme, 'pays', p.nom, 'nom', btrim(u.prenom || ' ' || u.nom), 'courriel', u.email,
                            'depuis', v.agree_le, 'dossiers', (SELECT COUNT(*) FROM marketplace.verification d WHERE d.verificateur_id = v.id)) ORDER BY p.nom, v.organisme), '[]')
                          FROM marketplace.verificateur v JOIN iam.utilisateur u ON u.id = v.utilisateur_id JOIN shared.pays p ON p.id = v.pays_id WHERE v.retire_le IS NULL),
            'seconds', (SELECT COALESCE(jsonb_agg({SECOND_SQL} ORDER BY d.signe_le), '[]') FROM marketplace.verification d JOIN marketplace.verificateur v ON v.id = d.verificateur_id
                          JOIN shared.pays p ON p.id = d.pays_id WHERE d.etat = 'acceptee' AND d.second_requis AND d.second_avis IS NULL),
            'operateurs', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', o.id, 'nom', o.nom, 'genre', o.genre, 'pays', to_jsonb(o.pays), 'nb_pays', o.nb_pays, 'source', o.source_url,
                            'valides', (SELECT COALESCE(jsonb_object_agg(lower(p.code_iso2), x.expire_le::DATE), '{{}}') FROM marketplace.operateur_validation x JOIN shared.pays p ON p.id = x.pays_id
                                         WHERE x.operateur_id = o.id AND x.retire_le IS NULL AND x.expire_le > NOW())) ORDER BY o.nom), '[]') FROM marketplace.operateur o WHERE o.retire_le IS NULL),
            'donnees', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', x.id, 'genre', x.genre, 'texte', x.texte, 'source', x.source, 'filiere', f.nom, 'de', o.nom, 'vers', d.nom, 'le', x.created_at,
                            'etat', x.etat, 'auteur', btrim(u.prenom || ' ' || u.nom), 'voix', (SELECT COUNT(*) FROM marketplace.donnee_confirmation k WHERE k.donnee_id = x.id)) ORDER BY x.etat = 'relue', x.created_at), '[]')
                          FROM marketplace.donnee x JOIN iam.utilisateur u ON u.id = x.auteur_id LEFT JOIN marketplace.filiere f ON f.id = x.filiere_id
                          LEFT JOIN shared.pays o ON o.id = x.de_id LEFT JOIN shared.pays d ON d.id = x.vers_id WHERE x.etat IN ('en_attente', 'relue')),
            'alertes', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', id, 'texte', texte, 'le', created_at) ORDER BY created_at DESC), '[]') FROM marketplace.alerte_desk WHERE traitee_le IS NULL),
            'sms', (SELECT sms_actif FROM marketplace.reglage))",
        membre_sql()
    ))
    .fetch_one(pool)
    .await?;
    v["desk"] = lire_desk(pool, None, true, true).await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct CompteDecision {
    /// `retablir` ou `exclure`
    decision: String,
}

/// POST /api/admin/zlecaf/marche/comptes/{id} : l'équipe seule rétablit ou exclut.
pub async fn decider_compte(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, id: web::Path<Uuid>, s: web::Json<CompteDecision>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let etat = match s.decision.as_str() {
        "retablir" => "actif",
        "exclure" => "exclu",
        _ => return Err(invalide("Décision inconnue.")),
    };
    if *id == admin.id {
        return Err(ApiErreur::AccesInterdit("Vous ne décidez pas de votre propre compte.".into()));
    }
    let mut tx = pool.begin().await?;
    let n = sqlx::query("UPDATE marketplace.compte_membre SET etat = $2, decide_par = $3, decide_le = NOW() WHERE utilisateur_id = $1 AND etat <> 'actif'")
        .bind(*id).bind(etat).bind(admin.id).execute(&mut *tx).await?;
    if n.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Ce compte n’est pas suspendu.".into()));
    }
    if etat == "actif" {
        sqlx::query("UPDATE marketplace.annonce SET etat = 'publiee', suspendue_avec_compte = FALSE, updated_at = NOW() WHERE cree_par = $1 AND etat = 'suspendue' AND suspendue_avec_compte AND deleted_at IS NULL")
            .bind(*id).execute(&mut *tx).await?;
        // Les signalements jugés ne comptent plus : cinq nouveaux membres seraient nécessaires.
        sqlx::query("UPDATE marketplace.signalement_membre SET ecarte_le = NOW() WHERE signale_id = $1 AND ecarte_le IS NULL").bind(*id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let texte = if etat == "actif" { "Votre compte AfroZmarket est rétabli : vos annonces paraissent de nouveau." } else { "Votre compte est exclu d’AfroZmarket." };
    creer_notification(pool.get_ref(), *id, "marche.compte_decide", texte, Some("/marche-africain/compte")).await;
    noter(pool.get_ref(), &admin, &req, "UPDATE", "compte_membre", Some(*id), json!({ "etat": etat })).await;
    ok(true)
}

#[derive(Deserialize)]
pub struct VerificateurSaisie {
    courriel: String,
    pays: String,
    genre: String,
    organisme: String,
}

/// POST /api/admin/zlecaf/marche/verificateurs
pub async fn agreer(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, s: web::Json<VerificateurSaisie>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let pool = pool.get_ref();
    if !["cham", "mair", "poli", "mode"].contains(&s.genre.as_str()) {
        return Err(invalide("Choisissez le genre de vérificateur."));
    }
    let organisme = court(Some(&s.organisme), 120)?.ok_or_else(|| invalide("Écrivez le nom de l’organisme."))?;
    let pays = pays_afrique(pool, &s.pays).await?;
    let membre: Uuid = sqlx::query_scalar("SELECT id FROM iam.utilisateur WHERE lower(email) = lower(btrim($1)) AND deleted_at IS NULL AND etat::TEXT = 'actif'")
        .bind(&s.courriel).fetch_optional(pool).await?
        .ok_or_else(|| ApiErreur::NonTrouve("Aucun membre actif avec ce courriel.".into()))?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO marketplace.verificateur (utilisateur_id, pays_id, genre, organisme, agree_par) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (utilisateur_id, pays_id) WHERE retire_le IS NULL DO NOTHING RETURNING id",
    )
    .bind(membre).bind(pays).bind(&s.genre).bind(&organisme).bind(admin.id)
    .fetch_optional(pool).await?;
    let id = id.ok_or_else(|| ApiErreur::Conflit("Ce membre est déjà agréé dans ce pays.".into()))?;
    creer_notification(pool, membre, "marche.verificateur", "Vous êtes agréé pour vérifier des comptes AfroZmarket.", Some("/marche-africain/verificateur")).await;
    noter(pool, &admin, &req, "CREATE", "verificateur", Some(id), json!({ "organisme": organisme })).await;
    ok(true)
}

/// DELETE /api/admin/zlecaf/marche/verificateurs/{id} : ses dossiers en attente sont rendus aux membres.
pub async fn retirer_agrement(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE marketplace.verificateur SET retire_le = NOW() WHERE id = $1 AND retire_le IS NULL").bind(*id).execute(&mut *tx).await?;
    let membres: Vec<Uuid> = sqlx::query_scalar("UPDATE marketplace.verification SET etat = 'annulee' WHERE verificateur_id = $1 AND etat = 'demandee' RETURNING utilisateur_id").bind(*id).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    for m in membres {
        creer_notification(pool.get_ref(), m, "marche.dossier_decide", "Votre vérificateur n’est plus agréé : choisissez-en un autre.", Some("/marche-africain/compte")).await;
    }
    noter(pool.get_ref(), &admin, &req, "DELETE", "verificateur", Some(*id), json!({})).await;
    ok(true)
}

/// POST /api/admin/zlecaf/marche/seconds/{id}
pub async fn second(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, id: web::Path<Uuid>, s: web::Json<AvisSaisie>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    noter_second(pool.get_ref(), *id, admin.id, s.conforme).await?;
    noter(pool.get_ref(), &admin, &req, "UPDATE", "verification", Some(*id), json!({ "conforme": s.conforme })).await;
    ok(true)
}

#[derive(Deserialize)]
pub struct OperateurSaisie {
    nom: String,
    genre: String,
    source: String,
    #[serde(default)]
    pays: Vec<String>,
}

/// POST /api/admin/zlecaf/marche/operateurs
pub async fn ajouter_operateur(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, s: web::Json<OperateurSaisie>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let nom = court(Some(&s.nom), 40)?.ok_or_else(|| invalide("Écrivez le nom de l’opérateur."))?;
    if !["mob", "ban", "lig"].contains(&s.genre.as_str()) {
        return Err(invalide("Choisissez le genre d’opérateur."));
    }
    if !lien_https_valide(s.source.trim()) {
        return Err(invalide("Collez le lien officiel, qui commence par https://"));
    }
    let mut pays = Vec::new();
    for p in s.pays.iter().take(54) {
        pays_afrique(pool.get_ref(), p).await?;
        pays.push(p.trim().to_lowercase());
    }
    let id: Option<Uuid> = sqlx::query_scalar("INSERT INTO marketplace.operateur (nom, genre, pays, source_url) VALUES ($1, $2, $3, $4) ON CONFLICT (nom) DO NOTHING RETURNING id")
        .bind(&nom).bind(&s.genre).bind(pays).bind(s.source.trim()).fetch_optional(pool.get_ref()).await?;
    let id = id.ok_or_else(|| ApiErreur::Conflit("Cet opérateur est déjà dans la liste.".into()))?;
    noter(pool.get_ref(), &admin, &req, "CREATE", "operateur", Some(id), json!({ "nom": nom })).await;
    ok(true)
}

#[derive(Deserialize)]
pub struct ValidationSaisie {
    licence: bool,
    frais: bool,
    reclamation: bool,
    rien_verse: bool,
}

/// PUT /api/admin/zlecaf/marche/operateurs/{id}/{pays} : les quatre points, un an.
pub async fn valider_operateur(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, c: web::Path<(Uuid, String)>, s: web::Json<ValidationSaisie>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    if !(s.licence && s.frais && s.reclamation && s.rien_verse) {
        return Err(invalide("Les quatre points doivent être vérifiés."));
    }
    let pays = pays_afrique(pool.get_ref(), &c.1).await?;
    let mut tx = pool.begin().await?;
    let n = sqlx::query("UPDATE marketplace.operateur SET pays = CASE WHEN lower($2) = ANY(pays) THEN pays ELSE pays || lower($2) END WHERE id = $1 AND retire_le IS NULL").bind(c.0).bind(&c.1).execute(&mut *tx).await?;
    if n.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Opérateur introuvable.".into()));
    }
    sqlx::query(
        "INSERT INTO marketplace.operateur_validation (operateur_id, pays_id, criteres, valide_par) VALUES ($1, $2, 4, $3)
         ON CONFLICT (operateur_id, pays_id) DO UPDATE SET valide_par = $3, valide_le = NOW(), expire_le = NOW() + INTERVAL '1 year', retire_le = NULL",
    )
    .bind(c.0).bind(pays).bind(admin.id).execute(&mut *tx).await?;
    tx.commit().await?;
    noter(pool.get_ref(), &admin, &req, "UPDATE", "operateur_validation", Some(c.0), json!({ "pays": c.1 })).await;
    ok(true)
}

/// DELETE /api/admin/zlecaf/marche/operateurs/{id}/{pays}
pub async fn retirer_validation(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, c: web::Path<(Uuid, String)>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let pays = pays_afrique(pool.get_ref(), &c.1).await?;
    sqlx::query("UPDATE marketplace.operateur_validation SET retire_le = NOW() WHERE operateur_id = $1 AND pays_id = $2").bind(c.0).bind(pays).execute(pool.get_ref()).await?;
    noter(pool.get_ref(), &admin, &req, "DELETE", "operateur_validation", Some(c.0), json!({ "pays": c.1 })).await;
    ok(true)
}

#[derive(Deserialize)]
pub struct DonneeDecision {
    accepte: bool,
    motif: Option<String>,
}

/// POST /api/admin/zlecaf/marche/donnees/{id} : relue, elle attend encore deux voix.
pub async fn relire_donnee(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, id: web::Path<Uuid>, s: web::Json<DonneeDecision>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let motif = court(s.motif.as_deref(), 300)?;
    if !s.accepte && motif.is_none() {
        return Err(invalide("Écrivez pourquoi : l’auteur le lira."));
    }
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE marketplace.donnee SET etat = CASE WHEN $2 THEN 'relue' ELSE 'refusee' END, motif_refus = CASE WHEN $2 THEN NULL ELSE $3 END, relue_par = $4, relue_le = NOW()
          WHERE id = $1 AND etat IN ('en_attente', 'relue') AND auteur_id <> $4 RETURNING auteur_id",
    )
    .bind(*id).bind(s.accepte).bind(motif).bind(admin.id)
    .fetch_optional(pool.get_ref()).await?;
    let auteur = auteur.ok_or_else(|| ApiErreur::NonTrouve("Cette information n’attend pas de relecture, ou elle est de vous.".into()))?;
    let texte = if s.accepte { "Votre information est relue : elle paraîtra quand deux membres la confirmeront." } else { "Votre information n’a pas été retenue. Lisez pourquoi." };
    creer_notification(pool.get_ref(), auteur, "marche.donnee", texte, Some("/marche-africain/mon-marche")).await;
    noter(pool.get_ref(), &admin, &req, "UPDATE", "donnee", Some(*id), json!({ "accepte": s.accepte })).await;
    ok(true)
}

/// POST /api/admin/zlecaf/marche/masquer/{genre}/{id} : une question ou une réponse du desk.
pub async fn masquer(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, c: web::Path<(String, Uuid)>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    let table = match c.0.as_str() {
        "question" => "desk_question",
        "reponse" => "desk_reponse",
        _ => return Err(invalide("Genre inconnu.")),
    };
    sqlx::query(&format!("UPDATE marketplace.{table} SET masque_le = NOW() WHERE id = $1")).bind(c.1).execute(pool.get_ref()).await?;
    noter(pool.get_ref(), &admin, &req, "UPDATE", table, Some(c.1), json!({ "masque": true })).await;
    ok(true)
}

/// POST /api/admin/zlecaf/marche/alertes/{id}
pub async fn traiter_alerte(admin: AdminUtilisateur, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "marketplace", "modifier");
    sqlx::query("UPDATE marketplace.alerte_desk SET traitee_le = NOW() WHERE id = $1").bind(*id).execute(pool.get_ref()).await?;
    ok(true)
}

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/zlecaf/marche", web::get().to(tableau))
        .route("/zlecaf/marche/comptes/{id}", web::post().to(decider_compte))
        .route("/zlecaf/marche/verificateurs", web::post().to(agreer))
        .route("/zlecaf/marche/verificateurs/{id}", web::delete().to(retirer_agrement))
        .route("/zlecaf/marche/seconds/{id}", web::post().to(second))
        .route("/zlecaf/marche/operateurs", web::post().to(ajouter_operateur))
        .route("/zlecaf/marche/operateurs/{id}/{pays}", web::put().to(valider_operateur))
        .route("/zlecaf/marche/operateurs/{id}/{pays}", web::delete().to(retirer_validation))
        .route("/zlecaf/marche/donnees/{id}", web::post().to(relire_donnee))
        .route("/zlecaf/marche/masquer/{genre}/{id}", web::post().to(masquer))
        .route("/zlecaf/marche/alertes/{id}", web::post().to(traiter_alerte));
}
