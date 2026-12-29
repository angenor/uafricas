//! Librafrica, étape 9 (migration 112) : la lecture partagée, « Dans ma
//! langue » et l'avis de recherche.
//!
//! Une voix ou une traduction ne sort JAMAIS sans l'accord de l'auteur : avant,
//! seuls lui et celui qui l'a donnée l'entendent. `VOIX_VISIBLE` est la seule
//! règle, relue à chaque demande du fichier.

use actix_multipart::Multipart;
use actix_web::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use std::path::PathBuf;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{membre_actif, paragraphe};
use crate::handlers::librafrica_acces::{NOM, REF};
use crate::handlers::librafrica_depot::{borne, invalide, ok, PAGE};
use crate::handlers::librafrica_jeux::cartes;
use crate::handlers::librafrica_rencontre;
use crate::handlers::librafrica_reponse::{self, POUR_LA_DEMANDE};
use crate::handlers::librafrica_usages::{en_ligne, pas_trop, phrase};
use crate::models::notification::{creer_notification, creer_notification_de};
use crate::services::{librafrica_depot as regle, messagerie_media};

/// Une part prise l'est pour quatorze jours.
const PART_JOURS: i32 = 14;
const VOIX_DUREE_S: i16 = 60;
const PAR_PAGE: i64 = 12;

// ── La lecture partagée ─────────────────────────────────────────────────────

/// Pages de la part `n` (1 à `parts`) : tout le texte, sans trou ni doublon.
fn pages_de(pages: i32, parts: i32, n: i32) -> (i32, i32) {
    ((n - 1) * pages / parts + 1, n * pages / parts)
}

#[derive(Deserialize)]
pub struct NouvelleLecture {
    livre: Uuid,
    pages: i16,
    parts: i16,
}

/// `POST /api/librafrica/lectures`
pub async fn former(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<NouvelleLecture>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    en_ligne(p, corps.livre).await?;
    if !(4..=20).contains(&corps.parts) {
        return Err(invalide("De 4 à 20 lecteurs."));
    }
    if !(4..=3000).contains(&corps.pages) || corps.pages < corps.parts {
        return Err(invalide("Dites combien de pages il a."));
    }
    let lisible: bool = sqlx::query_scalar("SELECT ouvert_a IS DISTINCT FROM 'fiche' FROM media_content.livre WHERE id = $1").bind(corps.livre).fetch_one(p).await?;
    if !lisible {
        return Err(ApiErreur::Conflit("L’auteur ne partage que la fiche : ce texte ne peut pas se lire à plusieurs.".into()));
    }
    pas_trop(p, "librafrica_lecture", moi).await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO media_content.librafrica_lecture (livre_id, membre_id, pages, parts) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(corps.livre)
        .bind(moi)
        .bind(corps.pages)
        .bind(corps.parts)
        .fetch_one(p)
        .await?;
    Ok(ok(json!({ "id": id })))
}

#[derive(FromRow)]
struct Lecture {
    livre_id: Uuid,
    membre_id: Uuid,
    pages: i16,
    parts: i16,
    finie_le: Option<DateTime<Utc>>,
    titre: String,
}

const LECTURE_SQL: &str = "SELECT x.livre_id, x.membre_id, x.pages, x.parts, x.finie_le, COALESCE(l.titre_court, l.titre) AS titre
      FROM media_content.librafrica_lecture x JOIN media_content.livre l ON l.id = x.livre_id AND l.etat = 'publie' AND l.deleted_at IS NULL
     WHERE x.id = $1 AND x.retire_le IS NULL";

fn plus_la() -> ApiErreur {
    ApiErreur::NonTrouve("Cette lecture n’existe plus.".into())
}

#[derive(FromRow)]
struct Part {
    numero: i16,
    membre_id: Uuid,
    jusqu_au: DateTime<Utc>,
    lignes: Option<Vec<String>>,
    qui: String,
}

