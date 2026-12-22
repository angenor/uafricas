use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{Duration, Utc};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::io::Write;
use uuid::Uuid;

use crate::config::{JwtConfig, SmtpConfig};
use crate::errors::ApiErreur;
use crate::jwt;
use crate::middleware::admin::charger_permissions;
use crate::models::utilisateur::*;
use crate::services::audit;
use crate::services::image_validation;

/// Reponse API generique
#[derive(Serialize)]
struct ApiResponse<T: Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

/// Reponse apres inscription (sans tokens car email non verifie)
#[derive(Serialize)]
struct InscriptionResponse {
    message: String,
    email: String,
}

/// Requete pour verifier l'email
#[derive(Debug, Deserialize)]
pub struct VerifierEmailRequest {
    pub token: String,
}

/// Requete pour renvoyer l'email de verification
#[derive(Debug, Deserialize)]
pub struct RenvoyerVerificationRequest {
    pub email: String,
}

/// Recuperer les roles d'un utilisateur depuis la BDD
async fn recuperer_roles(pool: &PgPool, utilisateur_id: Uuid) -> Result<Vec<String>, ApiErreur> {
    let roles = sqlx::query_scalar::<_, String>(
        "SELECT r.slug FROM iam.role r
         JOIN iam.utilisateur_role ur ON ur.role_id = r.id
         WHERE ur.utilisateur_id = $1",
    )
    .bind(utilisateur_id)
    .fetch_all(pool)
    .await?;

    Ok(roles)
}

/// Droits de back-office au format `ressource.action`, pour que l'interface
/// n'affiche que les ecrans ouverts. Le serveur reste seul juge.
async fn recuperer_permissions(pool: &PgPool, utilisateur_id: Uuid) -> Result<Vec<String>, ApiErreur> {
    Ok(charger_permissions(pool, utilisateur_id)
        .await?
        .into_iter()
        .map(|p| format!("{}.{}", p.type_ressource, p.action))
        .collect())
}

/// Generer le slug utilisateur : prenom-nom-{8 chars uuid}
fn generer_slug(prenom: &str, nom: &str) -> String {
    let base = format!("{}-{}", prenom, nom)
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            ' ' | '\t' => '-',
            c if c.is_alphanumeric() || c == '-' => c,
            _ => '-',
        })
        .collect::<String>();

    let court_uuid = &Uuid::new_v4().to_string()[..8];
    format!("{}-{}", base, court_uuid)
}

/// Creer un refresh token en BDD et retourner le token brut
async fn creer_refresh_token(
    pool: &PgPool,
    utilisateur_id: Uuid,
    config: &JwtConfig,
) -> Result<String, ApiErreur> {
    let token_brut = jwt::generer_refresh_token();
    let token_hash = jwt::hasher_refresh_token(&token_brut);
    let expire_at = Utc::now() + Duration::days(config.refresh_expiration_days);

    sqlx::query(
        "INSERT INTO iam.refresh_token (utilisateur_id, token_hash, expire_at)
         VALUES ($1, $2, $3)",
    )
    .bind(utilisateur_id)
    .bind(&token_hash)
    .bind(expire_at)
    .execute(pool)
    .await?;

    Ok(token_brut)
}

/// Creer un token de verification email en BDD et retourner le token brut
async fn creer_token_verification(
    pool: &PgPool,
    utilisateur_id: Uuid,
    expiration_hours: i64,
) -> Result<String, ApiErreur> {
    // Invalider les anciens tokens non utilises
    sqlx::query(
        "UPDATE iam.token_verification_email SET utilise = TRUE
         WHERE utilisateur_id = $1 AND utilise = FALSE",
    )
    .bind(utilisateur_id)
    .execute(pool)
    .await?;

    // Generer un nouveau token
    let token_brut = jwt::generer_refresh_token();
    let token_hash = jwt::hasher_refresh_token(&token_brut);
    let expire_at = Utc::now() + Duration::hours(expiration_hours);

    sqlx::query(
        "INSERT INTO iam.token_verification_email (utilisateur_id, token_hash, expire_at)
         VALUES ($1, $2, $3)",
    )
    .bind(utilisateur_id)
    .bind(&token_hash)
    .bind(expire_at)
    .execute(pool)
    .await?;

    Ok(token_brut)
}

