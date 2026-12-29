//! Librafrica, étape 10 (migration 113) : la seconde soutenance.
//!
//! Librafrica ne construit aucune visioconférence : la rencontre est un
//! évènement d'Africalive, créé SEULEMENT quand l'auteur a dit oui
//! (`ouvrir`). Avant, l'invitation n'est lue que par celui qui invite et par
//! l'auteur. L'auteur reprend son accord quand il veut : l'évènement disparaît.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::config::SmtpConfig;
use crate::errors::ApiErreur;
use crate::handlers::humantech::membre_actif;
use crate::handlers::librafrica_acces::{NOM, REF};
use crate::handlers::librafrica_depot::{invalide, ok, page, PAGE};
use crate::handlers::librafrica_jeux::cartes;
use crate::handlers::librafrica_usages::{en_ligne, pas_trop, phrase};
use crate::models::admin::evenement::generer_slug;
use crate::models::notification::{creer_notification, creer_notification_de};

const PUBLICS: [&str; 8] = ["mairie", "admin", "dev", "prof", "etu", "asso", "entre", "presse"];
const DUREE_HEURES: i64 = 2;
/// Un évènement encore visible sur Africalive (`e`).
const VIVANT: &str = "e.deleted_at IS NULL AND e.etat = 'publie'";

fn absente() -> ApiErreur {
    ApiErreur::NonTrouve("Cette rencontre n’existe plus.".into())
}

/// Au moins une heure d'avance, un an au plus.
fn date_possible(d: DateTime<Utc>, maintenant: DateTime<Utc>) -> bool {
    d >= maintenant + Duration::hours(1) && d <= maintenant + Duration::days(366)
}
fn date_valide(d: DateTime<Utc>) -> Result<DateTime<Utc>, ApiErreur> {
    if date_possible(d, Utc::now()) { Ok(d) } else { Err(invalide("Choisissez une date à venir, dans l’année.")) }
}

fn publics_propres(l: &[String]) -> Result<Vec<String>, ApiErreur> {
    let pris: Vec<String> = PUBLICS.iter().filter(|p| l.iter().any(|x| x == *p)).map(|p| p.to_string()).collect();
    if pris.is_empty() || l.iter().any(|x| !PUBLICS.contains(&x.as_str())) {
        return Err(invalide("Choisissez au moins un public."));
    }
    Ok(pris)
}

#[derive(Deserialize)]
pub struct Invitation {
    lieu: String,
    mode: String,
    publics: Vec<String>,
    debut: Option<DateTime<Utc>>,
    /// Titres du même sujet dont on invite l'auteur (cote ou adresse).
    #[serde(default)]
    titres: Vec<String>,
    #[serde(default)]
    noms: Vec<String>,
    lecture: Option<Uuid>,
}

#[derive(FromRow)]
struct Rencontre {
    id: Uuid,
    livre_id: Uuid,
    membre_id: Uuid,
    lecture_id: Option<Uuid>,
    lieu: String,
    mode: String,
    prevenir: Vec<Uuid>,
    debut: Option<DateTime<Utc>>,
    propose: Option<DateTime<Utc>>,
    etat: String,
    evenement_id: Option<Uuid>,
    compte_rendu: Option<String>,
    rendu_accepte_le: Option<DateTime<Utc>>,
    auteur: Uuid,
    titre: String,
    reference: String,
    probleme: Option<String>,
}

/// La rencontre, verrouillée, pour l'une de ses deux personnes seulement.
async fn verrouiller(cx: &mut PgConnection, id: Uuid, moi: Uuid) -> Result<Rencontre, ApiErreur> {
    sqlx::query_as(&format!(
        "SELECT x.id, x.livre_id, x.membre_id, x.lecture_id, x.lieu, x.mode, x.prevenir, x.debut, x.propose, x.etat, x.evenement_id, x.compte_rendu, x.rendu_accepte_le,
                l.cree_par AS auteur, COALESCE(l.titre_court, l.titre) AS titre, {REF} AS reference, l.probleme
           FROM media_content.librafrica_rencontre x JOIN media_content.livre l ON l.id = x.livre_id
          WHERE x.id = $1 AND $2 IN (x.membre_id, l.cree_par) AND l.auteur_accord_le IS NOT NULL AND l.etat = 'publie' AND l.deleted_at IS NULL
            FOR UPDATE OF x"
    ))
    .bind(id)
    .bind(moi)
    .fetch_optional(cx)
    .await?
    .ok_or_else(absente)
}

fn vers(id: Uuid) -> String {
    format!("{PAGE}?vue=seconde&rencontre={id}")
}

