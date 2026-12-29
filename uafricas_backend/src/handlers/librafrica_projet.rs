//! Librafrica, étape 12 (migration 115) : « Avant de lancer une étude ».
//!
//! Les études des voisins, leurs chiffres côte à côte, les projets annoncés.
//! Un chiffre que l'auteur n'a pas écrit manque dans la réponse : l'écran dit
//! « Non indiqué ». Librafrica met en contact par la messagerie du site, sans
//! jamais montrer une adresse, et ne tient aucun contrat.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{Datelike, Months, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::PgPool;
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::membre_actif;
use crate::handlers::librafrica::{en_ligne as titres_en_ligne, Carte};
use crate::handlers::librafrica_depot::{invalide, ok, PAGE};
use crate::handlers::librafrica_usages::{en_ligne, pas_trop, phrase};
use crate::models::notification::creer_notification_de;
use crate::services::messagerie_directe::{bloques, ecrire};
use crate::services::messagerie_sse::RegistreSse;

const ANNONCES_OUVERTES: i64 = 5;
const LIGNES_MAX: usize = 6;
const CHIFFRES_MAX: usize = 12;
const ASSOCIES_MAX: usize = 10;
/// Une annonce reste un an après le mois prévu.
const VIVANTE: &str = "a.retire_le IS NULL AND a.masque_le IS NULL AND a.prevu_le > CURRENT_DATE - INTERVAL '1 year'";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Chiffre {
    nom: String,
    valeur: String,
}

#[derive(Serialize)]
struct Etude {
    #[serde(flatten)]
    carte: Carte,
    id: Uuid,
    commandee_par: Option<String>,
    a_reprendre: Vec<String>,
    a_refaire: Vec<String>,
    chiffres: Vec<Chiffre>,
    /// Ce que son auteur conseille, métier par métier.
    conseils: Vec<String>,
    /// Son auteur a un compte ici : on peut lui écrire.
    joignable: bool,
}

#[derive(Deserialize)]
pub struct Quel {
    projet: Option<String>,
}

async fn projet_connu(pool: &PgPool, cle: &str) -> Result<String, ApiErreur> {
    sqlx::query_scalar("SELECT nom FROM media_content.librafrica_projet WHERE cle = $1")
        .bind(cle)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| invalide("Choisissez un projet."))
}

/// `GET /api/librafrica/projets?projet=` : le nombre d'études de chaque projet ;
/// avec `projet`, ses études, les recherches utiles et les projets annoncés.
pub async fn projets(pool: web::Data<PgPool>, req: HttpRequest, quel: web::Query<Quel>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = extraire_utilisateur_id(&req);
    let comptes: BTreeMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "SELECT x.cle, COUNT(l.id) FROM media_content.librafrica_projet x
           LEFT JOIN media_content.livre l ON l.projet = x.cle AND l.famille_cle = 'commande' AND l.etat = 'publie' AND l.deleted_at IS NULL
          GROUP BY x.cle",
    )
    .fetch_all(p)
    .await?
    .into_iter()
    .collect();
    let Some(cle) = quel.into_inner().projet.filter(|c| !c.is_empty()) else {
        return Ok(ok(json!({ "comptes": comptes, "etudes": [], "recherches": [], "annonces": [] })));
    };
    projet_connu(p, &cle).await?;

    type Reste = (Uuid, Vec<String>, Json<Vec<Chiffre>>, bool);
    let restes: Vec<Reste> = sqlx::query_as(
        "SELECT id, a_refaire, chiffres, auteur_accord_le IS NOT NULL AND cree_par IS DISTINCT FROM $2 FROM media_content.livre
          WHERE projet = $1 AND etat = 'publie' AND deleted_at IS NULL",
    )
    .bind(&cle)
    .bind(moi)
    .fetch_all(p)
    .await?;
    let (mut etudes, mut recherches) = (Vec::new(), Vec::new());
    for t in titres_en_ligne(p).await? {
        let Some((id, a_refaire, chiffres, joignable)) = restes.iter().find(|r| r.0 == t.id).cloned() else { continue };
        if t.famille_cle.as_deref() == Some("commande") {
            etudes.push(Etude {
                id,
                commandee_par: t.commandee_par.clone(),
                a_reprendre: t.a_reprendre.clone(),
                a_refaire,
                chiffres: chiffres.0,
                conseils: t.metiers_textes.clone(),
                joignable,
                carte: t.carte(None),
            });
        } else {
            recherches.push(t.carte(None));
        }
    }
    let annonces: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', a.id, 'qui', a.qui, 'pays', a.pays, 'associes', a.associes,
                    'mois', to_char(a.prevu_le, 'YYYY-MM'), 'mienne', a.membre_id IS NOT DISTINCT FROM $2,
                    'demandee', EXISTS (SELECT 1 FROM media_content.librafrica_contact c WHERE c.annonce_id = a.id AND c.membre_id = $2))
                    ORDER BY a.prevu_le, a.created_at), '[]')
           FROM media_content.librafrica_annonce a JOIN iam.utilisateur u ON u.id = a.membre_id AND u.deleted_at IS NULL
          WHERE a.projet = $1 AND {VIVANTE}"
    ))
    .bind(&cle)
    .bind(moi)
    .fetch_one(p)
    .await?;
    Ok(ok(json!({ "comptes": comptes, "etudes": etudes, "recherches": recherches, "annonces": annonces })))
}

