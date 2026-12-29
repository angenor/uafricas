//! Librafrica, étape 13 (migration 116) : l'auteur répond à qui cherche son
//! texte, et les mercis.
//!
//! Une réponse privée n'est lisible que de deux personnes : celle qui a demandé
//! et l'auteur. La fonction SQL `librafrica_reponse_ouverte` est la seule règle,
//! relue à chaque demande ; l'adresse du fichier, seule, n'ouvre rien : il faut
//! le jeton d'un des deux. Pour tout autre, la réponse n'existe pas.

use actix_multipart::Multipart;
use actix_web::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::membre_actif;
use crate::handlers::librafrica_acces::{copie_pour, Appareil, NOM, REF};
use crate::handlers::librafrica_depot::{borne, invalide, ok, PAGE};
use crate::handlers::librafrica_lecture::ouverte;
use crate::handlers::librafrica_usages::{en_ligne, pas_trop};
use crate::handlers::livres::{lire_octets, lire_texte};
use crate::models::notification::{creer_notification, creer_notification_de};
use crate::services::coffre::empreinte;
use crate::services::messagerie_directe::bloques;
use crate::services::{librafrica_acces, librafrica_depot as regle};

/// Sous la limite d'envoi générale du serveur web (50 Mo).
const FICHIER_MAX: usize = 45 * 1024 * 1024;
const VISAGES: [&str; 5] = ["merci", "bravo", "coeur", "idee", "utile"];

fn absente() -> ApiErreur {
    ApiErreur::NonTrouve("Cette réponse n’est pas là.".into())
}

/// Ce que l'auteur accepte, dans sa langue : gardé avec la réponse.
fn phrase_accord(langue: &str, copie: bool, jours: Option<i64>) -> String {
    if langue == "en" {
        let garder = if copie { " and keep a protected copy of it" } else { "" };
        let duree = jours.map_or("with no time limit".into(), |j| format!("for {j} days"));
        format!("I am the author. I allow this person, and no one else, to read this text{garder}, {duree}. I can withdraw at any time.")
    } else {
        let garder = if copie { " et en garde une copie protégée" } else { "" };
        let duree = jours.map_or("sans limite de durée".into(), |j| format!("pendant {j} jours"));
        format!("Je suis l’auteur. J’accepte que cette personne, et elle seule, lise ce texte{garder}, {duree}. Je peux reprendre mon accord à tout moment.")
    }
}

#[derive(Deserialize)]
struct Donnees {
    titre: String,
    #[serde(default)]
    copie: bool,
    /// 7, 30, ou rien : sans limite.
    jours: Option<i64>,
    #[serde(default)]
    accord: bool,
    #[serde(default)]
    langue: String,
}

