//! AfroZmarket v2 (`Bouillons/afrozmarket-v2`, migration 120) : les échanges
//! entre pays, les comptes du marché, les annonces par route, la vérification
//! par un tiers et l'échange suivi à deux. Routes sous `/api/zlecaf`, déclarées
//! par [`routes`] ; les activités et les données vivent dans `marche_activites`.
//!
//! L'auteur, le niveau de confiance, l'état et les droits viennent toujours du
//! serveur. Publier et écrire demandent un compte orange.

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::models::notification::creer_notification_de;
use crate::services::image_validation;
use crate::services::marche::*;
use crate::services::messagerie_directe::{bloques, ecrire};
use crate::services::messagerie_sse::RegistreSse;
use crate::ApiResponse;

pub fn ok<T: Serialize>(data: T) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

pub fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

pub async fn limite(pool: &PgPool, sql: &'static str, uid: Uuid, max: i64) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(sql).bind(uid).fetch_one(pool).await?;
    if n >= max {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup envoyé aujourd’hui. Réessayez demain.".into()));
    }
    Ok(())
}

/// Une ligne de texte bornée, ou rien.
pub fn court(v: Option<&str>, max: usize) -> Result<Option<String>, ApiErreur> {
    let t = ligne(v.unwrap_or(""));
    if t.is_empty() {
        return Ok(None);
    }
    if t.chars().count() > max {
        return Err(ApiErreur::Validation(format!("{max} caractères au plus.")));
    }
    Ok(Some(t))
}

/// Un pays d'Afrique par son code ISO2.
pub async fn pays_afrique(pool: &PgPool, iso: &str) -> Result<Uuid, ApiErreur> {
    sqlx::query_scalar("SELECT id FROM shared.pays WHERE upper(code_iso2) = upper(btrim($1)) AND continent = 'Afrique' AND actif")
        .bind(iso)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| invalide("Choisissez un pays d’Afrique."))
}

pub async fn pays_facultatif(pool: &PgPool, iso: Option<&str>) -> Result<Option<Uuid>, ApiErreur> {
    match iso.map(str::trim).filter(|i| !i.is_empty()) {
        Some(i) => Ok(Some(pays_afrique(pool, i).await?)),
        None => Ok(None),
    }
}

/// Une filière par son slug : son identifiant et son nom.
pub async fn filiere(pool: &PgPool, slug: Option<&str>) -> Result<Option<(Uuid, String)>, ApiErreur> {
    let Some(s) = slug.map(str::trim).filter(|s| !s.is_empty()) else { return Ok(None) };
    let f = sqlx::query_as("SELECT id, nom FROM marketplace.filiere WHERE slug = $1").bind(s).fetch_optional(pool).await?;
    f.map(Some).ok_or_else(|| invalide("Produit inconnu."))
}

pub async fn niveau(pool: &PgPool, membre: Uuid) -> Result<i16, ApiErreur> {
    Ok(sqlx::query_scalar("SELECT COALESCE(marketplace.niveau_compte($1), 0::SMALLINT)").bind(membre).fetch_one(pool).await?)
}

/// Le membre connecté, actif, et dont le contact est confirmé : la porte de tout
/// ce qui se publie ou s'écrit sur le marché.
pub async fn membre_orange(pool: &PgPool, req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    let moi = membre_actif(pool, req).await?;
    exiger_orange(pool, moi).await?;
    Ok(moi)
}

pub async fn exiger_orange(pool: &PgPool, moi: Uuid) -> Result<(), ApiErreur> {
    let etat: Option<String> =
        sqlx::query_scalar("SELECT etat FROM marketplace.compte_membre WHERE utilisateur_id = $1").bind(moi).fetch_optional(pool).await?;
    if etat.is_some_and(|e| e != "actif") {
        return Err(ApiErreur::AccesInterdit("Votre compte est suspendu sur AfroZmarket. L’équipe examine votre dossier.".into()));
    }
    if niveau(pool, moi).await? < 1 {
        return Err(ApiErreur::AccesInterdit("Confirmez d’abord votre courriel et votre téléphone.".into()));
    }
    Ok(())
}

/// Le nom montré : celui du marché, sinon « Awa K. ».
pub const NOM: &str = "COALESCE(NULLIF(c.nom_affiche, ''), btrim(u.prenom || ' ' || left(u.nom, 1) || '.'))";

/// Un membre tel qu'on le montre (`u` utilisateur, `c` compte du marché, jointure externe).
pub fn membre_sql() -> String {
    format!(
        "jsonb_build_object('id', u.id, 'nom', {NOM}, 'niveau', marketplace.niveau_compte(u.id),
            'type', marketplace.type_verifie(u.id), 'photo', u.photo_url, 'depuis', u.created_at)"
    )
}

// ── Les échanges entre pays ─────────────────────────────────────────────────

/// GET /api/zlecaf/atlas : tout ce qu'il faut pour calculer une route.
/// `ventes` [pays, filière, rang], `achats` [pays, filière, M$, [[fournisseur, part]…]],
/// `monde` [pays, filière, M$, part de l'Afrique, [[fournisseur, part]…]].
pub async fn atlas(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'filieres', (SELECT jsonb_agg(jsonb_build_object('id', id, 'slug', slug, 'nom', nom, 'famille', famille) ORDER BY nom) FROM marketplace.filiere),
            'pays', (SELECT jsonb_agg(jsonb_build_object('id', p.id, 'iso', lower(p.code_iso2), 'nom', p.nom, 'lat', p.latitude, 'lon', p.longitude,
                        'acteurs', (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a WHERE a.pays_id = p.id AND a.etat = 'publie' AND a.deleted_at IS NULL),
                        'annonces', (SELECT COUNT(*) FROM marketplace.annonce a WHERE a.etat = 'publiee' AND a.deleted_at IS NULL
                                      AND (p.id IN (a.pays_origine_id, a.pays_destination_id)
                                           OR EXISTS (SELECT 1 FROM marketplace.annonce_pays ap WHERE ap.annonce_id = a.id AND ap.pays_id = p.id)))) ORDER BY p.nom)
                       FROM shared.pays p WHERE p.continent = 'Afrique' AND p.actif AND p.code_iso2 IS NOT NULL),
            'ventes', (SELECT COALESCE(jsonb_agg(jsonb_build_array(lower(p.code_iso2), f.slug, fp.rang) ORDER BY p.code_iso2, fp.rang), '[]')
                         FROM marketplace.filiere_pays fp JOIN shared.pays p ON p.id = fp.pays_id JOIN marketplace.filiere f ON f.id = fp.filiere_id),
            'achats', (SELECT COALESCE(jsonb_agg(jsonb_build_array(lower(p.code_iso2), f.slug, ip.valeur_musd,
                            (SELECT COALESCE(jsonb_agg(jsonb_build_array(lower(x.code_iso2), (e->>'part')::INT) ORDER BY o), '[]')
                               FROM jsonb_array_elements(ip.fournisseurs) WITH ORDINALITY AS z(e, o) JOIN shared.pays x ON x.code_iso3 = e->>'iso3'))
                            ORDER BY p.code_iso2, ip.rang), '[]')
                         FROM marketplace.importation_pays ip JOIN shared.pays p ON p.id = ip.pays_id JOIN marketplace.filiere f ON f.id = ip.filiere_id),
            'monde', (SELECT COALESCE(jsonb_agg(jsonb_build_array(lower(p.code_iso2), f.slug, im.valeur_musd, im.part_afrique, im.fournisseurs)
                            ORDER BY p.code_iso2, im.valeur_musd DESC), '[]')
                         FROM marketplace.importation_monde im JOIN shared.pays p ON p.id = im.pays_id JOIN marketplace.filiere f ON f.id = im.filiere_id),
            'periode', COALESCE((SELECT periode FROM marketplace.importation_pays LIMIT 1), ''),
            'vides', '[]'::jsonb)",
    )
    .fetch_one(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "public, max-age=300"))
        .json(ApiResponse { success: true, data: Some(v), error: None }))
}