/// Envoyer l'email de verification en arriere-plan
fn envoyer_verification_async(
    smtp_config: SmtpConfig,
    email: String,
    prenom: String,
    token: String,
) {
    let lien = format!(
        "{}/verification-email?token={}",
        smtp_config.frontend_url, token
    );

    tokio::spawn(async move {
        if let Err(e) =
            crate::email::envoyer_email_verification(&smtp_config, &email, &prenom, &lien).await
        {
            log::error!("Echec envoi email de verification a {}: {}", email, e);
        }
    });
}

/// POST /api/auth/inscription
/// Creer un nouveau compte utilisateur (etat = en_attente, email non verifie)
pub async fn inscription(
    pool: web::Data<PgPool>,
    smtp_config: web::Data<SmtpConfig>,
    body: web::Json<InscriptionRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let req = body.into_inner();

    // Validation des champs
    if req.nom.trim().is_empty() || req.prenom.trim().is_empty() || req.email.trim().is_empty() {
        return Err(ApiErreur::Validation(
            "Nom, prenom et email sont obligatoires".into(),
        ));
    }

    if req.mot_de_passe.len() < 6 {
        return Err(ApiErreur::Validation(
            "Le mot de passe doit contenir au moins 6 caracteres".into(),
        ));
    }

    if req.mot_de_passe != req.confirmation_mot_de_passe {
        return Err(ApiErreur::Validation(
            "Les mots de passe ne correspondent pas".into(),
        ));
    }

    // Verifier unicite email
    let existe = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM iam.utilisateur WHERE LOWER(email) = LOWER($1) AND deleted_at IS NULL)",
    )
    .bind(&req.email)
    .fetch_one(pool.get_ref())
    .await?;

    if existe {
        return Err(ApiErreur::Conflit(
            "Un compte avec cet email existe deja".into(),
        ));
    }

    // Hasher le mot de passe
    let hash = bcrypt::hash(&req.mot_de_passe, 12)
        .map_err(|e| ApiErreur::BaseDeDonnees(format!("Erreur hashage mot de passe: {}", e)))?;

    let slug = generer_slug(&req.prenom, &req.nom);

    // Inserer l'utilisateur (etat = 'en_attente', email_verifie = false)
    let utilisateur = sqlx::query_as::<_, Utilisateur>(&format!(
        "INSERT INTO iam.utilisateur (nom, prenom, email, mot_de_passe_hash, slug, etat)
         VALUES ($1, $2, $3, $4, $5, 'en_attente'::iam.etat_utilisateur)
         RETURNING {}",
        UTILISATEUR_COLONNES
    ))
    .bind(req.nom.trim())
    .bind(req.prenom.trim())
    .bind(req.email.trim())
    .bind(&hash)
    .bind(&slug)
    .fetch_one(pool.get_ref())
    .await?;

    // Assigner le role 'utilisateur' par defaut
    sqlx::query(
        "INSERT INTO iam.utilisateur_role (utilisateur_id, role_id)
         SELECT $1, id FROM iam.role WHERE slug = 'utilisateur'",
    )
    .bind(utilisateur.id)
    .execute(pool.get_ref())
    .await?;

    // Generer le token de verification et envoyer l'email
    let token_brut = creer_token_verification(
        pool.get_ref(),
        utilisateur.id,
        smtp_config.verification_expiration_hours,
    )
    .await?;

    envoyer_verification_async(
        smtp_config.get_ref().clone(),
        utilisateur.email.clone(),
        utilisateur.prenom.clone(),
        token_brut,
    );

    log::info!(
        "Nouvel utilisateur inscrit (en attente de verification): {} ({})",
        utilisateur.email,
        utilisateur.id
    );

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(InscriptionResponse {
            message: "Compte cree avec succes. Verifiez votre email pour activer votre compte."
                .into(),
            email: utilisateur.email,
        }),
        error: None,
    }))
}

