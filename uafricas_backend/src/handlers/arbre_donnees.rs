// ════════════════════════════════════════════════════════════════════════════
// Handlers : « Tout vous appartient » (emporter, effacer, choisir l'héritier)
// ════════════════════════════════════════════════════════════════════════════
//
// Endpoints (toujours sur l'arbre du membre connecté, jamais sur un autre) :
//   GET    /api/arbre/mes-donnees/export?format=json|gedcom : exporter
//   DELETE /api/arbre/mes-donnees : effacer_arbre
//   GET    /api/arbre/heritier : obtenir_heritier
//   PUT    /api/arbre/heritier : designer_heritier
//   DELETE /api/arbre/heritier : retirer_heritier
//
// L'héritier est une DÉSIGNATION : elle ne donne aucun accès, et personne n'est
// prévenu. La remise de l'arbre après un décès n'est pas automatisée.

use actix_web::{web, HttpRequest, HttpResponse};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::arbre_genealogique::extraire_utilisateur_id;
use crate::models::arbre_genealogique::{LienArbreResponse, PersonneNoeud};
use crate::services::{audit, effacement_arbre};
use crate::ApiResponse;

async fn mon_arbre(pool: &PgPool, utilisateur_id: Uuid) -> Result<Uuid, ApiErreur> {
    sqlx::query_scalar("SELECT id FROM arbre_genealogique.arbres WHERE utilisateur_id = $1 AND deleted_at IS NULL")
        .bind(utilisateur_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Aucun arbre trouvé".into()))
}

// ─── Emporter ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ExportParams {
    pub format: Option<String>,
}

pub async fn exporter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    params: web::Query<ExportParams>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let format = params.format.as_deref().unwrap_or("json");
    if !["json", "gedcom"].contains(&format) {
        return Err(ApiErreur::Validation("Format invalide : json ou gedcom".into()));
    }
    let arbre_id = mon_arbre(pool.get_ref(), uid).await?;

    let personnes = sqlx::query_as::<_, PersonneNoeud>(
        "SELECT p.id, r.id AS rattachement_id, p.nom, p.prenoms, p.genre,
                p.naissance_annee, p.naissance_mois, p.naissance_jour, p.naissance_lieu,
                p.deces_annee, p.deces_mois, p.deces_jour, p.deces_lieu, p.photo_url
         FROM arbre_genealogique.personnes p
         JOIN arbre_genealogique.rattachements r ON r.personne_id = p.id
         WHERE r.arbre_id = $1 AND r.deleted_at IS NULL AND p.deleted_at IS NULL
         ORDER BY p.nom, p.prenoms, p.id",
    )
    .bind(arbre_id)
    .fetch_all(pool.get_ref())
    .await?;
    let liens = sqlx::query_as::<_, LienArbreResponse>(
        "SELECT id, rattachement_source_id, rattachement_cible_id, type_lien
         FROM arbre_genealogique.liens_familiaux
         WHERE arbre_id = $1 AND deleted_at IS NULL ORDER BY created_at, id",
    )
    .bind(arbre_id)
    .fetch_all(pool.get_ref())
    .await?;

    audit::log_action(
        pool.get_ref(), Some(uid), "exporter_arbre", "arbre_genealogique", "arbres", Some(arbre_id),
        None, Some(json!({"format": format})),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    ).await;

    let (type_mime, nom, corps) = if format == "gedcom" {
        ("text/plain; charset=utf-8", "mon-arbre.ged", en_gedcom(&personnes, &liens))
    } else {
        let date = |a: Option<i16>, m: Option<i16>, j: Option<i16>| json!({"annee": a, "mois": m, "jour": j});
        let mut fiches = Vec::with_capacity(personnes.len());
        for p in &personnes {
            let photo = match p.photo_url.as_deref().and_then(effacement_arbre::fichier_photo) {
                Some(f) => tokio::fs::read(format!("{}/personnes/{f}", upload_dir.get_ref())).await.ok()
                    .map(|o| json!({"fichier": f, "base64": base64::engine::general_purpose::STANDARD.encode(o)})),
                None => None,
            };
            fiches.push(json!({
                "id": p.rattachement_id, "nom": p.nom, "prenoms": p.prenoms, "genre": p.genre,
                "naissance": date(p.naissance_annee, p.naissance_mois, p.naissance_jour), "naissance_lieu": p.naissance_lieu,
                "deces": date(p.deces_annee, p.deces_mois, p.deces_jour), "deces_lieu": p.deces_lieu,
                "photo": photo,
            }));
        }
        let liens: Vec<_> = liens.iter().map(|l| json!({
            "type": l.type_lien, "de": l.rattachement_source_id, "vers": l.rattachement_cible_id,
        })).collect();
        let tout = json!({
            "source": "Rootstree, AfricanS", "exporte_le": chrono::Utc::now(),
            "lecture_des_liens": "pere, mere, parent : « de » est le parent, « vers » est l'enfant. conjoint : sans ordre.",
            "personnes": fiches, "liens": liens,
        });
        ("application/json; charset=utf-8", "mon-arbre.json", serde_json::to_string_pretty(&tout)
            .map_err(|e| ApiErreur::BaseDeDonnees(format!("Export impossible : {e}")))?)
    };

    Ok(HttpResponse::Ok()
        .content_type(type_mime)
        .insert_header(("Content-Disposition", format!("attachment; filename=\"{nom}\"")))
        .insert_header(("Cache-Control", "no-store"))
        .body(corps))
}

