//! Librafrica, étape 5 (migration 107) : demander, ouvrir, refermer ; garder
//! une copie protégée ; signaler un problème de droits.
//!
//! L'auteur seul répond aux demandes : l'équipe n'ouvre jamais un texte à sa
//! place. Elle ne tranche qu'un désaccord sur les droits.

use actix_web::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::handlers::humantech::{membre_actif, paragraphe};
use crate::handlers::librafrica_depot::{
    borne, echapper, envoyer_plus_tard, invalide, ok, page, porte, Porte, CODE_ESSAIS, CODE_MINUTES, ENVOIS_MAX, PAGE,
};
use crate::middleware::admin::AdminUtilisateur;
use crate::models::notification::{creer_notification, creer_notification_de};
use crate::services::coffre::empreinte;
use crate::services::librafrica_acces as regle;
use crate::services::{audit, librafrica_depot};
use crate::verifier_permission;

const DEMANDES_PAR_JOUR: i64 = 20;
const COPIES_PAR_JOUR: i64 = 20;
const SIGNALEMENTS_PAR_JOUR: i64 = 3;
/// Après un refus, on ne redemande pas tout de suite.
const JOURS_APRES_REFUS: i32 = 30;

fn long(texte: &str, max: usize, manque: &str) -> Result<String, ApiErreur> {
    let v = paragraphe(texte);
    if v.is_empty() {
        return Err(invalide(manque));
    }
    if v.chars().count() > max { Err(invalide("Ce texte est trop long.")) } else { Ok(v) }
}

async fn nom_membre(pool: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar::<_, Option<String>>("SELECT NULLIF(btrim(concat_ws(' ', prenom, nom)), '') FROM iam.utilisateur WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .flatten()
        .unwrap_or_else(|| "Un membre".into())
}

/// Le courriel que l'auteur a donné à son dépôt, sinon celui de son compte, et sa langue.
async fn courriel_auteur(pool: &PgPool, livre: Uuid) -> Option<(String, bool)> {
    sqlx::query_as(
        "SELECT COALESCE(d.courriel, u.email), COALESCE(d.accord->'texte'->>'langue' = 'en', FALSE)
           FROM media_content.livre l JOIN iam.utilisateur u ON u.id = l.cree_par
           LEFT JOIN media_content.librafrica_depot d ON d.livre_id = l.id AND d.remplace_le IS NULL AND d.courriel_confirme_le IS NOT NULL
          WHERE l.id = $1 AND u.deleted_at IS NULL AND (d.id IS NOT NULL OR u.email_verifie)",
    )
    .bind(livre)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

/// Un courriel court : ce qui se passe, et le bouton pour répondre.
async fn ecrire_auteur(pool: &PgPool, smtp: &SmtpConfig, livre: Uuid, fr: (&str, String), en: (&str, String)) {
    let Some((vers, anglais)) = courriel_auteur(pool, livre).await else { return };
    let ((sujet, texte), salut, bouton, fin) =
        if anglais { (en, "Hello,", "Answer", "The AfricanS team") } else { (fr, "Bonjour,", "Répondre", "L’équipe AfricanS") };
    let html = format!("<p>{salut}</p>{texte}<p><a href=\"{}\">{bouton}</a></p><p>{fin}</p>", page(smtp, "vue=contributions"));
    envoyer_plus_tard(smtp, vers, sujet.into(), html);
}

// ── Ce que CE lecteur peut faire ────────────────────────────────────────────

/// Peut-il garder une copie protégée, et jusqu'à quand ? L'auteur le peut toujours.
async fn copie_permise(pool: &PgPool, p: &Porte, id: Uuid, lecteur: Uuid) -> Result<Option<Option<DateTime<Utc>>>, ApiErreur> {
    if p.fichier.is_none() || !regle::protegeable(p.forme.as_deref()) || !p.ouverte(pool, id, Some(lecteur)).await? {
        return Ok(None);
    }
    if p.cree_par == lecteur {
        return Ok(Some(None));
    }
    // « Sur demande » : l'auteur a dit, personne par personne, qui garde.
    if p.telechargement == "protegee" && p.ouvert_a != "demande" {
        return Ok(Some(None));
    }
    if !matches!(p.telechargement.as_str(), "protegee" | "demande") {
        return Ok(None);
    }
    let fin: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT jusqu_au FROM media_content.librafrica_acces
          WHERE livre_id = $1 AND membre_id = $2 AND copie AND ferme_le IS NULL AND jusqu_au > NOW()",
    )
    .bind(id)
    .bind(lecteur)
    .fetch_optional(pool)
    .await?;
    Ok(fin.map(Some))
}

fn copie_demandable(p: &Porte, ouvert: bool) -> bool {
    ouvert && p.fichier.is_some() && regle::protegeable(p.forme.as_deref())
        && (p.telechargement == "demande" || p.telechargement == "protegee" && p.ouvert_a == "demande")
}

/// Joint à `GET /titres/{id}/acces`. Vide pour un visiteur.
pub(crate) async fn pour_ce_lecteur(pool: &PgPool, p: &Porte, id: Uuid, lecteur: Option<Uuid>) -> Result<Value, ApiErreur> {
    let Some(l) = lecteur else { return Ok(Value::Null) };
    let copie = copie_permise(pool, p, id, l).await?;
    let ouvert = p.ouverte(pool, id, Some(l)).await?;
    // La dernière réponse à chaque demande : en attente, oui, non.
    let demandes: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT DISTINCT ON (objet) objet, reponse FROM media_content.librafrica_demande
          WHERE livre_id = $1 AND membre_id = $2 ORDER BY objet, created_at DESC",
    )
    .bind(id)
    .bind(l)
    .fetch_all(pool)
    .await?;
    let jusqu_au: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT jusqu_au FROM media_content.librafrica_acces WHERE livre_id = $1 AND membre_id = $2 AND ferme_le IS NULL AND jusqu_au > NOW()",
    )
    .bind(id)
    .bind(l)
    .fetch_optional(pool)
    .await?;
    Ok(json!({
        "nom": nom_membre(pool, l).await,
        "jusqu_au": jusqu_au.filter(|_| p.ouvert_a == "demande"),
        "copie": copie.is_some(),
        "copie_demandable": copie.is_none() && copie_demandable(p, ouvert),
        "demandes": demandes.into_iter().map(|(o, r)| (o, r.unwrap_or_else(|| "attente".into()))).collect::<std::collections::HashMap<_, _>>(),
    }))
}

