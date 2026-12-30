//! Les groupes d'échange : un lieu, des années. Qui n'est pas membre ne lit
//! rien de la discussion et ne voit personne. Ni numéro ni lien dans un message.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::models::notification;
use crate::services::afroconnect::{self as regles, plat, proches};
use crate::services::messagerie_directe::bloques;
use crate::services::messagerie_sse::RegistreSse;
use crate::ApiResponse;

use super::avis_public::refus;
use super::commun::*;

const GROUPES_CREES_PAR_JOUR: i64 = 5;
const MESSAGES_PAR_HEURE: i64 = 60;
const SIGNALEMENTS_POUR_MASQUER: i64 = 3;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

#[derive(Clone, Serialize, sqlx::FromRow)]
struct Groupe {
    id: Option<Uuid>,
    /// Groupe du lieu : ouvert à la première arrivée, il n'a alors pas encore d'id.
    cle_lieu: Option<String>,
    nom: String,
    type_lieu: String,
    ville: String,
    pays_code: String,
    annee_debut: Option<i32>,
    annee_fin: Option<i32>,
    entree: String,
    createur: Option<String>,
    est_createur: bool,
    membres: i64,
    /// membre, demande, invite ou rien.
    mon_etat: Option<String>,
    non_lus: i64,
}

const GROUPE: &str = "SELECT g.id, g.cle_lieu, g.nom, g.type_lieu, g.ville, lower(g.pays_code) AS pays_code, g.annee_debut, g.annee_fin, g.entree,
        CASE WHEN g.cle_lieu IS NULL THEN c.prenom END AS createur, g.createur_id IS NOT DISTINCT FROM $1 AND g.cle_lieu IS NULL AS est_createur,
        (SELECT COUNT(*) FROM retrouve_amis.groupe_membre x WHERE x.groupe_id = g.id AND x.etat = 'membre') AS membres,
        CASE WHEN m.etat = 'refuse' THEN 'demande' ELSE m.etat END AS mon_etat,
        CASE WHEN m.etat = 'membre' THEN (SELECT COUNT(*) FROM retrouve_amis.groupe_message t WHERE t.groupe_id = g.id AND t.masque_at IS NULL AND t.auteur_id <> $1 AND t.created_at > m.lu_at) ELSE 0 END AS non_lus
   FROM retrouve_amis.groupe g
   LEFT JOIN iam.utilisateur c ON c.id = g.createur_id AND c.deleted_at IS NULL
   LEFT JOIN retrouve_amis.groupe_membre m ON m.groupe_id = g.id AND m.membre_id = $1
  WHERE g.ferme_at IS NULL";

#[derive(sqlx::FromRow)]
struct Lieu {
    type_entree: String,
    nom: String,
    ville: String,
    pays: String,
}

async fn mes_lieux(pool: &PgPool, moi: Uuid) -> Result<Vec<Lieu>, ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT r.type_entree::text AS type_entree, r.nom, r.ville, p.code_iso2 AS pays FROM retrouve_amis.parcours_trouvable r
           JOIN shared.pays p ON p.id = r.pays_id AND p.code_iso2 IS NOT NULL
          WHERE r.utilisateur_id = $1 AND btrim(COALESCE(r.ville, '')) <> '' AND r.type_entree::text <> 'ville_residence' ORDER BY r.created_at",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?)
}

fn cle_lieu(ville: &str, pays: &str) -> String {
    format!("{}-{}", plat(ville).replace(' ', "-"), pays.to_lowercase())
}

fn passe_ici(lieux: &[Lieu], ville: &str, pays: &str) -> bool {
    lieux.iter().any(|l| plat(&l.ville) == plat(ville) && l.pays.eq_ignore_ascii_case(pays))
}

/// GET /api/retrouve-amis/groupes : les miens, puis ceux des lieux de ma route.
pub async fn lister_groupes(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let lieux = mes_lieux(&pool, moi).await?;
    let pays: Vec<String> = lieux.iter().map(|l| l.pays.clone()).collect();
    let mut groupes: Vec<Groupe> = sqlx::query_as(&format!(
        "{GROUPE} AND (m.etat IN ('membre', 'demande', 'invite') OR g.pays_code = ANY($2)) ORDER BY (m.etat = 'membre') DESC NULLS LAST, g.created_at DESC LIMIT 400"
    ))
    .bind(moi)
    .bind(&pays)
    .fetch_all(pool.get_ref())
    .await?;
    groupes.retain(|g| {
        g.mon_etat.is_some()
            || lieux.iter().any(|l| plat(&l.ville) == plat(&g.ville) && l.pays.eq_ignore_ascii_case(&g.pays_code) && (g.cle_lieu.is_some() || proches(&l.nom, &g.nom) || l.type_entree == g.type_lieu))
    });
    for l in &lieux {
        let cle = cle_lieu(&l.ville, &l.pays);
        if !groupes.iter().any(|g| g.cle_lieu.as_deref() == Some(cle.as_str())) {
            groupes.push(Groupe {
                id: None, cle_lieu: Some(cle), nom: l.ville.clone(), type_lieu: "naissance".into(), ville: l.ville.clone(), pays_code: l.pays.to_lowercase(),
                annee_debut: None, annee_fin: None, entree: "route".into(), createur: None, est_createur: false, membres: 0, mon_etat: None, non_lus: 0,
            });
        }
    }
    Ok(ok(groupes))
}

