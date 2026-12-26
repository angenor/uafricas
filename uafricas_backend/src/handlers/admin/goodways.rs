//! Relecture de Goodways (migration 101), sous `/api/admin/goodways` :
//!
//!   GET  /?file=relecture|preuves|publiees|equipe|refusees|raisons&q=&page=
//!   PUT  /{id}                    corriger la fiche
//!   POST /{id}/publier            paraît, avec sa limite et son niveau
//!   POST /{id}/refuser            avec un motif, que l'auteur lit
//!   POST /{id}/demander-preuve    écrire à l'auteur d'un ancien récit
//!   POST /{id}/preuve             { accepter } la preuve ajoutée après coup
//!   POST /{id}/retirer-photo      visage d'enfant sans accord, par exemple
//!   POST /raisons/{id}/masquer    une raison « On a arrêté » qui nomme quelqu'un
//!
//! Seule l'équipe change le niveau de preuve. Un champ `limite` vide bloque la
//! parution (contrôlé ici, garanti par un CHECK).

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::{ligne, paragraphe};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification;
use crate::services::audit;
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::goodways::{categorie_du_theme, PAGE, THEMES};
use crate::{verifier_permission, ApiResponse};

const PAR_PAGE: i64 = 25;

fn ok(data: Value) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Bonne pratique introuvable.".into())
}

async fn journaliser(pool: &PgPool, req: &HttpRequest, admin: Uuid, action: &str, id: Uuid, apres: Value) {
    let (ip, ua) = (audit::extraire_ip(req), audit::extraire_user_agent(req));
    audit::log_action(pool, Some(admin), action, "governance", "bonne_pratique", Some(id), None, Some(apres), ip.as_deref(), ua.as_deref()).await;
}

#[derive(Deserialize)]
pub struct Filtre {
    file: Option<String>,
    q: Option<String>,
    page: Option<i64>,
}

pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>, q: web::Query<Filtre>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "voir");
    let pool = pool.get_ref();
    let page = q.page.unwrap_or(1).clamp(1, 1000);
    let motif = q.q.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(|t| format!("%{}%", t.to_lowercase()));
    if q.file.as_deref() == Some("raisons") {
        let v: Value = sqlx::query_scalar(&format!(
            "WITH l AS (SELECT n.*, r.ville, r.pays_iso, b.titre FROM governance.goodways_nouvelle n
                          JOIN governance.goodways_reprise r ON r.id = n.reprise_id JOIN governance.bad_habit b ON b.id = r.pratique_id
                         WHERE n.reponse = 'stop' AND n.accord_montrer AND n.raison IS NOT NULL AND ($1::TEXT IS NULL OR LOWER(n.raison) LIKE $1))
             SELECT jsonb_build_object('total', (SELECT COUNT(*) FROM l), 'page', $2, 'par_page', {PAR_PAGE},
                'raisons', COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'titre', x.titre, 'ville', x.ville, 'pays', x.pays_iso,
                    'echeance', x.echeance, 'raison', x.raison, 'masquee', x.raison_masquee, 'le', x.repondu_le) ORDER BY x.repondu_le DESC)
                  FROM (SELECT * FROM l ORDER BY repondu_le DESC LIMIT {PAR_PAGE} OFFSET ($2 - 1) * {PAR_PAGE}) x), '[]'))"
        ))
        .bind(motif)
        .bind(page)
        .fetch_one(pool)
        .await?;
        return ok(v);
    }
    let file = match q.file.as_deref() {
        Some("preuves") => "b.origine = 'membre' AND b.preuve_proposee IS NOT NULL",
        Some("publiees") => "b.origine = 'membre' AND b.etat = 'publie'",
        Some("equipe") => "b.origine = 'africans'",
        Some("refusees") => "b.origine = 'membre' AND b.etat = 'suspendu'",
        _ => "b.origine = 'membre' AND b.etat = 'en_attente'",
    };
    let v: Value = sqlx::query_scalar(&format!(
        "WITH l AS (SELECT b.* FROM governance.bad_habit b
                     WHERE b.deleted_at IS NULL AND b.type_pratique = 'bonne' AND {file}
                       AND ($1::TEXT IS NULL OR LOWER(b.titre) LIKE $1 OR LOWER(b.description_generale) LIKE $1))
         SELECT jsonb_build_object('total', (SELECT COUNT(*) FROM l), 'page', $2, 'par_page', {PAR_PAGE},
            'pratiques', COALESCE((SELECT jsonb_agg(jsonb_build_object(
                'id', x.id, 'code', x.code, 'origine', x.origine, 'etat', x.etat, 'titre', x.titre, 'recit', x.description_generale,
                'ville', x.ville_quartier_zone, 'pays', COALESCE(x.territoire_iso, LOWER(p.code_iso2)), 'pays_nom', p.nom, 'afro', x.afrodescendant,
                'effet', x.effet, 'portee', x.impact, 'themes', x.themes, 'theme_libre', x.theme_libre, 'chiffre', x.chiffre, 'legende', x.legende,
                'etapes', x.etapes, 'limite', x.limite, 'niveau', x.niveau_preuve, 'source_nom', x.source_nom, 'source_lien', x.source_lien,
                'photo', x.photo, 'photo_alt', x.photo_alt, 'photo_credit', x.photo_credit, 'document', x.preuve_document,
                'preuves', x.preuves_photos, 'preuve_proposee', x.preuve_proposee, 'preuve_demandee_le', x.preuve_demandee_le,
                'whatsapp', x.whatsapp_lien, 'motif_refus', x.motif_refus, 'cree_le', x.created_at, 'bravos', x.nombre_soutiens,
                'reprises', (SELECT COUNT(*) FROM governance.goodways_reprise r WHERE r.pratique_id = x.id AND r.retiree_le IS NULL),
                'branches', (SELECT COUNT(*) FROM governance.goodways_reprise r WHERE r.pratique_id = x.id AND r.retiree_le IS NULL AND r.publique_le IS NOT NULL),
                'auteur', CASE WHEN x.origine = 'membre' THEN btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')) END)
                ORDER BY x.created_at DESC, x.code)
              FROM (SELECT * FROM l ORDER BY created_at DESC, code LIMIT {PAR_PAGE} OFFSET ($2 - 1) * {PAR_PAGE}) x
              LEFT JOIN shared.pays p ON p.id = x.pays_id LEFT JOIN iam.utilisateur u ON u.id = x.cree_par), '[]'))"
    ))
    .bind(motif)
    .bind(page)
    .fetch_one(pool)
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct Fiche {
    titre: String,
    recit: String,
    ville: Option<String>,
    themes: Vec<String>,
    theme_libre: Option<String>,
    chiffre: Option<String>,
    legende: Option<String>,
    etapes: Vec<String>,
    limite: Option<String>,
    niveau: i16,
    source_nom: Option<String>,
    source_lien: Option<String>,
    photo_alt: Option<String>,
    photo_credit: Option<String>,
    whatsapp: Option<String>,
}

fn court(v: &Option<String>, max: usize, champ: &str) -> Result<Option<String>, ApiErreur> {
    let t = ligne(v.as_deref().unwrap_or(""));
    if t.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{champ} : {max} caractères au plus.")));
    }
    Ok(Some(t).filter(|t| !t.is_empty()))
}