/// `GET /api/librafrica/lectures/{id}` : qui a le lien voit les parts libres ;
/// les noms et les lignes ne se montrent qu'aux lecteurs du groupe.
pub async fn lire(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), extraire_utilisateur_id(&req));
    let l: Lecture = sqlx::query_as(LECTURE_SQL).bind(id).fetch_optional(p).await?.ok_or_else(plus_la)?;
    let prises: Vec<Part> = sqlx::query_as(&format!(
        "SELECT x.numero, x.membre_id, x.jusqu_au, x.lignes, {NOM} AS qui FROM media_content.librafrica_part x JOIN iam.utilisateur u ON u.id = x.membre_id
          WHERE x.lecture_id = $1 AND (x.lignes IS NOT NULL OR x.jusqu_au > NOW())"
    ))
    .bind(id)
    .fetch_all(p)
    .await?;
    let groupe = moi.is_some() && (moi == Some(l.membre_id) || prises.iter().any(|x| Some(x.membre_id) == moi));
    let parts: Vec<Value> = (1..=l.parts)
        .map(|n| {
            let (de, a) = pages_de(l.pages.into(), l.parts.into(), n.into());
            let x = prises.iter().find(|x| x.numero == n);
            json!({
                "n": n, "de": de, "a": a, "prise": x.is_some(), "faite": x.is_some_and(|x| x.lignes.is_some()),
                "mienne": x.is_some_and(|x| Some(x.membre_id) == moi),
                "jusqu_au": x.filter(|x| x.lignes.is_none() && Some(x.membre_id) == moi).map(|x| x.jusqu_au),
                "qui": x.filter(|_| groupe).map(|x| &x.qui), "lignes": x.filter(|_| groupe).and_then(|x| x.lignes.as_ref()),
            })
        })
        .collect();
    let titre = cartes(p, &[l.livre_id]).await?.into_iter().next().map(|x| x.1);
    Ok(ok(json!({
        "id": id, "titre": titre, "pages": l.pages, "parts": parts, "finie": l.finie_le.is_some(),
        "organise": moi == Some(l.membre_id), "groupe": groupe, "rencontre": librafrica_rencontre::du_groupe(p, id).await?,
    })))
}

/// `POST /api/librafrica/lectures/{id}/parts/{n}` : une part à la fois, pour 14 jours.
pub async fn prendre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<(Uuid, i16)>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (id, n) = chemin.into_inner();
    let mut tx = p.begin().await?;
    let l: Lecture = sqlx::query_as(&format!("{LECTURE_SQL} FOR UPDATE OF x")).bind(id).fetch_optional(&mut *tx).await?.ok_or_else(plus_la)?;
    if !(1..=l.parts).contains(&n) {
        return Err(ApiErreur::NonTrouve("Cette part n’existe pas.".into()));
    }
    let en_cours: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM media_content.librafrica_part WHERE lecture_id = $1 AND membre_id = $2 AND numero <> $3 AND lignes IS NULL AND jusqu_au > NOW())",
    )
    .bind(id)
    .bind(moi)
    .bind(n)
    .fetch_one(&mut *tx)
    .await?;
    if en_cours {
        return Err(ApiErreur::Conflit("Écrivez d’abord vos trois lignes, ou rendez votre part.".into()));
    }
    let faite = sqlx::query(
        "INSERT INTO media_content.librafrica_part AS x (lecture_id, numero, membre_id, jusqu_au) VALUES ($1, $2, $3, NOW() + make_interval(days => $4))
         ON CONFLICT (lecture_id, numero) DO UPDATE SET membre_id = EXCLUDED.membre_id, prise_le = NOW(), jusqu_au = EXCLUDED.jusqu_au
          WHERE x.lignes IS NULL AND x.jusqu_au <= NOW()",
    )
    .bind(id)
    .bind(n)
    .bind(moi)
    .bind(PART_JOURS)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if faite == 0 {
        return Err(ApiErreur::Conflit("Cette part vient d’être prise.".into()));
    }
    tx.commit().await?;
    if l.membre_id != moi {
        let m = format!("Une part de plus est prise dans votre lecture partagée de « {} ».", l.titre);
        creer_notification_de(p, l.membre_id, moi, "librafrica.lecture", &m, Some(&format!("{PAGE}?vue=partage&lecture={id}"))).await;
    }
    Ok(ok(json!({})))
}