/// GEDCOM 5.5.1, le format que lisent les autres logiciels de généalogie.
fn en_gedcom(personnes: &[PersonneNoeud], liens: &[LienArbreResponse]) -> String {
    const MOIS: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
    // Une valeur tient sur une ligne, et `@` se double (c'est le signe des renvois).
    let net = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").replace('@', "@@");
    let numero: BTreeMap<Uuid, usize> = personnes.iter().enumerate().map(|(i, p)| (p.rattachement_id, i + 1)).collect();
    let femme = |id: &Uuid| numero.get(id).is_some_and(|n| personnes[n - 1].genre.as_deref() == Some("feminin"));

    // Une famille = un ou deux parents, et leurs enfants.
    let mut parents: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
    let mut familles: BTreeMap<Vec<Uuid>, Vec<Uuid>> = BTreeMap::new();
    for l in liens {
        let (s, c) = (l.rattachement_source_id, l.rattachement_cible_id);
        if !numero.contains_key(&s) || !numero.contains_key(&c) {
            continue;
        }
        if l.type_lien == "conjoint" {
            let mut couple = vec![s, c];
            couple.sort();
            familles.entry(couple).or_default();
        } else {
            let p = parents.entry(c).or_default();
            if !p.contains(&s) {
                p.push(s);
            }
        }
    }
    for (enfant, p) in &parents {
        for deux in p.chunks(2) {
            let mut couple = deux.to_vec();
            couple.sort();
            familles.entry(couple).or_default().push(*enfant);
        }
    }

    let mut g = String::from("0 HEAD\n1 SOUR Rootstree\n1 GEDC\n2 VERS 5.5.1\n2 FORM LINEAGE-LINKED\n1 CHAR UTF-8\n1 SUBM @U1@\n0 @U1@ SUBM\n1 NAME Rootstree\n");
    for (i, p) in personnes.iter().enumerate() {
        g += &format!("0 @I{}@ INDI\n1 NAME {} /{}/\n", i + 1, net(p.prenoms.as_deref().unwrap_or("")), net(&p.nom).replace('/', "-"));
        match p.genre.as_deref() {
            Some("masculin") => g += "1 SEX M\n",
            Some("feminin") => g += "1 SEX F\n",
            _ => {}
        }
        let mut evenement = |balise: &str, a: Option<i16>, m: Option<i16>, j: Option<i16>, lieu: Option<&str>| {
            let mois = m.and_then(|m| MOIS.get((m - 1) as usize)).map(|m| m.to_string());
            // Un jour sans mois ne veut rien dire en GEDCOM.
            let jour = j.filter(|_| mois.is_some()).map(|j| j.to_string());
            let date = [jour, mois, a.map(|a| a.to_string())].into_iter().flatten().collect::<Vec<_>>().join(" ");
            let lieu = lieu.map(net).filter(|l| !l.is_empty());
            if date.is_empty() && lieu.is_none() {
                return;
            }
            g += &format!("1 {balise}\n");
            if !date.is_empty() {
                g += &format!("2 DATE {date}\n");
            }
            if let Some(l) = lieu {
                g += &format!("2 PLAC {l}\n");
            }
        };
        evenement("BIRT", p.naissance_annee, p.naissance_mois, p.naissance_jour, p.naissance_lieu.as_deref());
        evenement("DEAT", p.deces_annee, p.deces_mois, p.deces_jour, p.deces_lieu.as_deref());
        for (f, (couple, enfants)) in familles.iter().enumerate() {
            if couple.contains(&p.rattachement_id) {
                g += &format!("1 FAMS @F{}@\n", f + 1);
            }
            if enfants.contains(&p.rattachement_id) {
                g += &format!("1 FAMC @F{}@\n", f + 1);
            }
        }
    }
    for (f, (couple, enfants)) in familles.iter().enumerate() {
        g += &format!("0 @F{}@ FAM\n", f + 1);
        // Une place chacun : la première femme en WIFE, l'autre personne en HUSB.
        let wife = couple.iter().find(|id| femme(id)).or_else(|| couple.get(1));
        for id in couple {
            g += &format!("1 {} @I{}@\n", if Some(id) == wife { "WIFE" } else { "HUSB" }, numero[id]);
        }
        for e in enfants {
            g += &format!("1 CHIL @I{}@\n", numero[e]);
        }
    }
    g += "0 TRLR\n";
    g
}

// ─── Effacer ────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct EffacerDto {
    pub confirmation: String,
}