/// `POST /api/librafrica/recherches/{id}/reponse` : « Je l'ai », en privé.
pub async fn repondre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, mut payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    // Avant de lire le moindre octet de l'envoi.
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (de, _) = a_qui(p, id, moi).await?;
    pas_trop(p, "librafrica_reponse", moi).await?;

    let (mut donnees, mut fichier) = (String::new(), None);
    while let Some(champ) = payload.next().await {
        let mut champ = champ.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
        let nom = champ.content_disposition().and_then(|c| c.get_name().map(str::to_string)).unwrap_or_default();
        match nom.as_str() {
            "donnees" => donnees = lire_texte(&mut champ).await?,
            "fichier" => fichier = Some(lire_octets(&mut champ, FICHIER_MAX, "Ce fichier dépasse 45 Mo.").await?),
            _ => return Err(invalide("Envoi illisible.")),
        }
    }
    let d: Donnees = serde_json::from_str(&donnees).map_err(|_| invalide("Envoi illisible."))?;
    let titre = borne(&d.titre, 300, "Ce titre est trop long.")?.ok_or_else(|| invalide("Il manque le titre."))?;
    if !matches!(d.jours, None | Some(7 | 30)) {
        return Err(invalide("Choisissez une durée."));
    }
    if !d.accord {
        return Err(invalide("Cochez votre accord. Seul l’auteur peut donner son texte."));
    }
    let octets = fichier.filter(|f: &Vec<u8>| !f.is_empty()).ok_or_else(|| invalide("Ajoutez votre fichier."))?;
    // Un Word ou un EPUB ne s'affiche pas dans la page : le lire, ce serait le garder.
    let format = regle::reconnaitre(&octets)
        .filter(|f| librafrica_acces::protegeable(Some(f.forme)))
        .ok_or_else(|| invalide("En privé, choisissez un PDF, une photo ou un son."))?;
    let signataire: String = sqlx::query_scalar(&format!("SELECT {NOM} FROM iam.utilisateur u WHERE u.id = $1")).bind(moi).fetch_one(p).await?;
    let accord = json!({
        "texte": phrase_accord(&d.langue, d.copie, d.jours), "nom": signataire, "signe_le": Utc::now(), "empreinte": empreinte(&octets),
    });
    let nom = web::block(move || regle::ranger(&octets, format))
        .await
        .map_err(|e| ApiErreur::Upload(format!("Écriture interrompue : {e}")))?
        .map_err(|e| {
            log::error!("Librafrica : réponse privée non rangée : {e}");
            invalide("Ce fichier ne se lit pas. Essayez-en un autre.")
        })?;
    let cree: Result<Option<Uuid>, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_reponse (recherche_id, membre_id, titre, fichier, fichier_mime, forme, copie, jusqu_au, accord, annonce_le)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW()) ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(id)
    .bind(moi)
    .bind(&titre)
    .bind(&nom)
    .bind(format.mime)
    .bind(format.forme)
    .bind(d.copie)
    .bind(d.jours.map(|j| Utc::now() + Duration::days(j)))
    .bind(&accord)
    .fetch_optional(p)
    .await;
    let reponse = match cree {
        Ok(Some(r)) => r,
        autre => {
            regle::effacer(&nom);
            autre?;
            return Err(deja());
        }
    };
    let m = format!("L’auteur vous a répondu en privé : « {titre} ».");
    creer_notification_de(p, de, moi, "librafrica.reponse", &m, Some(&format!("{PAGE}?reponse={reponse}"))).await;
    Ok(ok(json!({ "id": reponse })))
}

fn deja() -> ApiErreur {
    ApiErreur::Conflit("Vous avez déjà répondu à cette demande.".into())
}

/// La personne qui demande, si je peux lui répondre.
async fn a_qui(p: &PgPool, id: Uuid, moi: Uuid) -> Result<(Uuid, String), ApiErreur> {
    let (de, quoi) = ouverte(p, id).await?;
    if de == moi {
        return Err(invalide("Cette demande est la vôtre."));
    }
    if bloques(p, moi, de).await? {
        return Err(ApiErreur::NonTrouve("Cette personne n’est pas joignable.".into()));
    }
    let faite: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media_content.librafrica_reponse WHERE recherche_id = $1 AND membre_id = $2 AND reprise_le IS NULL)")
        .bind(id)
        .bind(moi)
        .fetch_one(p)
        .await?;
    if faite { Err(deja()) } else { Ok((de, quoi)) }
}

#[derive(Deserialize)]
pub struct Depose {
    numero: String,
}

/// `POST /api/librafrica/recherches/{id}/depot` : « Avec tous ». Le dépôt complet
/// est fait et signé ; la personne l'apprend dès que le titre est en ligne.
pub async fn deposer(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Depose>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    a_qui(p, id, moi).await?;
    let n = sqlx::query(
        "INSERT INTO media_content.librafrica_reponse (recherche_id, membre_id, livre_id, titre)
         SELECT $1, $2, l.id, LEFT(COALESCE(l.titre_court, l.titre), 300)
           FROM media_content.librafrica_depot d JOIN media_content.livre l ON l.id = d.livre_id
          WHERE d.numero = $3 AND d.membre_id = $2 AND l.cree_par = $2 AND l.deleted_at IS NULL ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(moi)
    .bind(corps.numero.trim())
    .execute(p)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Ce dépôt est introuvable.".into()));
    }
    annoncer(p).await?;
    Ok(ok(json!({})))
}

