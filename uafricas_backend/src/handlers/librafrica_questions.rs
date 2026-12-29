//! Librafrica, étape 6 (migration 108) : les questions d'ici, « Trouver mon
//! sujet », « Me prévenir ».
//!
//! Lecture publique ; un compte pour poser, soutenir, réserver, suivre. Rien
//! n'attend l'équipe : une question paraît tout de suite, trois signalements
//! la masquent. Le rapprochement avec un travail est `services::librafrica::repond`.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{membre_actif, paragraphe};
use crate::handlers::librafrica::{en_ligne, Titre};
use crate::handlers::librafrica_depot::{borne, invalide, ok, PAGE};
use crate::models::notification::{creer_notification, creer_notification_de};
use crate::services::librafrica::{plat, repond, termes};

const QUESTIONS_PAR_JOUR: i64 = 5;
const SIGNALEMENTS_POUR_MASQUER: i64 = 3;
const SUJETS_A_LA_FOIS: i64 = 3;
const ALERTES_MAX: i64 = 30;
const PAR_PAGE: usize = 24;

#[derive(FromRow)]
struct Question {
    id: Uuid,
    pays: String,
    lieu: Option<String>,
    domaine: String,
    metier: String,
    texte: String,
    aussi: i64,
    moi_aussi: bool,
    mienne: bool,
    reserve_id: Option<Uuid>,
    reserve_par: Option<String>,
    reserve_moi: Option<bool>,
    reserve_jusqu_au: Option<DateTime<Utc>>,
}

/// `$1` : le lecteur, vide pour un visiteur.
const QUESTION_SQL: &str = "
SELECT q.id, q.pays::TEXT AS pays, q.lieu, q.domaine, q.metier, q.texte,
       (SELECT COUNT(*) FROM media_content.librafrica_question_aussi a WHERE a.question_id = q.id) AS aussi,
       EXISTS (SELECT 1 FROM media_content.librafrica_question_aussi a WHERE a.question_id = q.id AND a.membre_id = $1) AS moi_aussi,
       COALESCE(q.membre_id = $1, FALSE) AS mienne,
       s.id AS reserve_id, NULLIF(btrim(concat_ws(' ', u.prenom, u.nom)), '') AS reserve_par,
       s.membre_id = $1 AS reserve_moi, s.jusqu_au AS reserve_jusqu_au
  FROM media_content.librafrica_question q
  LEFT JOIN LATERAL (SELECT * FROM media_content.librafrica_sujet s
                      WHERE s.question_id = q.id AND s.rendu_le IS NULL AND s.jusqu_au > NOW()
                      ORDER BY s.reserve_le LIMIT 1) s ON TRUE
  LEFT JOIN iam.utilisateur u ON u.id = s.membre_id
 WHERE q.masquee_le IS NULL AND q.retiree_le IS NULL";

impl Question {
    /// Le travail qui en parle le mieux : le plus de mots communs, puis celui qui a sa minute.
    fn reponse<'a>(&self, titres: &'a [Titre]) -> Option<&'a Titre> {
        titres
            .iter()
            .map(|t| (t, t.mots_communs(&self.texte)))
            .filter(|(t, n)| repond(&self.pays, &self.domaine, &t.territoires, t.domaine_cle.as_deref(), *n))
            .max_by_key(|(t, n)| (*n, t.a_sa_minute()))
            .map(|(t, _)| t)
    }

    fn vue(&self, reponse: Option<&Titre>) -> Value {
        json!({
            "id": self.id, "pays": self.pays, "lieu": self.lieu, "domaine": self.domaine, "metier": self.metier, "texte": self.texte,
            "aussi": self.aussi, "moi_aussi": self.moi_aussi, "mienne": self.mienne,
            "reserve": self.reserve_id.map(|id| {
                let moi = self.reserve_moi == Some(true);
                json!({ "id": moi.then_some(id), "par": self.reserve_par, "moi": moi, "jusqu_au": self.reserve_jusqu_au })
            }),
            "reponse": reponse.map(|t| t.clone().carte(None)),
        })
    }
}