/// GET /api/zlecaf/ratifications
pub async fn ratifications_servies(upload_dir: web::Data<String>) -> Result<HttpResponse, ApiErreur> {
    ok(ratifications(upload_dir.get_ref()))
}

// ── Mon compte du marché ────────────────────────────────────────────────────

/// GET /api/zlecaf/compte
pub async fn compte(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    ok(lire_compte(pool.get_ref(), moi).await?)
}

async fn lire_compte(pool: &PgPool, moi: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT {} || jsonb_build_object(
            'type_compte', COALESCE(c.type_compte, 'part'), 'nom_affiche', c.nom_affiche,
            'courriel', u.email, 'courriel_confirme', u.email_verifie, 'telephone', u.telephone,
            'telephone_confirme', c.telephone_confirme IS NOT NULL AND c.telephone_confirme = regexp_replace(COALESCE(u.telephone, ''), '\\D', '', 'g'),
            'sms', (SELECT sms_actif FROM marketplace.reglage), 'son', COALESCE(c.son, TRUE),
            'etat', COALESCE(c.etat, 'actif'), 'suspendu_le', c.suspendu_le, 'reponse', c.reponse,
            'pays', (SELECT lower(code_iso2) FROM shared.pays WHERE id = COALESCE(u.pays_residence_id, u.pays_origine_id) AND continent = 'Afrique'),
            'bonnes_reponses', (SELECT COUNT(*) FROM marketplace.quiz_reponse q WHERE q.utilisateur_id = u.id AND q.juste),
            'verificateur', EXISTS (SELECT 1 FROM marketplace.verificateur v WHERE v.utilisateur_id = u.id AND v.retire_le IS NULL),
            'desk', {DESK},
            'dossier', (SELECT jsonb_build_object('id', d.id, 'numero', d.numero, 'etat', d.etat, 'type', d.type_compte, 'nom', d.nom,
                            'pays', lower(p.code_iso2), 'organisme', v.organisme, 'genre', v.genre, 'motif', d.motif_refus,
                            'valide_jusque', d.valide_jusque, 'signe_le', d.signe_le)
                          FROM marketplace.verification d JOIN marketplace.verificateur v ON v.id = d.verificateur_id JOIN shared.pays p ON p.id = d.pays_id
                         WHERE d.utilisateur_id = u.id AND d.etat <> 'annulee' ORDER BY d.created_at DESC LIMIT 1))
           FROM iam.utilisateur u LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id WHERE u.id = $1",
        membre_sql()
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?)
}

/// Qui répond au nom du desk ZLECAf : le droit « marketplace.modifier » (`u`).
pub const DESK: &str = "EXISTS (SELECT 1 FROM iam.utilisateur_role ur JOIN iam.role r ON r.id = ur.role_id
    WHERE ur.utilisateur_id = u.id AND (r.slug = 'super_admin' OR EXISTS (SELECT 1 FROM iam.role_permission rp
        JOIN iam.permission pe ON pe.id = rp.permission_id WHERE rp.role_id = r.id AND pe.type_ressource = 'marketplace' AND pe.action = 'modifier')))";

pub async fn est_desk(pool: &PgPool, membre: Uuid) -> Result<bool, ApiErreur> {
    Ok(sqlx::query_scalar(&format!("SELECT {DESK} FROM iam.utilisateur u WHERE u.id = $1")).bind(membre).fetch_optional(pool).await?.unwrap_or(false))
}

#[derive(Deserialize)]
pub struct CompteSaisie {
    type_compte: Option<String>,
    nom_affiche: Option<String>,
    telephone: Option<String>,
    son: Option<bool>,
}

/// PUT /api/zlecaf/compte
pub async fn regler_compte(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<CompteSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    if s.type_compte.as_deref().is_some_and(|t| !["part", "com", "adm", "ass"].contains(&t)) {
        return Err(invalide("Type de compte inconnu."));
    }
    let nom = court(s.nom_affiche.as_deref(), 80)?;
    if let Some(t) = s.telephone.as_deref() {
        chiffres(t).ok_or_else(|| invalide("Écrivez votre numéro avec l’indicatif du pays, par exemple +225 07 00 00 00 00."))?;
        sqlx::query("UPDATE iam.utilisateur SET telephone = $2, updated_at = NOW() WHERE id = $1").bind(moi).bind(ligne(t)).execute(pool).await?;
    }
    sqlx::query(
        "INSERT INTO marketplace.compte_membre (utilisateur_id, type_compte, nom_affiche, son)
         VALUES ($1, COALESCE($2, 'part'), $3, COALESCE($4, TRUE))
         ON CONFLICT (utilisateur_id) DO UPDATE SET type_compte = COALESCE($2, marketplace.compte_membre.type_compte),
            nom_affiche = COALESCE($3, marketplace.compte_membre.nom_affiche), son = COALESCE($4, marketplace.compte_membre.son)",
    )
    .bind(moi)
    .bind(&s.type_compte)
    .bind(nom)
    .bind(s.son)
    .execute(pool)
    .await?;
    ok(lire_compte(pool, moi).await?)
}

#[derive(Deserialize)]
pub struct TelephoneSaisie {
    telephone: String,
}

/// POST /api/zlecaf/compte/code : envoie un code à six chiffres.
pub async fn envoyer_code(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<TelephoneSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    if !sms_configure() {
        return Err(invalide("L’envoi de codes par téléphone n’est pas encore ouvert."));
    }
    let numero = chiffres(&s.telephone).ok_or_else(|| invalide("Écrivez votre numéro avec l’indicatif du pays, par exemple +225 07 00 00 00 00."))?;
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    // Un numéro déjà confirmé par un autre membre n'est pas repris.
    let pris: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM marketplace.compte_membre WHERE telephone_confirme = $1 AND utilisateur_id <> $2)")
        .bind(&numero)
        .bind(moi)
        .fetch_one(pool)
        .await?;
    if pris {
        return Err(invalide("Ce numéro sert déjà à un autre compte."));
    }
    let fait = sqlx::query(
        "INSERT INTO marketplace.code_telephone (utilisateur_id, telephone, code_hache, expire_le)
         VALUES ($1, $2, $3, NOW() + make_interval(mins => $4))
         ON CONFLICT (utilisateur_id) DO UPDATE SET telephone = $2, code_hache = $3, expire_le = EXCLUDED.expire_le, essais = 0,
            envois = CASE WHEN marketplace.code_telephone.jour = CURRENT_DATE THEN marketplace.code_telephone.envois + 1 ELSE 1 END, jour = CURRENT_DATE
          WHERE marketplace.code_telephone.jour <> CURRENT_DATE OR marketplace.code_telephone.envois < $5",
    )
    .bind(moi)
    .bind(&numero)
    .bind(hacher_code(moi, &code))
    .bind(CODE_MINUTES)
    .bind(CODE_ENVOIS_JOUR)
    .execute(pool)
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ApiErreur::LimiteAtteinte("Trois codes sont déjà partis aujourd’hui. Réessayez demain.".into()));
    }
    envoyer_sms(numero, format!("AfroZmarket : votre code est {code}. Il vaut {CODE_MINUTES} minutes. Ne le donnez à personne.")).await?;
    ok(json!({ "minutes": CODE_MINUTES }))
}

