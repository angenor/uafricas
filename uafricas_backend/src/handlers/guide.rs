//! « Africans IA », le guide de la messagerie (maquette du fil v2, annexe § 7.6).
//!
//! Une envie (tourisme, cuisine, langue…) et un pays donnent jusqu'à trois
//! contenus du site. Le garde-fou de la maquette (« Ni vos messages, ni votre
//! coffre familial, ni vos données personnelles ne sont lus ») est tenu ICI :
//! la route ne prend aucune identité, n'interroge que des contenus publiés et
//! publics, et ne touche à aucune table privée (messages, coffre, profils
//! non publics). Aucune écriture, aucune table nouvelle.

use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::errors::ApiErreur;
use crate::ApiResponse;

#[derive(Debug, Deserialize)]
pub struct GuideQuery {
    pub theme: String,
    /// Code ISO2 du pays ; absent = toute l'Afrique.
    pub pays: Option<String>,
}

/// Une carte de résultat. `genre` nomme l'application côté client (traduit).
#[derive(Debug, Serialize, FromRow)]
pub struct CarteGuide {
    pub genre: String,
    pub titre: String,
    pub detail: Option<String>,
    pub image_url: Option<String>,
    pub pays_nom: Option<String>,
    pub lien: String,
}

#[derive(Debug, Serialize)]
pub struct GuideResponse {
    pub cartes: Vec<CarteGuide>,
    /// Vrai quand rien ne répondait dans ce pays et que la réponse vaut pour
    /// toute l'Afrique.
    pub elargi: bool,
}

/// Résumé sur une ligne, borné à 140 caractères.
macro_rules! resume {
    ($col:expr) => {
        concat!("NULLIF(LEFT(REGEXP_REPLACE(COALESCE(", $col, ", ''), '\\s+', ' ', 'g'), 140), '')")
    };
}