#[derive(Deserialize)]
pub struct Tri {
    /// `oui` : avec une réponse ; `non` : sans.
    #[serde(default)]
    reponse: String,
    #[serde(default)]
    pays: String,
    page: Option<usize>,
}

/// `GET /api/librafrica/questions`
pub async fn lister(pool: web::Data<PgPool>, req: HttpRequest, tri: web::Query<Tri>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let questions: Vec<Question> = sqlx::query_as(&format!("{QUESTION_SQL} AND ($2 = '' OR q.pays = $2) ORDER BY q.created_at DESC, q.id LIMIT 2000"))
        .bind(extraire_utilisateur_id(&req))
        .bind(tri.pays.to_uppercase())
        .fetch_all(p)
        .await?;
    let titres = en_ligne(p).await?;
    let vues: Vec<(&Question, Option<&Titre>)> = questions.iter().map(|q| (q, q.reponse(&titres))).collect();
    let (toutes, avec) = (vues.len(), vues.iter().filter(|(_, r)| r.is_some()).count());
    let gardees: Vec<_> = vues
        .into_iter()
        .filter(|(_, r)| match tri.reponse.as_str() {
            "oui" => r.is_some(),
            "non" => r.is_none(),
            _ => true,
        })
        .collect();
    let page = tri.page.unwrap_or(1).max(1);
    Ok(ok(json!({
        "questions": gardees.iter().skip((page - 1).saturating_mul(PAR_PAGE)).take(PAR_PAGE).map(|(q, r)| q.vue(*r)).collect::<Vec<_>>(),
        "pages": gardees.len().div_ceil(PAR_PAGE).max(1),
        "comptes": { "toutes": toutes, "avec": avec, "sans": toutes - avec },
    })))
}

#[derive(Deserialize)]
pub struct Proches {
    #[serde(default)]
    q: String,
    #[serde(default)]
    pays: String,
    #[serde(default)]
    domaine: String,
}

/// `GET /api/librafrica/questions/proches` : avant l'envoi, ce qui en parle déjà.
/// Avec un pays : ce pays seulement, même domaine ou mots communs.
pub async fn proches(pool: web::Data<PgPool>, f: web::Query<Proches>) -> Result<HttpResponse, ApiErreur> {
    let q: String = f.q.chars().take(140).collect();
    let pays = f.pays.to_uppercase();
    let mut l: Vec<(Titre, usize, bool)> = Vec::new();
    if !termes(&q).is_empty() {
        for t in en_ligne(pool.get_ref()).await? {
            let n = t.mots_communs(&q);
            let meme = !pays.is_empty() && f.domaine != "autre" && t.domaine_cle.as_deref() == Some(f.domaine.as_str());
            if (pays.is_empty() || t.territoires.contains(&pays)) && (n > 0 || meme) {
                l.push((t, n, meme));
            }
        }
    }
    l.sort_by_key(|(_, n, meme)| std::cmp::Reverse((*n, *meme)));
    Ok(ok(l.into_iter().take(3).map(|(t, ..)| t.carte(None)).collect::<Vec<_>>()))
}

#[derive(Deserialize)]
pub struct Nouvelle {
    pays: String,
    #[serde(default)]
    lieu: String,
    domaine: String,
    metier: String,
    texte: String,
}

async fn connus(pool: &PgPool, pays: &str, domaine: &str, metier: Option<&str>) -> Result<(), ApiErreur> {
    let (p, d, m): (bool, bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM media_content.librafrica_territoire WHERE code = $1),
                EXISTS (SELECT 1 FROM media_content.librafrica_domaine WHERE cle = $2),
                $3::TEXT IS NULL OR EXISTS (SELECT 1 FROM media_content.librafrica_metier WHERE cle = $3)",
    )
    .bind(pays)
    .bind(domaine)
    .bind(metier)
    .fetch_one(pool)
    .await?;
    match (p, d, m) {
        (false, ..) => Err(invalide("Choisissez un pays.")),
        (_, false, _) => Err(invalide("Choisissez un sujet.")),
        (_, _, false) => Err(invalide("Dites qui vous êtes.")),
        _ => Ok(()),
    }
}

