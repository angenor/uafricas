//! Africanité : statuts de 24 heures (spec 012, puis fil v2, étape 4).
//!
//! `GET    /api/africanites`                     : statuts visibles, par auteur
//! `POST   /api/africanites/media`               : photo ou vidéo (multipart)
//! `POST   /api/africanites/texte`               : texte sur fond (forme ancienne)
//! `POST   /api/africanites/{id}/vue`            : vu
//! `DELETE /api/africanites/{id}`                : retirer le sien (fichiers effacés)
//! `POST   /api/africanites/{id}/reponse`        : répondre en message privé
//! `GET    /api/africanites/medias/{id}/{nom}`   : fichier, adresse signée
//! `GET    /api/africanites/defi`                : défi du jour et amis qui l'ont relevé
//! `GET|POST /api/africanites/duels`, `PUT /duels/{id}`, `POST /duels/{id}/vote`
//!
//! Les réactions passent par la route commune des douze animaux
//! (`PUT /api/reactions/africanite/{id}`), qui vérifie qu'on peut voir le statut.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;

use actix_multipart::Multipart;
use actix_web::{HttpRequest, HttpResponse, web};
use chrono::{DateTime, Duration, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::media_detention::exiger_utilisateur_id;
use crate::handlers::messagerie::{blocage_existe, obtenir_ou_creer_conversation};
use crate::models::africanite::{
    AFRICANITE_COLONNES, AfricaniteResponse, AfricaniteRow, AuteurAfricanitesResponse, CreerAfricaniteTexteBody,
    DUREE_VIE_HEURES, LEGENDE_MAX as LEGENDE_TEXTE_MAX, TEXTE_MAX,
};
use crate::models::messagerie::{MessageResponse, RappelAfricanite, evt_message};
use crate::models::notification;
use crate::services::africanite as regle;
use crate::services::messagerie_sse::RegistreSse;
use crate::services::{audit, publication, reaction};
use crate::ApiResponse;

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Africanité introuvable ou expirée.".into())
}

fn nom_complet(prenom: &Option<String>, nom: &Option<String>) -> String {
    format!("{} {}", prenom.as_deref().unwrap_or(""), nom.as_deref().unwrap_or("")).trim().to_string()
}

// ══════════════════════════════════════════════════════════════════════════
// GET /api/africanites
// ══════════════════════════════════════════════════════════════════════════

pub async fn lister_africanites(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let lecteur = exiger_utilisateur_id(&req)?;
    let requete = format!(
        "SELECT {cols},
                u.nom  AS auteur_nom, u.prenom AS auteur_prenom, u.photo_url AS auteur_photo_url,
                EXISTS(SELECT 1 FROM social.africanite_vue v
                        WHERE v.africanite_id = a.id AND v.utilisateur_id = $1) AS vue,
                (SELECT COUNT(*) FROM social.africanite_vue v2 WHERE v2.africanite_id = a.id) AS nombre_vues
           FROM social.africanite a
           JOIN iam.utilisateur u ON u.id = a.auteur_id
          WHERE {visible}
          ORDER BY a.auteur_id, a.created_at",
        cols = AFRICANITE_COLONNES,
        visible = regle::VISIBLE
    );
    let lignes: Vec<AfricaniteRow> = sqlx::query_as(&requete).bind(lecteur).fetch_all(pool.get_ref()).await?;

    let cibles: Vec<(String, Uuid)> = lignes.iter().map(|l| ("africanite".to_string(), l.id)).collect();
    let mut resumes = reaction::resumes(pool.get_ref(), &cibles, Some(lecteur)).await?;
    let defi_jour = regle::defi_du_jour(Utc::now());
    let debut_jour = regle::fin_du_jour(Utc::now()) - Duration::days(1);

    let mut par_auteur: BTreeMap<Uuid, (AuteurAfricanitesResponse, DateTime<Utc>)> = BTreeMap::new();
    for l in &lignes {
        let est_moi = l.auteur_id == lecteur;
        let (groupe, dernier) = par_auteur.entry(l.auteur_id).or_insert_with(|| {
            (
                AuteurAfricanitesResponse {
                    auteur_id: l.auteur_id,
                    nom: l.auteur_nom.clone(),
                    prenom: l.auteur_prenom.clone(),
                    photo_url: l.auteur_photo_url.clone(),
                    est_moi,
                    a_du_nouveau: false,
                    defi_du_jour: false,
                    africanites: Vec::new(),
                },
                l.created_at,
            )
        });
        if !l.vue && !est_moi {
            groupe.a_du_nouveau = true;
        }
        if l.defi.as_deref() == Some(defi_jour) && l.created_at >= debut_jour {
            groupe.defi_du_jour = true;
        }
        *dernier = (*dernier).max(l.created_at);
        let (media_url, vignette_url) = match (&l.fichier, l.traitement.as_str()) {
            (Some(f), "prete") => (
                Some(regle::adresse(l.id, f, lecteur)),
                l.vignette.as_deref().map(|v| regle::adresse(l.id, v, lecteur)),
            ),
            (Some(_), _) => (None, None),
            (None, _) => (l.media_url.clone(), None),
        };
        groupe.africanites.push(AfricaniteResponse {
            id: l.id,
            forme: l.forme.clone(),
            media_url,
            vignette_url,
            texte: l.texte.clone(),
            couleur_fond: l.couleur_fond.clone(),
            legende: l.legende.clone(),
            defi: l.defi.clone(),
            duree_s: l.duree_s,
            en_preparation: l.traitement == "conversion",
            duel_id: l.duel_id,
            expire_at: l.expire_at,
            created_at: l.created_at,
            vue: l.vue || est_moi,
            nombre_vues: est_moi.then_some(l.nombre_vues),
            reactions: resumes.remove(&("africanite".to_string(), l.id)).unwrap_or_default(),
        });
    }

    // Moi d'abord, puis ceux qui ont du nouveau, les plus récents en tête.
    let mut groupes: Vec<(AuteurAfricanitesResponse, DateTime<Utc>)> = par_auteur.into_values().collect();
    groupes.sort_by(|(a, da), (b, db)| {
        (!a.est_moi, !a.a_du_nouveau).cmp(&(!b.est_moi, !b.a_du_nouveau)).then(db.cmp(da))
    });
    Ok(ok(groupes.into_iter().map(|(g, _)| g).collect::<Vec<_>>()))
}