/// `DELETE /api/librafrica/lectures/{id}/parts/{n}` : rendre sa part, tant qu'elle n'est pas écrite.
pub async fn rendre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<(Uuid, i16)>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (id, n) = chemin.into_inner();
    let faite = sqlx::query("DELETE FROM media_content.librafrica_part WHERE lecture_id = $1 AND numero = $2 AND membre_id = $3 AND lignes IS NULL")
        .bind(id)
        .bind(n)
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if faite == 0 { Err(ApiErreur::NonTrouve("Cette part n’est pas la vôtre.".into())) } else { Ok(ok(json!({}))) }
}

#[derive(Deserialize)]
pub struct Lignes {
    lignes: Vec<String>,
}

/// `PUT /api/librafrica/lectures/{id}/parts/{n}` : trois lignes. La dernière part fait la synthèse.
pub async fn ecrire(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<(Uuid, i16)>, corps: web::Json<Lignes>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (id, n) = chemin.into_inner();
    if corps.lignes.len() != 3 {
        return Err(invalide("Écrivez trois lignes."));
    }
    let lignes = corps.lignes.iter().map(|x| phrase(x, 200, "Écrivez trois lignes.")).collect::<Result<Vec<_>, _>>()?;
    let mut tx = p.begin().await?;
    let l: Lecture = sqlx::query_as(&format!("{LECTURE_SQL} FOR UPDATE OF x")).bind(id).fetch_optional(&mut *tx).await?.ok_or_else(plus_la)?;
    let faite = sqlx::query("UPDATE media_content.librafrica_part SET lignes = $4, lignes_le = NOW() WHERE lecture_id = $1 AND numero = $2 AND membre_id = $3")
        .bind(id)
        .bind(n)
        .bind(moi)
        .bind(&lignes)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if faite == 0 {
        return Err(ApiErreur::NonTrouve("Cette part n’est pas la vôtre.".into()));
    }
    let finie = sqlx::query(
        "UPDATE media_content.librafrica_lecture x SET finie_le = NOW() WHERE id = $1 AND finie_le IS NULL
            AND (SELECT COUNT(*) FROM media_content.librafrica_part y WHERE y.lecture_id = x.id AND y.lignes IS NOT NULL) = x.parts",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        > 0;
    tx.commit().await?;
    if finie {
        let lecteurs: Vec<Uuid> = sqlx::query_scalar("SELECT membre_id FROM media_content.librafrica_part WHERE lecture_id = $1 UNION SELECT $2").bind(id).bind(l.membre_id).fetch_all(p).await?;
        let m = format!("Votre groupe a fini de lire « {} ». La synthèse est prête.", l.titre);
        for a in lecteurs {
            creer_notification(p, a, "librafrica.lecture", &m, Some(&format!("{PAGE}?vue=partage&lecture={id}"))).await;
        }
    }
    Ok(ok(json!({ "finie": finie })))
}

/// `DELETE /api/librafrica/lectures/{id}` : celui qui l'a formée l'arrête.
pub async fn arreter(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE media_content.librafrica_lecture SET retire_le = NOW() WHERE id = $1 AND membre_id = $2 AND retire_le IS NULL")
        .bind(chemin.into_inner())
        .bind(moi)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 { Err(plus_la()) } else { Ok(ok(json!({}))) }
}

// ── Dans ma langue ──────────────────────────────────────────────────────────

fn dossier_voix() -> PathBuf {
    regle::dossier().join("voix")
}

/// Efface le son d'une voix refusée ou retirée : personne ne l'entendra plus.
fn effacer(fichier: Option<String>) {
    if let Some(f) = fichier.filter(|f| messagerie_media::nom_sur(f)) {
        let _ = std::fs::remove_file(dossier_voix().join(f));
    }
}

/// La seule règle : $2 est le lecteur (ou NULL). `x` la voix, `l` le titre.
pub(crate) const VOIX_VISIBLE: &str = "x.retire_le IS NULL AND l.etat = 'publie' AND l.deleted_at IS NULL
    AND (x.etat = 'acceptee' AND x.masque_le IS NULL OR x.etat <> 'refusee' AND $2 IN (x.membre_id, l.cree_par))";

/// `POST /api/librafrica/titres/{id}/voix` : multipart `langue`, `texte`, `son`.
pub async fn donner_voix(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, mut payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, titre, _) = en_ligne(p, id).await?;
    let Some(auteur) = auteur else {
        return Err(ApiErreur::Conflit("Ce titre n’a pas encore son auteur ici : personne ne peut donner son accord.".into()));
    };
    let resume: bool = sqlx::query_scalar("SELECT trouve IS NOT NULL FROM media_content.livre WHERE id = $1").bind(id).fetch_one(p).await?;
    if !resume {
        return Err(ApiErreur::Conflit("Ce titre n’a pas encore de résumé à dire.".into()));
    }
    let (mut langue, mut texte, mut son) = (String::new(), String::new(), None);
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
        let nom = champ.content_disposition().and_then(|c| c.get_name()).unwrap_or("").to_string();
        let max = if nom == "son" { messagerie_media::VOIX_POIDS_MAX } else { 8 * 1024 };
        let mut lu = Vec::new();
        while let Some(m) = champ.next().await {
            let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
            if lu.len() + m.len() > max {
                return Err(invalide("Cet enregistrement est trop lourd."));
            }
            lu.extend_from_slice(&m);
        }
        match nom.as_str() {
            "langue" => langue = String::from_utf8_lossy(&lu).into_owned(),
            "texte" => texte = String::from_utf8_lossy(&lu).into_owned(),
            "son" if !lu.is_empty() => son = Some(lu),
            _ => {}
        }
    }
    let langue = phrase(&langue, 60, "Choisissez votre langue.")?;
    let texte = if texte.trim().is_empty() { None } else { Some(phrase(&texte, 900, "Enregistrez ou écrivez d’abord.")?) };
    if texte.is_none() && son.is_none() {
        return Err(invalide("Enregistrez ou écrivez d’abord."));
    }
    pas_trop(p, "librafrica_voix", moi).await?;
    let (fichier, duree) = match son {
        Some(o) => {
            let (f, d) = web::block(move || messagerie_media::convertir_voix(&o, &dossier_voix(), VOIX_DUREE_S))
                .await
                .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement interrompu : {e}")))??;
            (Some(f), Some(d))
        }
        None => (None, None),
    };
    // L'auteur parle pour lui-même : son accord est donné.
    let sien = auteur == moi;
    let fait = sqlx::query(
        "INSERT INTO media_content.librafrica_voix (livre_id, membre_id, langue, texte, fichier, duree_s, etat, decide_le)
         VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $7 THEN 'acceptee' ELSE 'attente' END, CASE WHEN $7 THEN NOW() END) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(moi)
    .bind(&langue)
    .bind(&texte)
    .bind(&fichier)
    .bind(duree)
    .bind(sien)
    .execute(p)
    .await;
    let n = match fait {
        Ok(r) => r.rows_affected(),
        Err(e) => {
            effacer(fichier);
            return Err(e.into());
        }
    };
    if n == 0 {
        effacer(fichier);
        return Err(ApiErreur::Conflit("Vous avez déjà donné votre version dans cette langue. Retirez-la pour en donner une autre.".into()));
    }
    if !sien {
        let m = format!("Une version de votre travail « {titre} » dans une autre langue attend votre accord.");
        creer_notification_de(p, auteur, moi, "librafrica.voix", &m, Some(&format!("{PAGE}?vue=contributions"))).await;
    }
    Ok(ok(json!({ "acceptee": sien })))
}

