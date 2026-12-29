//! Librafrica, étape 11 (migration 114) : les notices des dépôts ouverts.
//!
//! Rien ici ne met un titre en ligne. Le lien que l'auteur donne remplit sa
//! fiche ; les notices relevées ne se proposent qu'à celui dont elles portent le
//! nom ; l'équipe peut en préparer une fiche, qui reste en brouillon tant que
//! l'auteur ne signe pas. Aucun fichier n'est demandé ni gardé.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::humantech::membre_actif;
use crate::handlers::librafrica_depot::{invalide, ok};
use crate::middleware::admin::AdminUtilisateur;
use crate::services::librafrica::plat;
use crate::services::{audit, librafrica_notices as notices};

const LECTURES_PAR_HEURE: usize = 20;
const PAR_PAGE: i64 = 25;

/// Les demandes récentes de chaque membre : on ne presse pas les dépôts.
static DEMANDES: Mutex<Option<HashMap<Uuid, Vec<Instant>>>> = Mutex::new(None);

fn encore_permis(moi: Uuid) -> bool {
    let mut g = DEMANDES.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    let maintenant = Instant::now();
    m.retain(|_, v| {
        v.retain(|t| maintenant.duration_since(*t) < Duration::from_secs(3600));
        !v.is_empty()
    });
    let v = m.entry(moi).or_default();
    let permis = v.len() < LECTURES_PAR_HEURE;
    if permis {
        v.push(maintenant);
    }
    permis
}

#[derive(Deserialize)]
pub struct Lien {
    lien: String,
}

/// `GET /api/librafrica/notices?lien=` : ce que le dépôt sait de ce travail.
pub async fn lire(pool: web::Data<PgPool>, req: HttpRequest, q: web::Query<Lien>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let cible = notices::cible(&q.lien).ok_or_else(|| {
        invalide("Nous ne savons pas lire cette adresse. Donnez un DOI, ou la page du travail sur theses.fr, HAL, DUMAS, DICAMES, ORBi, Papyrus ou Archipel. Vous pouvez aussi remplir la fiche vous-même.")
    })?;
    if !encore_permis(moi) {
        return Err(ApiErreur::LimiteAtteinte("Vous avez lu beaucoup de liens. Réessayez dans une heure, ou remplissez la fiche vous-même.".into()));
    }
    let n = notices::lire(&cible).await.ok_or_else(|| ApiErreur::NonTrouve("Ce dépôt n’a rien donné pour cette adresse. Remplissez la fiche vous-même.".into()))?;
    Ok(ok(n))
}

/// `GET /api/librafrica/notices/moi` : les travaux relevés qui portent mon nom,
/// et que personne n'a encore proposés.
pub async fn les_miennes(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let nom: String = sqlx::query_scalar("SELECT concat_ws(' ', prenom, nom) FROM iam.utilisateur WHERE id = $1").bind(moi).fetch_one(p).await?;
    let mots = mots_du_nom(&nom);
    if mots.len() < 2 {
        return Ok(ok(json!([])));
    }
    let v: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(x)), '[]') FROM (
            SELECT n.source, n.lien, n.titre, n.auteurs, n.annee, n.type_cle AS type, n.etablissement, n.pays
              FROM media_content.librafrica_notice n
             WHERE n.auteurs_nets LIKE ALL ($1)
               AND NOT EXISTS (SELECT 1 FROM media_content.livre l WHERE l.lien = n.lien AND l.deleted_at IS NULL AND l.auteur_accord_le IS NOT NULL)
             ORDER BY n.annee DESC, n.titre LIMIT 5) x",
    )
    .bind(mots.iter().map(|m| format!("% {m} %")).collect::<Vec<_>>())
    .fetch_one(p)
    .await?;
    Ok(ok(v))
}

/// Les mots entiers d'un nom, sans accent. Un nom d'un seul mot ne dit pas qui l'on est.
fn mots_du_nom(nom: &str) -> Vec<String> {
    let mut l: Vec<String> = plat(nom).split(|c: char| !c.is_ascii_alphabetic()).filter(|m| m.len() >= 2).map(String::from).collect();
    l.sort();
    l.dedup();
    l
}

// ── L'équipe ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Filtre {
    q: Option<String>,
    pays: Option<String>,
    page: Option<i64>,
}