// ══════════════════════════════════════════════════════════════════════════
// POST /api/africanites/texte (forme ancienne)
// ══════════════════════════════════════════════════════════════════════════

pub async fn creer_africanite_texte(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    corps: web::Json<CreerAfricaniteTexteBody>,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_utilisateur_id(&req)?;
    exiger_sous_la_limite(pool.get_ref(), auteur_id).await?;
    let texte = corps.texte.trim();
    if texte.is_empty() || texte.chars().count() > TEXTE_MAX {
        return Err(ApiErreur::Validation(format!("Le texte compte de 1 à {TEXTE_MAX} caractères.")));
    }
    if corps.legende.as_deref().is_some_and(|l| l.chars().count() > LEGENDE_TEXTE_MAX) {
        return Err(ApiErreur::Validation(format!("Légende trop longue ({LEGENDE_TEXTE_MAX} caractères au plus).")));
    }
    let couleur = corps.couleur_fond.as_deref().filter(|c| c.len() <= 9 && c.starts_with('#')).unwrap_or("#A74916");
    let expire_at = Utc::now() + Duration::hours(DUREE_VIE_HEURES);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO social.africanite (auteur_id, forme, texte, couleur_fond, legende, expire_at)
         VALUES ($1, 'texte', $2, $3, $4, $5) RETURNING id",
    )
    .bind(auteur_id)
    .bind(texte)
    .bind(couleur)
    .bind(corps.legende.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(expire_at)
    .fetch_one(pool.get_ref())
    .await?;
    journaliser(&req, pool.get_ref(), auteur_id, id, json!({ "forme": "texte" })).await;
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(json!({ "id": id, "expire_at": expire_at })), error: None }))
}

async fn journaliser(req: &HttpRequest, pool: &PgPool, auteur: Uuid, id: Uuid, detail: Value) {
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(pool, Some(auteur), "create", "social", "africanite", Some(id), None, Some(detail), ip.as_deref(), ua.as_deref())
        .await;
}

async fn exiger_sous_la_limite(pool: &PgPool, auteur: Uuid) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.africanite WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(auteur)
    .fetch_one(pool)
    .await?;
    if n >= regle::PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte(format!(
            "{} statuts par jour au plus : revenez demain.",
            regle::PAR_JOUR
        )));
    }
    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════
// POST /api/africanites/media
// ══════════════════════════════════════════════════════════════════════════

/// Champs : `media` (photo ou vidéo), `forme` (`image` | `video`), `legende`
/// (90), `defi` (facultatif), `duel_id` (facultatif : la photo d'un duel fixé).
pub async fn creer_africanite_media(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    mut payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let auteur_id = exiger_utilisateur_id(&req)?;
    let actif: bool = sqlx::query_scalar("SELECT etat = 'actif' FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL")
        .bind(auteur_id)
        .fetch_optional(pool.get_ref())
        .await?
        .unwrap_or(false);
    if !actif {
        return Err(ApiErreur::AccesInterdit("Compte inactif".into()));
    }
    exiger_sous_la_limite(pool.get_ref(), auteur_id).await?;

    let mut photo: Option<Vec<u8>> = None;
    let mut source: Option<String> = None;
    let mut champs: HashMap<String, String> = HashMap::new();
    let ecriture = |e: std::io::Error| ApiErreur::Upload(format!("Impossible d'écrire la vidéo : {e}"));

    let resultat: Result<(), ApiErreur> = async {
        while let Some(item) = payload.next().await {
            let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
            let nom = champ.content_disposition().and_then(|c| c.get_name()).unwrap_or("").to_string();
            match nom.as_str() {
                "media" if champs.get("forme").map(String::as_str) == Some("video") => {
                    std::fs::create_dir_all(regle::dossier()).map_err(ecriture)?;
                    let s = format!("{}.source", Uuid::new_v4());
                    source = Some(s.clone());
                    let mut f = std::fs::File::create(regle::dossier().join(&s)).map_err(ecriture)?;
                    let mut poids: u64 = 0;
                    while let Some(m) = champ.next().await {
                        let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                        poids += m.len() as u64;
                        if poids > regle::VIDEO_POIDS_MAX {
                            return Err(ApiErreur::Validation("Cette vidéo est trop lourde : 100 Mo au plus.".into()));
                        }
                        f.write_all(&m).map_err(ecriture)?;
                    }
                }
                "media" => {
                    let mut octets = Vec::new();
                    while let Some(m) = champ.next().await {
                        let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
                        if octets.len() + m.len() > publication::PHOTO_POIDS_MAX {
                            return Err(ApiErreur::Validation("Photo trop lourde : 15 Mo au plus".into()));
                        }
                        octets.extend_from_slice(&m);
                    }
                    photo = Some(octets);
                }
                _ => {
                    let mut contenu = Vec::new();
                    while let Some(m) = champ.next().await {
                        let m = m.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
                        if contenu.len() + m.len() > 4096 {
                            return Err(ApiErreur::Validation("Champ trop long".into()));
                        }
                        contenu.extend_from_slice(&m);
                    }
                    champs.insert(nom, String::from_utf8_lossy(&contenu).trim().to_string());
                }
            }
        }
        Ok(())
    }
    .await;
    let nettoyer = |s: &Option<String>| {
        if let Some(s) = s {
            let _ = std::fs::remove_file(regle::dossier().join(s));
        }
    };
    if let Err(e) = resultat {
        nettoyer(&source);
        return Err(e);
    }

    let res = enregistrer_media(pool.get_ref(), auteur_id, photo, source.clone(), &champs).await;
    match res {
        Ok((id, expire_at, conversion)) => {
            if let (Some(s), true) = (source, conversion) {
                regle::lancer_conversion(pool.get_ref().clone(), id, s);
            }
            journaliser(&req, pool.get_ref(), auteur_id, id, json!({ "forme": champs.get("forme"), "defi": champs.get("defi") })).await;
            Ok(HttpResponse::Created().json(ApiResponse {
                success: true,
                data: Some(json!({ "id": id, "expire_at": expire_at, "en_preparation": conversion })),
                error: None,
            }))
        }
        Err(e) => {
            nettoyer(&source);
            Err(e)
        }
    }
}