/// `GET /api/librafrica/voix/{id}/son` : revérifié à chaque écoute.
pub async fn son(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let nom: Option<String> = sqlx::query_scalar(&format!(
        "SELECT x.fichier FROM media_content.librafrica_voix x JOIN media_content.livre l ON l.id = x.livre_id WHERE x.id = $1 AND x.fichier IS NOT NULL AND {VOIX_VISIBLE}"
    ))
    .bind(chemin.into_inner())
    .bind(extraire_utilisateur_id(&req))
    .fetch_optional(pool.get_ref())
    .await?;
    let absente = || ApiErreur::NonTrouve("Cette voix n’est pas là.".into());
    let nom = nom.filter(|n| messagerie_media::nom_sur(n)).ok_or_else(absente)?;
    let f = actix_files::NamedFile::open_async(dossier_voix().join(nom)).await.map_err(|_| absente())?;
    let mut r = f.into_response(&req);
    r.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("audio/mpeg"));
    // Jamais en cache : l'auteur reprend son accord quand il veut.
    r.headers_mut().insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    r.headers_mut().insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(r)
}

#[derive(Deserialize)]
pub struct Decision {
    accepter: bool,
}

/// `POST /api/librafrica/voix/{id}/decision` : l'auteur seul, et il peut revenir sur son oui.
pub async fn decider(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Decision>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let mut tx = p.begin().await?;
    let (de, fichier, titre, r): (Uuid, Option<String>, String, String) = sqlx::query_as(&format!(
        "SELECT x.membre_id, x.fichier, COALESCE(l.titre_court, l.titre), {REF} FROM media_content.librafrica_voix x JOIN media_content.livre l ON l.id = x.livre_id
          WHERE x.id = $1 AND l.cree_par = $2 AND l.auteur_accord_le IS NOT NULL AND l.deleted_at IS NULL AND x.retire_le IS NULL AND x.masque_le IS NULL
            AND (x.etat = 'attente' OR x.etat = 'acceptee' AND NOT $3) FOR UPDATE OF x"
    ))
    .bind(id)
    .bind(moi)
    .bind(corps.accepter)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette version n’attend pas votre réponse.".into()))?;
    sqlx::query(
        "UPDATE media_content.librafrica_voix SET etat = CASE WHEN $2 THEN 'acceptee' ELSE 'refusee' END, decide_le = NOW(), fichier = CASE WHEN $2 THEN fichier END WHERE id = $1",
    )
    .bind(id)
    .bind(corps.accepter)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    if !corps.accepter {
        effacer(fichier);
    }
    if de != moi {
        let m = if corps.accepter { format!("L’auteur a dit oui : votre version de « {titre} » est en ligne. Merci.") } else { format!("L’auteur ne garde pas votre version de « {titre} ». Merci d’avoir prêté votre voix.") };
        creer_notification(p, de, "librafrica.voix", &m, Some(&format!("{PAGE}?titre={r}"))).await;
    }
    Ok(ok(json!({})))
}