/// Enregistre la fiche ; rend la limite et l'état pour qui veut publier ensuite.
async fn enregistrer(pool: &PgPool, admin: Uuid, id: Uuid, f: &Fiche) -> Result<(), ApiErreur> {
    let titre = ligne(&f.titre);
    if !(3..=120).contains(&titre.chars().count()) {
        return Err(invalide("Le titre doit faire entre 3 et 120 caractères."));
    }
    let recit = paragraphe(&f.recit);
    if !(15..=1500).contains(&recit.chars().count()) {
        return Err(invalide("Le récit doit faire entre 15 et 1 500 caractères."));
    }
    if !(1..=3).contains(&f.niveau) {
        return Err(invalide("Le niveau de preuve va de 1 à 3."));
    }
    if f.themes.len() > 4 || f.themes.iter().any(|t| !THEMES.contains(&t.as_str())) {
        return Err(invalide("Choisissez quatre thèmes au plus dans la liste."));
    }
    let etapes: Vec<String> = f.etapes.iter().map(|e| ligne(e)).filter(|e| !e.is_empty()).collect();
    if etapes.len() > 4 || etapes.iter().any(|e| e.chars().count() > 200) {
        return Err(invalide("Quatre étapes au plus, de 200 caractères."));
    }
    let limite = Some(paragraphe(f.limite.as_deref().unwrap_or(""))).filter(|l| !l.is_empty());
    let lien = court(&f.source_lien, 500, "Lien de la source")?;
    if lien.as_deref().is_some_and(|l| !lien_https_valide(l)) {
        return Err(invalide("Le lien de la source doit commencer par https://."));
    }
    let whatsapp = court(&f.whatsapp, 200, "Lien WhatsApp")?;
    if whatsapp.as_deref().is_some_and(|l| {
        l.strip_prefix("https://chat.whatsapp.com/").is_none_or(|c| !(8..=40).contains(&c.len()) || !c.chars().all(|x| x.is_ascii_alphanumeric()))
    }) {
        return Err(invalide("Le lien du groupe a la forme https://chat.whatsapp.com/…, sans rien après le code."));
    }
    let n = sqlx::query(
        "UPDATE governance.bad_habit SET titre = $2, description_generale = $3, ville_quartier_zone = COALESCE($4, ville_quartier_zone),
                themes = $5, theme_libre = $6, chiffre = $7, legende = $8, etapes = $9,
                limite = CASE WHEN etat = 'publie' THEN COALESCE($10, limite) ELSE $10 END, niveau_preuve = $11,
                source_nom = $12, source_lien = $13, photo_alt = $14, photo_credit = $15, whatsapp_lien = $16,
                categorie_probleme = CASE WHEN origine = 'africans' OR cardinality($5) = 0 THEN categorie_probleme ELSE $17 END,
                relu_par = CASE WHEN origine = 'africans' THEN $18 ELSE relu_par END,
                relu_le = CASE WHEN origine = 'africans' THEN NOW() ELSE relu_le END, updated_at = NOW()
          WHERE id = $1 AND type_pratique = 'bonne' AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(&titre)
    .bind(&recit)
    .bind(court(&f.ville, 120, "Lieu")?)
    .bind(&f.themes)
    .bind(court(&f.theme_libre, 40, "Autre thème")?)
    .bind(court(&f.chiffre, 60, "Chiffre")?)
    .bind(court(&f.legende, 200, "Légende")?)
    .bind(&etapes)
    .bind(&limite)
    .bind(f.niveau)
    .bind(court(&f.source_nom, 200, "Source")?)
    .bind(&lien)
    .bind(court(&f.photo_alt, 300, "Description de la photo")?)
    .bind(court(&f.photo_credit, 300, "Crédit de la photo")?)
    .bind(&whatsapp)
    .bind(categorie_du_theme(f.themes.first().map(String::as_str)))
    .bind(admin)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 { Err(introuvable()) } else { Ok(()) }
}

pub async fn modifier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Fiche>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    enregistrer(pool, admin.id, id, &corps).await?;
    journaliser(pool, &req, admin.id, "UPDATE", id, json!({ "titre": corps.titre, "niveau": corps.niveau })).await;
    ok(json!({ "id": id }))
}