async fn enregistrer_media(
    pool: &PgPool,
    auteur: Uuid,
    photo: Option<Vec<u8>>,
    source: Option<String>,
    champs: &HashMap<String, String>,
) -> Result<(Uuid, DateTime<Utc>, bool), ApiErreur> {
    let forme = champs.get("forme").map(String::as_str).unwrap_or("");
    if forme != "image" && forme != "video" {
        return Err(ApiErreur::Validation("Champ « forme » attendu : image ou video.".into()));
    }
    let legende = champs.get("legende").filter(|l| !l.is_empty()).cloned();
    if legende.as_deref().is_some_and(|l| l.chars().count() > regle::LEGENDE_MAX) {
        return Err(ApiErreur::Validation(format!("Légende trop longue : {} caractères au plus.", regle::LEGENDE_MAX)));
    }
    let mut defi = champs.get("defi").filter(|d| !d.is_empty()).cloned();
    if defi.as_deref().is_some_and(|d| !regle::defi_connu(d)) {
        return Err(ApiErreur::Validation("Défi inconnu".into()));
    }

    // La photo d'un duel : joueur du duel fixé, pendant ses 24 heures.
    let duel_id = match champs.get("duel_id").filter(|d| !d.is_empty()) {
        None => None,
        Some(d) => {
            let id = Uuid::parse_str(d).map_err(|_| ApiErreur::Validation("Duel inconnu".into()))?;
            let duel: Option<String> = sqlx::query_scalar(
                "SELECT defi FROM social.duel_defi
                  WHERE id = $1 AND etat = 'fixe' AND $2 IN (lanceur_id, adversaire_id)
                    AND NOW() >= debut_at AND NOW() < debut_at + INTERVAL '24 hours'",
            )
            .bind(id)
            .bind(auteur)
            .fetch_optional(pool)
            .await?;
            let d = duel.ok_or_else(|| ApiErreur::Validation("Ce duel n'est pas ouvert aux photos en ce moment.".into()))?;
            defi = Some(d);
            Some(id)
        }
    };

    let expire_at = Utc::now() + Duration::hours(DUREE_VIE_HEURES);
    let (fichier, duree_s, conversion) = if forme == "image" {
        let octets = photo.ok_or_else(|| ApiErreur::Validation("Aucune photo reçue.".into()))?;
        let propre = publication::photo_propre(&octets).map_err(ApiErreur::Validation)?;
        std::fs::create_dir_all(regle::dossier()).map_err(|e| ApiErreur::Upload(e.to_string()))?;
        let nom = format!("{}.jpg", Uuid::new_v4());
        std::fs::write(regle::dossier().join(&nom), &propre.octets).map_err(|e| ApiErreur::Upload(e.to_string()))?;
        (nom, None, false)
    } else {
        let s = source.ok_or_else(|| ApiErreur::Validation("Aucune vidéo reçue.".into()))?;
        let ms = crate::services::video::controler_duree(regle::dossier().join(&s), regle::VIDEO_DUREE_SONDEE_MS).await?;
        let secondes = ((ms as i64 + 999) / 1000).min(regle::VIDEO_SECONDES as i64) as i16;
        (s, Some(secondes), true)
    };

    let inserer = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO social.africanite (auteur_id, forme, fichier, legende, expire_at, defi, duree_s, traitement, duel_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(auteur)
    .bind(forme)
    .bind(&fichier)
    .bind(legende.as_deref())
    .bind(expire_at)
    .bind(defi.as_deref())
    .bind(duree_s)
    .bind(if conversion { "conversion" } else { "prete" })
    .bind(duel_id)
    .fetch_one(pool)
    .await;
    match inserer {
        Ok(id) => Ok((id, expire_at, conversion)),
        Err(e) => {
            if !conversion {
                let _ = std::fs::remove_file(regle::dossier().join(&fichier));
            }
            if let sqlx::Error::Database(d) = &e
                && d.constraint() == Some("uq_africanite_duel_auteur")
            {
                return Err(ApiErreur::Conflit("Vous avez déjà posté votre photo pour ce duel.".into()));
            }
            Err(e.into())
        }
    }
}

// ══════════════════════════════════════════════════════════════════════════
// POST /api/africanites/{id}/vue
// ══════════════════════════════════════════════════════════════════════════

pub async fn marquer_vue(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let lecteur = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    if !regle::visible(pool.get_ref(), id, lecteur).await? {
        return Err(introuvable());
    }
    sqlx::query(
        "INSERT INTO social.africanite_vue (africanite_id, utilisateur_id)
         SELECT $1, $2 WHERE NOT EXISTS (SELECT 1 FROM social.africanite WHERE id = $1 AND auteur_id = $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(lecteur)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({ "vue": true })))
}

// ══════════════════════════════════════════════════════════════════════════
// DELETE /api/africanites/{id}
// ══════════════════════════════════════════════════════════════════════════

pub async fn retirer(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let n = sqlx::query("UPDATE social.africanite SET deleted_at = NOW() WHERE id = $1 AND auteur_id = $2 AND deleted_at IS NULL")
        .bind(id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(introuvable());
    }
    regle::detruire(pool.get_ref(), upload_dir.get_ref(), id).await?;
    sqlx::query("DELETE FROM social.reaction WHERE type_objet = 'africanite' AND objet_id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(json!({ "retire": true })))
}

// ══════════════════════════════════════════════════════════════════════════
// GET /api/africanites/medias/{id}/{nom}
// ══════════════════════════════════════════════════════════════════════════

#[derive(Deserialize)]
pub struct SignatureParams {
    pub l: Option<Uuid>,
    pub exp: Option<i64>,
    pub sig: Option<String>,
}

pub async fn media(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, String)>,
    q: web::Query<SignatureParams>,
) -> Result<HttpResponse, ApiErreur> {
    let (id, nom) = chemin.into_inner();
    let refus = || ApiErreur::NonTrouve("Fichier introuvable".into());
    if !regle::nom_sur(&nom) {
        return Err(refus());
    }
    let (Some(l), Some(exp), Some(sig)) = (q.l, q.exp, q.sig.as_deref()) else { return Err(refus()) };
    if !regle::signature_valide(id, &nom, l, exp, sig) {
        return Err(refus());
    }
    // Le statut porte bien ce fichier, il n'est ni échu ni purgé, et CE lecteur
    // peut encore le voir (amitié et blocages relus).
    let sql = format!(
        "SELECT EXISTS(SELECT 1 FROM social.africanite a
                        WHERE a.id = $2 AND (a.fichier = $3 OR a.vignette = $3) AND a.media_detruit_at IS NULL AND {})",
        regle::VISIBLE
    );
    let permis: bool = sqlx::query_scalar(&sql).bind(l).bind(id).bind(&nom).fetch_one(pool.get_ref()).await?;
    if !permis {
        return Err(refus());
    }
    let fichier = actix_files::NamedFile::open_async(regle::dossier().join(&nom)).await.map_err(|_| refus())?;
    let mut reponse = fichier.use_etag(true).use_last_modified(true).into_response(&req);
    let entetes = reponse.headers_mut();
    entetes.insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static("private, max-age=3600"));
    entetes.insert(actix_web::http::header::X_CONTENT_TYPE_OPTIONS, actix_web::http::header::HeaderValue::from_static("nosniff"));
    Ok(reponse)
}