/// POST /api/auth/connexion
/// Connecter un utilisateur existant
pub async fn connexion(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    body: web::Json<ConnexionRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let req = body.into_inner();

    // Chercher l'utilisateur par email
    let utilisateur = sqlx::query_as::<_, Utilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE LOWER(email) = LOWER($1) AND deleted_at IS NULL",
        UTILISATEUR_COLONNES
    ))
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonAutorise("Email ou mot de passe incorrect".into()))?;

    // Verifier le mot de passe.
    //
    // Une erreur de `verify` ne signifie PAS une panne : elle signifie que le
    // hash stocké n'est pas un bcrypt lisible (enregistrement corrompu, ou
    // valeur factice insérée par un seed). Le compte est alors inauthentifiable
    // c'est un échec de connexion, pas une erreur de base de données. La
    // mapper en 500 exposait la différence entre « mauvais mot de passe » et
    // « enregistrement abîmé », et faisait remonter des 500 sur une simple
    // tentative de connexion. On journalise pour que l'exploitant voie le
    // compte fautif, et on répond comme pour un mot de passe faux.
    let valide = match bcrypt::verify(&req.mot_de_passe, &utilisateur.mot_de_passe_hash) {
        Ok(v) => v,
        Err(e) => {
            log::warn!(
                "Hash de mot de passe illisible pour l'utilisateur {} : {}",
                utilisateur.id,
                e
            );
            false
        }
    };

    if !valide {
        return Err(ApiErreur::NonAutorise(
            "Email ou mot de passe incorrect".into(),
        ));
    }

    // Verifier l'etat du compte
    match utilisateur.etat.as_str() {
        "actif" => {}
        "en_attente" => {
            return Err(ApiErreur::NonAutorise(
                "Veuillez verifier votre adresse email avant de vous connecter. Consultez votre boite de reception.".into(),
            ));
        }
        "suspendu" => {
            return Err(ApiErreur::NonAutorise(
                "Votre compte est suspendu. Contactez le support.".into(),
            ));
        }
        "bloque" => {
            return Err(ApiErreur::NonAutorise(
                "Votre compte est bloque. Contactez le support.".into(),
            ));
        }
        _ => {
            return Err(ApiErreur::NonAutorise("Compte non disponible".into()));
        }
    }

    // Mettre a jour la derniere connexion
    sqlx::query("UPDATE iam.utilisateur SET derniere_connexion = NOW() WHERE id = $1")
        .bind(utilisateur.id)
        .execute(pool.get_ref())
        .await?;

    // Recuperer les roles
    let roles = recuperer_roles(pool.get_ref(), utilisateur.id).await?;
    let permissions = recuperer_permissions(pool.get_ref(), utilisateur.id).await?;

    // Generer les tokens
    let access_token = jwt::generer_access_token(utilisateur.id, jwt_config.get_ref())?;
    let refresh_token =
        creer_refresh_token(pool.get_ref(), utilisateur.id, jwt_config.get_ref()).await?;

    log::info!(
        "Utilisateur connecte: {} ({})",
        utilisateur.email,
        utilisateur.id
    );

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(AuthResponse {
            utilisateur: utilisateur.to_response(roles, permissions),
            access_token,
            refresh_token,
        }),
        error: None,
    }))
}

/// POST /api/auth/deconnexion
/// Revoquer le refresh token
pub async fn deconnexion(
    pool: web::Data<PgPool>,
    body: web::Json<RafraichirTokenRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let token_hash = jwt::hasher_refresh_token(&body.refresh_token);

    // Revoquer le token (silencieux si non trouve)
    sqlx::query("UPDATE iam.refresh_token SET revoque = TRUE WHERE token_hash = $1")
        .bind(&token_hash)
        .execute(pool.get_ref())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::<()> {
        success: true,
        data: None,
        error: None,
    }))
}

/// Extraire l'utilisateur_id depuis le JWT dans le header Authorization
fn extraire_utilisateur_id(req: &HttpRequest, jwt_config: &JwtConfig) -> Result<Uuid, ApiErreur> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiErreur::NonAutorise("Header Authorization manquant".into()))?;

    let token = jwt::extraire_token_du_header(header)?;
    let claims = jwt::valider_token(token, &jwt_config.secret)?;

    Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiErreur::NonAutorise("Token invalide: sub n'est pas un UUID".into()))
}

/// GET /api/auth/moi
/// Recuperer le profil complet de l'utilisateur connecte
pub async fn moi(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req, jwt_config.get_ref())?;

    let profil = sqlx::query_as::<_, ProfilUtilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
        PROFIL_COLONNES
    ))
    .bind(utilisateur_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonAutorise("Utilisateur non trouve".into()))?;

    let roles = recuperer_roles(pool.get_ref(), profil.id).await?;
    let permissions = recuperer_permissions(pool.get_ref(), profil.id).await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(profil.to_profil_response(roles, permissions)),
        error: None,
    }))
}