async fn entrer(pool: &PgPool, groupe: Uuid, moi: Uuid, etat: &str, par: Option<Uuid>) -> Result<(), ApiErreur> {
    sqlx::query(
        "INSERT INTO retrouve_amis.groupe_membre (groupe_id, membre_id, etat, invite_par) VALUES ($1, $2, $3, $4)
         ON CONFLICT (groupe_id, membre_id) DO UPDATE SET etat = EXCLUDED.etat, lu_at = NOW() WHERE retrouve_amis.groupe_membre.etat <> 'membre'",
    )
    .bind(groupe)
    .bind(moi)
    .bind(etat)
    .bind(par)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Deserialize)]
pub struct RejoindreLieu {
    cle: String,
}

/// POST /api/retrouve-amis/groupes/lieu : le groupe du lieu, ouvert au besoin.
pub async fn rejoindre_lieu(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<RejoindreLieu>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let lieux = mes_lieux(&pool, moi).await?;
    let Some(l) = lieux.iter().find(|l| cle_lieu(&l.ville, &l.pays) == body.cle) else { return refus("Ajoutez d’abord ce lieu à votre route.") };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.groupe (cle_lieu, nom, type_lieu, ville, pays_code) VALUES ($1, $2, 'naissance', $2, $3)
         ON CONFLICT (cle_lieu) DO UPDATE SET cle_lieu = EXCLUDED.cle_lieu RETURNING id",
    )
    .bind(&body.cle)
    .bind(l.ville.chars().take(80).collect::<String>())
    .bind(&l.pays)
    .fetch_one(pool.get_ref())
    .await?;
    entrer(&pool, id, moi, "membre", None).await?;
    Ok(ok(serde_json::json!({ "id": id, "etat": "membre" })))
}

#[derive(Deserialize)]
pub struct SaisieGroupe {
    #[serde(rename = "type")]
    genre: String,
    #[serde(default)]
    nom: String,
    #[serde(default)]
    ville: String,
    #[serde(default)]
    pays: String,
    annee_debut: Option<i32>,
    annee_fin: Option<i32>,
    entree: String,
}

/// POST /api/retrouve-amis/groupes
pub async fn creer_groupe(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<SaisieGroupe>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let ville = regles::propre(Some(body.ville.clone()), 80);
    let nom = regles::propre(Some(body.nom.clone()), 70).or_else(|| ville.clone());
    let Some(nom) = nom else { return refus("Donnez le nom du lieu ou de l’établissement.") };
    let Some(ville) = ville else { return refus("Dans quelle ville ou quel village ?") };
    let pays: Option<String> = sqlx::query_scalar("SELECT code_iso2 FROM shared.pays WHERE code_iso2 = upper(btrim($1)) AND actif").bind(&body.pays).fetch_optional(pool.get_ref()).await?;
    let Some(pays) = pays else { return refus("Choisissez le pays.") };
    let annees = [body.annee_debut, body.annee_fin];
    if annees.into_iter().flatten().any(|a| !(1920..=Utc::now().year()).contains(&a)) {
        return refus("Écrivez les années sur quatre chiffres.");
    }
    if body.annee_debut.is_some() != body.annee_fin.is_some() {
        return refus("Donnez les deux années, ou aucune.");
    }
    if body.annee_debut > body.annee_fin {
        return refus("La fin est notée avant le début. Vérifiez les deux années.");
    }
    if regles::porte_des_coordonnees(&nom) || regles::porte_des_coordonnees(&ville) {
        return refus("Retirez le numéro, l’adresse e-mail ou le lien.");
    }
    if !regles::ETAPES.contains(&body.genre.as_str()) || !["route", "accord"].contains(&body.entree.as_str()) {
        return refus("Choisissez le type de lieu et qui peut entrer.");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.groupe WHERE createur_id = $1 AND created_at > NOW() - INTERVAL '1 day'").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= GROUPES_CREES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez ouvert cinq groupes aujourd’hui. Revenez demain.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.groupe (nom, type_lieu, ville, pays_code, annee_debut, annee_fin, entree, createur_id)
         VALUES ($1, left($2, 12), $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(&nom)
    .bind(if body.genre == "ville_residence" { "naissance" } else { &body.genre })
    .bind(&ville)
    .bind(&pays)
    .bind(body.annee_debut)
    .bind(body.annee_fin)
    .bind(&body.entree)
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    entrer(&pool, id, moi, "membre", None).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id })), error: None }))
}