/// `DELETE /api/librafrica/voix/{id}` : la sienne ; le son s'efface.
pub async fn retirer_voix(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let f: Option<Option<String>> = sqlx::query_scalar(
        "UPDATE media_content.librafrica_voix x SET retire_le = NOW(), fichier = NULL FROM media_content.librafrica_voix v
          WHERE x.id = $1 AND v.id = x.id AND x.membre_id = $2 AND x.retire_le IS NULL RETURNING v.fichier",
    )
    .bind(chemin.into_inner())
    .bind(moi)
    .fetch_optional(pool.get_ref())
    .await?;
    effacer(f.ok_or_else(|| ApiErreur::NonTrouve("Rien à retirer.".into()))?);
    Ok(ok(json!({})))
}

// ── Avis de recherche ───────────────────────────────────────────────────────

const RECHERCHE_VUE: &str = "x.masque_le IS NULL AND x.retire_le IS NULL AND u.deleted_at IS NULL";

#[derive(Deserialize)]
pub struct Page {
    page: Option<i64>,
}

/// `GET /api/librafrica/recherches` : sans le nom de qui cherche. Les pistes, à lui seul.
pub async fn recherches(pool: web::Data<PgPool>, req: HttpRequest, q: web::Query<Page>) -> Result<HttpResponse, ApiErreur> {
    let page = q.page.unwrap_or(1).clamp(1, 1000);
    let (total, liste): (i64, Value) = sqlx::query_as(&format!(
        "SELECT (SELECT COUNT(*) FROM media_content.librafrica_recherche x JOIN iam.utilisateur u ON u.id = x.membre_id WHERE {RECHERCHE_VUE}),
                COALESCE((SELECT jsonb_agg(v.j ORDER BY v.fini, v.le DESC) FROM (
                    SELECT (x.retrouve_le IS NOT NULL) AS fini, x.created_at AS le, jsonb_build_object('id', x.id, 'genre', x.genre, 'qui', x.qui, 'pays', x.pays, 'texte', x.texte,
                           'pourquoi', x.pourquoi, 'le', x.created_at, 'retrouve', x.retrouve_le IS NOT NULL, 'mien', x.membre_id IS NOT DISTINCT FROM $1,
                           'aidee', EXISTS (SELECT 1 FROM media_content.librafrica_piste p WHERE p.recherche_id = x.id AND p.membre_id = $1),
                           'pistes', CASE WHEN x.membre_id = $1 THEN {PISTES} END, {POUR_LA_DEMANDE}) AS j
                      FROM media_content.librafrica_recherche x JOIN iam.utilisateur u ON u.id = x.membre_id WHERE {RECHERCHE_VUE}
                     ORDER BY (x.retrouve_le IS NOT NULL), x.created_at DESC LIMIT $2 OFFSET $3) v), '[]')"
    ))
    .bind(extraire_utilisateur_id(&req))
    .bind(PAR_PAGE)
    .bind((page - 1) * PAR_PAGE)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(json!({ "recherches": liste, "total": total, "pages": (total + PAR_PAGE - 1) / PAR_PAGE })))
}