/// Ni adresse, ni courriel, ni numéro : la question est publique.
pub(crate) fn propre(texte: &str) -> bool {
    let chiffres = texte.chars().filter(char::is_ascii_digit).count();
    !texte.contains('@') && !texte.contains("://") && !texte.to_lowercase().contains("www.") && chiffres < 8
}

/// `POST /api/librafrica/questions`
pub async fn poser(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Nouvelle>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let pays = corps.pays.trim().to_uppercase();
    connus(p, &pays, &corps.domaine, Some(&corps.metier)).await?;
    let texte = paragraphe(&corps.texte).split_whitespace().collect::<Vec<_>>().join(" ");
    let lieu = borne(&corps.lieu, 120, "Ce nom de lieu est trop long.")?;
    if termes(&texte).is_empty() {
        return Err(invalide("Écrivez votre question."));
    }
    if texte.chars().count() > 140 {
        return Err(invalide("Votre question est trop longue : 140 signes au plus."));
    }
    if !propre(&texte) || !lieu.as_deref().is_none_or(propre) {
        return Err(invalide("Une question est publique : sans lien, courriel ni numéro de téléphone."));
    }
    let (du_jour, deja): (i64, bool) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE created_at > NOW() - INTERVAL '24 hours'),
                COALESCE(BOOL_OR(LOWER(texte) = LOWER($2) AND pays = $3 AND retiree_le IS NULL), FALSE)
           FROM media_content.librafrica_question WHERE membre_id = $1",
    )
    .bind(moi)
    .bind(&texte)
    .bind(&pays)
    .fetch_one(p)
    .await?;
    if deja {
        return Err(ApiErreur::Conflit("Vous avez déjà posé cette question.".into()));
    }
    if du_jour >= QUESTIONS_PAR_JOUR {
        return Err(ApiErreur::LimiteAtteinte("Vous avez posé cinq questions aujourd’hui. Réessayez demain.".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_question (membre_id, pays, lieu, domaine, metier, texte) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(moi)
    .bind(&pays)
    .bind(&lieu)
    .bind(&corps.domaine)
    .bind(&corps.metier)
    .bind(&texte)
    .fetch_one(p)
    .await?;
    let q: Question = sqlx::query_as(&format!("{QUESTION_SQL} AND q.id = $2")).bind(Some(moi)).bind(id).fetch_one(p).await?;
    let titres = en_ligne(p).await?;
    Ok(ok(q.vue(q.reponse(&titres))))
}

/// Une question visible : son auteur, son texte, son pays, son domaine.
async fn visible(pool: &PgPool, id: Uuid) -> Result<(Uuid, String, String, String), ApiErreur> {
    sqlx::query_as(
        "SELECT membre_id, texte, pays::TEXT, domaine FROM media_content.librafrica_question
          WHERE id = $1 AND masquee_le IS NULL AND retiree_le IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette question n’est plus là.".into()))
}

/// `DELETE /api/librafrica/questions/{id}` : la sienne seulement, même masquée.
pub async fn retirer(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let n = sqlx::query("UPDATE media_content.librafrica_question SET retiree_le = NOW() WHERE id = $1 AND membre_id = $2 AND retiree_le IS NULL")
        .bind(chemin.into_inner())
        .bind(moi)
        .execute(p)
        .await?
        .rows_affected();
    if n == 0 { Err(ApiErreur::NonTrouve("Cette question n’est plus là.".into())) } else { Ok(ok(json!({}))) }
}

/// `POST /api/librafrica/questions/{id}/aussi` : une fois par membre.
pub async fn aussi(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    if visible(p, id).await?.0 == moi {
        return Err(invalide("Cette question est la vôtre."));
    }
    sqlx::query("INSERT INTO media_content.librafrica_question_aussi (question_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(moi)
        .execute(p)
        .await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_content.librafrica_question_aussi WHERE question_id = $1").bind(id).fetch_one(p).await?;
    Ok(ok(json!({ "aussi": n })))
}

/// `POST /api/librafrica/questions/{id}/signalements`
pub async fn signaler(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (id, moi) = (chemin.into_inner(), membre_actif(p, &req).await?);
    let (auteur, texte, ..) = visible(p, id).await?;
    if auteur == moi {
        return Err(invalide("Cette question est la vôtre."));
    }
    sqlx::query("INSERT INTO media_content.librafrica_question_signalement (question_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(moi)
        .execute(p)
        .await?;
    let masquee = sqlx::query(
        "UPDATE media_content.librafrica_question SET masquee_le = NOW()
          WHERE id = $1 AND masquee_le IS NULL
            AND (SELECT COUNT(*) FROM media_content.librafrica_question_signalement WHERE question_id = $1) >= $2",
    )
    .bind(id)
    .bind(SIGNALEMENTS_POUR_MASQUER)
    .execute(p)
    .await?
    .rows_affected()
        > 0;
    if masquee {
        let m = format!("Votre question « {texte} » a été signalée trois fois : elle est masquée. Vous pouvez la poser autrement.");
        creer_notification(p, auteur, "librafrica.question_masquee", &m, Some(&format!("{PAGE}?vue=demandes"))).await;
    }
    Ok(ok(json!({ "masquee": masquee })))
}

// ── Trouver mon sujet ───────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Terrain {
    pays: String,
    domaine: String,
}

/// `GET /api/librafrica/sujets?pays=&domaine=` : ce qui existe, ce qui manque.
pub async fn terrain(pool: web::Data<PgPool>, req: HttpRequest, f: web::Query<Terrain>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let (pays, moi) = (f.pays.to_uppercase(), extraire_utilisateur_id(&req));
    connus(p, &pays, &f.domaine, None).await?;
    let titres = en_ligne(p).await?;
    let du_domaine: Vec<&Titre> = titres.iter().filter(|t| t.domaine_cle.as_deref() == Some(f.domaine.as_str())).collect();
    let (ici, ailleurs): (Vec<&Titre>, Vec<&Titre>) = du_domaine.into_iter().partition(|t| t.territoires.contains(&pays));
    // D'abord une question que personne n'a réservée.
    let question: Option<Question> = sqlx::query_as(&format!(
        "{QUESTION_SQL} AND q.pays = $2 AND q.domaine = $3 AND s.id IS NULL
         ORDER BY (SELECT COUNT(*) FROM media_content.librafrica_question_aussi a WHERE a.question_id = q.id) DESC, q.created_at LIMIT 1"
    ))
    .bind(moi)
    .bind(&pays)
    .bind(&f.domaine)
    .fetch_optional(p)
    .await?;
    let reserves: Vec<(Uuid, Uuid, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, membre_id, jusqu_au FROM media_content.librafrica_sujet
          WHERE pays = $1 AND domaine = $2 AND rendu_le IS NULL AND jusqu_au > NOW() ORDER BY reserve_le DESC",
    )
    .bind(&pays)
    .bind(&f.domaine)
    .fetch_all(p)
    .await?;
    let autres = reserves.iter().filter(|r| Some(r.1) != moi).map(|r| r.1).collect::<std::collections::HashSet<_>>().len();
    Ok(ok(json!({
        "ici": ici.len(),
        "a_prolonger": ici.first().map(|t| (*t).clone().carte(None)),
        "ailleurs": ailleurs.first().map(|t| (*t).clone().carte(None)),
        "question": question.map(|q| json!({ "id": q.id, "texte": q.texte })),
        "autres": autres,
        "mien": reserves.iter().find(|r| Some(r.1) == moi).map(|r| json!({ "id": r.0, "jusqu_au": r.2 })),
    })))
}

#[derive(Deserialize)]
pub struct Reservation {
    #[serde(default)]
    pays: String,
    #[serde(default)]
    domaine: String,
    question: Option<Uuid>,
}

/// `POST /api/librafrica/sujets` : pour un an. Le pays et le domaine d'une question sont les siens.
pub async fn reserver(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Reservation>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (pays, domaine, posee) = match corps.question {
        Some(q) => {
            let (auteur, texte, pays, domaine) = visible(p, q).await?;
            (pays, domaine, Some((auteur, texte)))
        }
        None => {
            let pays = corps.pays.to_uppercase();
            connus(p, &pays, &corps.domaine, None).await?;
            (pays, corps.domaine.clone(), None)
        }
    };
    // Un envoi à la fois par question, et par membre : ni deux étudiants, ni un quatrième sujet.
    let mut tx = p.begin().await?;
    if let Some(q) = corps.question {
        sqlx::query("SELECT 1 FROM media_content.librafrica_question WHERE id = $1 FOR UPDATE").bind(q).execute(&mut *tx).await?;
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('librafrica_sujet:' || $1::TEXT, 0))").bind(moi).execute(&mut *tx).await?;
    let (miens, ce_sujet, prise): (i64, bool, bool) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE membre_id = $1),
                COALESCE(BOOL_OR(membre_id = $1 AND question_id IS NOT DISTINCT FROM $4 AND pays = $2 AND domaine = $3), FALSE),
                COALESCE(BOOL_OR($4 IS NOT NULL AND question_id = $4 AND membre_id <> $1), FALSE)
           FROM media_content.librafrica_sujet WHERE rendu_le IS NULL AND jusqu_au > NOW()",
    )
    .bind(moi)
    .bind(&pays)
    .bind(&domaine)
    .bind(corps.question)
    .fetch_one(&mut *tx)
    .await?;
    if prise {
        return Err(ApiErreur::Conflit("Un autre étudiant a réservé cette question. Elle redeviendra libre.".into()));
    }
    if ce_sujet {
        return Err(ApiErreur::Conflit("Vous avez déjà réservé ce sujet.".into()));
    }
    if miens >= SUJETS_A_LA_FOIS {
        return Err(ApiErreur::LimiteAtteinte("Trois sujets à la fois. Rendez-en un pour en réserver un autre.".into()));
    }
    let (id, fin): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO media_content.librafrica_sujet (membre_id, pays, domaine, question_id, jusqu_au)
         VALUES ($1, $2, $3, $4, NOW() + INTERVAL '1 year') RETURNING id, jusqu_au",
    )
    .bind(moi)
    .bind(&pays)
    .bind(&domaine)
    .bind(corps.question)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    if let Some((auteur, texte)) = posee.filter(|(a, _)| *a != moi) {
        let m = format!("Un étudiant prend votre question « {texte} » comme sujet d’étude.");
        creer_notification_de(p, auteur, moi, "librafrica.sujet", &m, Some(&format!("{PAGE}?vue=demandes"))).await;
    }
    Ok(ok(json!({ "id": id, "jusqu_au": fin })))
}

/// `DELETE /api/librafrica/sujets/{id}` : rendre un sujet, il redevient libre.
pub async fn rendre(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    sqlx::query("UPDATE media_content.librafrica_sujet SET rendu_le = NOW() WHERE id = $1 AND membre_id = $2 AND rendu_le IS NULL")
        .bind(chemin.into_inner())
        .bind(moi)
        .execute(p)
        .await?;
    Ok(ok(json!({})))
}

// ── Me prévenir ─────────────────────────────────────────────────────────────

/// `GET /api/librafrica/suivis` : mes questions, mes sujets, mes alertes.
pub async fn suivis(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let (questions, sujets, alertes): (Value, Value, Value) = sqlx::query_as(
        "SELECT COALESCE((SELECT jsonb_agg(jsonb_build_object('id', q.id, 'texte', q.texte, 'pays', q.pays, 'domaine', q.domaine, 'masquee', q.masquee_le IS NOT NULL,
                         'aussi', (SELECT COUNT(*) FROM media_content.librafrica_question_aussi a WHERE a.question_id = q.id)) ORDER BY q.created_at DESC)
                   FROM media_content.librafrica_question q WHERE q.membre_id = $1 AND q.retiree_le IS NULL), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', s.id, 'pays', s.pays, 'domaine', s.domaine, 'jusqu_au', s.jusqu_au, 'question', q.texte) ORDER BY s.reserve_le DESC)
                   FROM media_content.librafrica_sujet s LEFT JOIN media_content.librafrica_question q ON q.id = s.question_id AND q.masquee_le IS NULL AND q.retiree_le IS NULL
                  WHERE s.membre_id = $1 AND s.rendu_le IS NULL AND s.jusqu_au > NOW()), '[]'),
                COALESCE((SELECT jsonb_agg(jsonb_build_object('id', a.id, 'genre', a.genre, 'valeur', a.valeur) ORDER BY a.created_at DESC)
                   FROM media_content.librafrica_alerte a WHERE a.membre_id = $1), '[]')",
    )
    .bind(moi)
    .fetch_one(p)
    .await?;
    Ok(ok(json!({ "questions": questions, "sujets": sujets, "alertes": alertes })))
}