/// POST /api/auth/rafraichir
/// Rafraichir les tokens (rotation du refresh token)
pub async fn rafraichir_token(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    body: web::Json<RafraichirTokenRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let token_hash = jwt::hasher_refresh_token(&body.refresh_token);

    // Chercher le refresh token en BDD
    let row = sqlx::query_as::<_, (Uuid, Uuid, chrono::DateTime<Utc>, bool)>(
        "SELECT id, utilisateur_id, expire_at, revoque
         FROM iam.refresh_token
         WHERE token_hash = $1",
    )
    .bind(&token_hash)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonAutorise("Refresh token invalide".into()))?;

    let (token_id, utilisateur_id, expire_at, revoque) = row;

    if revoque {
        return Err(ApiErreur::NonAutorise("Refresh token revoque".into()));
    }

    if expire_at < Utc::now() {
        return Err(ApiErreur::NonAutorise("Refresh token expire".into()));
    }

    // Revoquer l'ancien refresh token
    sqlx::query("UPDATE iam.refresh_token SET revoque = TRUE WHERE id = $1")
        .bind(token_id)
        .execute(pool.get_ref())
        .await?;

    // Recuperer l'utilisateur
    let utilisateur = sqlx::query_as::<_, Utilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
        UTILISATEUR_COLONNES
    ))
    .bind(utilisateur_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonAutorise("Utilisateur non trouve".into()))?;

    let roles = recuperer_roles(pool.get_ref(), utilisateur.id).await?;
    let permissions = recuperer_permissions(pool.get_ref(), utilisateur.id).await?;

    // Generer de nouveaux tokens
    let access_token = jwt::generer_access_token(utilisateur.id, jwt_config.get_ref())?;
    let refresh_token =
        creer_refresh_token(pool.get_ref(), utilisateur.id, jwt_config.get_ref()).await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(AuthResponse {
            utilisateur: utilisateur.to_response(roles, permissions),
            access_token,
            refresh_token,
        }),
        error: None,
    }))
}

/// POST /api/auth/verifier-email
/// Verifier l'adresse email avec le token recu par mail
pub async fn verifier_email(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    body: web::Json<VerifierEmailRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let token_hash = jwt::hasher_refresh_token(&body.token);

    // Chercher le token de verification en BDD
    let row = sqlx::query_as::<_, (Uuid, Uuid, chrono::DateTime<Utc>, bool)>(
        "SELECT id, utilisateur_id, expire_at, utilise
         FROM iam.token_verification_email
         WHERE token_hash = $1",
    )
    .bind(&token_hash)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| {
        ApiErreur::Validation("Token de verification invalide ou deja utilise".into())
    })?;

    let (token_id, utilisateur_id, expire_at, utilise) = row;

    if utilise {
        return Err(ApiErreur::Validation(
            "Ce lien de verification a deja ete utilise".into(),
        ));
    }

    if expire_at < Utc::now() {
        return Err(ApiErreur::Validation(
            "Ce lien de verification a expire. Demandez un nouveau lien.".into(),
        ));
    }

    // Marquer le token comme utilise
    sqlx::query("UPDATE iam.token_verification_email SET utilise = TRUE WHERE id = $1")
        .bind(token_id)
        .execute(pool.get_ref())
        .await?;

    // Activer le compte utilisateur
    sqlx::query(
        "UPDATE iam.utilisateur
         SET email_verifie = TRUE, etat = 'actif'::iam.etat_utilisateur, updated_at = NOW()
         WHERE id = $1",
    )
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;

    // Recuperer l'utilisateur mis a jour
    let utilisateur = sqlx::query_as::<_, Utilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
        UTILISATEUR_COLONNES
    ))
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;

    let roles = recuperer_roles(pool.get_ref(), utilisateur.id).await?;
    let permissions = recuperer_permissions(pool.get_ref(), utilisateur.id).await?;

    // Generer les tokens de session (l'utilisateur est maintenant connecte)
    let access_token = jwt::generer_access_token(utilisateur.id, jwt_config.get_ref())?;
    let refresh_token =
        creer_refresh_token(pool.get_ref(), utilisateur.id, jwt_config.get_ref()).await?;

    log::info!(
        "Email verifie pour: {} ({})",
        utilisateur.email,
        utilisateur.id
    );

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(AuthResponse {
            utilisateur: utilisateur.to_response(roles, permissions),
            access_token,
            refresh_token,
        }),
        error: None,
    }))
}