#[derive(Deserialize)]
pub struct CodeSaisie {
    code: String,
}

/// POST /api/zlecaf/compte/code/valider
pub async fn valider_code(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<CodeSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    // L'essai est compté avant d'être jugé : deux requêtes en même temps ne gagnent rien.
    let ligne_: Option<(String, String)> = sqlx::query_as(
        "UPDATE marketplace.code_telephone SET essais = essais + 1
          WHERE utilisateur_id = $1 AND expire_le > NOW() AND essais < $2 RETURNING telephone, code_hache",
    )
    .bind(moi)
    .bind(CODE_ESSAIS)
    .fetch_optional(pool)
    .await?;
    let Some((numero, hache)) = ligne_ else { return Err(invalide("Ce code n’est plus valable. Demandez-en un autre.")) };
    if hacher_code(moi, s.code.trim()) != hache {
        return Err(invalide("Ce n’est pas le bon code."));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE iam.utilisateur SET telephone = '+' || $2, telephone_verifie = TRUE, updated_at = NOW() WHERE id = $1")
        .bind(moi)
        .bind(&numero)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO marketplace.compte_membre (utilisateur_id, telephone_confirme, telephone_confirme_le) VALUES ($1, $2, NOW())
         ON CONFLICT (utilisateur_id) DO UPDATE SET telephone_confirme = $2, telephone_confirme_le = NOW()",
    )
    .bind(moi)
    .bind(&numero)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM marketplace.code_telephone WHERE utilisateur_id = $1").bind(moi).execute(&mut *tx).await?;
    tx.commit().await?;
    ok(lire_compte(pool, moi).await?)
}

#[derive(Deserialize)]
pub struct TexteSaisie {
    pub texte: String,
}

/// POST /api/zlecaf/compte/reponse : un membre suspendu s'explique.
pub async fn repondre_suspension(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<TexteSaisie>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let t = paragraphe(&s.texte);
    if !(5..=1500).contains(&t.chars().count()) {
        return Err(invalide("Écrivez votre réponse en quelques mots."));
    }
    let n = sqlx::query("UPDATE marketplace.compte_membre SET reponse = $2 WHERE utilisateur_id = $1 AND etat = 'suspendu'")
        .bind(moi)
        .bind(t)
        .execute(pool.get_ref())
        .await?;
    if n.rows_affected() == 0 {
        return Err(invalide("Votre compte n’est pas suspendu."));
    }
    ok(true)
}

// ── La vérification par un tiers ────────────────────────────────────────────

/// GET /api/zlecaf/verificateurs?pays=ci : le membre choisit toujours.
#[derive(Deserialize)]
pub struct PaysQuery {
    pub pays: Option<String>,
}
pub async fn verificateurs(pool: web::Data<PgPool>, q: web::Query<PaysQuery>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', v.id, 'genre', v.genre, 'organisme', v.organisme, 'pays', lower(p.code_iso2)) ORDER BY p.nom, v.organisme), '[]')
           FROM marketplace.verificateur v JOIN shared.pays p ON p.id = v.pays_id
          WHERE v.retire_le IS NULL AND ($1::TEXT IS NULL OR lower(p.code_iso2) = lower($1))",
    )
    .bind(q.pays.as_deref().filter(|p| !p.is_empty()))
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct VerificationSaisie {
    type_compte: String,
    nom: String,
    pays: String,
    verificateur_id: Uuid,
}

/// POST /api/zlecaf/verifications
pub async fn demander_verification(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<VerificationSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    if !["part", "com", "adm", "ass"].contains(&s.type_compte.as_str()) {
        return Err(invalide("Type de compte inconnu."));
    }
    let nom = court(Some(&s.nom), 160)?.ok_or_else(|| invalide("Écrivez le nom qui figure sur vos papiers."))?;
    let pays = pays_afrique(pool, &s.pays).await?;
    let tiers: Option<Uuid> = sqlx::query_scalar(
        "SELECT utilisateur_id FROM marketplace.verificateur WHERE id = $1 AND pays_id = $2 AND retire_le IS NULL",
    )
    .bind(s.verificateur_id)
    .bind(pays)
    .fetch_optional(pool)
    .await?;
    let tiers = tiers.ok_or_else(|| invalide("Ce vérificateur n’est plus agréé dans ce pays."))?;
    if tiers == moi {
        return Err(invalide("On ne se vérifie pas soi-même : choisissez un autre vérificateur."));
    }
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO marketplace.verification (numero, utilisateur_id, type_compte, nom, pays_id, verificateur_id)
         VALUES ('AZ-' || nextval('marketplace.verification_numero'), $1, $2, $3, $4, $5)
         ON CONFLICT (utilisateur_id) WHERE etat = 'demandee' DO NOTHING RETURNING id",
    )
    .bind(moi)
    .bind(&s.type_compte)
    .bind(&nom)
    .bind(pays)
    .bind(s.verificateur_id)
    .fetch_optional(pool)
    .await?;
    if id.is_none() {
        return Err(ApiErreur::Conflit("Vous avez déjà un dossier en cours.".into()));
    }
    creer_notification_de(pool, tiers, moi, "marche.dossier_recu", "Un membre demande à faire vérifier son compte AfroZmarket.", Some("/marche-africain/verificateur")).await;
    ok(lire_compte(pool, moi).await?)
}

/// DELETE /api/zlecaf/verifications/{id}
pub async fn annuler_verification(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("UPDATE marketplace.verification SET etat = 'annulee' WHERE id = $1 AND utilisateur_id = $2 AND etat = 'demandee'")
        .bind(*id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?;
    ok(lire_compte(pool.get_ref(), moi).await?)
}

/// GET /api/zlecaf/verificateur/dossiers : les SIENS, et les seconds contrôles
/// de son pays qu'il n'a pas signés.
pub async fn mes_dossiers(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object(
            'agrements', (SELECT COALESCE(jsonb_agg(jsonb_build_object('organisme', v.organisme, 'genre', v.genre, 'pays', lower(p.code_iso2))), '[]')
                            FROM marketplace.verificateur v JOIN shared.pays p ON p.id = v.pays_id WHERE v.utilisateur_id = $1 AND v.retire_le IS NULL),
            'dossiers', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', d.id, 'numero', d.numero, 'nom', d.nom, 'type', d.type_compte, 'etat', d.etat,
                                'pays', lower(p.code_iso2), 'demande_le', d.created_at, 'signe_le', d.signe_le, 'piece', d.piece, 'quatre', d.quatre, 'mode', d.mode,
                                'membre', {membre}) ORDER BY d.etat <> 'demandee', d.created_at DESC), '[]')
                           FROM marketplace.verification d JOIN marketplace.verificateur v ON v.id = d.verificateur_id AND v.utilisateur_id = $1 AND v.retire_le IS NULL
                           JOIN shared.pays p ON p.id = d.pays_id JOIN iam.utilisateur u ON u.id = d.utilisateur_id
                           LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
                          WHERE d.etat IN ('demandee', 'acceptee', 'refusee')),
            'seconds', (SELECT COALESCE(jsonb_agg({SECOND_SQL} ORDER BY d.signe_le), '[]')
                          FROM marketplace.verification d JOIN marketplace.verificateur v ON v.id = d.verificateur_id JOIN shared.pays p ON p.id = d.pays_id
                         WHERE d.etat = 'acceptee' AND d.second_requis AND d.second_avis IS NULL AND v.utilisateur_id <> $1 AND d.utilisateur_id <> $1
                           AND EXISTS (SELECT 1 FROM marketplace.verificateur m WHERE m.utilisateur_id = $1 AND m.pays_id = d.pays_id AND m.retire_le IS NULL)))",
        membre = membre_sql()
    ))
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if v["agrements"].as_array().is_none_or(Vec::is_empty) {
        return Err(ApiErreur::AccesInterdit("Cette page est réservée aux vérificateurs agréés.".into()));
    }
    ok(v)
}

