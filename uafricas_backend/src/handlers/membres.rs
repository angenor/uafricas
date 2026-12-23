use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::membre::{
    MembreListeResponse, MembreQueryParams, MembreRow, MEMBRE_COLONNES,
};

#[derive(serde::Serialize)]
struct ApiResponse<T: serde::Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

// ────────────────────────────────────────────────────────────────
// Endpoints
// ────────────────────────────────────────────────────────────────

/// GET /api/utilisateurs : Annuaire public paginee de tous les membres actifs
pub async fn lister_membres(
    pool: web::Data<PgPool>,
    params: web::Query<MembreQueryParams>,
) -> Result<HttpResponse, ApiErreur> {
    let page = params.page.unwrap_or(1).max(1);
    let par_page = params.par_page.unwrap_or(12).clamp(1, 50);
    let offset = (page - 1) * par_page;

    // Conditions de base : comptes actifs et non supprimes uniquement
    let mut conditions: Vec<String> = vec![
        "u.deleted_at IS NULL".to_string(),
        "u.etat = 'actif'".to_string(),
    ];
    let mut bind_index = 1u32;
    let mut bind_values: Vec<String> = Vec::new();

    // Filtre par type de membre (expert ou bibliotheque humaine)
    match params.r#type.as_deref().map(str::trim) {
        Some("expert") => conditions.push(
            "EXISTS (SELECT 1 FROM iam.expertise e
                WHERE e.utilisateur_id = u.id AND e.statut = 'valide' AND e.deleted_at IS NULL)"
                .to_string(),
        ),
        Some("biblio") => conditions.push(
            "EXISTS (SELECT 1 FROM iam.demande_biblio_humaine d
                WHERE d.utilisateur_id = u.id AND d.statut = 'valide' AND d.deleted_at IS NULL)"
                .to_string(),
        ),
        _ => {}
    }

    // Filtre par pays de residence
    if let Some(ref pays) = params.pays {
        let trimmed = pays.trim();
        if !trimmed.is_empty() {
            conditions.push(format!("LOWER(p.nom) = LOWER(${})", bind_index));
            bind_values.push(trimmed.to_string());
            bind_index += 1;
        }
    }

    // Recherche textuelle (nom, prenom, fonction, ville)
    if let Some(ref recherche) = params.recherche {
        let trimmed = recherche.trim();
        if !trimmed.is_empty() {
            let terme = format!("%{}%", trimmed.to_lowercase());
            conditions.push(format!(
                "(LOWER(u.nom) LIKE ${idx} OR LOWER(u.prenom) LIKE ${idx} \
                 OR LOWER(COALESCE(u.fonction, '')) LIKE ${idx} \
                 OR LOWER(COALESCE(u.ville, '')) LIKE ${idx})",
                idx = bind_index
            ));
            bind_values.push(terme);
            bind_index += 1;
        }
    }

    let where_clause = conditions.join(" AND ");

    // Compter le total
    let count_query = format!(
        "SELECT COUNT(*) FROM iam.utilisateur u
         LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
         WHERE {}",
        where_clause
    );
    let mut count_q = sqlx::query_scalar::<_, i64>(&count_query);
    for val in &bind_values {
        count_q = count_q.bind(val);
    }
    let total: i64 = count_q.fetch_one(pool.get_ref()).await?;

    // Recuperer les membres
    let select_query = format!(
        "SELECT {} FROM iam.utilisateur u
         LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
         WHERE {} ORDER BY u.created_at DESC LIMIT ${} OFFSET ${}",
        MEMBRE_COLONNES,
        where_clause,
        bind_index,
        bind_index + 1
    );

    let mut select_q = sqlx::query_as::<_, MembreRow>(&select_query);
    for val in &bind_values {
        select_q = select_q.bind(val);
    }
    select_q = select_q.bind(par_page).bind(offset);

    let rows = select_q.fetch_all(pool.get_ref()).await?;
    let membres: Vec<_> = rows.iter().map(|r| r.to_response()).collect();

    let total_pages = if total == 0 {
        1
    } else {
        (total as f64 / par_page as f64).ceil() as i64
    };

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(MembreListeResponse {
            membres,
            total,
            page,
            par_page,
            total_pages,
        }),
        error: None,
    }))
}

/// GET /api/utilisateurs/{id} : Detail public d'un membre par son id
pub async fn obtenir_membre(
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = chemin.into_inner();

    let query = format!(
        "SELECT {} FROM iam.utilisateur u
         LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
         WHERE u.id = $1 AND u.deleted_at IS NULL AND u.etat = 'actif'",
        MEMBRE_COLONNES
    );

    let row = sqlx::query_as::<_, MembreRow>(&query)
        .bind(utilisateur_id)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| {
            ApiErreur::NonTrouve(format!("Membre avec id {} non trouve", utilisateur_id))
        })?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(row.to_response()),
        error: None,
    }))
}

// ── Aperçu d'un membre pour la fenêtre « Profil » du fil ────────────────────