/// POST /api/auth/renvoyer-verification
/// Renvoyer l'email de verification
pub async fn renvoyer_verification(
    pool: web::Data<PgPool>,
    smtp_config: web::Data<SmtpConfig>,
    body: web::Json<RenvoyerVerificationRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let message_generique = "Si un compte avec cet email existe et n'est pas encore verifie, un nouveau lien vous sera envoye.";

    // Chercher l'utilisateur
    let utilisateur = sqlx::query_as::<_, Utilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE LOWER(email) = LOWER($1) AND deleted_at IS NULL",
        UTILISATEUR_COLONNES
    ))
    .bind(&body.email)
    .fetch_optional(pool.get_ref())
    .await?;

    // Reponse generique pour ne pas reveler si l'email existe
    let utilisateur = match utilisateur {
        Some(u) => u,
        None => {
            return Ok(HttpResponse::Ok().json(ApiResponse {
                success: true,
                data: Some(serde_json::json!({ "message": message_generique })),
                error: None,
            }));
        }
    };

    // Verifier que le compte est bien en attente de verification
    if utilisateur.email_verifie || utilisateur.etat != "en_attente" {
        return Ok(HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(serde_json::json!({ "message": message_generique })),
            error: None,
        }));
    }

    // Generer un nouveau token et envoyer l'email
    let token_brut = creer_token_verification(
        pool.get_ref(),
        utilisateur.id,
        smtp_config.verification_expiration_hours,
    )
    .await?;

    envoyer_verification_async(
        smtp_config.get_ref().clone(),
        utilisateur.email.clone(),
        utilisateur.prenom.clone(),
        token_brut,
    );

    log::info!("Email de verification renvoye a: {}", utilisateur.email);

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "message": message_generique })),
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// PUT /api/auth/profil : Modifier son propre profil
// ──────────────────────────────────────────────────────────────
pub async fn modifier_profil(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    req: HttpRequest,
    body: web::Json<ModifierProfilRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req, jwt_config.get_ref())?;

    // Valider le genre si fourni
    if let Some(ref genre) = body.genre {
        let genres_valides = ["homme", "femme", "non_precise"];
        if !genres_valides.contains(&genre.as_str()) {
            return Err(ApiErreur::Validation(format!(
                "Genre invalide. Valeurs acceptees: {}",
                genres_valides.join(", ")
            )));
        }
    }

    // Valider la langue si fournie
    if let Some(ref langue) = body.langue_preferee {
        let langues_valides = ["fr", "en", "pt", "ar", "sw"];
        if !langues_valides.contains(&langue.as_str()) {
            return Err(ApiErreur::Validation(format!(
                "Langue invalide. Valeurs acceptees: {}",
                langues_valides.join(", ")
            )));
        }
    }

    // Valider les pays fournis (shared.pays)
    for (pays, libelle) in [
        (body.pays_residence_id, "Pays de résidence invalide"),
        (body.pays_origine_id, "Pays d'origine invalide"),
        (body.pays_naissance_id, "Pays de naissance invalide"),
    ] {
        let Some(pays_id) = pays else { continue };
        let pays_existe: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM shared.pays WHERE id = $1)",
        )
        .bind(pays_id)
        .fetch_one(pool.get_ref())
        .await?;
        if !pays_existe {
            return Err(ApiErreur::Validation(libelle.into()));
        }
    }

    // Lien avec l'Afrique : l'afro-descendant dit où il est né (CHECK de la migration 55)
    if let Some(ref lien) = body.lien_afrique {
        if !LIENS_AFRIQUE.contains(&lien.as_str()) {
            return Err(ApiErreur::Validation(format!(
                "Lien avec l'Afrique invalide. Valeurs acceptées : {}",
                LIENS_AFRIQUE.join(", ")
            )));
        }
        if lien == "afrodescendant" && body.pays_naissance_id.is_none() {
            return Err(ApiErreur::Validation(
                "Indiquez votre pays de naissance.".into(),
            ));
        }
    }

    // Construire la requete UPDATE dynamiquement
    let mut sets: Vec<String> = Vec::new();
    let mut param_idx = 2u32; // $1 est utilisateur_id

    if let Some(ref nom) = body.nom {
        let nom = nom.trim();
        if nom.is_empty() {
            return Err(ApiErreur::Validation("Le nom ne peut pas etre vide".into()));
        }
        sets.push(format!("nom = ${}", param_idx));
        param_idx += 1;
    }
    if let Some(ref prenom) = body.prenom {
        let prenom = prenom.trim();
        if prenom.is_empty() {
            return Err(ApiErreur::Validation("Le prenom ne peut pas etre vide".into()));
        }
        sets.push(format!("prenom = ${}", param_idx));
        param_idx += 1;
    }
    if body.telephone.is_some() {
        sets.push(format!("telephone = ${}", param_idx));
        param_idx += 1;
    }
    if body.genre.is_some() {
        sets.push(format!("genre = ${}::iam.genre", param_idx));
        param_idx += 1;
    }
    if body.date_naissance.is_some() {
        sets.push(format!("date_naissance = ${}", param_idx));
        param_idx += 1;
    }
    if body.fonction.is_some() {
        sets.push(format!("fonction = ${}", param_idx));
        param_idx += 1;
    }
    if body.localite.is_some() {
        sets.push(format!("localite = ${}", param_idx));
        param_idx += 1;
    }
    if body.ville.is_some() {
        sets.push(format!("ville = ${}", param_idx));
        param_idx += 1;
    }
    if body.biographie.is_some() {
        sets.push(format!("biographie = ${}", param_idx));
        param_idx += 1;
    }
    if body.langue_preferee.is_some() {
        sets.push(format!("langue_preferee = ${}", param_idx));
        param_idx += 1;
    }
    if body.pays_residence_id.is_some() {
        sets.push(format!("pays_residence_id = ${}", param_idx));
        param_idx += 1;
    }
    if body.pays_origine_id.is_some() {
        sets.push(format!("pays_origine_id = ${}", param_idx));
        param_idx += 1;
    }
    if body.lien_afrique.is_some() {
        sets.push(format!("lien_afrique = ${}", param_idx));
        param_idx += 1;
    }
    if body.pays_naissance_id.is_some() {
        sets.push(format!("pays_naissance_id = ${}", param_idx));
        // param_idx += 1; -- dernier champ
    }

    if sets.is_empty() {
        return Err(ApiErreur::Validation("Aucun champ a modifier".into()));
    }

    sets.push("updated_at = NOW()".to_string());

    let sql = format!(
        "UPDATE iam.utilisateur SET {} WHERE id = $1 AND deleted_at IS NULL",
        sets.join(", ")
    );

    let mut query = sqlx::query(&sql).bind(utilisateur_id);

    if let Some(ref nom) = body.nom {
        query = query.bind(nom.trim());
    }
    if let Some(ref prenom) = body.prenom {
        query = query.bind(prenom.trim());
    }
    if let Some(ref telephone) = body.telephone {
        query = query.bind(telephone.trim());
    }
    if let Some(ref genre) = body.genre {
        query = query.bind(genre.as_str());
    }
    if let Some(ref date) = body.date_naissance {
        query = query.bind(date);
    }
    if let Some(ref fonction) = body.fonction {
        query = query.bind(fonction.trim());
    }
    if let Some(ref localite) = body.localite {
        query = query.bind(localite.trim());
    }
    if let Some(ref ville) = body.ville {
        query = query.bind(ville.trim());
    }
    if let Some(ref biographie) = body.biographie {
        query = query.bind(biographie.trim());
    }
    if let Some(ref langue) = body.langue_preferee {
        query = query.bind(langue.as_str());
    }
    if let Some(ref pays_id) = body.pays_residence_id {
        query = query.bind(pays_id);
    }
    if let Some(ref pays_id) = body.pays_origine_id {
        query = query.bind(pays_id);
    }
    if let Some(ref lien) = body.lien_afrique {
        query = query.bind(lien.as_str());
    }
    if let Some(ref pays_id) = body.pays_naissance_id {
        query = query.bind(pays_id);
    }

    query.execute(pool.get_ref()).await?;

    // Audit
    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    let pool_clone = pool.get_ref().clone();
    tokio::spawn(async move {
        audit::log_action(
            &pool_clone,
            Some(utilisateur_id),
            "modifier_profil",
            "iam",
            "utilisateur",
            Some(utilisateur_id),
            None,
            None,
            ip.as_deref(),
            ua.as_deref(),
        )
        .await;
    });

    // Retourner le profil mis a jour
    let profil = sqlx::query_as::<_, ProfilUtilisateur>(&format!(
        "SELECT {} FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
        PROFIL_COLONNES
    ))
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;

    let roles = recuperer_roles(pool.get_ref(), profil.id).await?;
    let permissions = recuperer_permissions(pool.get_ref(), profil.id).await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(profil.to_profil_response(roles, permissions)),
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// POST /api/auth/profil/photo : Uploader une photo de profil
// ──────────────────────────────────────────────────────────────
pub async fn uploader_photo_profil(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    mut payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req, jwt_config.get_ref())?;

    // Recuperer l'ancienne photo pour la supprimer apres
    let ancienne_photo: Option<String> = sqlx::query_scalar(
        "SELECT photo_url FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(utilisateur_id)
    .fetch_optional(pool.get_ref())
    .await?
    .flatten();

    // Contrôlée et réencodée (320 × 320), jamais crue sur son extension.
    let octets = lire_image_multipart(&mut payload).await?;
    let photo = image_validation::image_profil(&octets, 320, 320).map_err(|e| ApiErreur::Validation(e.message()))?;
    let photo_url = enregistrer_image_profil(upload_dir.get_ref(), "photos-profil", &photo)?;

    // Mettre a jour en BDD
    sqlx::query(
        "UPDATE iam.utilisateur SET photo_url = $1, updated_at = NOW() WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(&photo_url)
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;

    // Supprimer l'ancienne photo si elle existait
    if let Some(ref ancienne) = ancienne_photo {
        if ancienne.starts_with("/uploads/photos-profil/") {
            let chemin = format!("{}{}", upload_dir.get_ref(), ancienne.strip_prefix("/uploads").unwrap_or(ancienne));
            let _ = std::fs::remove_file(chemin);
        }
    }

    // Audit
    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    let pool_clone = pool.get_ref().clone();
    tokio::spawn(async move {
        audit::log_action(
            &pool_clone,
            Some(utilisateur_id),
            "modifier_photo_profil",
            "iam",
            "utilisateur",
            Some(utilisateur_id),
            None,
            None,
            ip.as_deref(),
            ua.as_deref(),
        )
        .await;
    });

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "photo_url": photo_url })),
        error: None,
    }))
}