/// Un dossier tel que le voit celui qui le relit (`d`, `v`, `p`).
pub const SECOND_SQL: &str = "jsonb_build_object('id', d.id, 'numero', d.numero, 'nom', d.nom, 'type', d.type_compte, 'pays', lower(p.code_iso2),
    'piece', d.piece, 'quatre', d.quatre, 'mode', d.mode, 'signe_le', d.signe_le, 'organisme', v.organisme)";

#[derive(Deserialize)]
pub struct DecisionSaisie {
    accepte: bool,
    piece: Option<String>,
    quatre: Option<String>,
    mode: Option<String>,
    #[serde(default)]
    sans_lien: bool,
    #[serde(default)]
    bonne_foi: bool,
    motif: Option<String>,
}

/// POST /api/zlecaf/verificateur/dossiers/{id} : signer ou refuser.
pub async fn signer_dossier(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<DecisionSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let membre: Option<Uuid> = sqlx::query_scalar(
        "SELECT d.utilisateur_id FROM marketplace.verification d JOIN marketplace.verificateur v ON v.id = d.verificateur_id
          WHERE d.id = $1 AND d.etat = 'demandee' AND v.utilisateur_id = $2 AND v.retire_le IS NULL AND d.utilisateur_id <> $2",
    )
    .bind(*id)
    .bind(moi)
    .fetch_optional(pool)
    .await?;
    let membre = membre.ok_or_else(|| ApiErreur::NonTrouve("Ce dossier n’est pas le vôtre, ou il est déjà signé.".into()))?;
    let texte = if s.accepte {
        let piece = court(s.piece.as_deref(), 60)?.ok_or_else(|| invalide("Dites quelle pièce vous avez vue."))?;
        let q = quatre(s.quatre.as_deref().unwrap_or("")).ok_or_else(|| invalide("Écrivez les quatre derniers caractères de la pièce."))?;
        let mode = s.mode.as_deref().filter(|m| ["personne", "visio"].contains(m)).ok_or_else(|| invalide("Dites comment vous avez rencontré la personne."))?;
        if !s.sans_lien || !s.bonne_foi {
            return Err(invalide("Cochez les deux déclarations avant de signer."));
        }
        sqlx::query(
            "UPDATE marketplace.verification SET etat = 'acceptee', piece = $2, quatre = $3, mode = $4, sans_lien = TRUE, signe_le = NOW(),
                valide_jusque = NOW() + INTERVAL '2 years', second_requis = random() < 0.05 WHERE id = $1 AND etat = 'demandee'",
        )
        .bind(*id)
        .bind(piece)
        .bind(q)
        .bind(mode)
        .execute(pool)
        .await?;
        "Votre compte est vérifié : votre badge est vert sur AfroZmarket."
    } else {
        let motif = court(s.motif.as_deref(), 300)?.ok_or_else(|| invalide("Écrivez ce qui manque, pour que la personne puisse revenir."))?;
        sqlx::query("UPDATE marketplace.verification SET etat = 'refusee', motif_refus = $2, signe_le = NOW() WHERE id = $1 AND etat = 'demandee'")
            .bind(*id)
            .bind(motif)
            .execute(pool)
            .await?;
        "Votre dossier de vérification n’a pas été accepté. Lisez ce qui manque."
    };
    creer_notification_de(pool, membre, moi, "marche.dossier_decide", texte, Some("/marche-africain/compte")).await;
    ok(true)
}

#[derive(Deserialize)]
pub struct AvisSaisie {
    pub conforme: bool,
}

/// POST /api/zlecaf/verificateur/seconds/{id} : relire le dossier d'un autre.
pub async fn second_avis(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<AvisSaisie>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let agree: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM marketplace.verificateur m JOIN marketplace.verification d ON d.pays_id = m.pays_id
          WHERE d.id = $1 AND m.utilisateur_id = $2 AND m.retire_le IS NULL)",
    )
    .bind(*id)
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if !agree {
        return Err(ApiErreur::AccesInterdit("Vous n’êtes pas agréé dans ce pays.".into()));
    }
    noter_second(pool.get_ref(), *id, moi, s.conforme).await?;
    ok(true)
}

/// Un « à revoir » retire le vert : le dossier est à refaire.
pub async fn noter_second(pool: &PgPool, id: Uuid, moi: Uuid, conforme: bool) -> Result<(), ApiErreur> {
    let membre: Option<Uuid> = sqlx::query_scalar(
        "UPDATE marketplace.verification d SET second_avis = CASE WHEN $3 THEN 'conforme' ELSE 'a_revoir' END, second_par = $2, second_le = NOW(),
                etat = CASE WHEN $3 THEN d.etat ELSE 'retiree' END
           FROM marketplace.verificateur v
          WHERE d.id = $1 AND v.id = d.verificateur_id AND v.utilisateur_id <> $2 AND d.utilisateur_id <> $2
            AND d.etat = 'acceptee' AND d.second_requis AND d.second_avis IS NULL
          RETURNING d.utilisateur_id",
    )
    .bind(id)
    .bind(moi)
    .bind(conforme)
    .fetch_optional(pool)
    .await?;
    let membre = membre.ok_or_else(|| ApiErreur::NonTrouve("Ce dossier n’attend pas votre avis.".into()))?;
    if !conforme {
        creer_notification_de(pool, membre, moi, "marche.dossier_decide", "Votre dossier est à revoir : faites vérifier votre compte à nouveau.", Some("/marche-africain/compte")).await;
    }
    Ok(())
}

// ── Les annonces ────────────────────────────────────────────────────────────

/// Une carte d'annonce (`a`), sans courriel ni téléphone.
fn annonce_sql() -> String {
    format!(
        "jsonb_build_object('id', a.id, 'titre', a.titre, 'genre', marketplace.genre_annonce(a.type_operation::TEXT, a.sens),
            'filiere', f.slug, 'filiere_nom', f.nom, 'produit', COALESCE(a.produit_libre, f.nom), 'texte', a.description,
            'de', lower(o.code_iso2), 'vers', lower(d.code_iso2), 'ville', a.ville,
            'pays', (SELECT COALESCE(jsonb_agg(lower(p.code_iso2)), '[]') FROM marketplace.annonce_pays ap JOIN shared.pays p ON p.id = ap.pays_id WHERE ap.annonce_id = a.id AND p.code_iso2 IS NOT NULL),
            'quantite', a.quantite_texte, 'prix', COALESCE(a.prix_texte, CASE WHEN a.prix > 0 THEN trim_scale(a.prix)::TEXT || ' ' || COALESCE(a.devise, '') END),
            'photo', (SELECT m.media_url FROM marketplace.annonce_media m WHERE m.annonce_id = a.id ORDER BY m.est_principale DESC NULLS LAST, m.ordre LIMIT 1),
            'date', a.created_at, 'etat', a.etat::TEXT, 'auteur', {} || CASE WHEN a.nom_affiche IS NULL THEN '{{}}'::jsonb ELSE jsonb_build_object('nom', a.nom_affiche) END)",
        membre_sql()
    )
}
const ANNONCE_FROM: &str = "marketplace.annonce a JOIN iam.utilisateur u ON u.id = a.cree_par LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
    LEFT JOIN marketplace.filiere f ON f.id = a.filiere_id LEFT JOIN shared.pays o ON o.id = a.pays_origine_id LEFT JOIN shared.pays d ON d.id = a.pays_destination_id";