async fn lire_groupe(pool: &PgPool, id: Uuid, moi: Option<Uuid>) -> Result<Groupe, ApiErreur> {
    let g: Option<Groupe> = sqlx::query_as(&format!("{GROUPE} AND g.id = $2")).bind(moi).bind(id).fetch_optional(pool).await?;
    g.ok_or_else(|| ApiErreur::NonTrouve("Ce groupe n’existe plus.".into()))
}

/// Membre, ou rien : la même absence pour tout le monde.
async fn exiger_membre(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<Groupe, ApiErreur> {
    let g = lire_groupe(pool, id, Some(moi)).await?;
    if g.mon_etat.as_deref() != Some("membre") {
        return Err(ApiErreur::AccesInterdit("Rejoignez le groupe pour lire la discussion.".into()));
    }
    Ok(g)
}

#[derive(Serialize, sqlx::FromRow)]
struct Membre {
    prenom: String,
    photo_url: Option<String>,
    /// Pays où la personne vit : le groupe seul le voit.
    pays: Option<String>,
    pays_nom: Option<String>,
    moi: bool,
}

/// GET /api/retrouve-amis/groupes/{id} : l'enseigne pour tous, les membres pour les membres.
pub async fn detail_groupe(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req).ok();
    let groupe = lire_groupe(&pool, path.into_inner(), moi).await?;
    let dedans = groupe.mon_etat.as_deref() == Some("membre");
    let membres: Vec<Membre> = if dedans {
        sqlx::query_as(
            "SELECT u.prenom, u.photo_url, lower(p.code_iso2) AS pays, p.nom AS pays_nom, u.id = $2 AS moi
               FROM retrouve_amis.groupe_membre m JOIN iam.utilisateur u ON u.id = m.membre_id AND u.deleted_at IS NULL
               LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
              WHERE m.groupe_id = $1 AND m.etat = 'membre' ORDER BY m.created_at LIMIT 300",
        )
        .bind(groupe.id)
        .bind(moi)
        .fetch_all(pool.get_ref())
        .await?
    } else {
        vec![]
    };
    Ok(ok(serde_json::json!({ "groupe": groupe, "membres": membres })))
}

/// POST /api/retrouve-amis/groupes/{id}/rejoindre
pub async fn rejoindre(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let g = lire_groupe(&pool, id, Some(moi)).await?;
    let createur: Option<Uuid> = sqlx::query_scalar("SELECT createur_id FROM retrouve_amis.groupe WHERE id = $1").bind(id).fetch_one(pool.get_ref()).await?;
    if let Some(c) = createur
        && bloques(&pool, moi, c).await?
    {
        return Err(ApiErreur::NonTrouve("Ce groupe n’existe plus.".into()));
    }
    let etat = match (g.mon_etat.as_deref(), g.entree.as_str()) {
        (Some("membre"), _) | (Some("invite"), _) => "membre",
        // Déjà demandé, ou refusé : la réponse est la même, le refus ne se dit pas.
        (Some(_), _) => return Ok(ok(serde_json::json!({ "id": id, "etat": "demande" }))),
        (None, "accord") => "demande",
        (None, _) if passe_ici(&mes_lieux(&pool, moi).await?, &g.ville, &g.pays_code) => "membre",
        _ => return refus("Ajoutez d’abord ce lieu à votre route : le groupe s’ouvrira."),
    };
    entrer(&pool, id, moi, etat, None).await?;
    if etat == "demande" && let Some(c) = createur {
        notification::creer_notification_de(&pool, c, moi, "afroconnect.groupe", &format!("Une personne demande à entrer dans « {} »", g.nom), Some("/retrouve-amis/liens")).await;
    }
    Ok(ok(serde_json::json!({ "id": id, "etat": etat })))
}

