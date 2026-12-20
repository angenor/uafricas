use actix_web::{web, HttpRequest, FromRequest};
use sqlx::PgPool;
use std::future::Future;
use std::pin::Pin;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::jwt;

/// Informations de l'utilisateur admin authentifie
/// Utilise comme extracteur Actix dans les handlers admin
#[derive(Debug, Clone)]
pub struct AdminUtilisateur {
    pub id: Uuid,
    pub nom: String,
    pub prenom: String,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<PermissionInfo>,
}

/// Information sur une permission
#[derive(Debug, Clone)]
pub struct PermissionInfo {
    pub slug: String,
    pub type_ressource: String,
    pub action: String,
}

/// Slug du rôle que porte tout membre : il n'ouvre jamais le back-office, même
/// si une permission lui était rattachée par erreur.
const ROLE_MEMBRE: &str = "utilisateur";

pub fn est_role_administrateur(roles: &[String]) -> bool {
    roles.iter().any(|r| r == "admin" || r == "super_admin")
}

/// Permissions de back-office d'un compte, tous rôles confondus. Vide pour un
/// membre ordinaire. Même source pour la garde des routes et pour l'interface
/// (`/api/auth/*`), qui n'affiche que ce que le serveur acceptera.
pub async fn charger_permissions(
    pool: &PgPool,
    utilisateur_id: Uuid,
) -> Result<Vec<PermissionInfo>, ApiErreur> {
    let lignes = sqlx::query_as::<_, (String, String, String)>(
        "SELECT DISTINCT p.slug, COALESCE(p.type_ressource, ''), p.action
           FROM iam.permission p
           JOIN iam.role_permission rp ON p.id = rp.permission_id
           JOIN iam.utilisateur_role ur ON rp.role_id = ur.role_id
           JOIN iam.role r ON r.id = ur.role_id
          WHERE ur.utilisateur_id = $1 AND r.slug <> $2",
    )
    .bind(utilisateur_id)
    .bind(ROLE_MEMBRE)
    .fetch_all(pool)
    .await?;

    Ok(lignes
        .into_iter()
        .map(|(slug, type_ressource, action)| PermissionInfo { slug, type_ressource, action })
        .collect())
}

impl AdminUtilisateur {
    /// Administrateur de la plateforme, par opposition à un modérateur dont
    /// l'accès se limite à ses permissions.
    pub fn est_administrateur(&self) -> bool {
        est_role_administrateur(&self.roles)
    }

    pub fn est_super_administrateur(&self) -> bool {
        self.roles.iter().any(|r| r == "super_admin")
    }

    /// Réserve aux administrateurs ce qui traverse tous les modules (totaux,
    /// activité récente) et ne relève donc d'aucune permission.
    pub fn exiger_administrateur(&self) -> Result<(), ApiErreur> {
        if self.est_administrateur() {
            Ok(())
        } else {
            Err(ApiErreur::AccesInterdit("Accès réservé aux administrateurs".into()))
        }
    }

    /// Vrai si l'une des permissions `(ressource, action)` est détenue.
    pub fn a_une_permission(&self, permissions: &[(&str, &str)]) -> bool {
        permissions.iter().any(|(r, a)| self.a_permission(r, a))
    }

    /// Nul ne donne ni ne retire un rôle plus puissant que lui : toutes les
    /// permissions du rôle doivent être détenues, le rôle Super Administrateur
    /// ne se gère qu'entre pairs et le rôle Administrateur qu'entre
    /// administrateurs. Sans cette garde, `utilisateur.modifier` suffisait à
    /// s'attribuer tous les droits.
    pub async fn exiger_role_delegable(&self, pool: &PgPool, role_id: Uuid) -> Result<(), ApiErreur> {
        if self.est_super_administrateur() {
            return Ok(());
        }
        let slug: String = sqlx::query_scalar("SELECT slug FROM iam.role WHERE id = $1")
            .bind(role_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| ApiErreur::NonTrouve("Role non trouve".into()))?;
        let reserve = slug == "super_admin" || (slug == "admin" && !self.est_administrateur());

        let permissions: Vec<(String, String)> = sqlx::query_as(
            "SELECT COALESCE(p.type_ressource, ''), p.action
               FROM iam.permission p
               JOIN iam.role_permission rp ON rp.permission_id = p.id
              WHERE rp.role_id = $1",
        )
        .bind(role_id)
        .fetch_all(pool)
        .await?;

        if reserve || !self.detient_toutes(&permissions) {
            return Err(ApiErreur::AccesInterdit(
                "Ce rôle donne des droits que vous n'avez pas : seul un super administrateur peut le gérer".into(),
            ));
        }
        Ok(())
    }