// ── L'auteur dit ce que son étude apporte à un autre projet ─────────────────

/// Des lignes courtes, sans vide ni doublon.
fn lignes(l: &[String], manque: &str) -> Result<Vec<String>, ApiErreur> {
    let mut v: Vec<String> = Vec::new();
    for x in l.iter().filter(|x| !x.trim().is_empty()) {
        let x = phrase(x, 120, manque)?;
        if !v.contains(&x) {
            v.push(x);
        }
    }
    if v.len() > LIGNES_MAX { Err(invalide("Six lignes au plus dans chaque liste.")) } else { Ok(v) }
}

/// Un nom et sa valeur, ou rien : un chiffre à moitié écrit est refusé.
fn chiffres_propres(l: &[Chiffre]) -> Result<Vec<Chiffre>, ApiErreur> {
    let manque = "Chaque chiffre a un nom et une valeur.";
    let mut v: Vec<Chiffre> = Vec::new();
    for c in l.iter().filter(|c| !(c.nom.trim().is_empty() && c.valeur.trim().is_empty())) {
        // Un grand nombre n'est pas un numéro de téléphone : `phrase` le refuserait.
        let court = |x: &str, max: usize| {
            let t = x.split_whitespace().collect::<Vec<_>>().join(" ");
            if t.is_empty() {
                Err(invalide(manque))
            } else if t.chars().count() > max || t.contains('@') || t.contains("://") {
                Err(invalide("Un chiffre s’écrit court, sans lien ni courriel."))
            } else {
                Ok(t)
            }
        };
        let c = Chiffre { nom: court(&c.nom, 60)?, valeur: court(&c.valeur, 60)? };
        if v.iter().any(|x| x.nom.to_lowercase() == c.nom.to_lowercase()) {
            return Err(invalide("Un chiffre est écrit deux fois."));
        }
        v.push(c);
    }
    if v.len() > CHIFFRES_MAX { Err(invalide("Douze chiffres au plus.")) } else { Ok(v) }
}