// ── Demander ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Demande {
    objet: String,
    #[serde(default)]
    raison: String,
}

/// `POST /api/librafrica/titres/{id}/demandes` : un clic pour lire ou garder ;
/// une phrase pour traduire, enseigner, imprimer.
pub async fn demander(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Demande>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(pool, &req).await?);
    let p = porte(pool, id).await?;
    if !p.en_ligne {
        return Err(ApiErreur::NonTrouve("Ce titre n’est pas dans la bibliothèque".into()));
    }
    if p.cree_par == moi {
        return Err(invalide("Ce travail est le vôtre."));
    }
    let objet = corps.objet.as_str();
    let ouvert = p.ouverte(pool, id, Some(moi)).await?;
    let possible = p.en_regle
        && match objet {
            "lire" => p.ouvert_a == "demande" && !ouvert,
            "copie" => copie_demandable(&p, ouvert) && copie_permise(pool, &p, id, moi).await?.is_none(),
            o => regle::USAGES_DEMANDES.contains(&o) && !p.usages.iter().any(|u| u == o),
        };
    if !possible {
        return Err(ApiErreur::Conflit("L’auteur ne reçoit pas cette demande pour ce titre.".into()));
    }
    let usage = regle::USAGES_DEMANDES.contains(&objet);
    let raison = if usage {
        Some(long(&corps.raison, 500, "Dites pour quoi, et pour qui.")?)
    } else {
        borne(&corps.raison, 500, "Ce texte est trop long.")?
    };
    let (du_jour, refuse): (i64, bool) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE created_at > NOW() - INTERVAL '24 hours'),
                COALESCE(BOOL_OR(livre_id = $2 AND objet = $3 AND reponse = 'non' AND repondu_le > NOW() - make_interval(days => $4)), FALSE)
           FROM media_content.librafrica_demande WHERE membre_id = $1",
    )
    .bind(moi)
    .bind(id)
    .bind(objet)
    .bind(JOURS_APRES_REFUS)
    .fetch_one(pool)
    .await?;
    if refuse {
        return Err(ApiErreur::Conflit("L’auteur a déjà répondu. Vous pourrez lui redemander plus tard.".into()));
    }
    if du_jour >= DEMANDES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup demandé aujourd’hui. Réessayez demain.".into()));
    }
    let neuve = sqlx::query(
        "INSERT INTO media_content.librafrica_demande (livre_id, membre_id, objet, raison) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(moi)
    .bind(objet)
    .bind(&raison)
    .execute(pool)
    .await?
    .rows_affected()
        > 0;
    if neuve {
        let qui = nom_membre(pool, moi).await;
        let (fr, en) = match objet {
            "lire" => ("demande à lire", "asks to read"),
            "copie" => ("demande à garder une copie de", "asks to keep a copy of"),
            "trad" => ("demande à traduire", "asks to translate"),
            "cours" => ("demande à utiliser en cours", "asks to use in class"),
            _ => ("demande à imprimer", "asks to print"),
        };
        creer_notification_de(pool, p.cree_par, moi, "librafrica.demande", &format!("{qui} {fr} « {} ».", p.titre), Some(&format!("{PAGE}?vue=contributions"))).await;
        let mot = raison.map(|r| format!("<p>« {} »</p>", echapper(&r))).unwrap_or_default();
        let (q, t) = (echapper(&qui), echapper(&p.titre));
        ecrire_auteur(
            pool, &smtp, id,
            ("Une demande pour votre travail", format!("<p>{q} {fr} <strong>{t}</strong>.</p>{mot}<p>Vous dites oui ou non, en privé, sans vous justifier.</p>")),
            ("A request about your work", format!("<p>{q} {en} <strong>{t}</strong>.</p>{mot}<p>You say yes or no, in private, without having to explain.</p>")),
        )
        .await;
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct Reponse {
    oui: bool,
    #[serde(default)]
    copie: bool,
    #[serde(default)]
    jours: i32,
}

/// `POST /api/librafrica/demandes/{id}/reponse` : l'auteur seul, une seule fois.
pub async fn repondre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Reponse>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let mut tx = pool.begin().await?;
    let (demande, livre, lecteur, objet): (Uuid, Uuid, Uuid, String) = sqlx::query_as(
        "SELECT d.id, d.livre_id, d.membre_id, d.objet FROM media_content.librafrica_demande d
           JOIN media_content.livre l ON l.id = d.livre_id
          WHERE d.id = $1 AND l.cree_par = $2 AND l.deleted_at IS NULL AND d.reponse IS NULL FOR UPDATE OF d",
    )
    .bind(chemin.into_inner())
    .bind(moi)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette demande n’attend plus de réponse.".into()))?;
    let p = porte(pool, livre).await?;
    let mut texte = format!("L’auteur de « {} » ne peut pas répondre oui à votre demande.", p.titre);
    if corps.oui {
        if matches!(objet.as_str(), "lire" | "copie") {
            if !regle::DUREES.contains(&corps.jours) {
                return Err(invalide("Choisissez pour combien de temps."));
            }
            let copie = corps.copie || objet == "copie";
            if copie && (p.telechargement == "non" || !regle::protegeable(p.forme.as_deref())) {
                return Err(invalide("Vos choix ne permettent pas de copie. Changez-les d’abord."));
            }
            sqlx::query("UPDATE media_content.librafrica_acces SET ferme_le = NOW() WHERE livre_id = $1 AND membre_id = $2 AND ferme_le IS NULL")
                .bind(livre)
                .bind(lecteur)
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO media_content.librafrica_acces (livre_id, membre_id, copie, jusqu_au) VALUES ($1, $2, $3, NOW() + make_interval(days => $4))")
                .bind(livre)
                .bind(lecteur)
                .bind(copie)
                .bind(corps.jours)
                .execute(&mut *tx)
                .await?;
            let duree = match corps.jours { 7 => "7 jours", 30 => "30 jours", _ => "un an" };
            texte = format!("L’auteur vous ouvre « {} » pendant {duree} : {}.", p.titre, if copie { "lire et garder une copie" } else { "lire en ligne" });
        } else {
            let quoi = match objet.as_str() { "trad" => "le traduire", "cours" => "l’utiliser en cours", _ => "l’imprimer" };
            texte = format!("L’auteur de « {} » vous permet de {quoi}. Gardez son nom.", p.titre);
        }
    }
    sqlx::query("UPDATE media_content.librafrica_demande SET reponse = $2, repondu_le = NOW() WHERE id = $1")
        .bind(demande)
        .bind(if corps.oui { "oui" } else { "non" })
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    creer_notification(pool, lecteur, "librafrica.reponse", &texte, Some(&format!("{PAGE}?titre={livre}"))).await;
    Ok(ok(json!({})))
}

/// `POST /api/librafrica/acces/{id}/fermer` : à tout moment, sans se justifier.
pub async fn fermer(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query(
        "UPDATE media_content.librafrica_acces a SET ferme_le = NOW() FROM media_content.livre l
          WHERE a.id = $1 AND l.id = a.livre_id AND l.cree_par = $2 AND a.ferme_le IS NULL",
    )
    .bind(chemin.into_inner())
    .bind(moi)
    .execute(pool.get_ref())
    .await?
    .rows_affected();
    if n == 0 { Err(ApiErreur::NonTrouve("Cet accès est déjà fermé.".into())) } else { Ok(ok(json!({}))) }
}

// ── La copie protégée ───────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Appareil {
    /// Point P-256 non compressé, en hexadécimal : la moitié publique de la clé.
    cle: String,
}