/// `GET /api/admin/librafrica/notices?q=&pays=&page=`
pub async fn lister(admin: AdminUtilisateur, pool: web::Data<PgPool>, f: web::Query<Filtre>) -> Result<HttpResponse, ApiErreur> {
    crate::verifier_permission!(admin, "livre", "voir");
    let q = f.q.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(|s| format!("%{}%", s.replace(['%', '_', '\\'], " ")));
    let pays = f.pays.as_deref().map(|s| s.trim().to_uppercase()).filter(|s| s.len() == 2);
    let page = f.page.unwrap_or(1).clamp(1, 10_000);
    let v: Value = sqlx::query_scalar(
        "WITH t AS (SELECT * FROM media_content.librafrica_notice n
                     WHERE ($1::TEXT IS NULL OR n.titre ILIKE $1 OR n.auteurs ILIKE $1) AND ($2::TEXT IS NULL OR n.pays @> ARRAY[$2::CHAR(2)]))
         SELECT jsonb_build_object('total', (SELECT COUNT(*) FROM t), 'notices', COALESCE((SELECT jsonb_agg(to_jsonb(x)) FROM (
            SELECT id, source, lien, titre, auteurs, annee, type_cle AS type, etablissement, pays, livre_id FROM t
             ORDER BY annee DESC, titre, id LIMIT $3 OFFSET $4) x), '[]'))",
    )
    .bind(q)
    .bind(pays)
    .bind(PAR_PAGE)
    .bind((page - 1) * PAR_PAGE)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(v))
}

/// `POST /api/admin/librafrica/notices/{id}/fiche` : une fiche en brouillon, pour
/// noter l'adresse de l'auteur et lui écrire. Lui seul la mettra en ligne.
pub async fn preparer(admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    crate::verifier_permission!(admin, "livre", "modifier");
    let (p, id) = (pool.get_ref(), chemin.into_inner());
    let mut tx = p.begin().await?;
    let deja: Option<Uuid> = sqlx::query_scalar("SELECT livre_id FROM media_content.librafrica_notice WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette notice n’existe pas.".into()))?;
    if let Some(livre) = deja {
        return Ok(ok(json!({ "livre": livre })));
    }
    let livre: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.livre
            (origine, etat, cree_par, slug, info_auteur, description, type_document, acces, titre, auteurs, annee, type_cle, depot, lien, forme, cle_import)
         SELECT 'releve', 'brouillon', $2, 'librafrica-notice-' || LEFT(n.id::TEXT, 13), n.auteurs, '', COALESCE(t.nom, 'Autre'), 'lecture_seule', n.titre, n.auteurs, n.annee, n.type_cle,
                LEFT(concat_ws(', ', n.source, n.etablissement), 200), n.lien, 'html', 'notice-' || n.id
           FROM media_content.librafrica_notice n LEFT JOIN media_content.librafrica_type t ON t.cle = n.type_cle WHERE n.id = $1
         RETURNING id",
    )
    .bind(id)
    .bind(admin.id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO media_content.livre_territoire (livre_id, code, rang)
         SELECT $1, c.code, c.rang - 1 FROM media_content.librafrica_notice n, unnest(n.pays) WITH ORDINALITY c(code, rang)
          WHERE n.id = $2 AND EXISTS (SELECT 1 FROM media_content.librafrica_territoire t WHERE t.code = c.code)",
    )
    .bind(livre)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE media_content.librafrica_notice SET livre_id = $1 WHERE id = $2").bind(livre).bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    let (ip, ua) = (audit::extraire_ip(&req), audit::extraire_user_agent(&req));
    audit::log_action(p, Some(admin.id), "librafrica_notice", "media_content", "livre", Some(livre), None, Some(json!({ "notice": id })), ip.as_deref(), ua.as_deref()).await;
    Ok(ok(json!({ "livre": livre })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn librafrica_un_nom_d_un_mot_ne_designe_personne() {
        assert_eq!(mots_du_nom("Thérèse OWONO-Avouzoa"), ["avouzoa", "owono", "therese"]);
        assert!(mots_du_nom("Awa").len() < 2);
        assert!(mots_du_nom("Awa D.").len() < 2);
    }

    #[test]
    fn librafrica_vingt_lectures_par_heure() {
        let moi = Uuid::new_v4();
        assert!((0..LECTURES_PAR_HEURE).all(|_| encore_permis(moi)));
        assert!(!encore_permis(moi));
        assert!(encore_permis(Uuid::new_v4()));
    }
}