#[derive(Deserialize)]
pub struct Alerte {
    genre: String,
    valeur: String,
}

/// `POST /api/librafrica/alertes` : sur une recherche ou un pays.
pub async fn alerter(pool: web::Data<PgPool>, req: HttpRequest, corps: web::Json<Alerte>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    let valeur = match corps.genre.as_str() {
        "pays" => {
            let code = corps.valeur.to_uppercase();
            let connu: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media_content.librafrica_territoire WHERE code = $1)").bind(&code).fetch_one(p).await?;
            if !connu {
                return Err(invalide("Ce pays n’est pas dans la liste."));
            }
            code
        }
        // Sans accents ni majuscules : « Déchets » et « dechets » font une seule alerte.
        "recherche" => plat(&corps.valeur).split_whitespace().collect::<Vec<_>>().join(" "),
        _ => return Err(invalide("On peut suivre une recherche ou un pays.")),
    };
    if valeur.chars().count() > 120 || corps.genre == "recherche" && termes(&valeur).is_empty() {
        return Err(invalide("Cette recherche ne peut pas être suivie."));
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_content.librafrica_alerte WHERE membre_id = $1").bind(moi).fetch_one(p).await?;
    if n >= ALERTES_MAX {
        return Err(ApiErreur::LimiteAtteinte("Trente alertes au plus. Retirez-en une dans « Mes contributions ».".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO media_content.librafrica_alerte (membre_id, genre, valeur) VALUES ($1, $2, $3)
         ON CONFLICT (membre_id, genre, valeur) DO UPDATE SET valeur = EXCLUDED.valeur RETURNING id",
    )
    .bind(moi)
    .bind(&corps.genre)
    .bind(&valeur)
    .fetch_one(p)
    .await?;
    Ok(ok(json!({ "id": id, "genre": corps.genre, "valeur": valeur })))
}

/// `DELETE /api/librafrica/alertes/{id}`
pub async fn ne_plus_alerter(pool: web::Data<PgPool>, req: HttpRequest, chemin: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let p = pool.get_ref();
    let moi = membre_actif(p, &req).await?;
    sqlx::query("DELETE FROM media_content.librafrica_alerte WHERE id = $1 AND membre_id = $2").bind(chemin.into_inner()).bind(moi).execute(p).await?;
    Ok(ok(json!({})))
}

#[cfg(test)]
mod tests {
    use super::propre;

    #[test]
    fn une_question_publique_ne_porte_aucun_contact() {
        assert!(propre("Pourquoi notre rue est-elle inondée en 2026 ?"));
        for t in ["voir www.exemple.org", "https://x.y", "écrire à moi@exemple.org", "appeler le 77 123 45 67"] {
            assert!(!propre(t), "{t}");
        }
    }
}