// ══════════════════════════════════════════════════════════════════════════
// POST /api/africanites/{id}/reponse
// ══════════════════════════════════════════════════════════════════════════

#[derive(Deserialize)]
pub struct ReponseCorps {
    pub texte: String,
}

/// La réponse part en message privé, dans la discussion avec l'auteur, avec
/// la référence du statut (note, partie 9). Elle n'apparaît nulle part ailleurs.
pub async fn repondre(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<ReponseCorps>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let texte = corps.texte.trim().to_string();
    if texte.is_empty() || texte.chars().count() > 2000 {
        return Err(ApiErreur::Validation("Le message compte de 1 à 2000 caractères.".into()));
    }
    let statut: Option<(Uuid, Option<String>)> = {
        let sql = format!("SELECT a.auteur_id, a.defi FROM social.africanite a WHERE a.id = $2 AND {}", regle::VISIBLE);
        sqlx::query_as(&sql).bind(moi).bind(id).fetch_optional(pool.get_ref()).await?
    };
    let Some((auteur, defi)) = statut else { return Err(introuvable()) };
    if auteur == moi {
        return Err(ApiErreur::Validation("On ne répond pas à son propre statut.".into()));
    }
    if blocage_existe(pool.get_ref(), moi, auteur).await? {
        return Err(introuvable());
    }
    let conv = obtenir_ou_creer_conversation(pool.get_ref(), moi, auteur).await?;
    let (message_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO social.message (conversation_id, expediteur_id, contenu, africanite_id)
         VALUES ($1, $2, $3, $4) RETURNING id, created_at",
    )
    .bind(conv)
    .bind(moi)
    .bind(&texte)
    .bind(id)
    .fetch_one(pool.get_ref())
    .await?;
    sqlx::query("UPDATE social.conversation SET dernier_message_at = NOW() WHERE id = $1")
        .bind(conv)
        .execute(pool.get_ref())
        .await?;
    let message = MessageResponse {
        id: message_id,
        expediteur_id: moi,
        contenu: Some(texte),
        supprime: false,
        created_at,
        lu_at: None,
        africanite: Some(RappelAfricanite { defi }),
        reactions: Vec::new(),
        ..Default::default()
    };
    let evt = evt_message(conv, &message);
    sse.publier(auteur, &evt);
    sse.publier(moi, &evt);
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(json!({ "conversation_id": conv, "message": message })), error: None }))
}