/// `POST /api/librafrica/titres/{id}/copie` : le texte chiffré pour cet appareil.
pub async fn copier(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Appareil>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(pool, &req).await?);
    let p = porte(pool, id).await?;
    let Some(fin) = copie_permise(pool, &p, id, moi).await? else {
        return Err(ApiErreur::AccesInterdit("L’auteur ne permet pas de garder une copie.".into()));
    };
    let nom = p.fichier.clone().filter(|n| librafrica_depot::nom_sur(n)).ok_or_else(|| ApiErreur::NonTrouve("Ce titre n’a pas de fichier.".into()))?;

    let entete = json!({
        "titre": p.titre, "auteurs": p.auteurs, "annee": p.annee, "livre": id, "forme": p.forme, "mime": p.fichier_mime,
    });
    log::info!("Librafrica : copie du titre {id} (fin : {fin:?})");
    copie_pour(pool, "livre_id", id, moi, &corps, nom, entete).await
}

/// Chiffre et délivre une copie. `source` : `livre_id` ou `reponse_id` ; la
/// permission est déjà vérifiée.
pub(crate) async fn copie_pour(pool: &PgPool, source: &'static str, id: Uuid, moi: Uuid, corps: &Appareil, nom: String, entete: Value) -> Result<HttpResponse, ApiErreur> {
    let c = corps.cle.trim();
    let cle: Vec<u8> = if c.len() == 130 && c.is_ascii() {
        (0..65).map(|i| u8::from_str_radix(&c[2 * i..2 * i + 2], 16)).collect::<Result<_, _>>().map_err(|_| invalide("La clé de cet appareil n’est pas valable."))?
    } else {
        return Err(invalide("La clé de cet appareil n’est pas valable."));
    };
    let appareil = empreinte(&cle);

    let mut tx = pool.begin().await?;
    // Deux appareils à la fois : le second attend, et voit le premier.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 107))").bind(format!("{id}{moi}")).execute(&mut *tx).await?;
    let (dernier, deplacements, du_jour): (Option<String>, i64, i64) = sqlx::query_as(&format!(
        "SELECT (SELECT appareil::TEXT FROM media_content.librafrica_copie WHERE {source} = $1 AND membre_id = $2 ORDER BY delivree_le DESC LIMIT 1),
                (SELECT COUNT(*) FROM media_content.librafrica_copie WHERE {source} = $1 AND membre_id = $2 AND deplacement AND delivree_le > NOW() - INTERVAL '1 year'),
                (SELECT COUNT(*) FROM media_content.librafrica_copie WHERE membre_id = $2 AND delivree_le > NOW() - INTERVAL '24 hours')"
    ))
    .bind(id)
    .bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    let deplacement = dernier.is_some_and(|d| d != appareil);
    if deplacement && deplacements >= regle::DEPLACEMENTS_PAR_AN {
        return Err(ApiErreur::LimiteAtteinte("Vous avez déjà changé d’appareil deux fois cette année pour ce texte.".into()));
    }
    if du_jour >= COPIES_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez gardé beaucoup de copies aujourd’hui. Réessayez demain.".into()));
    }
    let copie = Uuid::new_v4();
    let octets = web::block(move || {
        let clair = std::fs::read(librafrica_depot::dossier().join(&nom)).map_err(|e| {
            log::error!("Librafrica : fichier {nom} illisible : {e}");
            "Ce fichier est introuvable.".to_string()
        })?;
        regle::proteger(copie, &cle, entete, clair)
    })
    .await
    .map_err(|e| ApiErreur::Upload(format!("Copie interrompue : {e}")))?
    .map_err(ApiErreur::Validation)?;
    sqlx::query(&format!("UPDATE media_content.librafrica_copie SET fermee_le = NOW() WHERE {source} = $1 AND membre_id = $2 AND fermee_le IS NULL"))
        .bind(id)
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    sqlx::query(&format!("INSERT INTO media_content.librafrica_copie (id, {source}, membre_id, appareil, deplacement, vue_le) VALUES ($1, $2, $3, $4, $5, NOW())"))
        .bind(copie)
        .bind(id)
        .bind(moi)
        .bind(&appareil)
        .bind(deplacement)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    log::info!("Librafrica : copie {copie} délivrée");
    Ok(HttpResponse::Ok()
        .insert_header((CONTENT_TYPE, "application/octet-stream"))
        .insert_header((CACHE_CONTROL, "private, no-store"))
        .body(octets))
}

