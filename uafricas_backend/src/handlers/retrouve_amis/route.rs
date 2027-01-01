//! Ma route, les personnes croisées, les accords et « Vos données ».
//! Rien ne se croise sans l'accord des DEUX membres, relu à chaque demande.

use std::collections::HashMap;

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::errors::ApiErreur;
use crate::services::afroconnect::{self as regles, Etape, Repere};
use crate::services::messagerie_sse::RegistreSse;
use crate::ApiResponse;

use super::avis_public::refus;
use super::commun::*;

/// Version du texte des accords : à changer avec lui.
pub const VERSION_ACCORDS: &str = "2027-01-01";
pub const ACCORDS: [&str; 5] = ["croisement", "amis", "origine", "suggestions", "messages"];
const ETAPES_MAX: i64 = 60;

fn ok<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

pub(super) async fn noter_accord(pool: &PgPool, moi: Uuid, genre: &str, oui: bool) -> Result<(), ApiErreur> {
    sqlx::query(
        "INSERT INTO retrouve_amis.accord (membre_id, type, oui, version)
         SELECT $1, $2, $3, $4 WHERE retrouve_amis.accord_donne($1, $2) IS DISTINCT FROM $3
             OR NOT EXISTS (SELECT 1 FROM retrouve_amis.accord WHERE membre_id = $1 AND type = $2)",
    )
    .bind(moi)
    .bind(genre)
    .bind(oui)
    .bind(VERSION_ACCORDS)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Serialize, sqlx::FromRow)]
struct MonEtape {
    id: Uuid,
    #[serde(rename = "type")]
    type_entree: String,
    nom: String,
    ville: Option<String>,
    pays: Option<String>,
    pays_nom: Option<String>,
    annee_debut: Option<i32>,
    annee_fin: Option<i32>,
    cache: bool,
}

#[derive(Serialize, sqlx::FromRow)]
struct Accords {
    croisement: bool,
    amis: bool,
    origine: bool,
    suggestions: bool,
    messages: bool,
}

#[derive(Serialize)]
struct Route {
    etapes: Vec<MonEtape>,
    accords: Accords,
    en_pause: bool,
}

async fn mes_accords(pool: &PgPool, moi: Uuid) -> Result<Accords, ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT retrouve_amis.accord_donne($1, 'croisement') AS croisement, retrouve_amis.accord_donne($1, 'amis') AS amis, retrouve_amis.accord_donne($1, 'origine') AS origine,
                retrouve_amis.accord_donne($1, 'suggestions') AS suggestions, retrouve_amis.accord_donne($1, 'messages') AS messages",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?)
}

async fn mes_etapes(pool: &PgPool, moi: Uuid) -> Result<Vec<MonEtape>, ApiErreur> {
    Ok(sqlx::query_as(
        "SELECT r.id, r.type_entree::text AS type_entree, r.nom, r.ville, lower(p.code_iso2) AS pays, p.nom AS pays_nom,
                r.periode_debut AS annee_debut, r.periode_fin AS annee_fin, r.cache
           FROM retrouve_amis.parcours_trouvable r LEFT JOIN shared.pays p ON p.id = r.pays_id
          WHERE r.utilisateur_id = $1 ORDER BY r.periode_debut NULLS LAST, r.created_at",
    )
    .bind(moi)
    .fetch_all(pool)
    .await?)
}

/// GET /api/retrouve-amis/route
pub async fn ma_route(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let en_pause: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM retrouve_amis.avis_recherche WHERE auteur_id = $1 AND pause_at IS NOT NULL AND deleted_at IS NULL)")
        .bind(moi)
        .fetch_one(pool.get_ref())
        .await?;
    Ok(ok(Route { etapes: mes_etapes(&pool, moi).await?, accords: mes_accords(&pool, moi).await?, en_pause }))
}

#[derive(Deserialize)]
pub struct SaisieEtape {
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
    #[serde(default)]
    cache: bool,
    /// L'accord donné au moment utile : « Me proposer ceux qui étaient aux mêmes endroits ».
    accord: Option<bool>,
}

struct EtapePropre {
    genre: &'static str,
    nom: String,
    ville: Option<String>,
    pays: Option<Uuid>,
    debut: Option<i32>,
    fin: Option<i32>,
}