// ══════════════════════════════════════════════════════════════════════════
// GET /api/africanites/defi
// ══════════════════════════════════════════════════════════════════════════

/// Le défi du jour, la fin de la journée, et les amis qui l'ont relevé
/// aujourd'hui (statut encore visible). Le texte des défis vit dans l'écran.
pub async fn defi(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let maintenant = Utc::now();
    let defi = regle::defi_du_jour(maintenant);
    let fin = regle::fin_du_jour(maintenant);
    let sql = format!(
        "SELECT DISTINCT ON (a.auteur_id) a.auteur_id, u.prenom, u.nom, u.photo_url, a.vignette, a.fichier, a.forme, a.id
           FROM social.africanite a JOIN iam.utilisateur u ON u.id = a.auteur_id
          WHERE a.defi = $2 AND a.created_at >= $3 AND {}
          ORDER BY a.auteur_id, a.created_at DESC",
        regle::VISIBLE
    );
    let lignes: Vec<(Uuid, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, String, Uuid)> =
        sqlx::query_as(&sql).bind(moi).bind(defi).bind(fin - Duration::days(1)).fetch_all(pool.get_ref()).await?;
    let moi_releve = lignes.iter().any(|l| l.0 == moi);
    let amis: Vec<Value> = lignes
        .iter()
        .filter(|l| l.0 != moi)
        .map(|(uid, prenom, nom, photo, vignette, fichier, forme, aid)| {
            let image = if forme == "image" { fichier.as_deref() } else { vignette.as_deref() };
            json!({
                "id": uid, "prenom": prenom, "nom": nom, "photo_url": photo,
                "image_url": image.map(|n| regle::adresse(*aid, n, moi)),
            })
        })
        .collect();
    Ok(ok(json!({ "defi": defi, "fin_at": fin, "moi_releve": moi_releve, "amis": amis })))
}

// ══════════════════════════════════════════════════════════════════════════
// Duels de défi
// ══════════════════════════════════════════════════════════════════════════

#[derive(sqlx::FromRow)]
struct LigneDuel {
    id: Uuid,
    defi: String,
    lanceur_id: Uuid,
    adversaire_id: Option<Uuid>,
    quand: Option<DateTime<Utc>>,
    propose_par: Uuid,
    mot: Option<String>,
    etat: String,
    debut_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

const COLONNES_DUEL: &str =
    "d.id, d.defi, d.lanceur_id, d.adversaire_id, d.quand, d.propose_par, d.mot, d.etat, d.debut_at, d.created_at";

/// Amis communs des deux joueurs, sans blocage avec l'un ni l'autre : eux
/// seuls voient les deux photos et votent.
const VOTANT: &str = "EXISTS (SELECT 1 FROM social.amitie x WHERE x.utilisateur_a_id = LEAST(d.lanceur_id, $1::uuid) AND x.utilisateur_b_id = GREATEST(d.lanceur_id, $1::uuid))
  AND EXISTS (SELECT 1 FROM social.amitie y WHERE y.utilisateur_a_id = LEAST(d.adversaire_id, $1::uuid) AND y.utilisateur_b_id = GREATEST(d.adversaire_id, $1::uuid))
  AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $1::uuid AND b.bloque_id IN (d.lanceur_id, d.adversaire_id))
                                                  OR (b.bloque_id = $1::uuid AND b.bloqueur_id IN (d.lanceur_id, d.adversaire_id)))";

fn phase(d: &LigneDuel, maintenant: DateTime<Utc>) -> &'static str {
    match (d.etat.as_str(), d.debut_at) {
        ("fixe", Some(debut)) if maintenant < debut => "a_venir",
        ("fixe", Some(debut)) if maintenant < debut + Duration::hours(regle::DUEL_HEURES) => "en_cours",
        ("fixe", _) => "termine",
        (e, _) if e == "attente" => "attente",
        _ => "clos",
    }
}

async fn membres(pool: &PgPool, ids: &[Uuid]) -> Result<HashMap<Uuid, Value>, sqlx::Error> {
    let lignes: Vec<(Uuid, Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, prenom, nom, photo_url FROM iam.utilisateur WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(pool)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, prenom, nom, photo)| (id, json!({ "id": id, "prenom": prenom, "nom": nom, "photo_url": photo })))
        .collect())
}