/// L'accord est donné : la rencontre naît sur Africalive, au nom de qui invite.
async fn ouvrir(cx: &mut PgConnection, smtp: &SmtpConfig, r: &Rencontre, debut: DateTime<Utc>) -> Result<Uuid, ApiErreur> {
    let (format, suivi) = match r.mode.as_str() {
        "place" => ("presentiel", "sur_place"),
        "deux" => ("hybride", "africalive"),
        _ => ("en_ligne", "africalive"),
    };
    let titre: String = format!("Rencontre avec l’auteur : {}", r.titre).chars().take(200).collect();
    let mut texte = format!("{} invite l’auteur de « {} » à présenter son travail et à répondre à vos questions.", r.lieu, r.titre);
    if let Some(p) = &r.probleme {
        texte.push_str("\n\n");
        texte.push_str(p);
    }
    let evenement: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.evenement (titre, slug, description, format, adresse, date_heure_debut, date_heure_fin, type_organisateur, contact_nom, contact_site_web, etat, cree_par, suivi)
         VALUES ($1, $2, $3, $4::media_content.format_evenement, $5, $6, $7, 'organisation'::media_content.type_organisateur, $8, $9, 'publie', $10, $11) RETURNING id",
    )
    .bind(&titre)
    .bind(format!("{}-{}", generer_slug(&titre), &r.id.simple().to_string()[..8]))
    .bind(&texte)
    .bind(format)
    .bind((r.mode != "ligne").then_some(&r.lieu))
    .bind(debut)
    .bind(debut + Duration::hours(DUREE_HEURES))
    .bind(&r.lieu)
    .bind(page(smtp, &format!("titre={}", r.reference)))
    .bind(r.membre_id)
    .bind(suivi)
    .fetch_one(&mut *cx)
    .await?;
    sqlx::query("UPDATE media_content.librafrica_rencontre SET etat = 'acceptee', debut = $2, propose = NULL, decide_le = NOW(), evenement_id = $3 WHERE id = $1")
        .bind(r.id)
        .bind(debut)
        .bind(evenement)
        .execute(cx)
        .await?;
    Ok(evenement)
}

/// Les autres auteurs invités et le groupe de lecture l'apprennent après l'accord, jamais avant.
async fn annoncer(pool: &PgPool, r: &Rencontre, evenement: Uuid) {
    let mut a: Vec<Uuid> = r.prevenir.clone();
    if let Some(l) = r.lecture_id {
        a.extend(sqlx::query_scalar::<_, Uuid>("SELECT membre_id FROM media_content.librafrica_part WHERE lecture_id = $1 AND (lignes IS NOT NULL OR jusqu_au > NOW())").bind(l).fetch_all(pool).await.unwrap_or_default());
    }
    a.sort();
    a.dedup();
    let m = format!("{} vous invite à une rencontre avec l’auteur de « {} ».", r.lieu, r.titre);
    for x in a.into_iter().filter(|x| *x != r.auteur && *x != r.membre_id) {
        creer_notification(pool, x, "librafrica.rencontre", &m, Some(&format!("/evenements/{evenement}"))).await;
    }
}