// ──────────────────────────────────────────────────────────────
// POST /api/auth/changer-mot-de-passe, Changer son mot de passe
// ──────────────────────────────────────────────────────────────
pub async fn changer_mot_de_passe(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    req: HttpRequest,
    body: web::Json<ChangerMotDePasseRequest>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req, jwt_config.get_ref())?;

    // Valider la confirmation
    if body.nouveau_mot_de_passe != body.confirmation_mot_de_passe {
        return Err(ApiErreur::Validation(
            "Le nouveau mot de passe et la confirmation ne correspondent pas".into(),
        ));
    }

    if body.nouveau_mot_de_passe.len() < 6 {
        return Err(ApiErreur::Validation(
            "Le nouveau mot de passe doit contenir au moins 6 caracteres".into(),
        ));
    }

    // Recuperer le hash actuel
    let hash_actuel: String = sqlx::query_scalar(
        "SELECT mot_de_passe_hash FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;

    // Verifier l'ancien mot de passe
    let ancien_valide = bcrypt::verify(&body.ancien_mot_de_passe, &hash_actuel)
        .map_err(|_| ApiErreur::BaseDeDonnees("Erreur verification mot de passe".into()))?;

    if !ancien_valide {
        return Err(ApiErreur::Validation("L'ancien mot de passe est incorrect".into()));
    }

    // Hasher le nouveau mot de passe
    let nouveau_hash = bcrypt::hash(&body.nouveau_mot_de_passe, 12)
        .map_err(|_| ApiErreur::BaseDeDonnees("Erreur hashage mot de passe".into()))?;

    // Mettre a jour
    sqlx::query(
        "UPDATE iam.utilisateur SET mot_de_passe_hash = $1, updated_at = NOW() WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(&nouveau_hash)
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;

    // Revoquer tous les refresh tokens (securite)
    sqlx::query("UPDATE iam.refresh_token SET revoque = TRUE WHERE utilisateur_id = $1")
        .bind(utilisateur_id)
        .execute(pool.get_ref())
        .await?;

    // Audit
    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    let pool_clone = pool.get_ref().clone();
    tokio::spawn(async move {
        audit::log_action(
            &pool_clone,
            Some(utilisateur_id),
            "changer_mot_de_passe",
            "iam",
            "utilisateur",
            Some(utilisateur_id),
            None,
            None,
            ip.as_deref(),
            ua.as_deref(),
        )
        .await;
    });

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({
            "message": "Mot de passe modifie avec succes. Veuillez vous reconnecter."
        })),
        error: None,
    }))
}