/// Assemble les duels pour ce lecteur : joueurs, photos (s'il peut les voir),
/// voix (après la fin, ou la sienne), ce qu'il peut faire.
async fn assembler(pool: &PgPool, moi: Uuid, lignes: Vec<LigneDuel>, votant: &HashSet<Uuid>) -> Result<Vec<Value>, sqlx::Error> {
    let maintenant = Utc::now();
    let mut ids: Vec<Uuid> = lignes.iter().flat_map(|d| [Some(d.lanceur_id), d.adversaire_id]).flatten().collect();
    ids.sort();
    ids.dedup();
    let gens = membres(pool, &ids).await?;
    let duels: Vec<Uuid> = lignes.iter().map(|d| d.id).collect();
    // Photos des duels que CE lecteur peut voir (VISIBLE : amis sans blocage).
    let sql = format!(
        "SELECT a.duel_id, a.auteur_id, a.id, a.fichier FROM social.africanite a
          WHERE a.duel_id = ANY($2) AND a.forme = 'image' AND a.fichier IS NOT NULL AND {}",
        regle::VISIBLE
    );
    let photos: Vec<(Uuid, Uuid, Uuid, String)> = sqlx::query_as(&sql).bind(moi).bind(&duels).fetch_all(pool).await?;
    let voix: Vec<(Uuid, Uuid, i64)> = sqlx::query_as(
        "SELECT duel_id, pour_id, COUNT(*) FROM social.duel_vote WHERE duel_id = ANY($1) GROUP BY duel_id, pour_id",
    )
    .bind(&duels)
    .fetch_all(pool)
    .await?;
    let miennes: Vec<(Uuid, Uuid)> = sqlx::query_as("SELECT duel_id, pour_id FROM social.duel_vote WHERE duel_id = ANY($1) AND votant_id = $2")
        .bind(&duels)
        .bind(moi)
        .fetch_all(pool)
        .await?;

    Ok(lignes
        .iter()
        .map(|d| {
            let ph = phase(d, maintenant);
            let joueur = moi == d.lanceur_id || Some(moi) == d.adversaire_id;
            let photo_de = |j: Uuid| {
                photos.iter().find(|p| p.0 == d.id && p.1 == j).map(|p| regle::adresse(p.2, &p.3, moi))
            };
            let compte = |j: Uuid| voix.iter().find(|v| v.0 == d.id && v.1 == j).map(|v| v.2).unwrap_or(0);
            let termine = ph == "termine";
            let joueurs: Vec<Value> = [Some(d.lanceur_id), d.adversaire_id]
                .into_iter()
                .flatten()
                .map(|j| {
                    let mut v = gens.get(&j).cloned().unwrap_or(json!({ "id": j }));
                    v["photo_url_duel"] = json!(if ph == "en_cours" || termine { photo_de(j) } else { None });
                    v["a_poste"] = json!(photos.iter().any(|p| p.0 == d.id && p.1 == j));
                    // Les voix ne se montrent qu'à la fin, à tous ceux qui voient le duel.
                    v["voix"] = json!(if termine { Some(compte(j)) } else { None });
                    v
                })
                .collect();
            let mon_role = if moi == d.lanceur_id {
                "lanceur"
            } else if Some(moi) == d.adversaire_id {
                "adversaire"
            } else if d.adversaire_id.is_none() {
                "invite"
            } else {
                "votant"
            };
            let a_repondre = d.etat == "attente" && d.propose_par != moi && (joueur || d.adversaire_id.is_none());
            json!({
                "id": d.id, "defi": d.defi, "etat": d.etat, "phase": ph, "mon_role": mon_role,
                "lanceur": gens.get(&d.lanceur_id), "adversaire": d.adversaire_id.and_then(|a| gens.get(&a)),
                "ouvert_a_tous": d.adversaire_id.is_none(),
                "quand": d.quand, "propose_par": d.propose_par, "mot": d.mot,
                "debut_at": d.debut_at, "fin_at": d.debut_at.map(|t| t + Duration::hours(regle::DUEL_HEURES)),
                "created_at": d.created_at,
                "a_repondre": a_repondre,
                "peut_poster": joueur && ph == "en_cours" && !photos.iter().any(|p| p.0 == d.id && p.1 == moi),
                "peut_voter": !joueur && ph == "en_cours" && votant.contains(&d.id),
                "mon_vote": miennes.iter().find(|m| m.0 == d.id).map(|m| m.1),
                "joueurs": joueurs,
            })
        })
        .collect())
}