/// `POST /api/librafrica/titres/{id}/rencontres`
pub async fn inviter(pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Invitation>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (livre, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, titre, _) = en_ligne(p, livre).await?;
    let Some(auteur) = auteur else {
        return Err(ApiErreur::Conflit("Ce titre n’a pas encore son auteur ici : il ne peut pas répondre.".into()));
    };
    let lieu = phrase(&corps.lieu, 120, "Dites qui invite.")?;
    if !["ligne", "place", "deux"].contains(&corps.mode.as_str()) {
        return Err(invalide("Choisissez en ligne ou sur place."));
    }
    let publics = publics_propres(&corps.publics)?;
    let debut = corps.debut.map(date_valide).transpose()?;
    if corps.noms.len() > 10 || corps.titres.len() > 4 {
        return Err(invalide("Dix personnes au plus."));
    }
    let mut invites = Vec::new();
    for n in corps.noms.iter().filter(|n| !n.trim().is_empty()) {
        invites.push(phrase(n, 80, "Écrivez un nom.")?);
    }
    let autres: Vec<(Uuid, String)> = sqlx::query_as(&format!(
        "SELECT DISTINCT l.cree_par, COALESCE(l.auteurs, {NOM}) FROM media_content.livre l JOIN iam.utilisateur u ON u.id = l.cree_par AND u.deleted_at IS NULL
          WHERE {REF} = ANY($1) AND l.auteur_accord_le IS NOT NULL AND l.etat = 'publie' AND l.deleted_at IS NULL AND l.cree_par NOT IN ($2, $3)"
    ))
    .bind(&corps.titres)
    .bind(moi)
    .bind(auteur)
    .fetch_all(p)
    .await?;
    let prevenir: Vec<Uuid> = autres.iter().map(|x| x.0).collect();
    invites.extend(autres.into_iter().map(|x| x.1));
    if let Some(l) = corps.lecture {
        let mienne: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media_content.librafrica_lecture WHERE id = $1 AND membre_id = $2 AND livre_id = $3 AND retire_le IS NULL)")
            .bind(l)
            .bind(moi)
            .bind(livre)
            .fetch_one(p)
            .await?;
        if !mienne {
            return Err(invalide("Seul celui qui a formé le groupe peut le réunir."));
        }
    }
    // L'auteur qui invite chez lui donne son accord en invitant : il lui faut une date.
    let sien = auteur == moi;
    if sien && debut.is_none() {
        return Err(invalide("Choisissez le jour et l’heure."));
    }
    pas_trop(p, "librafrica_rencontre", moi).await?;
    let mut tx = p.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_rencontre (livre_id, membre_id, lecture_id, lieu, mode, publics, invites, prevenir, debut)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(livre)
    .bind(moi)
    .bind(corps.lecture)
    .bind(&lieu)
    .bind(&corps.mode)
    .bind(&publics)
    .bind(&invites)
    .bind(&prevenir)
    .bind(debut)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiErreur::Conflit("Votre invitation attend déjà la réponse de l’auteur.".into()))?;
    if let (true, Some(d)) = (sien, debut) {
        let r = verrouiller(&mut tx, id, moi).await?;
        let e = ouvrir(&mut tx, &smtp, &r, d).await?;
        tx.commit().await?;
        annoncer(p, &r, e).await;
    } else {
        tx.commit().await?;
        creer_notification_de(p, auteur, moi, "librafrica.rencontre", &format!("{lieu} vous invite à présenter « {titre} ». Répondez quand vous voulez."), Some(&vers(id))).await;
    }
    Ok(ok(json!({ "id": id, "acceptee": sien })))
}

/// `GET /api/librafrica/rencontres/{id}` : pour celui qui invite et pour l'auteur.
pub async fn lire(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (livre, corps): (Uuid, Value) = sqlx::query_as(&format!(
        "SELECT x.livre_id, jsonb_build_object('id', x.id, 'lieu', x.lieu, 'mode', x.mode, 'publics', x.publics, 'invites', x.invites, 'debut', x.debut, 'propose', x.propose,
                'etat', CASE WHEN x.etat = 'acceptee' AND e.id IS NULL THEN 'annulee' ELSE x.etat END, 'evenement', e.id, 'par', {NOM},
                'auteur', l.cree_par = $2, 'invite', x.membre_id = $2, 'passee', COALESCE(e.date_heure_debut < NOW(), FALSE), 'compte_rendu', x.compte_rendu,
                'rendu_accepte', x.rendu_accepte_le IS NOT NULL, 'replay', e.enregistrement_url)
           FROM media_content.librafrica_rencontre x JOIN media_content.livre l ON l.id = x.livre_id JOIN iam.utilisateur u ON u.id = x.membre_id
           LEFT JOIN media_content.evenement e ON e.id = x.evenement_id AND {VIVANT}
          WHERE x.id = $1 AND $2 IN (x.membre_id, l.cree_par) AND l.auteur_accord_le IS NOT NULL AND l.etat = 'publie' AND l.deleted_at IS NULL"
    ))
    .bind(id)
    .bind(moi)
    .fetch_optional(p)
    .await?
    .ok_or_else(absente)?;
    let titre = cartes(p, &[livre]).await?.into_iter().next().map(|x| x.1);
    Ok(ok(json!({ "titre": titre, "rencontre": corps })))
}

#[derive(Deserialize)]
pub struct Reponse {
    /// oui, non, ou date (l'auteur en propose une autre).
    reponse: String,
    debut: Option<DateTime<Utc>>,
}