/// `POST /api/librafrica/copies/{id}/verifier` : l'appareil demande s'il peut
/// encore ouvrir. Fermée pour de bon, la copie s'efface de l'appareil.
pub async fn verifier(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(pool, &req).await?);
    let (livre, reponse, fermee, bloque): (Option<Uuid>, Option<Uuid>, bool, bool) = sqlx::query_as(
        "SELECT livre_id, reponse_id, fermee_le IS NOT NULL, livre_id IS NOT NULL AND media_content.librafrica_bloque(livre_id) FROM media_content.librafrica_copie WHERE id = $1 AND membre_id = $2",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::AccesInterdit("Cette copie appartient à une autre personne ou à un autre appareil.".into()))?;
    if fermee {
        return Ok(ok(json!({ "etat": "fermee" })));
    }
    if bloque {
        return Ok(ok(json!({ "etat": "suspendue" })));
    }
    let permise = match (livre, reponse) {
        (Some(livre), _) => match porte(pool, livre).await {
            Ok(p) => copie_permise(pool, &p, livre, moi).await?,
            Err(ApiErreur::NonTrouve(_)) => None,
            Err(e) => return Err(e),
        },
        (None, Some(r)) => super::librafrica_reponse::copie_permise(pool, r, moi).await?,
        (None, None) => None,
    };
    let sql = if permise.is_some() {
        "UPDATE media_content.librafrica_copie SET vue_le = NOW() WHERE id = $1"
    } else {
        "UPDATE media_content.librafrica_copie SET fermee_le = NOW() WHERE id = $1"
    };
    sqlx::query(sql).bind(id).execute(pool).await?;
    Ok(ok(match permise {
        Some(fin) => {
            let relire = Utc::now() + Duration::days(regle::JOURS_SANS_CONNEXION);
            json!({ "etat": "ouverte", "jusqu_au": fin.map_or(relire, |f| f.min(relire)), "fin": fin })
        }
        None => json!({ "etat": "fermee" }),
    }))
}