async fn controler(pool: &PgPool, s: &SaisieEtape) -> Result<EtapePropre, ApiErreur> {
    let Some(genre) = regles::ETAPES.into_iter().find(|g| *g == s.genre) else { return refus("Choisissez une étape.") };
    let nom = regles::propre(Some(s.nom.clone()), 80);
    let ville = regles::propre(Some(s.ville.clone()), 60);
    if ["loisir", "evenement"].contains(&genre) && nom.is_none() {
        return refus(if genre == "loisir" { "Indiquez votre loisir." } else { "Donnez le nom de l’événement." });
    }
    if [&nom, &ville].into_iter().flatten().any(|t| regles::porte_des_coordonnees(t)) {
        return refus("Gardez numéros, adresses et liens pour une conversation à deux.");
    }
    // « Je m'en souviens » : un grand jour, sans lieu. Personne n'y prétend avoir été.
    let souvenir = genre == "evenement" && ville.is_none() && s.pays.trim().is_empty();
    if ville.is_none() && genre != "ville_residence" && !souvenir {
        return refus("Donnez une ville ou un village.");
    }
    let pays: Option<Uuid> = sqlx::query_scalar("SELECT id FROM shared.pays WHERE code_iso2 = upper(btrim($1)) AND actif")
        .bind(&s.pays)
        .fetch_optional(pool)
        .await?;
    if pays.is_none() && !souvenir {
        return refus("Choisissez le pays.");
    }
    let (debut, fin) = if genre == "evenement" { (s.annee_debut, s.annee_debut) } else if genre == "origine" { (None, None) } else { (s.annee_debut, s.annee_fin) };
    if [debut, fin].into_iter().flatten().any(|a| !(1920..=Utc::now().year()).contains(&a)) {
        return refus("Écrivez l’année sur quatre chiffres.");
    }
    if genre == "evenement" && debut.is_none() {
        return refus("Indiquez l’année de l’événement.");
    }
    if let (Some(d), Some(f)) = (debut, fin)
        && f < d
    {
        return refus("Le départ est noté avant l’arrivée. Vérifiez les deux années.");
    }
    Ok(EtapePropre { genre, nom: nom.or_else(|| ville.clone()).unwrap_or_default(), ville, pays, debut, fin })
}

/// POST /api/retrouve-amis/route/etapes
pub async fn ajouter_etape(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<SaisieEtape>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let e = controler(&pool, &body).await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM retrouve_amis.parcours_trouvable WHERE utilisateur_id = $1")
        .bind(moi)
        .fetch_one(pool.get_ref())
        .await?;
    if n >= ETAPES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Votre route est complète.".into()));
    }
    if let Some(oui) = body.accord {
        noter_accord(&pool, moi, if e.genre == "origine" { "origine" } else { "croisement" }, oui).await?;
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO retrouve_amis.parcours_trouvable (utilisateur_id, type_entree, nom, ville, pays_id, periode_debut, periode_fin, cache)
         VALUES ($1, $2::retrouve_amis.type_parcours, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(moi)
    .bind(e.genre)
    .bind(&e.nom)
    .bind(&e.ville)
    .bind(e.pays)
    .bind(e.debut)
    .bind(e.fin)
    .bind(body.cache)
    .fetch_one(pool.get_ref())
    .await?;
    super::liens::signaler_etape(&pool, moi, id).await?;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(serde_json::json!({ "id": id })), error: None }))
}

/// PUT /api/retrouve-amis/route/etapes/{id}
pub async fn modifier_etape(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>, body: web::Json<SaisieEtape>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let id = path.into_inner();
    let e = controler(&pool, &body).await?;
    if let Some(oui) = body.accord {
        noter_accord(&pool, moi, if e.genre == "origine" { "origine" } else { "croisement" }, oui).await?;
    }
    let n = sqlx::query(
        "UPDATE retrouve_amis.parcours_trouvable SET type_entree = $3::retrouve_amis.type_parcours, nom = $4, ville = $5, pays_id = $6,
                periode_debut = $7, periode_fin = $8, cache = $9, updated_at = NOW() WHERE id = $1 AND utilisateur_id = $2",
    )
    .bind(id)
    .bind(moi)
    .bind(e.genre)
    .bind(&e.nom)
    .bind(&e.ville)
    .bind(e.pays)
    .bind(e.debut)
    .bind(e.fin)
    .bind(body.cache)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Étape introuvable.".into()));
    }
    Ok(ok(serde_json::json!({ "id": id })))
}

