//! Afroconnect, lecture publique : la liste des avis, la fiche, l'accueil.
//! Aucun jeton n'est exigé ; celui d'un membre ajoute ses propres gestes.
//! Rien ici ne rend un nom de famille, une photo nette de la personne
//! cherchée, le nom d'un auteur anonyme ou la réponse à la question secrète.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::retrouve_amis::*;
use crate::services::afroconnect::{plat, AVIS_VISIBLE, LIENS, NATURES};
use crate::services::audit;
use crate::ApiResponse;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Le membre du jeton, s'il y en a un et s'il est encore bon.
fn lecteur(req: &HttpRequest) -> Option<Uuid> {
    super::retrouve_amis::extraire_utilisateur_id(req).ok()
}

/// POST /api/retrouve-amis/public/{slug}/partage
pub async fn incrementer_partage(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let (compteur, avis_id): (i32, Uuid) = sqlx::query_as(&format!(
        "UPDATE retrouve_amis.avis_recherche a SET compteur_partages = compteur_partages + 1
          WHERE a.slug = $1 AND {AVIS_VISIBLE} RETURNING compteur_partages, id"
    ))
    .bind(path.into_inner())
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Avis non disponible.".into()))?;
    audit::log_action(
        pool.get_ref(), lecteur(&req), "UPDATE", "retrouve_amis", "avis_recherche", Some(avis_id), None,
        Some(serde_json::json!({ "compteur_partages": compteur })),
        audit::extraire_ip(&req).as_deref(), audit::extraire_user_agent(&req).as_deref(),
    )
    .await;
    Ok(ok(PartageResponse { compteur_partages: compteur }))
}

/// GET /api/retrouve-amis/public/rechercher
/// Mots cherchés sans accent, chacun devant se trouver quelque part dans l'avis.
pub async fn rechercher_avis_publics(
    pool: web::Data<PgPool>,
    params: web::Query<RecherchePubliqueParams>,
) -> Result<HttpResponse, ApiErreur> {
    let page = params.page.unwrap_or(1).clamp(1, 10_000);
    let par_page = params.par_page.unwrap_or(24).clamp(1, 60);
    let mots: Vec<String> = plat(params.recherche.as_deref().unwrap_or_default())
        .split(' ')
        .filter(|m| !m.is_empty())
        .take(8)
        .map(|m| format!("%{m}%"))
        .collect();
    let lien = params.lien.as_deref().filter(|l| LIENS.contains(l));
    let nature = params.nature.as_deref().filter(|n| NATURES.contains(n));
    let pays = params.pays.as_deref().map(|p| p.trim().to_uppercase()).filter(|p| !p.is_empty());
    // Le nom de famille se cherche (« Traoré ») sans jamais s'afficher.
    let ou = format!(
        "{AVIS_VISIBLE}
         AND ($1::text IS NULL OR a.lien = $1) AND ($2::text IS NULL OR a.nature = $2)
         AND ($3::text IS NULL OR p.code_iso2 = $3) AND ($4::uuid IS NULL OR a.pays_id = $4)
         AND (cardinality($5::text[]) = 0 OR unaccent(lower(concat_ws(' ', a.titre, a.prenom_recherche, a.nom_recherche, a.surnom,
              a.localite_rencontre, a.ecole_rencontre, a.ecole, a.ville, a.ville_rencontre, p.nom, a.description, a.periode_debut::text)))
              LIKE ALL($5))"
    );
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {AVIS_CARTE_SOURCES} WHERE {ou}"))
        .bind(lien).bind(nature).bind(&pays).bind(params.pays_id).bind(&mots)
        .fetch_one(pool.get_ref())
        .await?;
    let lignes: Vec<AvisCarteRow> = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES} FROM {AVIS_CARTE_SOURCES} WHERE {ou}
          ORDER BY a.created_at DESC, a.id LIMIT {par_page} OFFSET {}",
        (page - 1) * par_page
    ))
    .bind(lien).bind(nature).bind(&pays).bind(params.pays_id).bind(&mots)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(ListeAvisPublicsResponse {
        avis: lignes.into_iter().map(AvisCarteRow::en_carte).collect(),
        pagination: PaginationInfo { page, par_page, total, pages: (total + par_page - 1) / par_page },
    }))
}

#[derive(Serialize, sqlx::FromRow)]
struct PaysCompte {
    code: String,
    nom: String,
    avis: i64,
}

#[derive(Serialize)]
struct Accueil {
    avis: i64,
    /// Retrouvailles acceptées par les deux : le seul chiffre qui compte.
    retrouvailles: i64,
    pays: Vec<PaysCompte>,
    recents: Vec<AvisCarte>,
    du_jour: Option<AvisCarte>,
}