pub async fn effacer_arbre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    body: web::Json<EffacerDto>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    if body.confirmation != "EFFACER" {
        return Err(ApiErreur::Validation("Écrivez EFFACER pour confirmer".into()));
    }
    let arbre_id = mon_arbre(pool.get_ref(), uid).await?;

    let mut tx = pool.begin().await?;
    // Aussi les personnes supprimées autrefois, qui n'étaient que masquées.
    let rattachements: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM arbre_genealogique.rattachements WHERE arbre_id = $1 FOR UPDATE")
        .bind(arbre_id)
        .fetch_all(&mut *tx)
        .await?;
    let photos = effacement_arbre::effacer_rattachements(&mut tx, &rattachements).await?;
    // Les invitations portent des adresses e-mail, y compris dans le journal.
    sqlx::query(
        "UPDATE shared.audit_log SET ancien_etat = NULL, nouvel_etat = NULL
         WHERE schema_name = 'arbre_genealogique'
           AND (record_id = $1 OR record_id IN (SELECT id FROM arbre_genealogique.invitations WHERE arbre_id = $1))",
    )
    .bind(arbre_id)
    .execute(&mut *tx)
    .await?;
    for table in ["collaborateurs", "invitations", "heritiers", "doublons_ignores"] {
        sqlx::query(&format!("DELETE FROM arbre_genealogique.{table} WHERE arbre_id = $1"))
            .bind(arbre_id)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("DELETE FROM arbre_genealogique.arbres WHERE id = $1").bind(arbre_id).execute(&mut *tx).await?;
    tx.commit().await?;
    effacement_arbre::retirer_photos(upload_dir.get_ref(), &photos);

    audit::log_action(
        pool.get_ref(), Some(uid), "effacer_arbre", "arbre_genealogique", "arbres", Some(arbre_id),
        None, None, audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    ).await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(json!({"nb_personnes": rattachements.len()})),
        error: None,
    }))
}

// ─── Héritier ───────────────────────────────────────────────────────────

#[derive(Serialize, sqlx::FromRow)]
pub struct Heritier {
    pub nom: String,
    pub email: String,
    pub designe_le: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct DesignerHeritierDto {
    pub nom: String,
    pub email: String,
}

pub async fn obtenir_heritier(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let heritier: Option<Heritier> = sqlx::query_as(
        "SELECT h.nom, h.email, h.designe_le FROM arbre_genealogique.heritiers h
         JOIN arbre_genealogique.arbres a ON a.id = h.arbre_id
         WHERE a.utilisateur_id = $1 AND a.deleted_at IS NULL",
    )
    .bind(uid)
    .fetch_optional(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"heritier": heritier})), error: None }))
}

pub async fn designer_heritier(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    body: web::Json<DesignerHeritierDto>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let (nom, email) = (body.nom.trim(), body.email.trim().to_lowercase());
    if nom.is_empty() || nom.chars().count() > 255 {
        return Err(ApiErreur::Validation("Indiquez le nom de cette personne".into()));
    }
    let valide = email.len() <= 255
        && !email.contains(char::is_whitespace)
        && email.split_once('@').is_some_and(|(a, d)| !a.is_empty() && !d.contains('@') && d.contains('.') && !d.starts_with('.') && !d.ends_with('.'));
    if !valide {
        return Err(ApiErreur::Validation("Adresse e-mail invalide".into()));
    }
    let soi_meme: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM iam.utilisateur WHERE id = $1 AND LOWER(email) = $2)")
        .bind(uid)
        .bind(&email)
        .fetch_one(pool.get_ref())
        .await?;
    if soi_meme {
        return Err(ApiErreur::Validation("Choisissez une autre personne que vous".into()));
    }
    let arbre_id = mon_arbre(pool.get_ref(), uid).await?;
    let heritier: Heritier = sqlx::query_as(
        "INSERT INTO arbre_genealogique.heritiers (arbre_id, nom, email) VALUES ($1, $2, $3)
         ON CONFLICT (arbre_id) DO UPDATE SET nom = EXCLUDED.nom, email = EXCLUDED.email, designe_le = NOW()
         RETURNING nom, email, designe_le",
    )
    .bind(arbre_id)
    .bind(nom)
    .bind(&email)
    .fetch_one(pool.get_ref())
    .await?;
    audit::log_action(
        pool.get_ref(), Some(uid), "designer_heritier", "arbre_genealogique", "arbres", Some(arbre_id),
        None, None, audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    ).await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"heritier": heritier})), error: None }))
}

pub async fn retirer_heritier(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let uid = extraire_utilisateur_id(&req)?;
    let arbre_id = mon_arbre(pool.get_ref(), uid).await?;
    sqlx::query("DELETE FROM arbre_genealogique.heritiers WHERE arbre_id = $1").bind(arbre_id).execute(pool.get_ref()).await?;
    audit::log_action(
        pool.get_ref(), Some(uid), "retirer_heritier", "arbre_genealogique", "arbres", Some(arbre_id),
        None, None, audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    ).await;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(json!({"heritier": null})), error: None }))
}