/// DELETE /api/retrouve-amis/route/etapes/{id}
pub async fn retirer_etape(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    sqlx::query("DELETE FROM retrouve_amis.parcours_trouvable WHERE id = $1 AND utilisateur_id = $2")
        .bind(path.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "retiree": true })))
}

#[derive(Deserialize)]
pub struct SaisieAccord {
    #[serde(rename = "type")]
    genre: String,
    oui: bool,
}

/// PUT /api/retrouve-amis/accords
pub async fn donner_accord(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<SaisieAccord>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    if !ACCORDS.contains(&body.genre.as_str()) {
        return refus("Accord inconnu.");
    }
    noter_accord(&pool, moi, &body.genre, body.oui).await?;
    Ok(ok(mes_accords(&pool, moi).await?))
}

// ── Les personnes croisées ─────────────────────────────────────────────────

#[derive(Serialize)]
struct Croisee {
    /// Propre à qui la lit : ne désigne le membre pour personne d'autre.
    cle: String,
    prenom: String,
    photo_url: Option<String>,
    niveau: u8,
    /// Vide quand seuls des amis relient les deux membres.
    reperes: Vec<Repere>,
    /// Le nombre seul, et si les deux membres l'acceptent ; jamais leurs noms.
    amis_communs: i64,
    /// ami, envoyee, recue ou rien.
    relation: Option<String>,
    /// Le membre lui-même, une fois ami.
    ami_id: Option<Uuid>,
}

#[derive(sqlx::FromRow)]
struct Candidat {
    id: Uuid,
    prenom: String,
    photo_url: Option<String>,
    relation: Option<String>,
    amis: i64,
}

/// Une étape visible des croisements : pas cachée, et l'accord de son membre.
const ETAPE_OUVERTE: &str = "NOT r.cache AND retrouve_amis.accord_donne(r.utilisateur_id, 'croisement')
    AND (r.type_entree <> 'origine' OR retrouve_amis.accord_donne(r.utilisateur_id, 'origine'))";