/// Un titre déposé pour quelqu'un est en ligne : une seule annonce, posée avant l'envoi.
async fn annoncer(pool: &PgPool) -> Result<(), sqlx::Error> {
    let pretes: Vec<(Uuid, String, String)> = sqlx::query_as(&format!(
        "UPDATE media_content.librafrica_reponse r SET annonce_le = NOW()
           FROM media_content.livre l, media_content.librafrica_recherche x
          WHERE l.id = r.livre_id AND x.id = r.recherche_id AND r.annonce_le IS NULL AND r.reprise_le IS NULL
            AND l.etat = 'publie' AND l.deleted_at IS NULL AND media_content.librafrica_en_regle(l.id) AND NOT media_content.librafrica_bloque(l.id)
          RETURNING x.membre_id, r.titre, {REF}"
    ))
    .fetch_all(pool)
    .await?;
    for (a, titre, reference) in pretes {
        let m = format!("L’auteur a répondu à votre demande : « {titre} » est dans la bibliothèque.");
        creer_notification(pool, a, "librafrica.reponse", &m, Some(&format!("{PAGE}?titre={reference}"))).await;
    }
    Ok(())
}

/// Avec la tournée des alertes : annoncer, et effacer les textes échus.
pub(crate) async fn tournee(pool: &PgPool) -> Result<(), sqlx::Error> {
    annoncer(pool).await?;
    let echus: Vec<String> = sqlx::query_scalar(
        "WITH v AS (SELECT id, fichier FROM media_content.librafrica_reponse WHERE fichier IS NOT NULL AND jusqu_au <= NOW() FOR UPDATE SKIP LOCKED)
         UPDATE media_content.librafrica_reponse r SET fichier = NULL FROM v WHERE r.id = v.id RETURNING v.fichier",
    )
    .fetch_all(pool)
    .await?;
    echus.iter().for_each(|f| regle::effacer(f));
    Ok(())
}

/// `GET /api/librafrica/reponses/{id}` : à deux personnes, ou 404.
pub async fn lire(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('id', r.id, 'titre', r.titre, 'forme', r.forme, 'mime', r.fichier_mime, 'auteur', {NOM}, 'jusqu_au', r.jusqu_au,
                'mienne', r.membre_id = $2, 'copie', r.copie AND r.membre_id <> $2, 'nom', (SELECT COALESCE(NULLIF(btrim(concat_ws(' ', y.prenom, y.nom)), ''), 'Un membre') FROM iam.utilisateur y WHERE y.id = $2),
                'mercis', {MIENS})
           FROM media_content.librafrica_reponse r JOIN iam.utilisateur u ON u.id = r.membre_id
          WHERE r.id = $1 AND media_content.librafrica_reponse_ouverte(r.id, $2)"
    ))
    .bind(id)
    .bind(moi)
    .fetch_optional(p)
    .await?
    .ok_or_else(absente)?;
    Ok(ok(v))
}

/// Les visages que $2 a donnés à la réponse `r`.
const MIENS: &str = "COALESCE((SELECT jsonb_agg(m.visage) FROM media_content.librafrica_merci m WHERE m.reponse_id = r.id AND m.membre_id = $2 AND m.repris_le IS NULL), '[]'::JSONB)";