#[derive(Deserialize)]
pub struct AnnoncesQuery {
    genre: Option<String>,
    filiere: Option<String>,
    /// Un pays, au départ, à l'arrivée ou cité.
    pays: Option<String>,
    de: Option<String>,
    vers: Option<String>,
    ville: Option<String>,
    q: Option<String>,
    /// 1 : contact confirmé, 2 : vérifiés seulement.
    confiance: Option<i16>,
    /// Slug d'une catégorie du marché (annonces d'avant la v2).
    categorie: Option<String>,
    prix_min: Option<f64>,
    prix_max: Option<f64>,
    /// recent (défaut), price-asc, price-desc.
    tri: Option<String>,
    page: Option<i64>,
    par_page: Option<i64>,
}

/// GET /api/zlecaf/annonces
pub async fn lister_annonces(pool: web::Data<PgPool>, q: web::Query<AnnoncesQuery>) -> Result<HttpResponse, ApiErreur> {
    let par_page = q.par_page.unwrap_or(24).clamp(1, 60);
    let page = q.page.unwrap_or(1).max(1);
    let t = |v: &Option<String>| v.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(str::to_lowercase);
    // Les jokers saisis par le membre sont de simples caractères.
    let motif = |v: &Option<String>| t(v).map(|x| format!("%{}%", x.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")));
    const FILTRE: &str = "a.etat = 'publiee' AND a.deleted_at IS NULL
        AND ($1::TEXT IS NULL OR marketplace.genre_annonce(a.type_operation::TEXT, a.sens) = $1)
        AND ($2::TEXT IS NULL OR f.slug = $2)
        AND ($3::TEXT IS NULL OR $3 IN (lower(o.code_iso2), lower(d.code_iso2)) OR EXISTS (
            SELECT 1 FROM marketplace.annonce_pays ap JOIN shared.pays p ON p.id = ap.pays_id WHERE ap.annonce_id = a.id AND lower(p.code_iso2) = $3))
        AND ($4::TEXT IS NULL OR lower(o.code_iso2) = $4) AND ($5::TEXT IS NULL OR lower(d.code_iso2) = $5)
        AND ($6::TEXT IS NULL OR public.unaccent(lower(COALESCE(a.ville, ''))) LIKE public.unaccent($6))
        AND ($7::TEXT IS NULL OR public.unaccent(lower(a.titre || ' ' || a.description || ' ' || COALESCE(a.produit_libre, f.nom, ''))) LIKE public.unaccent($7))
        AND ($8::SMALLINT IS NULL OR marketplace.niveau_compte(a.cree_par) >= $8)
        AND ($11::TEXT IS NULL OR EXISTS (SELECT 1 FROM shared.categorie k WHERE k.id = a.categorie_id AND k.slug = $11))
        AND ($12::FLOAT8 IS NULL OR a.prix >= $12) AND ($13::FLOAT8 IS NULL OR (a.prix > 0 AND a.prix <= $13))";
    let filtre = FILTRE;
    let ordre = match q.tri.as_deref() {
        Some("price-asc") => "CASE WHEN a.prix > 0 THEN a.prix END ASC NULLS LAST, a.created_at DESC",
        Some("price-desc") => "CASE WHEN a.prix > 0 THEN a.prix END DESC NULLS LAST, a.created_at DESC",
        _ => "a.created_at DESC",
    };
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('total', (SELECT COUNT(*) FROM {ANNONCE_FROM} WHERE {filtre}), 'page', $10::BIGINT / $9 + 1,
            'annonces', COALESCE((SELECT jsonb_agg(l.j ORDER BY l.rang) FROM (
                SELECT {} AS j, ROW_NUMBER() OVER (ORDER BY {ordre}) AS rang FROM {ANNONCE_FROM} WHERE {filtre} ORDER BY {ordre} LIMIT $9 OFFSET $10) l), '[]'))",
        annonce_sql()
    ))
    .bind(t(&q.genre))
    .bind(t(&q.filiere))
    .bind(t(&q.pays))
    .bind(t(&q.de))
    .bind(t(&q.vers))
    .bind(motif(&q.ville))
    .bind(motif(&q.q))
    .bind(q.confiance.filter(|c| (1..=2).contains(c)))
    .bind(par_page)
    .bind((page - 1) * par_page)
    .bind(t(&q.categorie))
    .bind(q.prix_min)
    .bind(q.prix_max)
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

async fn lire_annonce(pool: &PgPool, id: Uuid, moi: Option<Uuid>) -> Result<Value, ApiErreur> {
    sqlx::query_scalar(&format!(
        "SELECT {} || jsonb_build_object('mienne', a.cree_par IS NOT DISTINCT FROM $2,
            'photos', (SELECT COALESCE(jsonb_agg(m.media_url ORDER BY m.est_principale DESC NULLS LAST, m.ordre), '[]') FROM marketplace.annonce_media m WHERE m.annonce_id = a.id),
            'favori', EXISTS (SELECT 1 FROM marketplace.annonce_favori x WHERE x.annonce_id = a.id AND x.utilisateur_id = $2),
            'echange', (SELECT e.id FROM marketplace.echange e WHERE e.annonce_id = a.id AND e.retire_le IS NULL AND $2 IN (e.vendeur_id, e.acheteur_id) AND a.cree_par <> $2 LIMIT 1),
            'signalee', EXISTS (SELECT 1 FROM marketplace.signalement_membre s WHERE s.signale_id = a.cree_par AND s.signaleur_id = $2))
           FROM {ANNONCE_FROM} WHERE a.id = $1 AND a.deleted_at IS NULL AND (a.etat = 'publiee' OR a.cree_par = $2)",
        annonce_sql()
    ))
    .bind(id)
    .bind(moi)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Cette annonce n’est plus disponible.".into()))
}

/// GET /api/zlecaf/annonces/{id}
pub async fn obtenir_annonce(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    ok(lire_annonce(pool.get_ref(), *id, extraire_utilisateur_id(&req)).await?)
}