async fn croisees(pool: &PgPool, moi: Uuid) -> Result<Vec<(Candidat, Vec<Repere>, u8)>, ApiErreur> {
    let lire = |ids: Vec<Uuid>| async move {
        sqlx::query_as::<_, Etape>(&format!(
            "SELECT r.utilisateur_id, r.type_entree::text AS type_entree, r.nom, r.ville, p.code_iso2 AS pays, r.periode_debut AS debut, r.periode_fin AS fin
               FROM retrouve_amis.parcours_trouvable r LEFT JOIN shared.pays p ON p.id = r.pays_id
              WHERE r.utilisateur_id = ANY($1) AND {ETAPE_OUVERTE}"
        ))
        .bind(ids)
        .fetch_all(pool)
        .await
    };
    let miennes = lire(vec![moi]).await?;
    let candidats: Vec<Candidat> = sqlx::query_as(&format!(
        "WITH lien AS (
             SELECT utilisateur_a_id AS de, utilisateur_b_id AS vers FROM social.amitie
             UNION ALL SELECT utilisateur_b_id, utilisateur_a_id FROM social.amitie),
         commun AS (
             SELECT y.vers AS id, count(DISTINCT x.vers) AS n
               FROM lien x JOIN lien y ON y.de = x.vers AND y.vers <> $1
               JOIN iam.utilisateur a ON a.id = x.vers AND a.etat::text = 'actif' AND a.deleted_at IS NULL
              WHERE x.de = $1 AND retrouve_amis.accord_donne($1, 'amis') GROUP BY y.vers)
         SELECT u.id, u.prenom, u.photo_url, COALESCE(c.n, 0) AS amis,
                CASE WHEN EXISTS(SELECT 1 FROM social.amitie m WHERE m.utilisateur_a_id = LEAST($1, u.id) AND m.utilisateur_b_id = GREATEST($1, u.id)) THEN 'ami'
                     WHEN EXISTS(SELECT 1 FROM social.demande_amitie d WHERE d.demandeur_id = $1 AND d.destinataire_id = u.id AND d.statut IN ('en_attente', 'refusee') AND d.deleted_at IS NULL) THEN 'envoyee'
                     WHEN EXISTS(SELECT 1 FROM social.demande_amitie d WHERE d.demandeur_id = u.id AND d.destinataire_id = $1 AND d.statut = 'en_attente' AND d.deleted_at IS NULL) THEN 'recue'
                END AS relation
           FROM iam.utilisateur u
           LEFT JOIN commun c ON c.id = u.id AND retrouve_amis.accord_donne(u.id, 'amis')
          WHERE u.id <> $1 AND u.etat::text = 'actif' AND u.deleted_at IS NULL
            AND (u.id IN (
                SELECT r.utilisateur_id FROM retrouve_amis.parcours_trouvable r
                  JOIN retrouve_amis.parcours_trouvable x ON x.utilisateur_id = $1 AND NOT x.cache
                   AND ((x.pays_id = r.pays_id AND unaccent(lower(btrim(x.ville))) = unaccent(lower(btrim(r.ville))))
                        OR (x.type_entree = r.type_entree AND x.type_entree IN ('loisir', 'evenement')))
                 WHERE {ETAPE_OUVERTE}) OR c.n >= {})
            AND NOT EXISTS (SELECT 1 FROM retrouve_amis.croisement_ecarte e WHERE e.membre_id = $1 AND e.autre_id = u.id)
            AND NOT EXISTS (SELECT 1 FROM retrouve_amis.blacklist l WHERE l.utilisateur_a_id = LEAST($1, u.id) AND l.utilisateur_b_id = GREATEST($1, u.id))
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id) OR (b.bloqueur_id = u.id AND b.bloque_id = $1))
          LIMIT 500",
        regles::AMIS_SEULS
    ))
    .bind(moi)
    .fetch_all(pool)
    .await?;
    let mut leurs: HashMap<Uuid, Vec<Etape>> = HashMap::new();
    for e in lire(candidats.iter().map(|c| c.id).collect()).await? {
        leurs.entry(e.utilisateur_id).or_default().push(e);
    }
    let an = Utc::now().year();
    let mut liste: Vec<(Candidat, Vec<Repere>, u8)> = candidats
        .into_iter()
        .filter_map(|c| {
            let (r, n) = regles::reperes(&miennes, leurs.get(&c.id).map_or(&[][..], Vec::as_slice), c.amis, an);
            // Sans lieu commun, un ami déjà accepté n'apprend rien.
            (!r.is_empty() || (c.amis >= regles::AMIS_SEULS && c.relation.as_deref() != Some("ami"))).then_some((c, r, n))
        })
        .collect();
    liste.sort_by_key(|(c, r, n)| std::cmp::Reverse((*n, r.iter().map(|r| r.points).sum::<i32>(), c.amis)));
    Ok(liste)
}

/// GET /api/retrouve-amis/route/croisees
pub async fn lister_croisees(req: HttpRequest, pool: web::Data<PgPool>, jwt: web::Data<JwtConfig>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let liste: Vec<Croisee> = croisees(&pool, moi)
        .await?
        .into_iter()
        .take(200)
        .map(|(c, reperes, niveau)| Croisee {
            cle: regles::cle_croisee(&jwt.secret, moi, c.id),
            ami_id: (c.relation.as_deref() == Some("ami")).then_some(c.id),
            prenom: c.prenom,
            photo_url: c.photo_url,
            niveau,
            reperes,
            amis_communs: c.amis,
            relation: c.relation,
        })
        .collect();
    Ok(ok(liste))
}

/// La personne derrière une clé, si elle est toujours croisée.
pub(super) async fn retrouver(pool: &PgPool, secret: &str, moi: Uuid, cle: &str) -> Result<Uuid, ApiErreur> {
    croisees(pool, moi)
        .await?
        .into_iter()
        .map(|(c, _, _)| c.id)
        .find(|id| regles::cle_croisee(secret, moi, *id) == cle)
        .ok_or_else(|| ApiErreur::NonTrouve("Cette personne ne figure plus sur votre route.".into()))
}

/// POST /api/retrouve-amis/route/croisees/{cle}/bonjour : une demande d'amitié
/// du site, avec toutes ses règles. L'autre décide ; un refus ne s'annonce pas.
pub async fn dire_bonjour(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    jwt: web::Data<JwtConfig>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let autre = retrouver(&pool, &jwt.secret, moi, &path).await?;
    crate::handlers::amitie::demander(pool, sse, req, moi, autre).await
}