/// `GET /api/librafrica/reponses/{id}/texte` : le jeton de l'un des deux, sinon rien.
pub async fn texte(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (nom, mime): (String, String) = sqlx::query_as(
        "SELECT fichier, COALESCE(fichier_mime, 'application/octet-stream') FROM media_content.librafrica_reponse
          WHERE id = $1 AND media_content.librafrica_reponse_ouverte(id, $2)",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(p)
    .await?
    .filter(|(n, _): &(String, String)| regle::nom_sur(n))
    .ok_or_else(absente)?;
    let f = actix_files::NamedFile::open_async(regle::dossier().join(nom)).await.map_err(|_| absente())?;
    let mut r = f.into_response(&req);
    let e = r.headers_mut();
    e.insert(CONTENT_TYPE, HeaderValue::from_str(&mime).unwrap_or(HeaderValue::from_static("application/octet-stream")));
    // Jamais en cache : l'auteur reprend son accord quand il veut.
    e.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    e.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(r)
}

/// Peut-il garder une copie, et jusqu'à quand ? Relu à chaque vérification de l'appareil.
pub(crate) async fn copie_permise(pool: &PgPool, id: Uuid, lecteur: Uuid) -> Result<Option<Option<DateTime<Utc>>>, ApiErreur> {
    Ok(sqlx::query_scalar("SELECT jusqu_au FROM media_content.librafrica_reponse WHERE id = $1 AND copie AND membre_id <> $2 AND media_content.librafrica_reponse_ouverte(id, $2)")
        .bind(id)
        .bind(lecteur)
        .fetch_optional(pool)
        .await?)
}

/// `POST /api/librafrica/reponses/{id}/copie` : la copie protégée, si l'auteur l'a permise.
pub async fn copier(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Appareil>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    copie_permise(p, id, moi).await?.ok_or_else(absente)?;
    let (nom, entete): (String, Value) = sqlx::query_as(&format!(
        "SELECT r.fichier, jsonb_build_object('titre', r.titre, 'auteurs', {NOM}, 'annee', NULL, 'livre', r.id, 'forme', r.forme, 'mime', r.fichier_mime)
           FROM media_content.librafrica_reponse r JOIN iam.utilisateur u ON u.id = r.membre_id WHERE r.id = $1 AND r.fichier IS NOT NULL"
    ))
    .bind(id)
    .fetch_optional(p)
    .await?
    .ok_or_else(absente)?;
    copie_pour(p, "reponse_id", id, moi, &corps, nom, entete).await
}

/// `DELETE /api/librafrica/reponses/{id}` : l'auteur reprend son accord, ou la
/// personne rend le texte. Le fichier est effacé, les copies se ferment.
pub async fn reprendre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let mut tx = p.begin().await?;
    let fichier: Option<String> = sqlx::query_scalar(
        "SELECT r.fichier FROM media_content.librafrica_reponse r JOIN media_content.librafrica_recherche x ON x.id = r.recherche_id
          WHERE r.id = $1 AND r.reprise_le IS NULL AND $2 IN (r.membre_id, x.membre_id) FOR UPDATE OF r",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(absente)?;
    sqlx::query("UPDATE media_content.librafrica_reponse SET reprise_le = NOW(), fichier = NULL WHERE id = $1").bind(id).execute(&mut *tx).await?;
    sqlx::query("UPDATE media_content.librafrica_copie SET fermee_le = NOW() WHERE reponse_id = $1 AND fermee_le IS NULL").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    if let Some(f) = fichier {
        regle::effacer(&f);
    }
    Ok(ok(json!({})))
}

// ── Dans les listes ─────────────────────────────────────────────────────────

/// Joint à chaque demande `x` : à celui qui cherche, les réponses reçues ; à un
/// auteur, la sienne. $1 est le lecteur. Rien pour les autres.
pub(crate) const POUR_LA_DEMANDE: &str = "'reponses', CASE WHEN x.membre_id = $1 THEN COALESCE((
        SELECT jsonb_agg(jsonb_build_object('id', r.id, 'titre', r.titre, 'copie', r.copie, 'jusqu_au', r.jusqu_au, 'qui', COALESCE(NULLIF(btrim(concat_ws(' ', w.prenom, w.nom)), ''), 'Un membre'),
               'ref', COALESCE(REPLACE(l.cote, ' ', '-'), l.slug), 'mercis', COALESCE((SELECT jsonb_agg(m.visage) FROM media_content.librafrica_merci m WHERE m.reponse_id = r.id AND m.membre_id = $1 AND m.repris_le IS NULL), '[]'::JSONB)) ORDER BY r.created_at)
          FROM media_content.librafrica_reponse r JOIN iam.utilisateur w ON w.id = r.membre_id LEFT JOIN media_content.livre l ON l.id = r.livre_id
         WHERE r.recherche_id = x.id AND r.reprise_le IS NULL
           AND (r.livre_id IS NULL AND media_content.librafrica_reponse_ouverte(r.id, $1)
                OR r.annonce_le IS NOT NULL AND l.etat = 'publie' AND l.deleted_at IS NULL)), '[]'::JSONB) END,
    'ma_reponse', (SELECT jsonb_build_object('id', r.id, 'prive', r.livre_id IS NULL, 'copie', r.copie, 'jusqu_au', r.jusqu_au, 'finie', r.livre_id IS NULL AND r.fichier IS NULL OR r.jusqu_au <= NOW(),
               'mercis', COALESCE((SELECT jsonb_agg(jsonb_build_object('visage', v.visage, 'n', 1)) FROM media_content.librafrica_merci v WHERE v.reponse_id = r.id AND v.repris_le IS NULL), '[]'::JSONB))
          FROM media_content.librafrica_reponse r WHERE r.recherche_id = x.id AND r.membre_id = $1 AND r.reprise_le IS NULL)";