    /// Même règle pour des permissions choisies une à une.
    pub async fn exiger_permissions_delegables(&self, pool: &PgPool, ids: &[Uuid]) -> Result<(), ApiErreur> {
        if self.est_super_administrateur() {
            return Ok(());
        }
        let permissions: Vec<(String, String)> = sqlx::query_as(
            "SELECT COALESCE(type_ressource, ''), action FROM iam.permission WHERE id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(pool)
        .await?;
        if !self.detient_toutes(&permissions) {
            return Err(ApiErreur::AccesInterdit(
                "Vous ne pouvez pas accorder une permission que vous n'avez pas".into(),
            ));
        }
        Ok(())
    }

    /// `*` n'est couvert que par `*` : `a_permission` compare des chaînes.
    fn detient_toutes(&self, permissions: &[(String, String)]) -> bool {
        permissions.iter().all(|(r, a)| self.a_permission(r, a))
    }

    /// Verifie si l'admin a une permission specifique
    pub fn a_permission(&self, type_ressource: &str, action: &str) -> bool {
        self.permissions.iter().any(|p| {
            (p.type_ressource == "*" || p.type_ressource == type_ressource)
                && (p.action == "*" || p.action == action)
        })
    }
}

/// Extracteur Actix : valide le JWT, charge rôles et permissions. Laisse entrer
/// un administrateur ou tout compte détenant au moins une permission : CHAQUE
/// handler doit donc poser sa garde (`verifier_permission!`,
/// `verifier_une_permission!` ou `exiger_administrateur`).
impl FromRequest for AdminUtilisateur {
    type Error = ApiErreur;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut actix_web::dev::Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            // 1. Extraire le token Bearer
            let header = req
                .headers()
                .get("Authorization")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| {
                    ApiErreur::NonAutorise("Token d'authentification requis".into())
                })?;

            let token = jwt::extraire_token_du_header(header)?;

            // 2. Valider le JWT
            let jwt_config = req
                .app_data::<web::Data<JwtConfig>>()
                .ok_or_else(|| {
                    ApiErreur::BaseDeDonnees("Configuration JWT non disponible".into())
                })?;

            let claims = jwt::valider_token(token, &jwt_config.secret)?;
            let utilisateur_id = Uuid::parse_str(&claims.sub)
                .map_err(|_| ApiErreur::NonAutorise("ID utilisateur invalide dans le token".into()))?;

            // 3. Recuperer l'utilisateur et ses roles depuis la BDD
            let pool = req
                .app_data::<web::Data<PgPool>>()
                .ok_or_else(|| {
                    ApiErreur::BaseDeDonnees("Pool de connexion non disponible".into())
                })?;

            let utilisateur = sqlx::query_as::<_, (String, String, String)>(
                "SELECT nom, prenom, email FROM iam.utilisateur
                 WHERE id = $1 AND etat::text = 'actif' AND deleted_at IS NULL"
            )
            .bind(utilisateur_id)
            .fetch_optional(pool.get_ref())
            .await
            .map_err(|e| ApiErreur::BaseDeDonnees(e.to_string()))?
            .ok_or_else(|| ApiErreur::NonAutorise("Utilisateur introuvable ou inactif".into()))?;

            // 4. Recuperer les roles
            let roles: Vec<String> = sqlx::query_scalar(
                "SELECT r.slug FROM iam.role r
                 JOIN iam.utilisateur_role ur ON r.id = ur.role_id
                 WHERE ur.utilisateur_id = $1"
            )
            .bind(utilisateur_id)
            .fetch_all(pool.get_ref())
            .await
            .map_err(|e| ApiErreur::BaseDeDonnees(e.to_string()))?;

            // 5. Charger les permissions, puis vérifier l'accès
            let permissions = charger_permissions(pool.get_ref(), utilisateur_id).await?;
            if !est_role_administrateur(&roles) && permissions.is_empty() {
                return Err(ApiErreur::AccesInterdit(
                    "Acces reserve a l'equipe d'administration et de moderation".into(),
                ));
            }

            Ok(AdminUtilisateur {
                id: utilisateur_id,
                nom: utilisateur.0,
                prenom: utilisateur.1,
                email: utilisateur.2,
                roles,
                permissions,
            })
        })
    }
}

/// Macro-helper pour verifier une permission dans un handler admin
/// Usage: verifier_permission!(admin, "utilisateur", "modifier")?;
#[macro_export]
macro_rules! verifier_permission {
    ($admin:expr, $ressource:expr, $action:expr) => {
        if !$admin.a_permission($ressource, $action) {
            return Err($crate::errors::ApiErreur::AccesInterdit(
                format!("Permission requise: {} {}", $action, $ressource),
            ));
        }
    };
}

/// Variante : il suffit de détenir l'une des permissions citées.
/// Usage: verifier_une_permission!(admin, [("afrolang", "moderer"), ("afrolang", "modifier")]);
#[macro_export]
macro_rules! verifier_une_permission {
    ($admin:expr, [$(($ressource:expr, $action:expr)),+ $(,)?]) => {
        if !$admin.a_une_permission(&[$(($ressource, $action)),+]) {
            return Err($crate::errors::ApiErreur::AccesInterdit(
                format!("Permission requise: {}", [$(format!("{} {}", $action, $ressource)),+].join(" ou ")),
            ));
        }
    };
}