/// `POST /api/librafrica/rencontres/{id}/reponse` : l'auteur d'abord ; celui qui
/// invite répond seulement à une autre date proposée par l'auteur.
pub async fn repondre(pool: web::Data<PgPool>, smtp: web::Data<SmtpConfig>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Reponse>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let mut tx = p.begin().await?;
    let r = verrouiller(&mut tx, id, moi).await?;
    let attendue = match r.etat.as_str() {
        "attente" => r.auteur == moi,
        "date" => r.membre_id == moi,
        _ => false,
    };
    if !attendue {
        return Err(ApiErreur::Conflit("Cette invitation n’attend pas votre réponse.".into()));
    }
    let autre = if r.auteur == moi { r.membre_id } else { r.auteur };
    let (mot, evenement) = match corps.reponse.as_str() {
        "oui" => {
            let d = if r.etat == "date" { r.propose } else { r.debut }.ok_or_else(|| invalide("Proposez d’abord une date."))?;
            if !date_possible(d, Utc::now()) {
                return Err(invalide("Cette date est passée. Proposez-en une autre."));
            }
            let e = ouvrir(&mut tx, &smtp, &r, d).await?;
            (format!("La rencontre autour de « {} » est acceptée. Elle est ouverte sur Africalive.", r.titre), Some(e))
        }
        "non" => {
            sqlx::query("UPDATE media_content.librafrica_rencontre SET etat = 'refusee', decide_le = NOW() WHERE id = $1").bind(id).execute(&mut *tx).await?;
            (format!("La rencontre autour de « {} » n’aura pas lieu.", r.titre), None)
        }
        "date" if r.etat == "attente" => {
            let d = date_valide(corps.debut.ok_or_else(|| invalide("Choisissez le jour et l’heure."))?)?;
            sqlx::query("UPDATE media_content.librafrica_rencontre SET etat = 'date', propose = $2 WHERE id = $1").bind(id).bind(d).execute(&mut *tx).await?;
            (format!("L’auteur de « {} » accepte, à une autre date. Dites-lui si elle vous va.", r.titre), None)
        }
        _ => return Err(invalide("Réponse inconnue.")),
    };
    tx.commit().await?;
    creer_notification_de(p, autre, moi, "librafrica.rencontre", &mot, Some(&vers(id))).await;
    if let Some(e) = evenement {
        annoncer(p, &r, e).await;
    }
    Ok(ok(json!({ "evenement": evenement })))
}

/// `DELETE /api/librafrica/rencontres/{id}` : l'un ou l'autre y met fin ; l'évènement disparaît d'Africalive.
pub async fn annuler(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let mut tx = p.begin().await?;
    let r = verrouiller(&mut tx, id, moi).await?;
    if !["attente", "date", "acceptee"].contains(&r.etat.as_str()) {
        return Err(absente());
    }
    sqlx::query("UPDATE media_content.librafrica_rencontre SET etat = 'annulee', evenement_id = NULL, decide_le = NOW() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    if let Some(e) = r.evenement_id {
        sqlx::query("UPDATE media_content.evenement SET deleted_at = NOW(), updated_at = NOW() WHERE id = $1 AND deleted_at IS NULL").bind(e).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let autre = if r.auteur == moi { r.membre_id } else { r.auteur };
    if autre != moi {
        creer_notification_de(p, autre, moi, "librafrica.rencontre", &format!("La rencontre autour de « {} » est annulée.", r.titre), Some(&vers(id))).await;
    }
    Ok(ok(json!({})))
}

#[derive(Deserialize)]
pub struct Rendu {
    texte: String,
}

/// `PUT /api/librafrica/rencontres/{id}/compte-rendu` : après la rencontre ; il attend l'accord de l'auteur.
pub async fn rendre_compte(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Rendu>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let texte = phrase(&corps.texte, 1500, "Écrivez ce qui s’est dit.")?;
    let mut tx = p.begin().await?;
    let r = verrouiller(&mut tx, id, moi).await?;
    if r.etat != "acceptee" || r.debut.is_none_or(|d| d > Utc::now()) {
        return Err(ApiErreur::Conflit("Le compte rendu s’écrit après la rencontre.".into()));
    }
    let sien = r.auteur == moi;
    if r.rendu_accepte_le.is_some() && !sien {
        return Err(ApiErreur::Conflit("L’auteur a accepté ce compte rendu : il ne change plus.".into()));
    }
    sqlx::query("UPDATE media_content.librafrica_rencontre SET compte_rendu = $2, rendu_accepte_le = CASE WHEN $3 THEN NOW() END WHERE id = $1").bind(id).bind(&texte).bind(sien).execute(&mut *tx).await?;
    tx.commit().await?;
    if !sien {
        creer_notification_de(p, r.auteur, moi, "librafrica.rencontre", &format!("Le compte rendu de la rencontre autour de « {} » attend votre accord.", r.titre), Some(&vers(id))).await;
    }
    Ok(ok(json!({ "accepte": sien })))
}

#[derive(Deserialize)]
pub struct Accord {
    accepter: bool,
}

/// `POST /api/librafrica/rencontres/{id}/compte-rendu/accord` : l'auteur seul ; un « non » l'efface.
pub async fn accorder(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>, corps: web::Json<Accord>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let mut tx = p.begin().await?;
    let r = verrouiller(&mut tx, id, moi).await?;
    if r.auteur != moi || r.compte_rendu.is_none() {
        return Err(absente());
    }
    sqlx::query("UPDATE media_content.librafrica_rencontre SET compte_rendu = CASE WHEN $2 THEN compte_rendu END, rendu_accepte_le = CASE WHEN $2 THEN NOW() END WHERE id = $1").bind(id).bind(corps.accepter).execute(&mut *tx).await?;
    tx.commit().await?;
    if r.membre_id != moi {
        let m = if corps.accepter { format!("Votre compte rendu est sur la fiche de « {} ». Merci.", r.titre) } else { format!("L’auteur ne garde pas le compte rendu de « {} ».", r.titre) };
        creer_notification_de(p, r.membre_id, moi, "librafrica.rencontre", &m, Some(&vers(id))).await;
    }
    Ok(ok(json!({})))
}

/// Ce que la fiche montre : les rencontres acceptées, encore sur Africalive.
pub(crate) async fn de_la_fiche(pool: &PgPool, livre: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('evenement', e.id, 'lieu', x.lieu, 'mode', x.mode, 'debut', e.date_heure_debut, 'passee', e.date_heure_debut < NOW(),
                'replay', CASE WHEN e.enregistrement_url ~ '^https://' THEN e.enregistrement_url END,
                'compte_rendu', CASE WHEN x.rendu_accepte_le IS NOT NULL THEN x.compte_rendu END) ORDER BY e.date_heure_debut DESC), '[]')
           FROM media_content.librafrica_rencontre x JOIN media_content.evenement e ON e.id = x.evenement_id AND {VIVANT}
          WHERE x.livre_id = $1 AND x.etat = 'acceptee'"
    ))
    .bind(livre)
    .fetch_one(pool)
    .await?)
}