type MonProjet = (Option<String>, bool, Vec<String>, Vec<String>, Json<Vec<Chiffre>>);
async fn mon_titre(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<MonProjet, ApiErreur> {
    sqlx::query_as(
        "SELECT projet, famille_cle IS NOT DISTINCT FROM 'commande', a_reprendre, a_refaire, chiffres FROM media_content.livre
          WHERE id = $1 AND cree_par = $2 AND auteur_accord_le IS NOT NULL AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Seul l’auteur écrit ces lignes.".into()))
}

/// `GET /api/librafrica/titres/{id}/projet` : pour l'auteur, avec les noms de
/// chiffres déjà employés pour ce projet (deux études se comparent mieux ainsi).
pub async fn mon_projet(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (projet, commande, a_reprendre, a_refaire, chiffres) = mon_titre(p, chemin.into_inner(), moi).await?;
    let noms: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT l.projet::TEXT, c->>'nom' FROM media_content.livre l, jsonb_array_elements(l.chiffres) c
          WHERE l.projet IS NOT NULL AND l.etat = 'publie' AND l.deleted_at IS NULL ORDER BY 1, 2",
    )
    .fetch_all(p)
    .await?;
    let mut connus: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (k, n) in noms {
        connus.entry(k).or_default().push(n);
    }
    Ok(ok(json!({ "projet": projet, "commande": commande, "a_reprendre": a_reprendre, "a_refaire": a_refaire, "chiffres": chiffres.0, "noms": connus })))
}

#[derive(Deserialize)]
pub struct Apport {
    projet: Option<String>,
    #[serde(default)]
    a_reprendre: Vec<String>,
    #[serde(default)]
    a_refaire: Vec<String>,
    #[serde(default)]
    chiffres: Vec<Chiffre>,
}

/// `PUT /api/librafrica/titres/{id}/projet` : ce qui n'est pas envoyé est retiré.
pub async fn ecrire_projet(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Apport>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let commande = mon_titre(p, id, moi).await?.1;
    let c = corps.into_inner();
    let projet = c.projet.filter(|x| !x.is_empty());
    if let Some(x) = &projet {
        projet_connu(p, x).await?;
    }
    // Seule une étude commandée se compare ; un autre travail dit seulement à quoi il sert.
    let (reprendre, refaire, chiffres) = if commande && projet.is_some() {
        let manque = "Écrivez une ligne.";
        (lignes(&c.a_reprendre, manque)?, lignes(&c.a_refaire, manque)?, chiffres_propres(&c.chiffres)?)
    } else {
        Default::default()
    };
    sqlx::query("UPDATE media_content.livre SET projet = $2, a_reprendre = $3, a_refaire = $4, chiffres = $5, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(&projet)
        .bind(&reprendre)
        .bind(&refaire)
        .bind(Json(chiffres))
        .execute(p)
        .await?;
    Ok(ok(json!({})))
}

// ── Les projets annoncés ────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Annonce {
    qui: String,
    projet: String,
    pays: String,
    #[serde(default)]
    associes: Vec<String>,
    /// « 2027-03 »
    mois: String,
}

/// Le premier jour du mois, entre ce mois-ci et dans dix ans.
fn mois_prevu(mois: &str, aujourd_hui: NaiveDate) -> Option<NaiveDate> {
    let d = NaiveDate::parse_from_str(&format!("{mois}-01"), "%Y-%m-%d").ok()?;
    let debut = aujourd_hui.with_day(1)?;
    (d >= debut && d <= debut.checked_add_months(Months::new(120))?).then_some(d)
}

/// `POST /api/librafrica/annonces` : ceux qui préparent la même étude sont prévenus.
pub async fn annoncer(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Annonce>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let c = corps.into_inner();
    let nom = projet_connu(p, &c.projet).await?;
    let qui = phrase(&c.qui, 120, "Dites qui vous êtes.")?;
    let pays = c.pays.trim().to_uppercase();
    let mut associes: Vec<String> = c.associes.iter().map(|x| x.trim().to_uppercase()).filter(|x| *x != pays).collect();
    associes.sort();
    associes.dedup();
    if associes.len() > ASSOCIES_MAX {
        return Err(invalide("Dix territoires associés au plus."));
    }
    let connus: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_content.librafrica_territoire WHERE code::TEXT = ANY($1)")
        .bind([associes.as_slice(), &[pays.clone()]].concat())
        .fetch_one(p)
        .await?;
    if connus != associes.len() as i64 + 1 {
        return Err(invalide("Choisissez un pays."));
    }
    let prevu_le = mois_prevu(&c.mois, Utc::now().date_naive()).ok_or_else(|| invalide("Choisissez un mois à venir."))?;
    pas_trop(p, "librafrica_annonce", moi).await?;

    let mut tx = p.begin().await?;
    // Un envoi à la fois par membre, sinon deux clics passent la limite.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('librafrica_annonce:' || $1::TEXT, 0))").bind(moi).execute(&mut *tx).await?;
    let (ouvertes, deja): (i64, bool) = sqlx::query_as(&format!(
        "SELECT COUNT(*), COALESCE(BOOL_OR(a.projet = $2 AND a.pays = $3), FALSE) FROM media_content.librafrica_annonce a WHERE a.membre_id = $1 AND {VIVANTE}"
    ))
    .bind(moi)
    .bind(&c.projet)
    .bind(&pays)
    .fetch_one(&mut *tx)
    .await?;
    if deja {
        return Err(ApiErreur::Conflit("Vous avez déjà annoncé ce projet dans ce pays.".into()));
    }
    if ouvertes >= ANNONCES_OUVERTES {
        return Err(ApiErreur::LimiteAtteinte("Vous avez cinq projets annoncés. Retirez-en un d’abord.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_annonce (membre_id, qui, projet, pays, associes, prevu_le) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(moi)
    .bind(&qui)
    .bind(&c.projet)
    .bind(&pays)
    .bind(&associes)
    .bind(prevu_le)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    let voisins: Vec<Uuid> = sqlx::query_scalar(&format!(
        "SELECT DISTINCT a.membre_id FROM media_content.librafrica_annonce a
          WHERE a.projet = $1 AND a.membre_id <> $2 AND {VIVANTE}
            AND NOT EXISTS (SELECT 1 FROM social.blocage b WHERE (b.bloqueur_id = a.membre_id AND b.bloque_id = $2) OR (b.bloqueur_id = $2 AND b.bloque_id = a.membre_id))
          LIMIT 200"
    ))
    .bind(&c.projet)
    .bind(moi)
    .fetch_all(p)
    .await?;
    let m = format!("{qui} prépare la même étude que vous : {nom}.");
    for v in voisins {
        creer_notification_de(p, v, moi, "librafrica.projet", &m, Some(&format!("{PAGE}?vue=projets&projet={}", c.projet))).await;
    }
    Ok(ok(json!({ "id": id })))
}

/// Écrit dans la messagerie des deux membres ; rien ne dit qu'il y a un blocage.
async fn transmettre(pool: &PgPool, sse: &RegistreSse, moi: Uuid, a: Uuid, texte: &str) -> Result<Uuid, ApiErreur> {
    if bloques(pool, moi, a).await? {
        return Err(ApiErreur::NonTrouve("Cette personne n’est pas joignable.".into()));
    }
    ecrire(pool, sse, moi, a, texte).await
}

/// `POST /api/librafrica/annonces/{id}/contact` : « Entrer en contact », une fois.
pub async fn joindre(pool: web::Data<PgPool>, sse: web::Data<RegistreSse>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (a, projet, nom): (Uuid, String, String) = sqlx::query_as(&format!(
        "SELECT a.membre_id, a.projet::TEXT, x.nom::TEXT FROM media_content.librafrica_annonce a
           JOIN media_content.librafrica_projet x ON x.cle = a.projet
           JOIN iam.utilisateur u ON u.id = a.membre_id AND u.deleted_at IS NULL
          WHERE a.id = $1 AND {VIVANTE}"
    ))
    .bind(id)
    .fetch_optional(p)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Ce projet n’est plus annoncé.".into()))?;
    if a == moi {
        return Err(invalide("Ce projet est le vôtre."));
    }
    pas_trop(p, "librafrica_contact", moi).await?;
    if bloques(p, moi, a).await? {
        return Err(ApiErreur::NonTrouve("Cette personne n’est pas joignable.".into()));
    }
    let neuf = sqlx::query("INSERT INTO media_content.librafrica_contact (membre_id, annonce_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(moi)
        .bind(id)
        .execute(p)
        .await?
        .rows_affected();
    if neuf == 0 {
        return Err(ApiErreur::Conflit("Votre demande est déjà partie.".into()));
    }
    let lien = format!("{PAGE}?vue=projets&projet={projet}");
    let conversation = transmettre(p, &sse, moi, a, &format!("Bonjour. Je prépare la même étude que vous : {nom}. Pouvons-nous en parler ? {lien}")).await?;
    Ok(ok(json!({ "conversation": conversation })))
}

#[derive(Deserialize)]
pub struct Mot {
    texte: String,
}

/// `POST /api/librafrica/titres/{id}/message` : écrire à l'auteur d'un titre.
/// Privé : un lien ou un numéro y ont leur place.
pub async fn parler(pool: web::Data<PgPool>, sse: web::Data<RegistreSse>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Mot>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let texte = corps.texte.trim();
    if texte.is_empty() {
        return Err(invalide("Écrivez votre question."));
    }
    if texte.chars().count() > 1000 {
        return Err(invalide("Votre question est trop longue : 1 000 signes au plus."));
    }
    let (auteur, titre, r) = en_ligne(p, id).await?;
    let a = auteur.ok_or_else(|| ApiErreur::NonTrouve("Son auteur n’est pas encore sur Librafrica.".into()))?;
    if a == moi {
        return Err(invalide("Ce travail est le vôtre."));
    }
    pas_trop(p, "librafrica_contact", moi).await?;
    let conversation = transmettre(p, &sse, moi, a, &format!("À propos de « {titre} » ({PAGE}?titre={r}) :\n{texte}")).await?;
    sqlx::query("INSERT INTO media_content.librafrica_contact (membre_id, livre_id) VALUES ($1, $2)").bind(moi).bind(id).execute(p).await?;
    Ok(ok(json!({ "conversation": conversation })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(nom: &str, valeur: &str) -> Chiffre {
        Chiffre { nom: nom.into(), valeur: valeur.into() }
    }

    #[test]
    fn un_chiffre_est_entier_ou_absent() {
        assert_eq!(chiffres_propres(&[c("", " "), c(" Longueur ", "18,4  km")]).unwrap(), vec![c("Longueur", "18,4 km")]);
        assert_eq!(chiffres_propres(&[c("Population", "12 785 278 habitants")]).unwrap().len(), 1);
        assert!(chiffres_propres(&[c("Stations", "")]).is_err());
        assert!(chiffres_propres(&[c("", "23")]).is_err());
        assert!(chiffres_propres(&[c("Stations", "23"), c("stations", "21")]).is_err());
        assert!(chiffres_propres(&[c("Site", "https://exemple.org")]).is_err());
    }

    #[test]
    fn un_projet_est_a_venir() {
        let j = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        assert_eq!(mois_prevu("2026-12", j), NaiveDate::from_ymd_opt(2026, 12, 1));
        assert!(mois_prevu("2026-11", j).is_none());
        assert!(mois_prevu("2036-12", j).is_some());
        assert!(mois_prevu("2037-01", j).is_none());
        assert!(mois_prevu("mars", j).is_none());
    }

    #[test]
    fn des_lignes_courtes_sans_doublon() {
        let l = |v: &[&str]| lignes(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>(), "x");
        assert_eq!(l(&["Le plan", "", "Le plan"]).unwrap(), vec!["Le plan"]);
        assert!(l(&["a", "b", "c", "d", "e", "f", "g"]).is_err());
    }
}