// ── Un problème de droits ───────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Signalement {
    qualite: String,
    motif: String,
    nom: String,
    courriel: String,
    vrai: bool,
}

/// `POST /api/librafrica/titres/{id}/signalements` : dire qui on est, signer,
/// confirmer son courriel. Alors seulement le texte se ferme.
pub async fn signaler(
    pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Signalement>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(pool, &req).await?);
    if !regle::QUALITES.contains(&corps.qualite.as_str()) {
        return Err(invalide("Dites qui vous êtes."));
    }
    let motif = long(&corps.motif, 2000, "Dites ce qui se passe.")?;
    let nom = borne(&corps.nom, 160, "Ce nom est trop long.")?.filter(|n| n.split(' ').count() > 1).ok_or_else(|| invalide("Écrivez votre nom complet."))?;
    let courriel = corps.courriel.trim().to_lowercase();
    if !librafrica_depot::courriel_plausible(&courriel) {
        return Err(invalide("Donnez votre courriel."));
    }
    if !corps.vrai {
        return Err(invalide("Déclarez que c’est vrai."));
    }
    let cree_par: Uuid = sqlx::query_scalar("SELECT cree_par FROM media_content.livre WHERE id = $1 AND deleted_at IS NULL AND etat = 'publie'")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Ce titre n’est pas dans la bibliothèque".into()))?;
    if cree_par == moi {
        return Err(invalide("Ce travail est le vôtre : retirez-le depuis votre dépôt."));
    }
    let (du_jour, deja_faux, verifie): (i64, bool, bool) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE created_at > NOW() - INTERVAL '24 hours' AND livre_id <> $2),
                COALESCE(BOOL_OR(livre_id = $2 AND issue = 'faux'), FALSE),
                EXISTS (SELECT 1 FROM iam.utilisateur WHERE id = $1 AND email_verifie AND LOWER(email) = $3)
           FROM media_content.librafrica_signalement WHERE membre_id = $1",
    )
    .bind(moi)
    .bind(id)
    .bind(&courriel)
    .fetch_one(pool)
    .await?;
    if deja_faux {
        return Err(ApiErreur::Conflit("Votre signalement sur ce titre a déjà été examiné.".into()));
    }
    if du_jour >= SIGNALEMENTS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez envoyé trois signalements aujourd’hui. Réessayez demain.".into()));
    }
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    // Pas encore confirmé, il se corrige : la personne s'est trompée d'adresse.
    let signalement: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_signalement AS s (livre_id, membre_id, qualite, motif, nom_signe, courriel, code_hash, expire_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, NOW() + make_interval(mins => $8))
         ON CONFLICT (livre_id, membre_id) WHERE issue IS NULL
         DO UPDATE SET qualite = $3, motif = $4, nom_signe = $5, courriel = $6, code_hash = $7, expire_at = NOW() + make_interval(mins => $8),
                       envois = s.envois + 1, essais = 0
          WHERE s.confirme_le IS NULL AND s.envois < $9
         RETURNING id",
    )
    .bind(id)
    .bind(moi)
    .bind(&corps.qualite)
    .bind(&motif)
    .bind(&nom)
    .bind(&courriel)
    .bind(empreinte(format!("{id}{moi}{code}").as_bytes()))
    .bind(CODE_MINUTES)
    .bind(ENVOIS_MAX)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Votre signalement est déjà parti.".into()))?;
    if verifie {
        confirme(pool, &smtp, signalement).await?;
        return Ok(ok(json!({ "id": signalement, "confirme": true })));
    }
    let html = format!(
        "<p>Bonjour,</p><p>Votre code pour confirmer cette adresse : <strong style=\"font-size:22px\">{code}</strong></p><p>Il est valable {CODE_MINUTES} minutes. Si vous n’avez rien signalé sur Librafrica, ignorez ce message.</p><p>L’équipe AfricanS</p>"
    );
    crate::email::envoyer_html(&smtp, &courriel, "Votre code Librafrica", html).await.map_err(|e| {
        log::error!("Librafrica : code de signalement non envoyé : {e}");
        ApiErreur::BaseDeDonnees("Le courriel n’est pas parti. Réessayez.".into())
    })?;
    Ok(ok(json!({ "id": signalement, "confirme": false })))
}