/// Requête de chaque envie ; `$1` = ISO2 en majuscules ou NULL (toute l'Afrique).
fn requete(theme: &str) -> Option<&'static str> {
    Some(match theme {
        "tourisme" => concat!(
            "SELECT 'site' AS genre, s.nom AS titre, ", resume!("s.description"), " AS detail,
                COALESCE(NULLIF(s.images[1], ''), NULLIF(s.image_url, '')) AS image_url, p.nom AS pays_nom,
                '/opportunite-afrique/' || f.id || '/sites/' || s.id AS lien
             FROM country_profile.site_touristique s
             JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id
             JOIN shared.pays p ON p.id = f.pays_id
             WHERE s.deleted_at IS NULL AND NOT s.suspendu AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY (COALESCE(NULLIF(s.images[1], ''), NULLIF(s.image_url, '')) IS NULL), random() LIMIT 3"
        ),
        "cuisine" => concat!(
            "SELECT 'plat' AS genre, r.titre, ", resume!("COALESCE(pl.accroche, r.histoire)"), " AS detail,
                NULLIF(r.images[1], '') AS image_url, p.nom AS pays_nom,
                CASE WHEN pl.slug IS NOT NULL THEN '/activites/cuisine/' || pl.slug
                     ELSE '/opportunite-afrique/' || f.id || '/recettes/' || r.id END AS lien
             FROM country_profile.recette_culinaire r
             JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id
             JOIN shared.pays p ON p.id = f.pays_id
             LEFT JOIN jeu.plat pl ON pl.recette_id = r.id AND pl.etat = 'publie'
             WHERE r.deleted_at IS NULL AND NOT r.suspendu AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY (pl.slug IS NULL), (NULLIF(r.images[1], '') IS NULL), random() LIMIT 3"
        ),
        "langue" => concat!(
            "SELECT 'salle' AS genre, s.titre, ", resume!("s.description"), " AS detail,
                NULLIF(s.image_couverture_url, '') AS image_url, NULL::text AS pays_nom,
                COALESCE('/afrolang#/langue/' || s.langue_inventaire, '/afrolang') AS lien
             FROM afrolang.salle s
             WHERE s.deleted_at IS NULL AND s.actif AND NOT s.suspendu
               AND ($1::text IS NULL OR EXISTS (SELECT 1 FROM afrolang.langue_pays lp
                                                 WHERE lp.code = s.langue_inventaire AND lp.pays_iso2 = $1))
             ORDER BY random() LIMIT 3"
        ),
        // Un expert validé : nom, domaine et pays, ce que son profil public montre déjà.
        "expert" => concat!(
            "SELECT 'expert' AS genre, TRIM(u.prenom || ' ' || u.nom) AS titre,
                ", resume!("COALESCE(e.domaine_autre, e.domaine::text)"), " AS detail,
                NULLIF(u.photo_url, '') AS image_url, p.nom AS pays_nom,
                '/profil/' || u.id AS lien
             FROM iam.expertise e
             JOIN iam.utilisateur u ON u.id = e.utilisateur_id AND u.deleted_at IS NULL AND u.etat = 'actif'
             LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
             WHERE e.deleted_at IS NULL AND e.statut = 'valide' AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY random() LIMIT 3"
        ),
        "marche" => concat!(
            "SELECT 'filiere' AS genre, fi.nom AS titre, ", resume!("fi.description"), " AS detail,
                NULL::text AS image_url, p.nom AS pays_nom,
                '/marche-africain/filieres/' || fi.slug AS lien
             FROM marketplace.filiere_pays fp
             JOIN marketplace.filiere fi ON fi.id = fp.filiere_id
             JOIN shared.pays p ON p.id = fp.pays_id
             WHERE ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY fp.rang, random() LIMIT 3"
        ),
        "evenement" => concat!(
            "SELECT 'evenement' AS genre, ev.titre, ", resume!("ev.description"), " AS detail,
                NULLIF(ev.image_couverture_url, '') AS image_url, p.nom AS pays_nom,
                '/evenements/' || ev.id AS lien
             FROM media_content.evenement ev
             LEFT JOIN shared.pays p ON p.id = ev.pays_id
             WHERE ev.deleted_at IS NULL AND ev.etat = 'publie'
               AND COALESCE(ev.date_heure_fin, ev.date_heure_debut) >= NOW()
               AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY ev.date_heure_debut LIMIT 3"
        ),
        "initiative" => concat!(
            "SELECT 'initiative' AS genre, a.titre, ", resume!("a.description"), " AS detail,
                NULLIF(a.image_couverture_url, '') AS image_url, p.nom AS pays_nom,
                '/africantives/' || a.id AS lien
             FROM innovation.africantive a
             LEFT JOIN shared.pays p ON p.id = a.pays_id
             WHERE a.deleted_at IS NULL AND a.etat = 'publie' AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY random() LIMIT 3"
        ),
        "lire" => concat!(
            "SELECT 'decouverte' AS genre, d.titre, ", resume!("d.accroche"), " AS detail,
                NULL::text AS image_url, p.nom AS pays_nom,
                '/activites/decouvertes/' || d.slug AS lien
             FROM jeu.decouverte d
             JOIN shared.pays p ON p.id = COALESCE(d.pays_id, d.pays_naissance_id)
             WHERE d.etat = 'publiee' AND ($1::text IS NULL OR p.code_iso2 = $1)
             ORDER BY random() LIMIT 3"
        ),
        _ => return None,
    })
}

/// GET /api/guide?theme=&pays= : jusqu'à trois contenus publics pour une envie.
/// Les envies sans contenu propre (jouer, racines, se former, regarder) sont
/// des liens fixes, posés par le client.
pub async fn guide(
    pool: web::Data<PgPool>,
    query: web::Query<GuideQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let Some(sql) = requete(query.theme.as_str()) else {
        return Err(ApiErreur::Validation("Envie inconnue".into()));
    };
    let pays = query
        .pays
        .as_deref()
        .map(str::trim)
        .filter(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()))
        .map(str::to_ascii_uppercase);

    let mut cartes: Vec<CarteGuide> = sqlx::query_as(sql).bind(pays.as_deref()).fetch_all(pool.get_ref()).await?;
    let mut elargi = false;
    if cartes.is_empty() && pays.is_some() {
        cartes = sqlx::query_as(sql).bind(None::<&str>).fetch_all(pool.get_ref()).await?;
        elargi = !cartes.is_empty();
    }
    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(GuideResponse { cartes, elargi }),
        error: None,
    }))
}