/// Lit le fichier image d'un envoi multipart (champ `photo`, `couverture`,
/// `fichier` ou `file`), 15 Mo au plus, en mémoire : il sera décodé ensuite.
async fn lire_image_multipart(payload: &mut Multipart) -> Result<Vec<u8>, ApiErreur> {
    while let Some(item) = payload.next().await {
        let mut field = item.map_err(|e| ApiErreur::Upload(format!("Erreur lecture multipart: {}", e)))?;
        let nom = field.content_disposition().and_then(|cd| cd.get_name().map(str::to_string)).unwrap_or_default();
        if !["photo", "couverture", "fichier", "file"].contains(&nom.as_str()) {
            continue;
        }
        let mut octets = Vec::new();
        while let Some(chunk) = field.next().await {
            let data = chunk.map_err(|e| ApiErreur::Upload(format!("Erreur lecture: {}", e)))?;
            if octets.len() + data.len() > image_validation::TAILLE_MAX_ENTREE {
                return Err(ApiErreur::Validation("L'image ne doit pas dépasser 15 Mo".into()));
            }
            octets.extend_from_slice(&data);
        }
        return Ok(octets);
    }
    Err(ApiErreur::Validation("Aucune image reçue".into()))
}

/// Écrit une image de profil déjà réencodée sous `uploads/<dossier>/`, nom opaque.
fn enregistrer_image_profil(upload_dir: &str, dossier: &str, octets: &[u8]) -> Result<String, ApiErreur> {
    let rep = format!("{}/{}", upload_dir, dossier);
    std::fs::create_dir_all(&rep).map_err(|e| ApiErreur::Upload(format!("Impossible de creer le repertoire: {}", e)))?;
    let nom = format!("{}.jpg", Uuid::new_v4());
    std::fs::write(format!("{}/{}", rep, nom), octets).map_err(|e| ApiErreur::Upload(format!("Erreur ecriture: {}", e)))?;
    Ok(format!("/uploads/{}/{}", dossier, nom))
}