/// Le courriel est confirmé : le texte se ferme, l'auteur du dépôt est prévenu.
async fn confirme(pool: &PgPool, smtp: &SmtpConfig, signalement: Uuid) -> Result<(), ApiErreur> {
    let s: Option<(Uuid, String, String, String, Uuid, String)> = sqlx::query_as(
        "UPDATE media_content.librafrica_signalement s SET confirme_le = NOW(), code_hash = NULL FROM media_content.livre l
          WHERE s.id = $1 AND s.confirme_le IS NULL AND s.issue IS NULL AND l.id = s.livre_id
         RETURNING s.livre_id, s.courriel, s.motif, s.nom_signe, l.cree_par, l.titre",
    )
    .bind(signalement)
    .fetch_optional(pool)
    .await?;
    let Some((livre, courriel, motif, nom, auteur, titre)) = s else { return Ok(()) };
    let jours = regle::JOURS_POUR_REPONDRE;
    creer_notification(pool, auteur, "librafrica.droits", &format!("Un problème de droits est signalé pour « {titre} ». Vous avez {jours} jours pour répondre."), Some(&format!("{PAGE}?vue=contributions"))).await;
    let (t, m, n) = (echapper(&titre), echapper(&motif), echapper(&nom));
    ecrire_auteur(
        pool, smtp, livre,
        ("Un problème de droits à éclaircir", format!("<p>{n} signale un problème de droits pour <strong>{t}</strong> :</p><p>« {m} »</p><p>Le texte est fermé, la fiche reste. Vous avez {jours} jours pour répondre. Sans réponse, le texte est retiré.</p>")),
        ("A rights issue to clear up", format!("<p>{n} reports a rights issue about <strong>{t}</strong>:</p><p>“{m}”</p><p>The text is closed, the record stays. You have {jours} days to answer. Without an answer, the text is withdrawn.</p>")),
    )
    .await;
    envoyer_plus_tard(
        smtp, courriel, "Votre signalement est reçu".into(),
        format!("<p>Bonjour {n},</p><p>Vous signalez un problème de droits pour <strong>{t}</strong> :</p><p>« {m} »</p><p>Le texte est fermé. Celui qui l’a déposé a {jours} jours pour répondre. Sans réponse, le texte est retiré. Vous lirez sa réponse ici :</p><p><a href=\"{}\">Suivre mon signalement</a></p><p>L’équipe AfricanS</p>", page(smtp, "vue=contributions")),
    );
    Ok(())
}

#[derive(Deserialize)]
pub struct Code {
    code: String,
}

/// `POST /api/librafrica/signalements/{id}/confirmer`
pub async fn confirmer(pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Code>) -> Result<HttpResponse, ApiErreur> {
    let (id, moi) = (chemin.into_inner(), membre_actif(pool.get_ref(), &req).await?);
    // L'essai est compté avant de comparer.
    let (livre, attendu): (Uuid, String) = sqlx::query_as(
        "UPDATE media_content.librafrica_signalement SET essais = essais + 1
          WHERE id = $1 AND membre_id = $2 AND confirme_le IS NULL AND issue IS NULL AND expire_at > NOW() AND essais < $3 AND code_hash IS NOT NULL
         RETURNING livre_id, code_hash::TEXT",
    )
    .bind(id)
    .bind(moi)
    .bind(CODE_ESSAIS)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| invalide("Ce code n’est plus valable. Demandez-en un autre."))?;
    if empreinte(format!("{livre}{moi}{}", corps.code.trim()).as_bytes()) != attendu {
        return Err(invalide("Ce code n’est pas le bon."));
    }
    confirme(pool.get_ref(), &smtp, id).await?;
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct ReponseSignalement {
    texte: String,
}

/// `POST /api/librafrica/signalements/{id}/reponse` : celui qui a déposé dit
/// pourquoi il n'est pas d'accord. Le texte reste fermé.
pub async fn repondre_signalement(
    pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<ReponseSignalement>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let texte = long(&corps.texte, 2000, "Écrivez votre réponse.")?;
    let (envoyeur, titre): (Uuid, String) = sqlx::query_as(
        "UPDATE media_content.librafrica_signalement s SET reponse = $3, repondu_le = NOW() FROM media_content.livre l
          WHERE s.id = $1 AND l.id = s.livre_id AND l.cree_par = $2 AND s.confirme_le > NOW() - make_interval(days => $4)
            AND s.issue IS NULL AND s.repondu_le IS NULL
         RETURNING s.membre_id, l.titre",
    )
    .bind(chemin.into_inner())
    .bind(moi)
    .bind(&texte)
    .bind(regle::JOURS_POUR_REPONDRE as i32)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Ce signalement n’attend plus de réponse.".into()))?;
    creer_notification(pool.get_ref(), envoyeur, "librafrica.droits", &format!("Une réponse à votre signalement sur « {titre} »."), Some(&format!("{PAGE}?vue=contributions"))).await;
    Ok(ok(json!({})))
}