/// Les chiffres et les amis de la fiche en fenêtre (maquette du fil v2) :
/// combien d'amis, de publications, de défis relevés ; les amis en commun ;
/// et la liste des amis, servie au membre lui-même et à ses amis SEULEMENT.
#[derive(serde::Serialize)]
pub struct ApercuMembre {
    pub nb_amis: i64,
    pub nb_publications: i64,
    pub nb_defis: i64,
    pub nb_amis_communs: i64,
    pub amis_communs: Vec<crate::models::amitie::MembreLight>,
    /// `None` : le lecteur n'est ni le membre ni l'un de ses amis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amis: Option<Vec<crate::models::amitie::MembreLight>>,
    pub est_ami: bool,
    /// « Originaire de » (pays d'origine déclaré).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pays_origine: Option<String>,
}

/// Amis d'un membre (comptes actifs, hors comptes supprimés).
const AMIS_DE: &str = "SELECT CASE WHEN am.utilisateur_a_id = $1 THEN am.utilisateur_b_id ELSE am.utilisateur_a_id END AS id
   FROM social.amitie am
  WHERE am.utilisateur_a_id = $1 OR am.utilisateur_b_id = $1";

/// GET /api/utilisateurs/{id}/apercu
pub async fn apercu_membre(
    req: actix_web::HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    use crate::models::amitie::{MembreLight, MEMBRE_LIGHT_COLONNES};
    let membre = chemin.into_inner();
    let lecteur = crate::handlers::fiche_pays_social::extraire_utilisateur_id(&req);
    let pool = pool.get_ref();

    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL AND etat = 'actif')",
    )
    .bind(membre)
    .fetch_one(pool)
    .await?;
    if !actif {
        return Err(ApiErreur::NonTrouve("Membre introuvable".into()));
    }
    // Un blocage, dans un sens ou dans l'autre : rien n'est servi.
    if let Some(l) = lecteur {
        let bloque: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM social.blocage
                 WHERE (bloqueur_id = $1 AND bloque_id = $2) OR (bloqueur_id = $2 AND bloque_id = $1))",
        )
        .bind(l)
        .bind(membre)
        .fetch_one(pool)
        .await?;
        if bloque {
            return Err(ApiErreur::NonTrouve("Membre introuvable".into()));
        }
    }

    let pays_origine: Option<String> = sqlx::query_scalar(
        "SELECT po.nom FROM iam.utilisateur u JOIN shared.pays po ON po.id = u.pays_origine_id WHERE u.id = $1",
    )
    .bind(membre)
    .fetch_optional(pool)
    .await?;

    let nb_amis: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM ({AMIS_DE}) x JOIN iam.utilisateur u ON u.id = x.id
          WHERE u.deleted_at IS NULL AND u.etat = 'actif'"
    ))
    .bind(membre)
    .fetch_one(pool)
    .await?;

    // Publications que CE lecteur peut lire (la règle unique de lecture).
    let nb_publications: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM social.publication p WHERE p.auteur_id = $2 AND p.etat = 'publiee' AND {}",
        crate::services::publication::VISIBLE
    ))
    .bind(lecteur.unwrap_or(Uuid::nil()))
    .bind(membre)
    .fetch_one(pool)
    .await?;

    let nb_defis: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.africanite
          WHERE auteur_id = $1 AND defi IS NOT NULL AND traitement = 'prete'",
    )
    .bind(membre)
    .fetch_one(pool)
    .await
    .unwrap_or(0);

    let (mut amis_communs, mut nb_amis_communs, mut amis, mut est_ami) = (Vec::new(), 0, None, false);
    if let Some(l) = lecteur.filter(|l| *l != membre) {
        let communs_sql = format!(
            "SELECT {MEMBRE_LIGHT_COLONNES} FROM iam.utilisateur u
               LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
              WHERE u.deleted_at IS NULL AND u.etat = 'actif'
                AND u.id IN ({AMIS_DE})
                AND u.id IN ({})
              ORDER BY u.prenom, u.nom",
            AMIS_DE.replace("$1", "$2")
        );
        let communs = sqlx::query_as::<_, MembreLight>(&communs_sql)
            .bind(membre)
            .bind(l)
            .fetch_all(pool)
            .await?;
        nb_amis_communs = communs.len() as i64;
        amis_communs = communs.into_iter().take(6).collect();
        est_ami = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM social.amitie
                 WHERE utilisateur_a_id = LEAST($1, $2) AND utilisateur_b_id = GREATEST($1, $2))",
        )
        .bind(l)
        .bind(membre)
        .fetch_one(pool)
        .await?;
    }
    if est_ami || lecteur == Some(membre) {
        let liste = sqlx::query_as::<_, MembreLight>(&format!(
            "SELECT {MEMBRE_LIGHT_COLONNES} FROM iam.utilisateur u
               LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
              WHERE u.deleted_at IS NULL AND u.etat = 'actif' AND u.id IN ({AMIS_DE})
              ORDER BY u.prenom, u.nom
              LIMIT 500"
        ))
        .bind(membre)
        .fetch_all(pool)
        .await?;
        amis = Some(liste);
    }

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(ApercuMembre { nb_amis, nb_publications, nb_defis, nb_amis_communs, amis_communs, amis, est_ami, pays_origine }),
        error: None,
    }))
}