/// POST /api/zlecaf/annonces (multipart) : `genre`, `filiere` ou `produit`, `de`,
/// `vers`, `ville`, `quantite`, `prix`, `texte`, `nom`, `photo` (facultative).
pub async fn publier_annonce(req: HttpRequest, pool: web::Data<PgPool>, upload_dir: web::Data<String>, mut payload: Multipart) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    limite(pool, "SELECT COUNT(*) FROM marketplace.annonce WHERE cree_par = $1 AND created_at > NOW() - INTERVAL '24 hours'", moi, 20).await?;

    let mut champs: std::collections::HashMap<String, String> = Default::default();
    let mut photo: Vec<u8> = Vec::new();
    while let Some(part) = payload.next().await {
        let mut part = part.map_err(|_| invalide("Envoi illisible."))?;
        let nom = part.content_disposition().and_then(|c| c.get_name()).unwrap_or("").to_string();
        let max = if nom == "photo" { image_validation::TAILLE_MAX_OCTETS_ANNONCE } else { 8 * 1024 };
        let mut octets: Vec<u8> = Vec::new();
        while let Some(m) = part.next().await {
            let m = m.map_err(|_| invalide("Envoi interrompu."))?;
            if octets.len() + m.len() > max {
                return Err(invalide(if nom == "photo" { "Cette photo est trop lourde." } else { "Ce texte est trop long." }));
            }
            octets.extend_from_slice(&m);
        }
        if nom == "photo" { photo = octets } else { champs.insert(nom, String::from_utf8_lossy(&octets).into_owned()); }
    }
    let c = |k: &str| champs.get(k).map(String::as_str);

    let genre = c("genre").unwrap_or("");
    let (type_op, sens) = match genre {
        "vend" => ("vente", "offre"),
        "cherche" => ("vente", "demande"),
        "troc" => ("troc", "offre"),
        "don" => ("don", "offre"),
        "investit" => ("opportunite_investissement", "offre"),
        _ => return Err(invalide("Dites ce que vous voulez faire.")),
    };
    let fil = filiere(pool, c("filiere")).await?;
    let libre = court(c("produit"), 40)?;
    let produit = libre.clone().or_else(|| fil.as_ref().map(|f| f.1.clone())).ok_or_else(|| invalide("Choisissez un produit, ou écrivez-le."))?;
    let de = pays_facultatif(pool, c("de")).await?;
    let vers = pays_facultatif(pool, c("vers")).await?;
    if de.is_none() && vers.is_none() {
        return Err(invalide("Choisissez au moins un pays."));
    }
    let quantite = court(c("quantite"), 60)?;
    let prix = court(c("prix"), 40)?;
    let ville = court(c("ville"), 100)?;
    let nom = court(c("nom"), 80)?;
    let texte = paragraphe(c("texte").unwrap_or(""));
    if texte.chars().count() > 2000 {
        return Err(invalide("2 000 caractères au plus."));
    }
    if genre == "investit" && texte.chars().count() < 10 {
        return Err(invalide("Présentez votre projet en quelques mots."));
    }
    let titre = match (court(c("titre"), 80)?, &quantite) {
        (Some(t), _) => t,
        (None, Some(q)) => format!("{produit}, {q}"),
        (None, None) => produit.clone(),
    };
    // La photo est réencodée : ni métadonnée, ni position.
    let image = if photo.is_empty() {
        None
    } else {
        let (grande, _) = image_validation::photo_et_vignette(&photo).map_err(|_| invalide("Cette photo n’est pas lisible : envoyez une image JPEG, PNG ou WebP."))?;
        Some(grande)
    };

    let id = Uuid::new_v4();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO marketplace.annonce (id, titre, slug, description, type_operation, sens, filiere_id, produit_libre, pays_origine_id, pays_destination_id,
            ville, quantite_texte, prix_texte, nom_affiche, type_contact, etat, cree_par)
         VALUES ($1, $2, $3, $4, $5::marketplace.type_operation, $6, $7, $8, $9, $10, $11, $12, $13, $14, 'messagerie_plateforme', 'publiee', $15)",
    )
    .bind(id)
    .bind(&titre)
    .bind(format!("annonce-{}", &id.to_string()[..13]))
    .bind(if texte.is_empty() { &titre } else { &texte })
    .bind(type_op)
    .bind(sens)
    .bind(fil.as_ref().map(|f| f.0))
    .bind(&libre)
    .bind(de)
    .bind(vers)
    .bind(ville)
    .bind(quantite)
    .bind(prix)
    .bind(nom)
    .bind(moi)
    .execute(&mut *tx)
    .await?;
    let mut lies: Vec<Uuid> = [de, vers].into_iter().flatten().collect();
    lies.dedup();
    sqlx::query("INSERT INTO marketplace.annonce_pays (annonce_id, pays_id) SELECT $1, unnest($2::UUID[]) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(&lies)
        .execute(&mut *tx)
        .await?;
    if let Some(octets) = image {
        let fichier = format!("{}.jpg", Uuid::new_v4());
        std::fs::write(format!("{}/marketplace/annonces/{fichier}", upload_dir.get_ref()), &octets)
            .map_err(|e| ApiErreur::Upload(format!("Écriture de la photo : {e}")))?;
        sqlx::query("INSERT INTO marketplace.annonce_media (annonce_id, media_url, type_mime, est_principale, ordre) VALUES ($1, $2, 'image/jpeg', TRUE, 0)")
            .bind(id)
            .bind(format!("/uploads/marketplace/annonces/{fichier}"))
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    // Ceux qui suivent cette route le savent.
    if let (Some(a), Some(b)) = (de, vers) {
        let suiveurs: Vec<Uuid> = sqlx::query_scalar("SELECT utilisateur_id FROM marketplace.suivi_route WHERE de_id = $1 AND vers_id = $2 AND utilisateur_id <> $3 LIMIT 500")
            .bind(a)
            .bind(b)
            .bind(moi)
            .fetch_all(pool)
            .await?;
        for m in suiveurs {
            creer_notification_de(pool, m, moi, "marche.route_suivie", &format!("Une annonce sur une route que vous suivez : {titre}."), Some(&format!("/marche-africain/{id}"))).await;
        }
    }
    ok(lire_annonce(pool, id, Some(moi)).await?)
}

/// POST /api/zlecaf/annonces/{id}/ecrire : le message part dans la messagerie,
/// et l'échange suivi commence (sauf pour un investissement).
pub async fn ecrire_annonce(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    id: web::Path<Uuid>,
    s: web::Json<TexteSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    let texte = paragraphe(&s.texte);
    if !(5..=2000).contains(&texte.chars().count()) {
        return Err(invalide("Écrivez un message de 5 à 2 000 caractères."));
    }
    type L = (Uuid, String, String, Option<Uuid>, Option<Uuid>, Option<Uuid>);
    let l: Option<L> = sqlx::query_as(
        "SELECT a.cree_par, marketplace.genre_annonce(a.type_operation::TEXT, a.sens), left(COALESCE(a.produit_libre, f.nom, a.titre), 100), a.filiere_id, a.pays_origine_id, a.pays_destination_id
           FROM marketplace.annonce a LEFT JOIN marketplace.filiere f ON f.id = a.filiere_id WHERE a.id = $1 AND a.etat = 'publiee' AND a.deleted_at IS NULL",
    )
    .bind(*id)
    .fetch_optional(pool)
    .await?;
    let (auteur, genre, produit, fil, de, vers) = l.ok_or_else(|| ApiErreur::NonTrouve("Cette annonce n’est plus disponible.".into()))?;
    if auteur == moi {
        return Err(invalide("C’est votre annonce."));
    }
    if bloques(pool, moi, auteur).await? {
        return Err(ApiErreur::AccesInterdit("Vous ne pouvez pas écrire à ce membre.".into()));
    }
    limite(pool, "SELECT COUNT(*) FROM marketplace.echange WHERE $1 IN (vendeur_id, acheteur_id) AND created_at > NOW() - INTERVAL '24 hours'", moi, 30).await?;
    let conversation = ecrire(pool, &sse, moi, auteur, &format!("À propos de votre annonce « {produit} » :\n{texte}")).await?;
    let echange: Option<Uuid> = if genre == "investit" {
        None
    } else {
        let (vendeur, acheteur) = if genre == "cherche" { (moi, auteur) } else { (auteur, moi) };
        sqlx::query_scalar(
            "INSERT INTO marketplace.echange (annonce_id, filiere_id, produit, de_id, vers_id, vendeur_id, acheteur_id) VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (annonce_id, vendeur_id, acheteur_id) WHERE annonce_id IS NOT NULL AND retire_le IS NULL DO UPDATE SET produit = EXCLUDED.produit
             RETURNING id",
        )
        .bind(*id)
        .bind(fil)
        .bind(&produit)
        .bind(de)
        .bind(vers)
        .bind(vendeur)
        .bind(acheteur)
        .fetch_optional(pool)
        .await?
    };
    ok(json!({ "conversation": conversation, "echange": echange, "ami": auteur }))
}

// ── Signaler un membre ──────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SignalementSaisie {
    motif: String,
    annonce_id: Option<Uuid>,
}