/// Enregistre et publie en un geste : ce que l'équipe a sous les yeux est ce qui paraît.
pub async fn publier(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Fiche>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    if corps.limite.as_deref().is_none_or(|l| l.trim().is_empty()) {
        return Err(invalide("Écrivez la limite : ce que l’on ne sait pas encore. Sans elle, la pratique ne paraît pas."));
    }
    // Vérifié avant d'enregistrer : une fiche déjà parue ne doit pas être réécrite par un second clic.
    let attend: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM governance.bad_habit WHERE id = $1 AND origine = 'membre' AND etat IN ('en_attente', 'suspendu')
                          AND type_pratique = 'bonne' AND cree_par <> $2 AND deleted_at IS NULL)",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_one(pool)
    .await?;
    let sans_decision = || ApiErreur::Conflit("Ce récit n’attend plus de décision, ou il est le vôtre.".into());
    if !attend {
        return Err(sans_decision());
    }
    enregistrer(pool, admin.id, id, &corps).await?;
    let auteur: Option<Uuid> = sqlx::query_scalar(
        "UPDATE governance.bad_habit SET etat = 'publie', motif_refus = NULL, relu_par = $2, relu_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND origine = 'membre' AND etat IN ('en_attente', 'suspendu') AND type_pratique = 'bonne'
            AND cree_par <> $2 AND deleted_at IS NULL RETURNING cree_par",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_optional(pool)
    .await?;
    // Personne ne relit son propre récit.
    let auteur = auteur.ok_or_else(sans_decision)?;
    crate::services::engagement::attribuer(
        pool, auteur, "contribution_validee", Some("bad_habit"), Some(id), &format!("contribution_validee:bad_habit:{id}"),
    )
    .await;
    notification::creer_notification(
        pool, auteur, "goodways.recit", "Votre bonne pratique est vérifiée et publiée sur Goodways.", Some(&format!("{PAGE}?pratique={id}")),
    )
    .await;
    journaliser(pool, &req, admin.id, "VALIDATION", id, json!({ "etat": "publie", "niveau": corps.niveau })).await;
    ok(json!({ "id": id }))
}

#[derive(Deserialize)]
pub struct Refus {
    motif: String,
}

/// Refuse un récit en attente, ou retire un récit publié : même état, même motif lu par l'auteur.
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
        return Err(invalide("Donnez un motif de 5 à 400 caractères."));
    }
    let (auteur, origine): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.bad_habit SET etat = 'suspendu', motif_refus = $2, relu_par = $3, relu_le = NOW(), updated_at = NOW()
          WHERE id = $1 AND etat IN ('en_attente', 'publie') AND type_pratique = 'bonne' AND deleted_at IS NULL RETURNING cree_par, origine",
    )
    .bind(id)
    .bind(&motif)
    .bind(admin.id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Cette pratique est déjà retirée.".into()))?;
    if origine == "membre" {
        let message = format!("Votre bonne pratique n’est pas publiée : {motif}");
        notification::creer_notification(pool, auteur, "goodways.recit", &message, Some(&format!("{PAGE}?pratique={id}"))).await;
    }
    journaliser(pool, &req, admin.id, "REFUS", id, json!({ "motif": motif })).await;
    ok(json!({ "id": id }))
}

/// « Demander une preuve » à l'auteur d'un récit d'avant la règle.
pub async fn demander_preuve(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let (auteur, titre): (Uuid, String) = sqlx::query_as(
        "UPDATE governance.bad_habit SET preuve_demandee_le = NOW()
          WHERE id = $1 AND origine = 'membre' AND type_pratique = 'bonne' AND deleted_at IS NULL AND preuve_proposee IS NULL
            AND photo IS NULL AND preuve_document IS NULL AND source_lien IS NULL
            AND (preuve_demandee_le IS NULL OR preuve_demandee_le < NOW() - INTERVAL '14 days')
          RETURNING cree_par, titre",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Une preuve est déjà là, ou déjà demandée depuis moins de deux semaines.".into()))?;
    let message = format!("Pouvez-vous ajouter une preuve à « {titre} » ? Une photo, un document ou un lien suffit.");
    notification::creer_notification(pool, auteur, "goodways.preuve", &message, Some(&format!("{PAGE}?vue=preuve&pratique={id}"))).await;
    journaliser(pool, &req, admin.id, "UPDATE", id, json!({ "preuve_demandee": true })).await;
    ok(json!({ "id": id }))
}