/// POST /api/auth/profil/couverture : la couverture du profil (fil v2, étape 9).
/// Recadrée à 960 × 320 dans le navigateur, contrôlée et réencodée ici.
pub async fn uploader_couverture(
    pool: web::Data<PgPool>,
    jwt_config: web::Data<JwtConfig>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    mut payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = extraire_utilisateur_id(&req, jwt_config.get_ref())?;
    let octets = lire_image_multipart(&mut payload).await?;
    let image = image_validation::image_profil(&octets, 960, 320).map_err(|e| ApiErreur::Validation(e.message()))?;
    let url = enregistrer_image_profil(upload_dir.get_ref(), "couvertures-profil", &image)?;

    let ancienne: Option<String> = sqlx::query_scalar(
        "UPDATE iam.utilisateur u SET couverture_url = $1, updated_at = NOW()
           FROM (SELECT couverture_url FROM iam.utilisateur WHERE id = $2) AS avant
          WHERE u.id = $2 AND u.deleted_at IS NULL
         RETURNING avant.couverture_url",
    )
    .bind(&url)
    .bind(utilisateur_id)
    .fetch_optional(pool.get_ref())
    .await?
    .flatten();
    if let Some(a) = ancienne.as_deref().and_then(|a| a.strip_prefix("/uploads/couvertures-profil/")) {
        let _ = std::fs::remove_file(format!("{}/couvertures-profil/{}", upload_dir.get_ref(), sanitize_filename::sanitize(a)));
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({ "couverture_url": url })), error: None }))
}