/// POST /api/zlecaf/membres/{id}/signaler
pub async fn signaler_membre(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<SignalementSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    // Un compte gris peut avoir été trompé : signaler demande seulement d'être connecté.
    let moi = membre_actif(pool, &req).await?;
    if moi == *id {
        return Err(invalide("C’est votre compte."));
    }
    if !["arnaque", "faux_profil", "imposteur", "interdit", "blessant", "autre"].contains(&s.motif.as_str()) {
        return Err(invalide("Choisissez ce qui ne va pas."));
    }
    limite(pool, "SELECT COUNT(*) FROM marketplace.signalement_membre WHERE signaleur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'", moi, 10).await?;
    let mut tx = pool.begin().await?;
    let existe: Option<Uuid> = sqlx::query_scalar("SELECT id FROM iam.utilisateur WHERE id = $1 AND deleted_at IS NULL FOR UPDATE").bind(*id).fetch_optional(&mut *tx).await?;
    if existe.is_none() {
        return Err(ApiErreur::NonTrouve("Membre introuvable.".into()));
    }
    sqlx::query(
        "INSERT INTO marketplace.signalement_membre (signaleur_id, signale_id, motif, annonce_id)
         VALUES ($1, $2, $3, (SELECT id FROM marketplace.annonce WHERE id = $4 AND cree_par = $2)) ON CONFLICT DO NOTHING",
    )
    .bind(moi)
    .bind(*id)
    .bind(&s.motif)
    .bind(s.annonce_id)
    .execute(&mut *tx)
    .await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM marketplace.signalement_membre WHERE signale_id = $1 AND ecarte_le IS NULL").bind(*id).fetch_one(&mut *tx).await?;
    let mut suspendu = false;
    if n >= SEUIL_SIGNALEMENTS {
        let r = sqlx::query(
            "INSERT INTO marketplace.compte_membre (utilisateur_id, etat, suspendu_le) VALUES ($1, 'suspendu', NOW())
             ON CONFLICT (utilisateur_id) DO UPDATE SET etat = 'suspendu', suspendu_le = NOW(), reponse = NULL WHERE marketplace.compte_membre.etat = 'actif'",
        )
        .bind(*id)
        .execute(&mut *tx)
        .await?;
        suspendu = r.rows_affected() > 0;
        if suspendu {
            sqlx::query("UPDATE marketplace.annonce SET etat = 'suspendue', suspendue_avec_compte = TRUE, updated_at = NOW() WHERE cree_par = $1 AND etat = 'publiee' AND deleted_at IS NULL")
                .bind(*id)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    if suspendu {
        crate::models::notification::creer_notification(pool, *id, "marche.compte_suspendu", "Plusieurs membres ont signalé votre compte AfroZmarket : il est suspendu. Vous pouvez répondre à l’équipe.", Some("/marche-africain/compte")).await;
    }
    // On ne dit pas combien de signalements ont été reçus.
    ok(true)
}

// ── Mener un échange, à deux ────────────────────────────────────────────────

fn echange_sql() -> String {
    format!(
        "jsonb_build_object('id', e.id, 'annonce', e.annonce_id, 'produit', e.produit, 'filiere', f.slug, 'de', lower(o.code_iso2), 'vers', lower(d.code_iso2),
            'etape', e.etape, 'accord', e.accord, 'cree_le', e.created_at, 'termine_le', e.termine_le, 'je_vends', e.vendeur_id = $1, 'autre', {},
            'mes_accords', (SELECT COALESCE(jsonb_agg(x.etape), '[]') FROM marketplace.echange_accord x WHERE x.echange_id = e.id AND x.utilisateur_id = $1),
            'ses_accords', (SELECT COALESCE(jsonb_agg(x.etape), '[]') FROM marketplace.echange_accord x WHERE x.echange_id = e.id AND x.utilisateur_id <> $1),
            'dates', (SELECT COALESCE(jsonb_object_agg(z.etape, z.le), '{{}}') FROM (SELECT x.etape, max(x.created_at) AS le FROM marketplace.echange_accord x
                        WHERE x.echange_id = e.id GROUP BY x.etape HAVING COUNT(*) = 2) z))",
        membre_sql()
    )
}
const ECHANGE_FROM: &str = "marketplace.echange e JOIN iam.utilisateur u ON u.id = CASE WHEN e.vendeur_id = $1 THEN e.acheteur_id ELSE e.vendeur_id END
    LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id LEFT JOIN marketplace.filiere f ON f.id = e.filiere_id
    LEFT JOIN shared.pays o ON o.id = e.de_id LEFT JOIN shared.pays d ON d.id = e.vers_id";

pub async fn echanges_de(pool: &PgPool, moi: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg({} ORDER BY e.termine_le IS NOT NULL, e.created_at DESC), '[]') FROM {ECHANGE_FROM} WHERE $1 IN (e.vendeur_id, e.acheteur_id) AND e.retire_le IS NULL",
        echange_sql()
    ))
    .bind(moi)
    .fetch_one(pool)
    .await?)
}

async fn lire_echange(pool: &PgPool, id: Uuid, moi: Uuid) -> Result<Value, ApiErreur> {
    sqlx::query_scalar(&format!("SELECT {} FROM {ECHANGE_FROM} WHERE e.id = $2 AND $1 IN (e.vendeur_id, e.acheteur_id) AND e.retire_le IS NULL", echange_sql()))
        .bind(moi)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Échange introuvable.".into()))
}

/// GET /api/zlecaf/echanges/{id}
pub async fn obtenir_echange(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    ok(lire_echange(pool.get_ref(), *id, moi).await?)
}

#[derive(Deserialize)]
pub struct EtapeSaisie {
    etape: i16,
    accord: Option<String>,
}