const PISTES: &str = "COALESCE((SELECT jsonb_agg(jsonb_build_object('qui', COALESCE(NULLIF(btrim(concat_ws(' ', w.prenom, w.nom)), ''), 'Un membre'), 'texte', p.texte, 'le', p.created_at) ORDER BY p.created_at)
      FROM media_content.librafrica_piste p JOIN iam.utilisateur w ON w.id = p.membre_id WHERE p.recherche_id = x.id), '[]'::JSONB)";

#[derive(Deserialize)]
pub struct Recherche {
    genre: String,
    qui: String,
    pays: String,
    texte: String,
    pourquoi: String,
}

/// `POST /api/librafrica/recherches` : la demande paraît tout de suite.
pub async fn chercher(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Recherche>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let pays = corps.pays.trim().to_uppercase();
    if !["travail", "etude", "oeuvre", "perdu"].contains(&corps.genre.as_str()) || !["per", "mai", "min", "uni", "aso"].contains(&corps.qui.as_str()) {
        return Err(invalide("Dites ce que vous cherchez, et qui vous êtes."));
    }
    let connu: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media_content.librafrica_territoire WHERE code = $1)").bind(&pays).fetch_one(p).await?;
    if !connu {
        return Err(invalide("Choisissez un pays."));
    }
    let texte = phrase(&corps.texte, 140, "Dites ce que vous cherchez.")?;
    let pourquoi = phrase(&corps.pourquoi, 160, "Dites pourquoi vous le cherchez.")?;
    pas_trop(p, "librafrica_recherche", moi).await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO media_content.librafrica_recherche (membre_id, genre, qui, pays, texte, pourquoi) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id")
        .bind(moi)
        .bind(&corps.genre)
        .bind(&corps.qui)
        .bind(&pays)
        .bind(&texte)
        .bind(&pourquoi)
        .fetch_one(p)
        .await?;
    Ok(ok(json!({ "id": id })))
}