/// POST /api/retrouve-amis/route/croisees/{cle}/ecarter
pub async fn ecarter(req: HttpRequest, pool: web::Data<PgPool>, jwt: web::Data<JwtConfig>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let autre = retrouver(&pool, &jwt.secret, moi, &path).await?;
    sqlx::query("INSERT INTO retrouve_amis.croisement_ecarte (membre_id, autre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(moi)
        .bind(autre)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "ecartee": true })))
}

// ── Vos données ────────────────────────────────────────────────────────────

#[derive(Serialize, sqlx::FromRow)]
struct AccordDate {
    #[serde(rename = "type")]
    genre: String,
    oui: bool,
    version: String,
    le: DateTime<Utc>,
}

/// GET /api/retrouve-amis/donnees : tout ce que le membre a enregistré, lisible.
pub async fn mes_donnees(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let accords: Vec<AccordDate> = sqlx::query_as("SELECT type AS genre, oui, version, created_at AS le FROM retrouve_amis.accord WHERE membre_id = $1 ORDER BY id")
        .bind(moi)
        .fetch_all(pool.get_ref())
        .await?;
    // Tout le reste en un seul document : la question y est, jamais sa réponse.
    let reste: serde_json::Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'avis', COALESCE((SELECT jsonb_agg(jsonb_build_object('nature', nature, 'titre', titre, 'prenom', prenom_recherche, 'nom', nom_recherche, 'surnom', surnom,
                        'lieu', localite_rencontre, 'ville', ville, 'annee_debut', periode_debut, 'annee_fin', periode_fin, 'mots', description,
                        'question', question, 'etat', etat, 'publie_le', created_at) ORDER BY created_at)
                     FROM retrouve_amis.avis_recherche WHERE auteur_id = $1 AND deleted_at IS NULL), '[]'),
            'pistes_envoyees', COALESCE((SELECT jsonb_agg(jsonb_build_object('type', type_reponse, 'message', message, 'le', created_at)) FROM retrouve_amis.reponse_publique WHERE repondeur_id = $1), '[]'),
            'groupes', COALESCE((SELECT jsonb_agg(g.nom) FROM retrouve_amis.groupe_membre m JOIN retrouve_amis.groupe g ON g.id = m.groupe_id WHERE m.membre_id = $1 AND m.etat = 'membre'), '[]'),
            'messages_de_groupe', COALESCE((SELECT jsonb_agg(jsonb_build_object('texte', contenu, 'le', created_at) ORDER BY created_at) FROM retrouve_amis.groupe_message WHERE auteur_id = $1), '[]'),
            'alertes', COALESCE((SELECT jsonb_agg(jsonb_build_object('genre', genre, 'mots', mots, 'pays', pays_code, 'lien', lien)) FROM retrouve_amis.alerte WHERE membre_id = $1), '[]'),
            'souvenirs', COALESCE((SELECT jsonb_agg(jsonb_build_object('texte', texte, 'decennie', decennie)) FROM retrouve_amis.baobab_souvenir WHERE membre_id = $1), '[]'),
            'promesses', COALESCE((SELECT jsonb_agg(jsonb_build_object('geste', geste, 'le', created_at)) FROM retrouve_amis.promesse WHERE membre_id = $1), '[]'),
            'surnom', (SELECT surnom_trouvable FROM iam.utilisateur WHERE id = $1),
            'retrouvable', (SELECT est_trouvable FROM iam.utilisateur WHERE id = $1))",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({ "route": mes_etapes(&pool, moi).await?, "accords": accords, "reste": reste })))
}

#[derive(Deserialize)]
pub struct Pause {
    pause: bool,
}

/// PUT /api/retrouve-amis/donnees/pause : lieux privés, avis en attente, accords retirés.
/// La reprise remet les avis en ligne ; les accords, eux, se redonnent un à un.
pub async fn mettre_en_pause(req: HttpRequest, pool: web::Data<PgPool>, body: web::Json<Pause>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    if body.pause {
        for a in ACCORDS {
            noter_accord(&pool, moi, a, false).await?;
        }
        sqlx::query("UPDATE iam.utilisateur SET est_trouvable = FALSE WHERE id = $1").bind(moi).execute(pool.get_ref()).await?;
    }
    sqlx::query("UPDATE retrouve_amis.avis_recherche SET pause_at = CASE WHEN $2 THEN NOW() END WHERE auteur_id = $1 AND deleted_at IS NULL")
        .bind(moi)
        .bind(body.pause)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "en_pause": body.pause })))
}