/// POST /api/zlecaf/echanges/{id}/etape : « c'est fait », de mon côté. L'étape
/// avance quand les deux membres l'ont dit, l'une après l'autre.
pub async fn franchir_etape(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<EtapeSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    let mut tx = pool.begin().await?;
    let l: Option<(i16, Uuid, Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT etape, vendeur_id, acheteur_id, produit, accord FROM marketplace.echange WHERE id = $1 AND $2 IN (vendeur_id, acheteur_id) AND retire_le IS NULL FOR UPDATE",
    )
    .bind(*id)
    .bind(moi)
    .fetch_optional(&mut *tx)
    .await?;
    let (etape, vendeur, acheteur, produit, accord) = l.ok_or_else(|| ApiErreur::NonTrouve("Échange introuvable.".into()))?;
    if s.etape != etape + 1 || s.etape > 5 {
        return Err(invalide("Cette étape n’est pas la suivante."));
    }
    // L'accord écrit : le premier l'écrit, le second accepte CE texte. Le changer
    // remet la signature de l'autre à zéro.
    if s.etape == 3 {
        let propose = court(s.accord.as_deref(), 400)?;
        match (&accord, &propose) {
            (None, None) => return Err(invalide("Écrivez votre accord : quantité, prix, date, qui paie le transport.")),
            (a, Some(p)) if a.as_ref() != Some(p) => {
                sqlx::query("UPDATE marketplace.echange SET accord = $2 WHERE id = $1").bind(*id).bind(p).execute(&mut *tx).await?;
                sqlx::query("DELETE FROM marketplace.echange_accord WHERE echange_id = $1 AND etape = 3").bind(*id).execute(&mut *tx).await?;
            }
            _ => {}
        }
    }
    sqlx::query("INSERT INTO marketplace.echange_accord (echange_id, etape, utilisateur_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(*id)
        .bind(s.etape)
        .bind(moi)
        .execute(&mut *tx)
        .await?;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM marketplace.echange_accord WHERE echange_id = $1 AND etape = $2").bind(*id).bind(s.etape).fetch_one(&mut *tx).await?;
    if n == 2 {
        sqlx::query("UPDATE marketplace.echange SET etape = $2, termine_le = CASE WHEN $2 = 5 THEN NOW() END WHERE id = $1").bind(*id).bind(s.etape).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let autre = if vendeur == moi { acheteur } else { vendeur };
    let texte = match (n == 2, s.etape) {
        (true, 5) => format!("Échange terminé pour « {produit} » : la route est ouverte, le tampon est à vous."),
        (true, _) => format!("Votre échange « {produit} » avance d’une étape."),
        _ => format!("Votre partenaire a confirmé une étape de l’échange « {produit} ». À vous de confirmer."),
    };
    creer_notification_de(pool, autre, moi, "marche.echange", &texte, Some(&format!("/marche-africain/echanges/{}", *id))).await;
    ok(lire_echange(pool, *id, moi).await?)
}

/// DELETE /api/zlecaf/echanges/{id} : ne plus suivre un échange pas encore fini.
pub async fn retirer_echange(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE marketplace.echange SET retire_le = NOW(), retire_par = $2 WHERE id = $1 AND $2 IN (vendeur_id, acheteur_id) AND etape < 5 AND retire_le IS NULL")
        .bind(*id)
        .bind(moi)
        .execute(pool.get_ref())
        .await?;
    if n.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Échange introuvable, ou déjà terminé.".into()));
    }
    ok(true)
}

/// Les routes de la v2, ajoutées au scope `/zlecaf` existant.
/// GET /api/zlecaf/membres/{id}/routes : les routes ouvertes d'un membre, pour
/// son profil. L'autre personne n'est jamais nommée.
pub async fn routes_ouvertes(pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('de', x.de, 'vers', x.vers, 'le', x.le) ORDER BY x.le DESC), '[]')
           FROM (SELECT lower(o.code_iso2) AS de, lower(d.code_iso2) AS vers, MAX(e.termine_le) AS le
                   FROM marketplace.echange e JOIN shared.pays o ON o.id = e.de_id JOIN shared.pays d ON d.id = e.vers_id
                  WHERE $1 IN (e.vendeur_id, e.acheteur_id) AND e.etape = 5 AND e.retire_le IS NULL AND o.id <> d.id
                  GROUP BY 1, 2 ORDER BY 3 DESC LIMIT 24) x",
    )
    .bind(*id)
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

pub fn routes(cfg: &mut web::ServiceConfig) {
    use super::marche_activites as act;
    cfg.route("/atlas", web::get().to(atlas))
        .route("/annuaire/comptes", web::get().to(comptes_annuaire))
        .route("/ratifications", web::get().to(ratifications_servies))
        .route("/compte", web::get().to(compte))
        .route("/compte", web::put().to(regler_compte))
        .route("/compte/code", web::post().to(envoyer_code))
        .route("/compte/code/valider", web::post().to(valider_code))
        .route("/compte/reponse", web::post().to(repondre_suspension))
        .route("/verificateurs", web::get().to(verificateurs))
        .route("/verifications", web::post().to(demander_verification))
        .route("/verifications/{id}", web::delete().to(annuler_verification))
        .route("/verificateur/dossiers", web::get().to(mes_dossiers))
        .route("/verificateur/dossiers/{id}", web::post().to(signer_dossier))
        .route("/verificateur/seconds/{id}", web::post().to(second_avis))
        .route("/annonces", web::get().to(lister_annonces))
        .route("/annonces", web::post().to(publier_annonce))
        .route("/annonces/{id}", web::get().to(obtenir_annonce))
        .route("/annonces/{id}/ecrire", web::post().to(ecrire_annonce))
        .route("/membres/{id}/signaler", web::post().to(signaler_membre))
        .route("/membres/{id}/routes", web::get().to(routes_ouvertes))
        .route("/echanges/{id}", web::get().to(obtenir_echange))
        .route("/echanges/{id}", web::delete().to(retirer_echange))
        .route("/echanges/{id}/etape", web::post().to(franchir_etape))
        .route("/mon-marche", web::get().to(act::mon_marche))
        .route("/suivis/{de}/{vers}", web::put().to(act::suivre))
        .route("/suivis/{de}/{vers}", web::delete().to(act::ne_plus_suivre))
        .route("/routes", web::get().to(act::etats_routes))
        .route("/routes/{cle}", web::put().to(act::dire_etat))
        .route("/groupes", web::get().to(act::groupes))
        .route("/groupes", web::post().to(act::creer_groupe))
        .route("/groupes/{id}", web::delete().to(act::fermer_groupe))
        .route("/groupes/{id}/part", web::put().to(act::prendre_part))
        .route("/groupes/{id}/part", web::delete().to(act::rendre_part))
        .route("/route-du-mois", web::get().to(act::route_du_mois))
        .route("/route-du-mois/{role}", web::put().to(act::prendre_role))
        .route("/route-du-mois/{role}", web::delete().to(act::rendre_role))
        .route("/prix", web::get().to(act::prix))
        .route("/prix", web::post().to(act::donner_prix))
        .route("/prix/{id}/confirmer", web::post().to(act::confirmer_prix))
        .route("/prix/{id}", web::delete().to(act::retirer_prix))
        .route("/donnees", web::get().to(act::donnees))
        .route("/donnees", web::post().to(act::partager_donnee))
        .route("/donnees/{id}/confirmer", web::post().to(act::confirmer_donnee))
        .route("/operateurs", web::get().to(act::operateurs))
        .route("/desk", web::get().to(act::desk))
        .route("/desk", web::post().to(act::demander_desk))
        .route("/desk/{id}/reponses", web::post().to(act::repondre_desk))
        .route("/question-du-jour", web::get().to(act::question_du_jour))
        .route("/question-du-jour", web::post().to(act::repondre_question));
}

/// GET /api/zlecaf/annuaire/comptes : combien d'organisations publiées par métier, et quels métiers par pays.
pub async fn comptes_annuaire(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        "WITH l AS (SELECT a.type_acteur, lower(p.code_iso2) AS iso FROM marketplace.acteur_zlecaf a LEFT JOIN shared.pays p ON p.id = a.pays_id
                     WHERE a.etat = 'publie' AND a.deleted_at IS NULL)
         SELECT jsonb_build_object(
            'types', (SELECT COALESCE(jsonb_object_agg(type_acteur, n), '{}') FROM (SELECT type_acteur, COUNT(*) AS n FROM l GROUP BY 1) t),
            'total', (SELECT COUNT(*) FROM l), 'pays', (SELECT COUNT(DISTINCT iso) FROM l),
            'par_pays', (SELECT COALESCE(jsonb_object_agg(iso, m), '{}') FROM (SELECT iso, jsonb_agg(DISTINCT type_acteur) AS m FROM l WHERE iso IS NOT NULL GROUP BY 1) t))",
    )
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}