/// Dans mes contributions : même si la demande a été retirée, je reprends mon accord ici.
pub(crate) async fn miennes(pool: &PgPool, moi: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', r.id, 'titre', r.titre, 'donnee', r.membre_id = $1, 'qui', {NOM}, 'copie', r.copie, 'jusqu_au', r.jusqu_au) ORDER BY r.created_at DESC), '[]')
           FROM media_content.librafrica_reponse r JOIN media_content.librafrica_recherche x ON x.id = r.recherche_id
           JOIN iam.utilisateur u ON u.id = CASE WHEN r.membre_id = $1 THEN x.membre_id ELSE r.membre_id END
          WHERE $1 IN (r.membre_id, x.membre_id) AND media_content.librafrica_reponse_ouverte(r.id, $1)"
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?)
}

// ── Les mercis ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Merci {
    livre: Option<Uuid>,
    reponse: Option<Uuid>,
    visage: String,
    oui: bool,
}

/// `POST /api/librafrica/mercis` : un visage donné ou repris. L'auteur est
/// prévenu au premier geste seulement.
pub async fn remercier(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Merci>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    if !VISAGES.contains(&corps.visage.as_str()) {
        return Err(invalide("Choisissez un visage."));
    }
    let (colonne, id, auteur, titre) = match (corps.livre, corps.reponse) {
        (Some(l), None) => {
            let (auteur, titre, _) = en_ligne(p, l).await?;
            ("livre_id", l, auteur, titre)
        }
        (None, Some(r)) => {
            let (a, titre): (Uuid, String) = sqlx::query_as(
                "SELECT r.membre_id, r.titre FROM media_content.librafrica_reponse r JOIN media_content.librafrica_recherche x ON x.id = r.recherche_id
                  WHERE r.id = $1 AND x.membre_id = $2 AND r.livre_id IS NULL AND r.reprise_le IS NULL",
            )
            .bind(r)
            .bind(moi)
            .fetch_optional(p)
            .await?
            .ok_or_else(absente)?;
            ("reponse_id", r, Some(a), titre)
        }
        _ => return Err(invalide("Choisissez un titre.")),
    };
    if auteur == Some(moi) {
        return Err(invalide("Ce travail est le vôtre."));
    }
    let premier: bool = sqlx::query_scalar(&format!("SELECT NOT EXISTS (SELECT 1 FROM media_content.librafrica_merci WHERE {colonne} = $1 AND membre_id = $2)"))
        .bind(id)
        .bind(moi)
        .fetch_one(p)
        .await?;
    if corps.oui {
        let n = sqlx::query(&format!(
            "INSERT INTO media_content.librafrica_merci ({colonne}, membre_id, visage) VALUES ($1, $2, $3)
             ON CONFLICT ({colonne}, membre_id, visage) WHERE {colonne} IS NOT NULL DO UPDATE SET repris_le = NULL"
        ))
        .bind(id)
        .bind(moi)
        .bind(&corps.visage)
        .execute(p)
        .await?
        .rows_affected();
        if let Some(a) = auteur.filter(|_| premier && n > 0) {
            if !bloques(p, moi, a).await? {
                let m = format!("Quelqu’un vous remercie pour « {titre} ».");
                creer_notification_de(p, a, moi, "librafrica.merci", &m, Some(&format!("{PAGE}?vue=contributions"))).await;
            }
        }
    } else {
        sqlx::query(&format!("UPDATE media_content.librafrica_merci SET repris_le = NOW() WHERE {colonne} = $1 AND membre_id = $2 AND visage = $3 AND repris_le IS NULL"))
            .bind(id)
            .bind(moi)
            .bind(&corps.visage)
            .execute(p)
            .await?;
    }
    Ok(ok(json!({})))
}

