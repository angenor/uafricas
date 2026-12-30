//! Helpers partagés du module Retrouve Amis (extraction JWT, résumés anonymisés, upload photos, slug).

use actix_web::{web, HttpRequest};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::jwt;

/// Extraire l'ID utilisateur depuis le token JWT dans le header Authorization
pub(crate) fn extraire_utilisateur_id(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| ApiErreur::NonAutorise("Token manquant".into()))?;

    let token = jwt::extraire_token_du_header(header)?;
    let jwt_config = req
        .app_data::<web::Data<crate::config::JwtConfig>>()
        .ok_or_else(|| ApiErreur::BaseDeDonnees("Configuration JWT manquante".into()))?;
    let claims = jwt::valider_token(token, &jwt_config.secret)?;
    claims
        .sub
        .parse::<Uuid>()
        .map_err(|_| ApiErreur::NonAutorise("ID utilisateur invalide".into()))
}

/// Le membre connecté, compte actif exigé.
pub(crate) async fn membre_actif(pool: &sqlx::PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let moi = extraire_utilisateur_id(req)?;
    let actif: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL)",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte non actif : vérifiez votre e-mail.".into()));
    }
    Ok(moi)
}

/// Construire la liste des critères communs à partir des détails du score
pub(super) fn construire_criteres_communs(details: &serde_json::Value) -> Vec<String> {
    let mut criteres = Vec::new();
    if let Some(obj) = details.as_object() {
        for (cle, valeur) in obj {
            if let Some(v) = valeur.as_f64() {
                if v > 0.0 {
                    criteres.push(cle.clone());
                }
            }
        }
    }
    criteres
}

/// Generer un slug URL-safe a partir du nom et prenom recherches
pub(super) fn generer_slug_avis(nom: &str, prenom: Option<&str>) -> String {
    let base = if let Some(p) = prenom {
        format!("{}-{}", nom, p)
    } else {
        nom.to_string()
    };

    // Normaliser : minuscules, remplacer espaces et caracteres speciaux par des tirets
    let slug: String = base
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else if c == ' ' || c == '_' {
                '-'
            } else {
                // Caracteres accentues courants
                match c {
                    'é' | 'è' | 'ê' | 'ë' => 'e',
                    'à' | 'â' | 'ä' => 'a',
                    'ù' | 'û' | 'ü' => 'u',
                    'î' | 'ï' => 'i',
                    'ô' | 'ö' => 'o',
                    'ç' => 'c',
                    'ñ' => 'n',
                    _ => '-',
                }
            }
        })
        .collect();

    // Supprimer les tirets multiples et les tirets en debut/fin
    let slug = slug
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    // Ajouter un suffixe UUID8 pour garantir l'unicite
    let uuid_suffix = &Uuid::new_v4().to_string()[..8];
    format!("{}-{}", slug, uuid_suffix)
}