/// `GET /api/africanites/duels` : `mes` (lancés, reçus, ouverts par un ami)
/// et `a_voter` (duels en cours de deux amis communs).
pub async fn lister_duels(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let pool = pool.get_ref();
    let sql_mes = format!(
        "SELECT {COLONNES_DUEL} FROM social.duel_defi d
          WHERE (
                  d.lanceur_id = $1 OR d.adversaire_id = $1
               OR (d.adversaire_id IS NULL AND d.etat = 'attente'
                   AND EXISTS (SELECT 1 FROM social.amitie am WHERE am.utilisateur_a_id = LEAST(d.lanceur_id, $1::uuid)
                                                             AND am.utilisateur_b_id = GREATEST(d.lanceur_id, $1::uuid))
                   AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = $1 AND b.bloque_id = d.lanceur_id)
                                                                   OR (b.bloqueur_id = d.lanceur_id AND b.bloque_id = $1)))
                )
            AND (d.etat = 'attente' AND (d.quand IS NULL OR d.quand > NOW() - INTERVAL '1 day')
                 OR d.etat = 'fixe' AND d.debut_at > NOW() - INTERVAL '8 days')
          ORDER BY d.created_at DESC LIMIT 30"
    );
    let mes: Vec<LigneDuel> = sqlx::query_as(&sql_mes).bind(moi).fetch_all(pool).await?;
    let sql_voter = format!(
        "SELECT {COLONNES_DUEL} FROM social.duel_defi d
          WHERE d.etat = 'fixe' AND d.lanceur_id <> $1 AND d.adversaire_id <> $1
            AND NOW() >= d.debut_at AND NOW() < d.debut_at + INTERVAL '24 hours'
            AND {VOTANT}
          ORDER BY d.debut_at DESC LIMIT 10"
    );
    let a_voter: Vec<LigneDuel> = sqlx::query_as(&sql_voter).bind(moi).fetch_all(pool).await?;
    let votant: HashSet<Uuid> = a_voter.iter().map(|d| d.id).collect();
    Ok(ok(json!({
        "mes": assembler(pool, moi, mes, &votant).await?,
        "a_voter": assembler(pool, moi, a_voter, &votant).await?,
    })))
}

#[derive(Deserialize)]
pub struct LancerDuel {
    pub defi: String,
    /// Un ami ; absent = ouvert à tous mes amis.
    pub ami_id: Option<Uuid>,
    /// Absent = dès qu'il accepte.
    pub quand: Option<DateTime<Utc>>,
    pub mot: Option<String>,
}

fn controler_quand(quand: Option<DateTime<Utc>>) -> Result<(), ApiErreur> {
    if let Some(q) = quand {
        let maintenant = Utc::now();
        if q < maintenant + Duration::minutes(30) || q > maintenant + Duration::days(regle::DUEL_JOURS_MAX + 1) {
            return Err(ApiErreur::Validation(format!(
                "Choisissez un jour entre demain et {} jours.",
                regle::DUEL_JOURS_MAX
            )));
        }
    }
    Ok(())
}

pub async fn lancer_duel(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<LancerDuel>) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let pool = pool.get_ref();
    if !regle::defi_connu(&corps.defi) {
        return Err(ApiErreur::Validation("Défi inconnu".into()));
    }
    controler_quand(corps.quand)?;
    let mot = corps.mot.as_deref().map(str::trim).filter(|m| !m.is_empty());
    if mot.is_some_and(|m| m.chars().count() > regle::MOT_DUEL_MAX) {
        return Err(ApiErreur::Validation(format!("Le mot compte {} caractères au plus.", regle::MOT_DUEL_MAX)));
    }
    if let Some(ami) = corps.ami_id
        && (ami == moi || !publication::amis_sans_blocage(pool, moi, ami).await?)
    {
        return Err(ApiErreur::Validation("On ne lance un duel qu'à un ami.".into()));
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM social.duel_defi WHERE lanceur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'")
        .bind(moi)
        .fetch_one(pool)
        .await?;
    if n >= regle::DUELS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Dix duels par jour au plus : revenez demain.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO social.duel_defi (defi, lanceur_id, adversaire_id, quand, propose_par, mot)
         VALUES ($1, $2, $3, $4, $2, $5) RETURNING id",
    )
    .bind(&corps.defi)
    .bind(moi)
    .bind(corps.ami_id)
    .bind(corps.quand)
    .bind(mot)
    .fetch_one(pool)
    .await?;
    if let Some(ami) = corps.ami_id {
        let nom = nom_de(pool, moi).await;
        notification::creer_notification_de(
            pool,
            ami,
            moi,
            notification::africanite::DUEL_RECU,
            &format!("{nom} vous lance un duel d'Africanité."),
            Some("/?duel=1"),
        )
        .await;
    }
    Ok(HttpResponse::Created().json(ApiResponse { success: true, data: Some(json!({ "id": id })), error: None }))
}