#[derive(Deserialize)]
pub struct DecisionPreuve {
    accepter: bool,
}

pub async fn trancher_preuve(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    uploads: web::Data<String>,
    id: web::Path<Uuid>,
    corps: web::Json<DecisionPreuve>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let (auteur, proposee): (Uuid, Value) = sqlx::query_as(
        "UPDATE governance.bad_habit b SET
                photo = CASE WHEN $2 THEN COALESCE(a.proposee->>'photo', b.photo) ELSE b.photo END,
                preuve_document = CASE WHEN $2 THEN COALESCE(a.proposee->>'document', preuve_document) ELSE preuve_document END,
                source_lien = CASE WHEN $2 THEN COALESCE(a.proposee->>'lien', source_lien) ELSE source_lien END,
                preuve_proposee = NULL, preuve_demandee_le = CASE WHEN $2 THEN preuve_demandee_le END, updated_at = NOW()
           FROM (SELECT id, preuve_proposee AS proposee FROM governance.bad_habit
                  WHERE id = $1 AND preuve_proposee IS NOT NULL AND deleted_at IS NULL FOR UPDATE) a
          WHERE b.id = a.id RETURNING b.cree_par, a.proposee",
    )
    .bind(id)
    .bind(corps.accepter)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Aucune preuve n’attend de décision.".into()))?;
    if !corps.accepter {
        for f in ["photo", "document"] {
            effacer(uploads.get_ref(), proposee[f].as_str().unwrap_or(""));
        }
    }
    let message = if corps.accepter {
        "Votre preuve est vérifiée. Merci !"
    } else {
        "Votre preuve ne permet pas de vérifier. Vous pouvez en ajouter une autre."
    };
    notification::creer_notification(pool, auteur, "goodways.preuve", message, Some(&format!("{PAGE}?pratique={id}"))).await;
    journaliser(pool, &req, admin.id, if corps.accepter { "VALIDATION" } else { "REFUS" }, id, json!({ "preuve": corps.accepter })).await;
    ok(json!({ "id": id }))
}

/// Un fichier refusé ne reste pas sur le disque (photo : ses deux tailles).
fn effacer(uploads: &str, adresse: &str) {
    if let Some(nom) = adresse.strip_prefix("/uploads/governance/goodways/").filter(|n| !n.contains(['/', '\\'])) {
        for f in [nom.to_string(), nom.replace("-1000.", "-480.")] {
            let _ = std::fs::remove_file(format!("{uploads}/governance/goodways/{f}"));
        }
    }
}

pub async fn retirer_photo(
    admin: AdminUtilisateur,
    req: HttpRequest,
    pool: web::Data<PgPool>,
    uploads: web::Data<String>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let photo: String = sqlx::query_scalar(
        "UPDATE governance.bad_habit b SET photo = NULL, photo_alt = NULL, photo_credit = NULL, updated_at = NOW()
           FROM (SELECT id, photo FROM governance.bad_habit WHERE id = $1 FOR UPDATE) a
          WHERE b.id = a.id AND b.origine = 'membre' AND a.photo IS NOT NULL RETURNING a.photo",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Aucune photo de membre à retirer.".into()))?;
    effacer(uploads.get_ref(), &photo);
    journaliser(pool, &req, admin.id, "UPDATE", id, json!({ "photo": "retirée" })).await;
    ok(json!({ "id": id }))
}

pub async fn masquer_raison(admin: AdminUtilisateur, req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "gouvernance", "modifier");
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let masquee: bool = sqlx::query_scalar("UPDATE governance.goodways_nouvelle SET raison_masquee = NOT raison_masquee WHERE id = $1 RETURNING raison_masquee")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(introuvable)?;
    journaliser(pool, &req, admin.id, "UPDATE", id, json!({ "raison_masquee": masquee })).await;
    ok(json!({ "masquee": masquee }))
}