/// GET /api/retrouve-amis/accueil?pays=
/// Nombres réels, un compte par pays pour la carte, les avis récents (le pays
/// choisi d'abord, puis ceux de la route d'un membre qui accepte les
/// suggestions) et « le visage du jour », le même pour tous toute la journée.
pub async fn accueil(req: HttpRequest, pool: web::Data<PgPool>, params: web::Query<RecherchePubliqueParams>) -> Result<HttpResponse, ApiErreur> {
    let pays = params.pays.as_deref().map(|p| p.trim().to_uppercase());
    let retrouvailles: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.correspondance WHERE etat = 'mutuelle'")
        .fetch_one(pool.get_ref())
        .await?;
    let par_pays: Vec<PaysCompte> = sqlx::query_as(&format!(
        "SELECT lower(p.code_iso2) AS code, p.nom, COUNT(*) AS avis FROM {AVIS_CARTE_SOURCES}
          WHERE {AVIS_VISIBLE} AND p.code_iso2 IS NOT NULL GROUP BY p.code_iso2, p.nom ORDER BY COUNT(*) DESC, p.nom"
    ))
    .fetch_all(pool.get_ref())
    .await?;
    let avis: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM retrouve_amis.avis_recherche a WHERE {AVIS_VISIBLE}"))
        .fetch_one(pool.get_ref())
        .await?;
    let recents: Vec<AvisCarteRow> = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES} FROM {AVIS_CARTE_SOURCES} WHERE {AVIS_VISIBLE}
          ORDER BY (p.code_iso2 IS NOT DISTINCT FROM $1 AND $1 IS NOT NULL) DESC,
                   (EXISTS (SELECT 1 FROM retrouve_amis.parcours_trouvable r WHERE r.utilisateur_id = $2 AND r.pays_id = a.pays_id)
                    AND retrouve_amis.accord_donne($2, 'suggestions')) DESC, a.created_at DESC LIMIT 14"
    ))
    .bind(&pays)
    .bind(lecteur(&req))
    .fetch_all(pool.get_ref())
    .await?;
    let du_jour: Option<AvisCarteRow> = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES} FROM {AVIS_CARTE_SOURCES} WHERE {AVIS_VISIBLE} AND a.nature = 'recherche'
          ORDER BY md5(a.id::text || (NOW() AT TIME ZONE 'UTC')::date::text) LIMIT 1"
    ))
    .fetch_optional(pool.get_ref())
    .await?;
    Ok(ok(Accueil {
        avis,
        retrouvailles,
        pays: par_pays,
        recents: recents.into_iter().map(AvisCarteRow::en_carte).collect(),
        du_jour: du_jour.map(AvisCarteRow::en_carte),
    }))
}

#[derive(sqlx::FromRow)]
struct FicheRow {
    #[sqlx(flatten)]
    carte: AvisCarteRow,
    comment: Option<String>,
    detail: Option<String>,
    question: Option<String>,
    visible: bool,
    est_public: bool,
    tags: i64,
    suivis: i64,
    suivi: bool,
    reponse: Option<String>,
    mes_tags: i64,
}

/// GET /api/retrouve-amis/public/{slug}
pub async fn detail_avis_public(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let slug = path.into_inner();
    let moi = lecteur(&req);
    let absent = || ApiErreur::NonTrouve("Avis non disponible.".into());
    let f: FicheRow = sqlx::query_as(&format!(
        "SELECT {AVIS_CARTE_COLONNES}, a.comment_connu AS comment, a.description_physique AS detail, a.question,
                ({AVIS_VISIBLE}) AS visible, a.est_public,
                (SELECT COUNT(*) FROM retrouve_amis.avis_tag t WHERE t.avis_id = a.id) AS tags,
                (SELECT COUNT(*) FROM retrouve_amis.avis_suivi s WHERE s.avis_id = a.id) AS suivis,
                EXISTS(SELECT 1 FROM retrouve_amis.avis_suivi s WHERE s.avis_id = a.id AND s.membre_id = $2) AS suivi,
                (SELECT r.type_reponse::text FROM retrouve_amis.reponse_publique r WHERE r.avis_id = a.id AND r.repondeur_id = $2) AS reponse,
                (SELECT COUNT(*) FROM retrouve_amis.avis_tag t WHERE t.avis_id = a.id AND t.membre_id = $2) AS mes_tags
           FROM {AVIS_CARTE_SOURCES} WHERE a.slug = $1 AND a.deleted_at IS NULL"
    ))
    .bind(&slug)
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(absent)?;
    let est_a_moi = moi == Some(f.carte.auteur_id);
    if !f.est_public {
        return Err(absent());
    }
    if !f.visible && !est_a_moi {
        let etat = if f.carte.etat == "actif" { "pause".to_string() } else { f.carte.etat.clone() };
        let message = match etat.as_str() {
            "cloture" => "Cet avis est refermé.",
            "suspendu" => "Cet avis a été retiré le temps d’une vérification.",
            _ => "Cet avis est en pause.",
        };
        // Refermé : la carte reste lisible. Suspendu ou en pause : plus rien.
        let carte = (etat == "cloture").then(|| f.carte.en_carte());
        return Ok(HttpResponse::Ok().insert_header(("X-Robots-Tag", "noindex, nofollow")).json(ApiResponse {
            success: true,
            data: Some(AvisPublicEtatResponse { slug, etat, message: message.into(), carte }),
            error: None,
        }));
    }
    Ok(ok(AvisFiche {
        carte: f.carte.en_carte(),
        comment: f.comment,
        detail: f.detail,
        a_question: f.question.is_some(),
        question: f.question.filter(|_| moi.is_some()),
        est_a_moi,
        tags: f.tags,
        suivis: f.suivis,
        mes: MesGestes { suivi: f.suivi, reponse: f.reponse, tags: f.mes_tags },
    }))
}