async fn nom_de(pool: &PgPool, id: Uuid) -> String {
    let l: Option<(Option<String>, Option<String>)> = sqlx::query_as("SELECT prenom, nom FROM iam.utilisateur WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    l.map(|(p, n)| nom_complet(&p, &n)).unwrap_or_default()
}

#[derive(Deserialize)]
pub struct DecisionDuel {
    /// `accepter`, `autre_jour`, `refuser`, `annuler`.
    pub action: String,
    pub quand: Option<DateTime<Utc>>,
}

pub async fn decider_duel(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<DecisionDuel>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let pool = pool.get_ref();
    let mut tx = pool.begin().await?;
    let d: Option<LigneDuel> = sqlx::query_as(&format!("SELECT {COLONNES_DUEL} FROM social.duel_defi d WHERE d.id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let d = d.ok_or_else(|| ApiErreur::NonTrouve("Duel introuvable".into()))?;
    let joueur = moi == d.lanceur_id || Some(moi) == d.adversaire_id;
    // Un duel ouvert à tous : n'importe quel ami du lanceur peut le prendre.
    let invite = d.adversaire_id.is_none()
        && moi != d.lanceur_id
        && publication::amis_sans_blocage(pool, moi, d.lanceur_id).await?;
    if !joueur && !invite {
        return Err(ApiErreur::NonTrouve("Duel introuvable".into()));
    }
    if d.etat != "attente" {
        return Err(ApiErreur::Conflit("Ce duel n'attend plus de réponse.".into()));
    }
    let autre = if moi == d.lanceur_id { d.adversaire_id } else { Some(d.lanceur_id) };
    let (type_notif, message) = match corps.action.as_str() {
        "accepter" => {
            if d.propose_par == moi {
                return Err(ApiErreur::Validation("C'est à l'autre joueur de répondre.".into()));
            }
            let debut = d.quand.filter(|q| *q > Utc::now()).unwrap_or_else(Utc::now);
            sqlx::query(
                "UPDATE social.duel_defi SET etat = 'fixe', adversaire_id = COALESCE(adversaire_id, $2), debut_at = $3, updated_at = NOW()
                  WHERE id = $1",
            )
            .bind(id)
            .bind(moi)
            .bind(debut)
            .execute(&mut *tx)
            .await?;
            (notification::africanite::DUEL_ACCEPTE, "{nom} accepte votre duel d'Africanité.")
        }
        "autre_jour" => {
            if d.propose_par == moi {
                return Err(ApiErreur::Validation("Attendez la réponse de l'autre joueur.".into()));
            }
            let Some(q) = corps.quand else { return Err(ApiErreur::Validation("Choisissez un jour.".into())) };
            controler_quand(Some(q))?;
            sqlx::query(
                "UPDATE social.duel_defi SET quand = $2, propose_par = $3, adversaire_id = COALESCE(adversaire_id, $3), updated_at = NOW()
                  WHERE id = $1",
            )
            .bind(id)
            .bind(q)
            .bind(moi)
            .execute(&mut *tx)
            .await?;
            (notification::africanite::DUEL_AUTRE_JOUR, "{nom} propose un autre jour pour votre duel.")
        }
        "refuser" if Some(moi) == d.adversaire_id => {
            sqlx::query("UPDATE social.duel_defi SET etat = 'refuse', updated_at = NOW() WHERE id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            (notification::africanite::DUEL_REFUSE, "{nom} décline votre duel d'Africanité.")
        }
        "annuler" if moi == d.lanceur_id => {
            sqlx::query("UPDATE social.duel_defi SET etat = 'annule', updated_at = NOW() WHERE id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            ("", "")
        }
        _ => return Err(ApiErreur::Validation("Action inconnue".into())),
    };
    tx.commit().await?;
    if let (Some(dest), false) = (autre, type_notif.is_empty()) {
        let nom = nom_de(pool, moi).await;
        notification::creer_notification(pool, dest, type_notif, &message.replace("{nom}", &nom), Some("/?duel=1")).await;
    }
    Ok(ok(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct VoteDuel {
    pub pour: Uuid,
}

pub async fn voter_duel(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    corps: web::Json<VoteDuel>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let sql = format!(
        "SELECT {COLONNES_DUEL} FROM social.duel_defi d
          WHERE d.id = $2 AND d.etat = 'fixe' AND d.lanceur_id <> $1 AND d.adversaire_id <> $1
            AND NOW() >= d.debut_at AND NOW() < d.debut_at + INTERVAL '24 hours' AND {VOTANT}"
    );
    let d: Option<LigneDuel> = sqlx::query_as(&sql).bind(moi).bind(id).fetch_optional(pool.get_ref()).await?;
    let d = d.ok_or_else(|| ApiErreur::NonTrouve("Duel introuvable".into()))?;
    if corps.pour != d.lanceur_id && Some(corps.pour) != d.adversaire_id {
        return Err(ApiErreur::Validation("On vote pour l'un des deux joueurs.".into()));
    }
    // On ne vote qu'une fois les deux photos postées.
    let photos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM social.africanite WHERE duel_id = $1 AND deleted_at IS NULL AND forme = 'image'")
        .bind(id)
        .fetch_one(pool.get_ref())
        .await?;
    if photos < 2 {
        return Err(ApiErreur::Validation("Les deux photos ne sont pas encore là.".into()));
    }
    sqlx::query(
        "INSERT INTO social.duel_vote (duel_id, votant_id, pour_id) VALUES ($1, $2, $3)
         ON CONFLICT (duel_id, votant_id) DO UPDATE SET pour_id = EXCLUDED.pour_id, created_at = NOW()",
    )
    .bind(id)
    .bind(moi)
    .bind(corps.pour)
    .execute(pool.get_ref())
    .await?;
    Ok(ok(json!({ "vote": corps.pour })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel(etat: &str, debut: Option<DateTime<Utc>>) -> LigneDuel {
        let u = Uuid::new_v4();
        LigneDuel {
            id: Uuid::new_v4(),
            defi: "mode".into(),
            lanceur_id: u,
            adversaire_id: Some(Uuid::new_v4()),
            quand: None,
            propose_par: u,
            mot: None,
            etat: etat.into(),
            debut_at: debut,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn phases_d_un_duel() {
        let t = Utc::now();
        assert_eq!(phase(&duel("attente", None), t), "attente");
        assert_eq!(phase(&duel("fixe", Some(t + Duration::hours(2))), t), "a_venir");
        assert_eq!(phase(&duel("fixe", Some(t - Duration::hours(2))), t), "en_cours");
        assert_eq!(phase(&duel("fixe", Some(t - Duration::hours(25))), t), "termine");
        assert_eq!(phase(&duel("refuse", None), t), "clos");
    }
}