/// `GET /api/librafrica/titres/{id}/mercis` : les miens ; à l'auteur, ceux qu'il a reçus.
pub async fn du_titre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), extraire_utilisateur_id(&req));
    let (auteur, _, _) = en_ligne(p, id).await?;
    let miens: Vec<String> = sqlx::query_scalar("SELECT visage FROM media_content.librafrica_merci WHERE livre_id = $1 AND membre_id = $2 AND repris_le IS NULL")
        .bind(id)
        .bind(moi)
        .fetch_all(p)
        .await?;
    let recus = if auteur.is_some() && auteur == moi { Some(compter(p, "m.livre_id = $1", id).await?) } else { None };
    Ok(ok(json!({ "miens": miens, "recus": recus })))
}

async fn compter(pool: &PgPool, ou: &str, id: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('visage', v.visage, 'n', v.n) ORDER BY v.n DESC, v.visage), '[]')
           FROM (SELECT m.visage, COUNT(*) AS n FROM media_content.librafrica_merci m
                   LEFT JOIN media_content.livre l ON l.id = m.livre_id LEFT JOIN media_content.librafrica_reponse r ON r.id = m.reponse_id
                  WHERE m.repris_le IS NULL AND {ou} GROUP BY m.visage) v"
    ))
    .bind(id)
    .fetch_one(pool)
    .await?)
}

/// Tous mes mercis, publics et privés : à moi seul, sans classement.
pub(crate) async fn mercis_recus(pool: &PgPool, moi: Uuid) -> Result<Value, ApiErreur> {
    compter(pool, "(l.cree_par = $1 AND l.auteur_accord_le IS NOT NULL AND l.deleted_at IS NULL OR r.membre_id = $1)", moi).await
}

#[cfg(test)]
mod tests {
    use super::phrase_accord;
    #[test]
    fn librafrica_l_accord_prive_dit_ce_qu_il_ouvre() {
        let a = phrase_accord("fr", false, Some(7));
        assert!(a.contains("elle seule") && a.contains("7 jours") && !a.contains("copie"));
        assert!(phrase_accord("fr", true, None).contains("copie protégée, sans limite"));
        assert!(phrase_accord("en", true, Some(30)).contains("no one else"));
        assert!(phrase_accord("wo", false, None).starts_with("Je suis"));
    }
}