/// `POST /api/librafrica/signalements/{id}/abandonner` : « c'est réglé ». Le texte rouvre.
pub async fn abandonner(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (auteur, titre, confirme): (Uuid, String, bool) = sqlx::query_as(
        "UPDATE media_content.librafrica_signalement s SET issue = 'abandonne', issue_le = NOW() FROM media_content.livre l
          WHERE s.id = $1 AND s.membre_id = $2 AND s.issue IS NULL AND l.id = s.livre_id
         RETURNING l.cree_par, l.titre, s.confirme_le IS NOT NULL",
    )
    .bind(chemin.into_inner())
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Ce signalement est déjà terminé.".into()))?;
    if confirme {
        creer_notification(pool.get_ref(), auteur, "librafrica.droits", &format!("Le signalement sur « {titre} » est retiré. Vos choix s’appliquent de nouveau."), Some(&format!("{PAGE}?vue=contributions"))).await;
    }
    Ok(ok(json!({})))
}

// ── Mes contributions ───────────────────────────────────────────────────────

/// a_confirmer, attente, repondu, retire (délai passé), abandonne, faux, fonde.
const ETAT_SIGNALEMENT: &str = "CASE WHEN s.issue IS NOT NULL THEN s.issue WHEN s.confirme_le IS NULL THEN 'a_confirmer'
      WHEN s.repondu_le IS NOT NULL THEN 'repondu' WHEN s.confirme_le < NOW() - INTERVAL '14 days' THEN 'retire' ELSE 'attente' END";
pub(crate) const REF: &str = "COALESCE(REPLACE(l.cote, ' ', '-'), l.slug, l.id::TEXT)";
pub(crate) const NOM: &str = "COALESCE(NULLIF(btrim(concat_ws(' ', u.prenom, u.nom)), ''), 'Un membre')";

#[derive(FromRow)]
struct Contributions {
    titres: Value,
    demandes: Value,
    acces: Value,
    recus: Value,
    envoyes: Value,
    mes_demandes: Value,
}

/// `GET /api/librafrica/contributions` : ce que j'ai déposé, ce qu'on me demande,
/// ce que j'ai ouvert, et ce que j'ai demandé moi-même.
pub async fn contributions(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let sql = format!(
        "SELECT
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', l.id, 'numero', d.numero, 'ref', {REF}, 'titre', COALESCE(l.titre_court, l.titre), 'ouvert_a', l.ouvert_a,
                    'ouvert_le', l.ouvert_le, 'telechargement', l.telechargement, 'en_regle', media_content.librafrica_en_regle(l.id),
                    'signale', media_content.librafrica_bloque(l.id)) ORDER BY l.created_at DESC)
               FROM media_content.livre l JOIN media_content.librafrica_depot d ON d.livre_id = l.id AND d.remplace_le IS NULL
              WHERE d.membre_id = $1 AND l.deleted_at IS NULL AND l.etat = 'publie'), '[]') AS titres,
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', d.id, 'qui', {NOM}, 'membre', u.id, 'objet', d.objet, 'raison', d.raison, 'titre', COALESCE(l.titre_court, l.titre),
                    'copie', l.telechargement <> 'non' AND l.forme IN ('pdf', 'photo', 'son'), 'le', d.created_at) ORDER BY d.created_at)
               FROM media_content.librafrica_demande d JOIN media_content.livre l ON l.id = d.livre_id JOIN iam.utilisateur u ON u.id = d.membre_id
              WHERE l.cree_par = $1 AND l.deleted_at IS NULL AND d.reponse IS NULL AND u.deleted_at IS NULL), '[]') AS demandes,
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', a.id, 'qui', {NOM}, 'titre', COALESCE(l.titre_court, l.titre), 'copie', a.copie, 'jusqu_au', a.jusqu_au) ORDER BY a.jusqu_au)
               FROM media_content.librafrica_acces a JOIN media_content.livre l ON l.id = a.livre_id JOIN iam.utilisateur u ON u.id = a.membre_id
              WHERE l.cree_par = $1 AND l.deleted_at IS NULL AND a.ferme_le IS NULL AND a.jusqu_au > NOW()), '[]') AS acces,
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', s.id, 'titre', COALESCE(l.titre_court, l.titre), 'qui', s.nom_signe, 'qualite', s.qualite, 'motif', s.motif,
                    'reponse', s.reponse, 'avant', s.confirme_le + INTERVAL '14 days', 'etat', {ETAT_SIGNALEMENT}) ORDER BY s.confirme_le DESC)
               FROM media_content.librafrica_signalement s JOIN media_content.livre l ON l.id = s.livre_id
              WHERE l.cree_par = $1 AND l.deleted_at IS NULL AND s.confirme_le IS NOT NULL AND (s.issue IS NULL OR s.issue_le > NOW() - INTERVAL '90 days')), '[]') AS recus,
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', s.id, 'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}, 'motif', s.motif, 'reponse', s.reponse,
                    'etat', {ETAT_SIGNALEMENT}) ORDER BY s.created_at DESC)
               FROM media_content.librafrica_signalement s JOIN media_content.livre l ON l.id = s.livre_id
              WHERE s.membre_id = $1), '[]') AS envoyes,
          COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'titre', x.titre, 'ref', x.ref, 'objet', x.objet, 'reponse', x.reponse) ORDER BY x.created_at DESC)
               FROM (SELECT d.id, d.objet, d.reponse, d.created_at, COALESCE(l.titre_court, l.titre) AS titre, {REF} AS ref
                       FROM media_content.librafrica_demande d JOIN media_content.livre l ON l.id = d.livre_id
                      WHERE d.membre_id = $1 AND l.deleted_at IS NULL AND l.etat = 'publie' ORDER BY d.created_at DESC LIMIT 30) x), '[]') AS mes_demandes"
    );
    let c: Contributions = sqlx::query_as(&sql).bind(moi).fetch_one(pool.get_ref()).await?;
    Ok(ok(json!({
        "titres": c.titres, "demandes": c.demandes, "acces": c.acces, "signalements_recus": c.recus,
        "signalements_envoyes": c.envoyes, "mes_demandes": c.mes_demandes,
    })))
}