/// DELETE /api/retrouve-amis/donnees : effacement réel, fichiers compris. Les
/// refus passés restent : ils protègent l'autre personne autant que celle-ci.
pub async fn tout_effacer(req: HttpRequest, pool: web::Data<PgPool>, upload_dir: web::Data<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let photos: Vec<(Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT photo_url, photo_floue_url, photo_moi_url FROM retrouve_amis.avis_recherche WHERE auteur_id = $1")
            .bind(moi)
            .fetch_all(pool.get_ref())
            .await?;
    let mut tx = pool.begin().await?;
    for sql in [
        "UPDATE retrouve_amis.blacklist SET correspondance_id = NULL WHERE utilisateur_a_id = $1 OR utilisateur_b_id = $1",
        "DELETE FROM retrouve_amis.notification_retrouve WHERE utilisateur_id = $1",
        "DELETE FROM retrouve_amis.reponse_publique WHERE repondeur_id = $1",
        "DELETE FROM retrouve_amis.correspondance WHERE cible_utilisateur_id = $1",
        "DELETE FROM retrouve_amis.avis_recherche WHERE auteur_id = $1",
        "DELETE FROM retrouve_amis.parcours_trouvable WHERE utilisateur_id = $1",
        "DELETE FROM retrouve_amis.avis_tag WHERE membre_id = $1 OR ami_id = $1",
        "DELETE FROM retrouve_amis.avis_suivi WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.alerte WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.signal WHERE membre_id = $1 OR autre_id = $1",
        "DELETE FROM retrouve_amis.reglage WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.groupe_message WHERE auteur_id = $1",
        "DELETE FROM retrouve_amis.groupe_membre WHERE membre_id = $1",
        "UPDATE retrouve_amis.groupe SET createur_id = NULL, entree = 'route' WHERE createur_id = $1",
        "DELETE FROM retrouve_amis.baobab_souvenir WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.baobab_moi_aussi WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.baobab_garde WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.promesse WHERE membre_id = $1",
        "DELETE FROM retrouve_amis.croisement_ecarte WHERE membre_id = $1 OR autre_id = $1",
        "DELETE FROM retrouve_amis.accord WHERE membre_id = $1",
        "UPDATE iam.utilisateur SET est_trouvable = FALSE, surnom_trouvable = NULL WHERE id = $1",
    ] {
        sqlx::query(sql).bind(moi).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    for url in photos.into_iter().flat_map(|(a, b, c)| [a, b, c]).flatten() {
        // Seuls nos fichiers, par leur nom : jamais un chemin venu de la base tel quel.
        if let Some(nom) = url.strip_prefix("/uploads/retrouve-amis/").filter(|n| !n.contains(['/', '\\'])) {
            let _ = tokio::fs::remove_file(std::path::Path::new(upload_dir.get_ref()).join("retrouve-amis").join(nom)).await;
        }
    }
    Ok(ok(serde_json::json!({ "efface": true })))
}

// ── « Lequel offrirez-vous à votre tour ? » ────────────────────────────────

/// GET /api/retrouve-amis/promesses
pub async fn mes_promesses(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    let l: Vec<String> = sqlx::query_scalar("SELECT geste FROM retrouve_amis.promesse WHERE membre_id = $1").bind(moi).fetch_all(pool.get_ref()).await?;
    Ok(ok(l))
}

/// PUT|DELETE /api/retrouve-amis/promesses/{geste}
pub async fn promettre(req: HttpRequest, pool: web::Data<PgPool>, path: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(&pool, &req).await?;
    if !["repas", "billet", "ecole", "mots"].contains(&path.as_str()) {
        return refus("Geste inconnu.");
    }
    let sql = if req.method() == actix_web::http::Method::PUT {
        "INSERT INTO retrouve_amis.promesse (membre_id, geste) VALUES ($1, $2) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM retrouve_amis.promesse WHERE membre_id = $1 AND geste = $2"
    };
    sqlx::query(sql).bind(moi).bind(path.as_str()).execute(pool.get_ref()).await?;
    mes_promesses(req, pool).await
}