/// POST /api/retrouve-amis/groupes/{id}/quitter : personne n'est prévenu. Refuse aussi une invitation.
pub async fn quitter(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    sqlx::query("DELETE FROM retrouve_amis.groupe_membre WHERE groupe_id = $1 AND membre_id = $2 AND etat <> 'refuse'").bind(path.into_inner()).bind(moi).execute(pool.get_ref()).await?;
    Ok(ok(serde_json::json!({ "etat": null })))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct EnAttente {
    /// invitation : on m'invite. demande : on veut entrer dans mon groupe.
    genre: String,
    groupe_id: Uuid,
    groupe: String,
    type_lieu: String,
    membre_id: Option<Uuid>,
    prenom: Option<String>,
    photo_url: Option<String>,
    created_at: DateTime<Utc>,
}

pub(super) async fn en_attente(pool: &PgPool, moi: Uuid) -> Result<Vec<EnAttente>, ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT CASE WHEN m.membre_id = $1 THEN 'invitation' ELSE 'demande' END AS genre, g.id AS groupe_id, g.nom AS groupe, g.type_lieu,
                u.id AS membre_id, u.prenom, u.photo_url, m.created_at
           FROM retrouve_amis.groupe_membre m JOIN retrouve_amis.groupe g ON g.id = m.groupe_id AND g.ferme_at IS NULL
           LEFT JOIN iam.utilisateur u ON u.id = CASE WHEN m.membre_id = $1 THEN m.invite_par ELSE m.membre_id END AND u.deleted_at IS NULL
          WHERE (m.membre_id = $1 AND m.etat = 'invite') OR (g.createur_id = $1 AND m.etat = 'demande')
          ORDER BY m.created_at DESC LIMIT 100",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?)
}

#[derive(Deserialize)]
pub struct Decision {
    membre_id: Uuid,
    accepter: bool,
}

/// POST /api/retrouve-amis/groupes/{id}/decider : le créateur seul.
pub async fn decider(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>, body: web::Json<Decision>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let nom: Option<String> = sqlx::query_scalar(
        "UPDATE retrouve_amis.groupe_membre m SET etat = CASE WHEN $4 THEN 'membre' ELSE 'refuse' END, lu_at = NOW()
           FROM retrouve_amis.groupe g WHERE g.id = m.groupe_id AND g.id = $1 AND g.createur_id = $2 AND m.membre_id = $3 AND m.etat = 'demande' RETURNING g.nom",
    )
    .bind(id)
    .bind(moi)
    .bind(body.membre_id)
    .bind(body.accepter)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some(nom) = nom else { return Err(ApiErreur::NonTrouve("Cette demande n’attend plus de réponse.".into())) };
    if body.accepter {
        notification::creer_notification(&pool, body.membre_id, "afroconnect.groupe", &format!("Vous êtes entré dans « {nom} »"), Some(&format!("/retrouve-amis/groupes/{id}"))).await;
    }
    Ok(ok(serde_json::json!({ "acceptee": body.accepter })))
}

/// Un ami, ou une personne croisée désignée par sa clé.
#[derive(Deserialize)]
pub struct Inviter {
    ami_id: Option<Uuid>,
    cle: Option<String>,
}

/// POST /api/retrouve-amis/groupes/{id}/inviter
pub async fn inviter(req: HttpRequest, pool: web::Data<PgPool>, jwt: web::Data<JwtConfig>, path: web::Path<Uuid>, body: web::Json<Inviter>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let g = exiger_membre(&pool, path.into_inner(), moi).await?;
    let autre = match (body.ami_id, &body.cle) {
        (Some(ami), _) => {
            let amis: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM social.amitie WHERE utilisateur_a_id = LEAST($1, $2) AND utilisateur_b_id = GREATEST($1, $2))").bind(moi).bind(ami).fetch_one(pool.get_ref()).await?;
            if !amis || bloques(&pool, moi, ami).await? {
                return Err(ApiErreur::AccesInterdit("Choisissez une personne de vos amis.".into()));
            }
            ami
        }
        (None, Some(cle)) => super::route::retrouver(&pool, &jwt.secret, moi, cle).await?,
        _ => return refus("Choisissez une personne."),
    };
    let du_jour: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.groupe_membre WHERE invite_par = $1 AND created_at > NOW() - INTERVAL '1 day'").bind(moi).fetch_one(pool.get_ref()).await?;
    if du_jour >= 20 {
        return Err(ApiErreur::LimiteAtteinte("Vous avez invité vingt personnes aujourd’hui. Revenez demain.".into()));
    }
    let neuf = sqlx::query("INSERT INTO retrouve_amis.groupe_membre (groupe_id, membre_id, etat, invite_par) VALUES ($1, $2, 'invite', $3) ON CONFLICT DO NOTHING")
        .bind(g.id)
        .bind(autre)
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if neuf == 1 {
        notification::creer_notification_de(&pool, autre, moi, "afroconnect.groupe", &format!("Vous êtes invité dans « {} »", g.nom), Some("/retrouve-amis/liens")).await;
    }
    Ok(ok(serde_json::json!({ "invitee": true })))
}