/// Une demande encore ouverte : celui qui cherche, et ce qu'il cherche.
pub(crate) async fn ouverte(pool: &PgPool, id: Uuid) -> Result<(Uuid, String), ApiErreur> {
    sqlx::query_as(&format!(
        "SELECT x.membre_id, x.texte FROM media_content.librafrica_recherche x JOIN iam.utilisateur u ON u.id = x.membre_id WHERE x.id = $1 AND x.retrouve_le IS NULL AND {RECHERCHE_VUE}"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette demande n’est plus ouverte.".into()))
}

/// Un lien de bibliothèque est utile ; le courriel ou le téléphone de quelqu'un, non.
fn sans_coordonnees(texte: &str) -> bool {
    let reste: String = texte.split_whitespace().filter(|m| !m.contains("://") && !m.starts_with("www.")).collect::<Vec<_>>().join(" ");
    let (mut suite, mut max) = (0, 0);
    for c in reste.chars() {
        if c.is_ascii_digit() {
            suite += 1;
            max = max.max(suite);
        } else if !matches!(c, ' ' | '.' | '-' | '(' | ')' | '+') {
            suite = 0;
        }
    }
    !texte.contains('@') && max < 9
}

#[derive(Deserialize)]
pub struct Piste {
    texte: String,
}

/// `POST /api/librafrica/recherches/{id}/pistes` : « Je sais où il est ». Une par membre.
pub async fn aider(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Piste>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (de, quoi) = ouverte(p, id).await?;
    if de == moi {
        return Err(invalide("Cette demande est la vôtre."));
    }
    let texte = borne(&paragraphe(&corps.texte), 400, "Ce texte est trop long.")?.ok_or_else(|| invalide("Dites où il se trouve."))?;
    if !sans_coordonnees(&texte) {
        return Err(invalide("Ne donnez ni courriel ni téléphone : dites la bibliothèque, un lien ou le nom de l’auteur."));
    }
    pas_trop(p, "librafrica_piste", moi).await?;
    let n = sqlx::query("INSERT INTO media_content.librafrica_piste (recherche_id, membre_id, texte) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(moi)
        .bind(&texte)
        .execute(p)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("Vous avez déjà donné une piste.".into()));
    }
    let m = format!("Quelqu’un sait où trouver « {quoi} ».");
    creer_notification_de(p, de, moi, "librafrica.piste", &m, Some(&format!("{PAGE}?vue=cherche"))).await;
    Ok(ok(json!({})))
}

/// `POST /api/librafrica/recherches/{id}/retrouve` : ceux qui ont aidé l'apprennent.
pub async fn retrouver(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let quoi: String = sqlx::query_scalar(
        "UPDATE media_content.librafrica_recherche SET retrouve_le = NOW() WHERE id = $1 AND membre_id = $2 AND retrouve_le IS NULL AND retire_le IS NULL RETURNING texte",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(p)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette demande n’est plus ouverte.".into()))?;
    let aides: Vec<Uuid> = sqlx::query_scalar("SELECT membre_id FROM media_content.librafrica_piste WHERE recherche_id = $1").bind(id).fetch_all(p).await?;
    for a in aides {
        creer_notification(p, a, "librafrica.piste", &format!("« {quoi} » est retrouvé. Merci pour votre piste."), Some(&format!("{PAGE}?vue=cherche"))).await;
    }
    Ok(ok(json!({})))
}

// ── Dans mes contributions ──────────────────────────────────────────────────

/// `GET /api/librafrica/participations` : mes lectures, mes voix, celles qui attendent mon accord.
pub async fn participations(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (lectures, a_decider, miennes): (Value, Value, Value) = sqlx::query_as(&format!(
        "SELECT COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'titre', COALESCE(l.titre_court, l.titre), 'finie', x.finie_le IS NOT NULL, 'parts', x.parts,
                          'faites', (SELECT COUNT(*) FROM media_content.librafrica_part y WHERE y.lecture_id = x.id AND y.lignes IS NOT NULL),
                          'avant', (SELECT MIN(y.jusqu_au) FROM media_content.librafrica_part y WHERE y.lecture_id = x.id AND y.membre_id = $1 AND y.lignes IS NULL AND y.jusqu_au > NOW()))
                          ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_lecture x JOIN media_content.livre l ON l.id = x.livre_id AND l.etat = 'publie' AND l.deleted_at IS NULL
                 WHERE x.retire_le IS NULL AND (x.membre_id = $1 OR EXISTS (SELECT 1 FROM media_content.librafrica_part y WHERE y.lecture_id = x.id AND y.membre_id = $1
                       AND (y.lignes IS NOT NULL OR y.jusqu_au > NOW())))), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}, 'qui', {NOM}, 'langue', x.langue, 'texte', x.texte,
                          'son', x.fichier IS NOT NULL, 'le', x.created_at) ORDER BY x.created_at)
                  FROM media_content.librafrica_voix x JOIN media_content.livre l ON l.id = x.livre_id JOIN iam.utilisateur u ON u.id = x.membre_id
                 WHERE l.cree_par = $1 AND l.auteur_accord_le IS NOT NULL AND l.deleted_at IS NULL AND x.etat = 'attente' AND x.retire_le IS NULL AND x.masque_le IS NULL AND u.deleted_at IS NULL), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', x.id, 'titre', COALESCE(l.titre_court, l.titre), 'ref', {REF}, 'langue', x.langue, 'etat', x.etat, 'son', x.fichier IS NOT NULL) ORDER BY x.created_at DESC)
                  FROM media_content.librafrica_voix x JOIN media_content.livre l ON l.id = x.livre_id
                 WHERE x.membre_id = $1 AND x.retire_le IS NULL AND l.etat = 'publie' AND l.deleted_at IS NULL), '[]')"
    ))
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    Ok(ok(json!({ "lectures": lectures, "a_decider": a_decider, "voix": miennes, "rencontres": librafrica_rencontre::miennes(pool.get_ref(), moi).await?, "reponses": librafrica_reponse::miennes(pool.get_ref(), moi).await? })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn librafrica_les_parts_couvrent_tout_le_texte() {
        assert_eq!(pages_de(280, 10, 2), (29, 56));
        for (pages, parts) in [(280, 10), (281, 7), (20, 20), (57, 4)] {
            let mut attendue = 1;
            for n in 1..=parts {
                let (de, a) = pages_de(pages, parts, n);
                assert_eq!(de, attendue);
                assert!(a >= de);
                attendue = a + 1;
            }
            assert_eq!(attendue, pages + 1);
        }
    }

    #[test]
    fn librafrica_une_piste_ne_donne_pas_de_coordonnees() {
        assert!(sans_coordonnees("À la bibliothèque de l’UCAD, cote 12345, voir https://bib.ucad.sn/123456789012"));
        assert!(sans_coordonnees("Soutenu entre 1978 et 1982"));
        assert!(!sans_coordonnees("Écrivez à awa@exemple.sn"));
        assert!(!sans_coordonnees("Appelez le +221 77 123 45 67"));
    }
}