/// La rencontre ouverte d'un groupe de lecture.
pub(crate) async fn du_groupe(pool: &PgPool, lecture: Uuid) -> Result<Option<Value>, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('evenement', e.id, 'debut', e.date_heure_debut) FROM media_content.librafrica_rencontre x JOIN media_content.evenement e ON e.id = x.evenement_id AND {VIVANT}
          WHERE x.lecture_id = $1 AND x.etat = 'acceptee' ORDER BY e.date_heure_debut DESC LIMIT 1"
    ))
    .bind(lecture)
    .fetch_optional(pool)
    .await?)
}

/// Mes rencontres : celles où j'invite, celles où l'on m'invite.
pub(crate) async fn miennes(pool: &PgPool, moi: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', x.id, 'titre', COALESCE(l.titre_court, l.titre), 'lieu', x.lieu, 'debut', COALESCE(e.date_heure_debut, x.propose, x.debut),
                'etat', CASE WHEN x.etat = 'acceptee' AND e.id IS NULL THEN 'annulee' ELSE x.etat END, 'evenement', e.id, 'passee', COALESCE(e.date_heure_debut < NOW(), FALSE),
                'a_moi', x.etat = 'attente' AND l.cree_par = $1 OR x.etat = 'date' AND x.membre_id = $1
                         OR x.etat = 'acceptee' AND l.cree_par = $1 AND x.compte_rendu IS NOT NULL AND x.rendu_accepte_le IS NULL) ORDER BY x.created_at DESC), '[]')
           FROM media_content.librafrica_rencontre x JOIN media_content.livre l ON l.id = x.livre_id AND l.etat = 'publie' AND l.deleted_at IS NULL AND l.auteur_accord_le IS NOT NULL
           LEFT JOIN media_content.evenement e ON e.id = x.evenement_id AND {VIVANT}
          WHERE $1 IN (x.membre_id, l.cree_par) AND x.created_at > NOW() - INTERVAL '1 year'"
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn librafrica_une_rencontre_a_une_date_a_venir() {
        let t = Utc::now();
        assert!(!date_possible(t - Duration::days(1), t));
        assert!(!date_possible(t + Duration::minutes(5), t));
        assert!(date_possible(t + Duration::days(30), t));
        assert!(!date_possible(t + Duration::days(500), t));
    }

    #[test]
    fn librafrica_les_publics_sont_connus_et_sans_doublon() {
        let l = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(publics_propres(&l(&["etu", "mairie", "etu"])).unwrap(), l(&["mairie", "etu"]));
        assert!(publics_propres(&l(&[])).is_err());
        assert!(publics_propres(&l(&["etu", "roi"])).is_err());
    }
}