#[derive(Serialize, sqlx::FromRow)]
struct Message {
    id: Uuid,
    prenom: String,
    photo_url: Option<String>,
    contenu: String,
    a_moi: bool,
    created_at: DateTime<Utc>,
}

/// GET /api/retrouve-amis/groupes/{id}/messages : les cent derniers. Les membres seuls.
pub async fn lire_messages(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    exiger_membre(&pool, id, moi).await?;
    let mut l: Vec<Message> = sqlx::query_as(
        "SELECT t.id, u.prenom, u.photo_url, t.contenu, t.auteur_id = $2 AS a_moi, t.created_at
           FROM retrouve_amis.groupe_message t JOIN iam.utilisateur u ON u.id = t.auteur_id
          WHERE t.groupe_id = $1 AND t.masque_at IS NULL
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $2 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $2))
          ORDER BY t.created_at DESC LIMIT 100",
    )
    .bind(id)
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    l.reverse();
    sqlx::query("UPDATE retrouve_amis.groupe_membre SET lu_at = NOW() WHERE groupe_id = $1 AND membre_id = $2").bind(id).bind(moi).execute(pool.get_ref()).await?;
    Ok(ok(l))
}

#[derive(Deserialize)]
pub struct SaisieMessage {
    contenu: String,
}

/// POST /api/retrouve-amis/groupes/{id}/messages
pub async fn ecrire_message(req: HttpRequest, pool: web::Data<PgPool>, sse: web::Data<RegistreSse>, path: web::Path<Uuid>, body: web::Json<SaisieMessage>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    exiger_membre(&pool, id, moi).await?;
    let Some(contenu) = regles::propre(Some(body.contenu.clone()), 300) else { return refus("Écrivez votre message.") };
    if regles::porte_des_coordonnees(&contenu) {
        return refus("Gardez numéros, adresses et liens pour une conversation à deux.");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.groupe_message WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '1 hour'").bind(moi).fetch_one(pool.get_ref()).await?;
    if n >= MESSAGES_PAR_HEURE {
        return Err(ApiErreur::LimiteAtteinte("Soufflez un peu : vous pourrez écrire de nouveau dans l’heure.".into()));
    }
    sqlx::query("INSERT INTO retrouve_amis.groupe_message (groupe_id, auteur_id, contenu) VALUES ($1, $2, $3)").bind(id).bind(moi).bind(&contenu).execute(pool.get_ref()).await?;
    let membres: Vec<Uuid> = sqlx::query_scalar("SELECT membre_id FROM retrouve_amis.groupe_membre WHERE groupe_id = $1 AND etat = 'membre' AND membre_id <> $2").bind(id).bind(moi).fetch_all(pool.get_ref()).await?;
    // Le flux dit seulement « du nouveau ici » : chacun relit par la route contrôlée.
    let evt = serde_json::json!({ "type": "groupe_afroconnect", "groupe_id": id });
    for m in membres {
        sse.publier(m, &evt);
    }
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "envoye": true })), error: None }))
}

/// DELETE /api/retrouve-amis/groupes/messages/{id} : le sien.
pub async fn retirer_message(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    sqlx::query("DELETE FROM retrouve_amis.groupe_message WHERE id = $1 AND auteur_id = $2").bind(path.into_inner()).bind(moi).execute(pool.get_ref()).await?;
    Ok(ok(serde_json::json!({ "retire": true })))
}

/// POST /api/retrouve-amis/groupes/messages/{id}/signaler : trois signalements le masquent.
pub async fn signaler_message(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let groupe: Uuid = sqlx::query_scalar("SELECT groupe_id FROM retrouve_amis.groupe_message WHERE id = $1").bind(id).fetch_optional(pool.get_ref()).await?.ok_or_else(|| ApiErreur::NonTrouve("Message introuvable.".into()))?;
    exiger_membre(&pool, groupe, moi).await?;
    sqlx::query("INSERT INTO retrouve_amis.groupe_signalement (message_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING").bind(id).bind(moi).execute(pool.get_ref()).await?;
    sqlx::query("UPDATE retrouve_amis.groupe_message SET masque_at = NOW() WHERE id = $1 AND masque_at IS NULL AND (SELECT COUNT(*) FROM retrouve_amis.groupe_signalement WHERE message_id = $1) >= $2").bind(id).bind(SIGNALEMENTS_POUR_MASQUER).execute(pool.get_ref()).await?;
    Ok(ok(serde_json::json!({ "signale": true })))
}