// ── L'équipe : trancher un désaccord ────────────────────────────────────────

/// `GET /api/admin/librafrica/droits`
pub async fn droits_lister(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "livre", "voir");
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', s.id, 'titre', l.titre, 'ref', {REF}, 'qui', s.nom_signe, 'courriel', s.courriel, 'qualite', s.qualite,
                 'motif', s.motif, 'reponse', s.reponse, 'confirme_le', s.confirme_le, 'etat', {ETAT_SIGNALEMENT},
                 'auteur', (SELECT {NOM} FROM iam.utilisateur u WHERE u.id = l.cree_par),
                 'faux', (SELECT COUNT(*) FROM media_content.librafrica_signalement f WHERE f.membre_id = s.membre_id AND f.issue = 'faux'))
                 ORDER BY (s.issue IS NOT NULL), s.confirme_le DESC), '[]')
           FROM (SELECT * FROM media_content.librafrica_signalement WHERE confirme_le IS NOT NULL ORDER BY (issue IS NOT NULL), confirme_le DESC LIMIT 200) s
           JOIN media_content.livre l ON l.id = s.livre_id"
    ))
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(v))
}

#[derive(Deserialize)]
pub struct Jugement {
    issue: String,
}

/// `POST /api/admin/librafrica/droits/{id}/juger` : `faux` rouvre le texte selon
/// les choix de son auteur ; `fonde` le garde fermé. Trois faux suspendent le compte.
pub async fn droits_juger(
    admin: AdminUtilisateur, pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Jugement>,
) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "livre", "modifier");
    let id = chemin.into_inner();
    if !matches!(corps.issue.as_str(), "faux" | "fonde") {
        return Err(invalide("Décision inconnue."));
    }
    let pool = pool.get_ref();
    let mut tx = pool.begin().await?;
    let (membre, auteur, titre): (Uuid, Uuid, String) = sqlx::query_as(
        "UPDATE media_content.librafrica_signalement s SET issue = $2, issue_le = NOW(), juge_par = $3 FROM media_content.livre l
          WHERE s.id = $1 AND s.confirme_le IS NOT NULL AND s.issue IS NULL AND l.id = s.livre_id AND s.membre_id <> $3 AND l.cree_par <> $3
         RETURNING s.membre_id, l.cree_par, l.titre",
    )
    .bind(id)
    .bind(&corps.issue)
    .bind(admin.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Ce signalement est déjà tranché, ou il vous concerne.".into()))?;
    let faux: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_content.librafrica_signalement WHERE membre_id = $1 AND issue = 'faux'")
        .bind(membre)
        .fetch_one(&mut *tx)
        .await?;
    let suspendu = corps.issue == "faux"
        && faux >= regle::FAUX_MAX
        && sqlx::query("UPDATE iam.utilisateur SET etat = 'suspendu', updated_at = NOW() WHERE id = $1 AND etat = 'actif'").bind(membre).execute(&mut *tx).await?.rows_affected() > 0;
    tx.commit().await?;
    let (ip, ua) = (audit::extraire_ip(&req), audit::extraire_user_agent(&req));
    audit::log_action(pool, Some(admin.id), "librafrica_droits", "media_content", "librafrica_signalement", Some(id), None, Some(json!({ "issue": corps.issue, "compte_suspendu": suspendu })), ip.as_deref(), ua.as_deref()).await;
    let lien = format!("{PAGE}?vue=contributions");
    let (a, m) = if corps.issue == "faux" {
        ("Le signalement est écarté : vos choix s’appliquent de nouveau.", "Votre signalement est écarté.")
    } else {
        ("Le problème de droits est reconnu : le texte reste fermé.", "Le problème de droits est reconnu : le texte reste fermé.")
    };
    creer_notification(pool, auteur, "librafrica.droits", &format!("« {titre} ». {a}"), Some(&lien)).await;
    creer_notification(pool, membre, "librafrica.droits", &format!("« {titre} ». {m}"), Some(&lien)).await;
    Ok(ok(json!({ "suspendu": suspendu })))
}
