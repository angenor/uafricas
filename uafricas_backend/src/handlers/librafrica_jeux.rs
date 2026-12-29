//! Librafrica, étape 8 (migration 110) : « Devinez, puis lisez », « En mots
//! simples », « La minute la plus claire », « Est-ce encore vrai ? ».
//!
//! Une réponse ne part jamais avant qu'on ait répondu. Les jeux ne demandent
//! pas de compte et n'enregistrent rien ; un avis est unique par membre et par
//! an, un vote par membre, par paire et par mois.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{Datelike, NaiveDate, Utc};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::membre_actif;
use crate::handlers::librafrica::{en_ligne as titres_en_ligne, Carte};
use crate::handlers::librafrica_depot::{invalide, ok, PAGE};
use crate::handlers::librafrica_usages::{en_ligne, phrase};
use crate::models::notification::creer_notification_de;

const VOTES_PAR_MOIS: usize = 3;
/// En dessous, un titre n'a pas été assez comparé pour passer en tête.
const VOTES_POUR_GAGNER: i64 = 5;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Devinette {
    q: String,
    min: f64,
    max: f64,
    pas: f64,
    r: f64,
    tol: f64,
    u: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct EnClair {
    phrase: String,
    juste: String,
    fort: String,
    cote: String,
}

/// Le pas du curseur (environ cent crans) et l'écart toléré (un dixième).
fn reglage(min: f64, max: f64) -> (f64, f64) {
    let etendue = max - min;
    let pas = 10f64.powf((etendue / 100.0).log10().floor());
    (if pas < 1.0 { (pas * 1e6).round() / 1e6 } else { pas }, (etendue / 10.0 * 1e6).round() / 1e6)
}

/// Les cartes des titres demandés, dans l'ordre demandé.
pub(crate) async fn cartes(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<(Uuid, Carte)>, ApiErreur> {
    let mut l: Vec<_> = titres_en_ligne(pool).await?.into_iter().filter(|t| ids.contains(&t.id)).collect();
    l.sort_by_key(|t| ids.iter().position(|i| *i == t.id));
    Ok(l.into_iter().map(|t| (t.id, t.carte(None))).collect())
}

/// Dix titres au hasard qui portent ce jeu.
async fn tirer(pool: &PgPool, colonne: &str, combien: i64) -> Result<Vec<(Uuid, Value)>, ApiErreur> {
    Ok(sqlx::query_as(&format!(
        "SELECT id, {colonne} FROM media_content.livre WHERE etat = 'publie' AND deleted_at IS NULL AND {colonne} IS NOT NULL ORDER BY random() LIMIT $1"
    ))
    .bind(combien)
    .fetch_all(pool)
    .await?)
}

async fn jeu<T: serde::de::DeserializeOwned>(pool: &PgPool, id: Uuid, colonne: &str) -> Result<(T, Option<String>), ApiErreur> {
    let l: Option<(Value, Option<String>)> = sqlx::query_as(&format!(
        "SELECT {colonne}, trouve FROM media_content.livre WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL AND {colonne} IS NOT NULL"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?;
    l.and_then(|(v, t)| Some((serde_json::from_value(v).ok()?, t))).ok_or_else(|| ApiErreur::NonTrouve("Cette question n’existe plus.".into()))
}

// ── Devinez, puis lisez ─────────────────────────────────────────────────────

/// `GET /api/librafrica/jeux/deviner` : les questions, sans leur réponse.
pub async fn devinettes(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let l = tirer(p, "deviner", 10).await?;
    let c = cartes(p, &l.iter().map(|x| x.0).collect::<Vec<_>>()).await?;
    let rendu: Vec<Value> = c
        .into_iter()
        .filter_map(|(id, carte)| {
            let d: Devinette = serde_json::from_value(l.iter().find(|x| x.0 == id)?.1.clone()).ok()?;
            Some(json!({ "id": id, "titre": carte, "question": d.q, "min": d.min, "max": d.max, "pas": d.pas, "unite": d.u }))
        })
        .collect();
    Ok(ok(rendu))
}

#[derive(Deserialize)]
pub struct Valeur {
    valeur: f64,
}

/// `POST /api/librafrica/jeux/deviner/{id}` : la réponse du travail.
pub async fn deviner(pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<Valeur>) -> Result<HttpResponse, ApiErreur> {
    let (d, trouve): (Devinette, _) = jeu(pool.get_ref(), chemin.into_inner(), "deviner").await?;
    if !(d.min..=d.max).contains(&corps.valeur) {
        return Err(invalide("Placez le curseur, puis validez."));
    }
    Ok(ok(json!({ "reponse": d.r, "proche": (corps.valeur - d.r).abs() <= d.tol, "trouve": trouve })))
}

// ── En mots simples ─────────────────────────────────────────────────────────

/// `GET /api/librafrica/jeux/phrases` : cinq phrases, choix mêlés, sans verdict.
pub async fn phrases(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let l = tirer(p, "en_clair", 5).await?;
    let c = cartes(p, &l.iter().map(|x| x.0).collect::<Vec<_>>()).await?;
    let rendu: Vec<Value> = c
        .into_iter()
        .filter_map(|(id, carte)| {
            let e: EnClair = serde_json::from_value(l.iter().find(|x| x.0 == id)?.1.clone()).ok()?;
            let mut choix = vec![e.juste, e.fort, e.cote];
            choix.shuffle(&mut rand::thread_rng());
            Some(json!({ "id": id, "titre": carte, "phrase": e.phrase, "choix": choix }))
        })
        .collect();
    Ok(ok(rendu))
}

#[derive(Deserialize)]
pub struct Choix {
    texte: String,
}

/// `POST /api/librafrica/jeux/phrases/{id}` : juste, trop fort ou à côté.
pub async fn traduire(pool: web::Data<PgPool>, chemin: web::Path<Uuid>, corps: web::Json<Choix>) -> Result<HttpResponse, ApiErreur> {
    let (e, _): (EnClair, _) = jeu(pool.get_ref(), chemin.into_inner(), "en_clair").await?;
    let verdict = match &corps.texte {
        t if *t == e.juste => "juste",
        t if *t == e.fort => "fort",
        t if *t == e.cote => "cote",
        _ => return Err(invalide("Choisissez une des trois phrases.")),
    };
    Ok(ok(json!({ "verdict": verdict, "juste": e.juste })))
}

// ── L'auteur écrit ses jeux ─────────────────────────────────────────────────

async fn mon_titre(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<(Option<Value>, Option<Value>), ApiErreur> {
    sqlx::query_as("SELECT deviner, en_clair FROM media_content.livre WHERE id = $1 AND cree_par = $2 AND auteur_accord_le IS NOT NULL AND deleted_at IS NULL")
        .bind(id)
        .bind(moi)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Seul l’auteur écrit ces questions.".into()))
}

/// `GET /api/librafrica/titres/{id}/jeux` : réponses comprises, pour l'auteur seul.
pub async fn mes_jeux(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (deviner, en_clair) = mon_titre(p, chemin.into_inner(), moi).await?;
    Ok(ok(json!({ "deviner": deviner, "en_clair": en_clair })))
}

#[derive(Deserialize)]
pub struct Jeux {
    deviner: Option<Question>,
    en_clair: Option<EnClair>,
}

#[derive(Deserialize)]
pub struct Question {
    q: String,
    u: String,
    min: f64,
    max: f64,
    r: f64,
}

/// `PUT /api/librafrica/titres/{id}/jeux` : ce qui n'est pas envoyé est retiré.
pub async fn ecrire_jeux(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Jeux>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let avant = mon_titre(p, id, moi).await?.0.and_then(|v| serde_json::from_value::<Devinette>(v).ok());
    let corps = corps.into_inner();
    let deviner = match corps.deviner {
        None => None,
        Some(d) => {
            if ![d.min, d.max, d.r].iter().all(|x| x.is_finite() && x.abs() <= 1e12) || d.min >= d.max || d.r < d.min || d.r > d.max {
                return Err(invalide("La réponse doit se trouver entre le plus petit et le plus grand nombre."));
            }
            // Les bornes n'ont pas bougé : on garde le réglage fin d'origine.
            let (pas, tol) = match &avant {
                Some(a) if a.min == d.min && a.max == d.max && a.r == d.r => (a.pas, a.tol),
                _ => reglage(d.min, d.max),
            };
            Some(json!(Devinette {
                q: phrase(&d.q, 220, "Écrivez votre question.")?, u: phrase(&d.u, 40, "Dites ce que l’on compte.")?, min: d.min, max: d.max, pas, r: d.r, tol,
            }))
        }
    };
    let en_clair = match corps.en_clair {
        None => None,
        Some(e) => {
            let manque = "Écrivez la phrase et ses trois traductions.";
            let e = EnClair { phrase: phrase(&e.phrase, 260, manque)?, juste: phrase(&e.juste, 200, manque)?, fort: phrase(&e.fort, 200, manque)?, cote: phrase(&e.cote, 200, manque)? };
            if e.juste == e.fort || e.juste == e.cote || e.fort == e.cote {
                return Err(invalide("Les trois traductions doivent être différentes."));
            }
            Some(json!(e))
        }
    };
    sqlx::query("UPDATE media_content.livre SET deviner = $2, en_clair = $3, updated_at = NOW() WHERE id = $1").bind(id).bind(deviner).bind(en_clair).execute(p).await?;
    Ok(ok(json!({})))
}

// ── Est-ce encore vrai ? ────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Avis {
    avis: String,
    /// Ce qui a changé : seulement avec « Cela a changé ».
    texte: Option<String>,
}

/// `POST /api/librafrica/titres/{id}/avis` : un par membre et par an, qu'on peut corriger.
pub async fn donner_avis(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Avis>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, titre, r) = en_ligne(p, id).await?;
    if !["oui", "non", "nsp"].contains(&corps.avis.as_str()) {
        return Err(invalide("Choisissez une réponse."));
    }
    let texte = match corps.texte.as_deref().map(str::trim).filter(|t| !t.is_empty() && corps.avis == "non") {
        Some(t) => Some(phrase(t, 300, "Dites ce qui a changé.")?),
        None => None,
    };
    let fait = sqlx::query(
        "INSERT INTO media_content.librafrica_avis (livre_id, membre_id, annee, avis, texte)
         SELECT id, $2, $3, $4, $5 FROM media_content.livre WHERE id = $1 AND trouve IS NOT NULL
         ON CONFLICT (livre_id, membre_id, annee) DO UPDATE SET avis = $4, texte = $5, retire_le = NULL, created_at = NOW()
          WHERE librafrica_avis.masque_le IS NULL",
    )
    .bind(id)
    .bind(moi)
    .bind(Utc::now().year() as i16)
    .bind(&corps.avis)
    .bind(&texte)
    .execute(p)
    .await?
    .rows_affected();
    if fait == 0 {
        return Err(ApiErreur::Conflit("Votre avis n’est pas possible sur ce titre.".into()));
    }
    if let (Some(a), Some(x)) = (auteur.filter(|a| *a != moi), &texte) {
        let m = format!("Un lecteur dit ce qui a changé depuis « {titre} » : « {x} »");
        creer_notification_de(p, a, moi, "librafrica.avis", &m, Some(&format!("{PAGE}?titre={r}"))).await;
    }
    Ok(ok(json!({})))
}

// ── La minute la plus claire ────────────────────────────────────────────────

fn ce_mois() -> NaiveDate {
    let j = Utc::now().date_naive();
    j.with_day(1).unwrap_or(j)
}

/// Deux à deux dans l'ordre du mois ; ce qui est déjà jugé n'est pas remontré.
fn paires(ordre: &[Uuid], votees: &[(Uuid, Uuid)]) -> Vec<(Uuid, Uuid)> {
    ordre
        .chunks_exact(2)
        .map(|c| (c[0].min(c[1]), c[0].max(c[1])))
        .filter(|x| !votees.contains(x))
        .take(VOTES_PAR_MOIS.saturating_sub(votees.len()))
        .collect()
}

/// Les paires que ce membre peut juger ce mois-ci, jamais avec son propre travail.
async fn a_juger<'e>(ex: &mut sqlx::PgConnection, moi: Option<Uuid>, mois: NaiveDate) -> Result<(Vec<(Uuid, Uuid)>, usize), ApiErreur> {
    let ordre: Vec<Uuid> = sqlx::query_scalar(
        "SELECT l.id FROM media_content.livre l
          WHERE l.etat = 'publie' AND l.deleted_at IS NULL AND l.probleme IS NOT NULL AND l.trouve IS NOT NULL
            AND ($1::UUID IS NULL OR (l.cree_par <> $1 AND NOT EXISTS (
                 SELECT 1 FROM media_content.librafrica_coauteur c JOIN media_content.librafrica_depot d ON d.id = c.depot_id JOIN iam.utilisateur u ON u.id = $1
                  WHERE d.livre_id = l.id AND LOWER(c.courriel) = LOWER(u.email))))
          ORDER BY md5($2::TEXT || COALESCE($1::TEXT, '') || l.id::TEXT)",
    )
    .bind(moi)
    .bind(mois)
    .fetch_all(&mut *ex)
    .await?;
    let votees: Vec<(Uuid, Uuid)> = sqlx::query_as("SELECT livre_a, livre_b FROM media_content.librafrica_vote WHERE membre_id = $1 AND mois = $2")
        .bind(moi)
        .bind(mois)
        .fetch_all(&mut *ex)
        .await?;
    Ok((paires(&ordre, &votees), votees.len()))
}

/// `GET /api/librafrica/concours` : les paires du mois, et le titre du mois passé.
pub async fn concours(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let mois = ce_mois();
    let (l, faits) = a_juger(&mut *p.acquire().await?, extraire_utilisateur_id(&req), mois).await?;
    let gagnant: Option<Uuid> = sqlx::query_scalar(
        "SELECT x.livre FROM media_content.librafrica_vote v CROSS JOIN LATERAL (VALUES (v.livre_a), (v.livre_b)) x(livre)
           JOIN media_content.livre l ON l.id = x.livre AND l.etat = 'publie' AND l.deleted_at IS NULL
          WHERE v.mois = ($1::DATE - INTERVAL '1 month')::DATE
          GROUP BY x.livre HAVING COUNT(*) >= $2
          ORDER BY AVG((v.choix = x.livre)::INT) DESC, COUNT(*) DESC, x.livre LIMIT 1",
    )
    .bind(mois)
    .bind(VOTES_POUR_GAGNER)
    .fetch_optional(p)
    .await?;
    let mut ids: Vec<Uuid> = l.iter().flat_map(|x| [x.0, x.1]).collect();
    ids.extend(gagnant);
    let minutes: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, probleme, trouve FROM media_content.livre WHERE id = ANY($1) AND probleme IS NOT NULL AND trouve IS NOT NULL").bind(&ids).fetch_all(p).await?;
    let c = cartes(p, &ids).await?;
    let vue = |id: Uuid| {
        let (_, carte) = c.iter().find(|x| x.0 == id)?;
        let (_, probleme, trouve) = minutes.iter().find(|x| x.0 == id)?;
        Some(json!({ "id": id, "titre": carte, "probleme": probleme, "trouve": trouve }))
    };
    let rendu: Vec<Value> = l.iter().filter_map(|(a, b)| Some(json!([vue(*a)?, vue(*b)?]))).collect();
    Ok(ok(json!({ "paires": rendu, "faits": faits, "gagnant": gagnant.and_then(vue) })))
}

#[derive(Deserialize)]
pub struct Vote {
    choix: Uuid,
    contre: Uuid,
}

/// `POST /api/librafrica/concours` : une paire que le serveur a proposée, une seule fois.
pub async fn voter(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Vote>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (mois, paire) = (ce_mois(), (corps.choix.min(corps.contre), corps.choix.max(corps.contre)));
    let mut tx = p.begin().await?;
    // Deux votes à la fois du même membre passent l'un après l'autre.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('librafrica-vote' || $1::TEXT))").bind(moi).execute(&mut *tx).await?;
    if !a_juger(&mut tx, Some(moi), mois).await?.0.contains(&paire) {
        return Err(ApiErreur::Conflit("Vous avez déjà voté pour ces deux résumés.".into()));
    }
    sqlx::query("INSERT INTO media_content.librafrica_vote (membre_id, mois, livre_a, livre_b, choix) VALUES ($1, $2, $3, $4, $5)")
        .bind(moi)
        .bind(mois)
        .bind(paire.0)
        .bind(paire.1)
        .bind(corps.choix)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(ok(json!({})))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn librafrica_reglage_du_curseur() {
        assert_eq!(reglage(0.0, 600.0), (1.0, 60.0));
        assert_eq!(reglage(0.0, 12000.0), (100.0, 1200.0));
        assert_eq!(reglage(1.0, 6.0), (0.01, 0.5));
    }

    #[test]
    fn librafrica_trois_votes_et_jamais_deux_fois_la_meme_paire() {
        let ids: Vec<Uuid> = (1..=10u128).map(Uuid::from_u128).collect();
        let toutes = paires(&ids, &[]);
        assert_eq!(toutes.len(), 3);
        assert!(toutes.iter().all(|(a, b)| a < b));
        let reste = paires(&ids, &toutes[..2]);
        assert_eq!(reste.len(), 1);
        assert!(!toutes[..2].contains(&reste[0]));
        assert!(paires(&ids, &toutes).is_empty());
        assert!(paires(&ids[..1], &[]).is_empty());
    }
}
