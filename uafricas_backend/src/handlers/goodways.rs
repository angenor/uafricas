//! Goodways (`Bouillons/goodways-v1`, migration 101). Routes `/api/goodways` :
//!
//!   GET  /                       toutes les pratiques publiées, en cartes
//!   GET  /moi                    mes reprises, nouvelles attendues, gestes, récits, trocs
//!   POST /recits                 raconter (multipart : photo, document ou lien exigé)
//!   POST /recits/{id}/preuve     ajouter une preuve à son récit
//!   PUT  /reprises/{id}          les semaines faites ; DELETE retire sa branche
//!   GET|POST /nouvelles/{id}     « ça tient ? », par lien signé ou par son compte
//!   POST /nouvelles/{id}/{raison|arret}
//!   POST /gestes                 un geste par jour
//!   GET|POST /trocs, POST /trocs/{id}/oui, DELETE /trocs/{id}
//!   GET  /pratiques/{ref}        la fiche (code ou identifiant)
//!   POST /pratiques/{ref}/{reprises|bravo}
//!
//! L'auteur, l'état, le niveau de preuve et les dates viennent toujours du
//! serveur. Rien ne paraît avant la relecture d'une personne de l'équipe ; une
//! branche n'est visible des autres qu'après « Oui, ça tient ».

use std::collections::HashMap;

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, membre_actif, paragraphe};
use crate::models::notification;
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::goodways::{
    categorie_du_theme, signature_valide, titre_du_recit, BRANCHE_PUBLIQUE, LIEN_JOURS, PAGE, PUBLIEE,
    RECIT_MAX, RECIT_MIN, THEMES,
};
use crate::services::image_validation;
use crate::services::messagerie_directe::{bloques, ecrire};
use crate::services::messagerie_sse::RegistreSse;
use crate::ApiResponse;

const RECITS_PAR_JOUR: i64 = 5;
const REPRISES_PAR_JOUR: i64 = 10;
const TROCS_OUVERTS: i64 = 5;
const REPONSES_TROC_PAR_JOUR: i64 = 10;
/// Terres afrodescendantes absentes de `shared.pays`, rattachées à la France.
const TERRITOIRES: [&str; 4] = ["gp", "mq", "gf", "re"];
const PDF_MAX: usize = 10 * 1024 * 1024;
const TEXTE_MAX: usize = 8 * 1024;

fn ok<T: Serialize>(data: T) -> Result<HttpResponse, ApiErreur> {
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None }))
}

fn invalide(t: &str) -> ApiErreur {
    ApiErreur::Validation(t.into())
}

fn introuvable() -> ApiErreur {
    ApiErreur::NonTrouve("Cette bonne pratique n’est pas disponible.".into())
}

async fn limite(pool: &PgPool, sql: &'static str, uid: Uuid, max: i64) -> Result<(), ApiErreur> {
    let n: i64 = sqlx::query_scalar(sql).bind(uid).fetch_one(pool).await?;
    if n >= max {
        return Err(ApiErreur::LimiteAtteinte("Vous avez beaucoup envoyé aujourd’hui. Réessayez demain.".into()));
    }
    Ok(())
}

// ── Les cartes et la fiche ──────────────────────────────────────────────────

/// Ce qu'une carte montre. `ref` : le code d'une fiche de l'équipe, sinon l'identifiant.
fn carte_sql() -> String {
    format!(
        "jsonb_build_object(
            'ref', COALESCE(b.code, b.id::TEXT), 'id', b.id, 'origine', b.origine, 'titre', b.titre,
            'pays', COALESCE(b.territoire_iso, LOWER(p.code_iso2)), 'lieu', COALESCE(NULLIF(b.ville_quartier_zone, ''), b.region, ''),
            'afro', b.afrodescendant, 'themes', b.themes, 'theme_libre', b.theme_libre, 'niveau', b.niveau_preuve,
            'chiffre', b.chiffre, 'legende', COALESCE(b.legende, b.effet), 'portee', b.impact,
            'photo', COALESCE(b.photo, (SELECT x FROM unnest(b.preuves_photos) x WHERE x !~* '\\.pdf$' LIMIT 1)),
            'position', b.photo_position, 'arbre', b.arbre, 'fuite', b.fuite, 'solution', b.solution,
            'bravo_a', b.bravo_a, 'bravo_pour', b.bravo_pour,
            'branches', (SELECT COUNT(*) FROM governance.goodways_reprise r WHERE r.pratique_id = b.id AND {BRANCHE_PUBLIQUE}))"
    )
}

/// GET /api/goodways
pub async fn lister(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(l.carte ORDER BY l.africans DESC, l.created_at DESC, l.code), '[]') FROM (
            SELECT {} AS carte, b.origine = 'africans' AS africans, b.created_at, b.code
              FROM governance.bad_habit b LEFT JOIN shared.pays p ON p.id = b.pays_id
             WHERE {PUBLIEE} ORDER BY africans DESC, b.created_at DESC LIMIT 500) l",
        carte_sql()
    ))
    .fetch_one(pool.get_ref())
    .await?;
    ok(json!({ "pratiques": v }))
}

/// L'identifiant d'une pratique lisible : publiée, ou la sienne.
async fn resoudre(pool: &PgPool, reference: &str, moi: Option<Uuid>, publiee: bool) -> Result<Uuid, ApiErreur> {
    let id = Uuid::parse_str(reference).ok();
    sqlx::query_scalar(&format!(
        "SELECT b.id FROM governance.bad_habit b
          WHERE (b.id = $1 OR b.code = $2) AND (({PUBLIEE})
             OR (NOT $4 AND b.cree_par = $3 AND b.origine = 'membre' AND b.type_pratique = 'bonne' AND b.deleted_at IS NULL))"
    ))
    .bind(id)
    .bind(reference)
    .bind(moi)
    .bind(publiee)
    .fetch_optional(pool)
    .await?
    .ok_or_else(introuvable)
}

/// GET /api/goodways/pratiques/{ref}
pub async fn lire(req: HttpRequest, pool: web::Data<PgPool>, reference: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = extraire_utilisateur_id(&req);
    let id = resoudre(pool, &reference, moi, false).await?;
    // `whatsapp` n'est servi qu'aux membres connectés : un lien d'invitation public attire les robots.
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT {} || jsonb_build_object(
            'recit', b.description_generale, 'effet', b.effet,
            'etapes', CASE WHEN b.etapes <> '{{}}' OR b.effet IS NOT NULL THEN to_jsonb(b.etapes)
                           ELSE to_jsonb(ARRAY(SELECT btrim(e) FROM regexp_split_to_table(b.details_problematique, E'\\n') e WHERE btrim(e) <> '' LIMIT 10)) END,
            'limite', b.limite, 'source', b.source_nom, 'lien', b.source_lien, 'document', b.preuve_document,
            'alt', b.photo_alt, 'credit', b.photo_credit, 'voyage', b.voyage, 'bravo_merci', b.bravo_merci,
            'etat', b.etat, 'motif_refus', CASE WHEN b.cree_par = $2 THEN b.motif_refus END,
            'mienne', b.origine = 'membre' AND b.cree_par IS NOT DISTINCT FROM $2,
            'preuve_attendue', b.cree_par IS NOT DISTINCT FROM $2 AND b.origine = 'membre' AND b.preuve_proposee IS NULL
                AND b.photo IS NULL AND b.source_lien IS NULL AND b.preuve_document IS NULL,
            'auteur', CASE WHEN b.origine = 'membre' AND NOT b.publication_anonyme THEN
                (SELECT jsonb_build_object('id', u.id, 'nom', btrim(COALESCE(u.prenom, '') || ' ' || COALESCE(u.nom, '')))
                   FROM iam.utilisateur u WHERE u.id = b.cree_par AND u.deleted_at IS NULL) END,
            'groupe', b.whatsapp_lien IS NOT NULL, 'whatsapp', CASE WHEN $2::UUID IS NOT NULL THEN b.whatsapp_lien END,
            'bravos', b.nombre_soutiens,
            'mon_bravo', EXISTS(SELECT 1 FROM governance.goodways_bravo v WHERE v.pratique_id = b.id AND v.membre_id = $2),
            'reprises', COALESCE((SELECT jsonb_agg(jsonb_build_object('ville', r.ville, 'pays', r.pays_iso) ORDER BY r.publique_le DESC)
                FROM (SELECT * FROM governance.goodways_reprise r WHERE r.pratique_id = b.id AND {BRANCHE_PUBLIQUE}
                       ORDER BY r.publique_le DESC LIMIT 12) r), '[]'),
            'raisons', COALESCE((SELECT jsonb_agg(jsonb_build_object('ville', x.ville, 'pays', x.pays_iso, 'echeance', x.echeance, 'raison', x.raison))
                FROM (SELECT r.ville, r.pays_iso, n.echeance, n.raison FROM governance.goodways_nouvelle n
                        JOIN governance.goodways_reprise r ON r.id = n.reprise_id
                       WHERE r.pratique_id = b.id AND r.retiree_le IS NULL AND n.reponse = 'stop' AND n.accord_montrer
                         AND NOT n.raison_masquee AND btrim(COALESCE(n.raison, '')) <> ''
                       ORDER BY n.repondu_le DESC LIMIT 5) x), '[]'),
            'ma_reprise', (SELECT jsonb_build_object('id', r.id, 'ville', r.ville, 'pays', r.pays_iso, 'semaines', r.semaines,
                    'publique', r.publique_le IS NOT NULL, 'depuis', r.created_at)
                FROM governance.goodways_reprise r WHERE r.pratique_id = b.id AND r.membre_id = $2 AND r.retiree_le IS NULL))
           FROM governance.bad_habit b LEFT JOIN shared.pays p ON p.id = b.pays_id WHERE b.id = $1",
        carte_sql()
    ))
    .bind(id)
    .bind(moi)
    .fetch_one(pool)
    .await?;
    ok(v)
}

/// GET /api/goodways/moi
pub async fn moi(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object(
            'reprises', COALESCE((SELECT jsonb_agg(jsonb_build_object('id', r.id, 'ref', COALESCE(b.code, b.id::TEXT), 'titre', b.titre,
                    'ville', r.ville, 'pays', r.pays_iso, 'publique', r.publique_le IS NOT NULL, 'semaines', r.semaines,
                    'nouvelle', (SELECT n.id FROM governance.goodways_nouvelle n WHERE n.reprise_id = r.id AND n.reponse IS NULL
                                    AND COALESCE(n.relancee_le, n.envoyee_le) > NOW() - make_interval(days => {LIEN_JOURS})
                                  ORDER BY n.echeance DESC LIMIT 1)) ORDER BY r.created_at DESC)
                FROM governance.goodways_reprise r JOIN governance.bad_habit b ON b.id = r.pratique_id AND b.deleted_at IS NULL
               WHERE r.membre_id = $1 AND r.retiree_le IS NULL), '[]'),
            'recits', COALESCE((SELECT jsonb_agg(jsonb_build_object('id', b.id, 'titre', b.titre, 'etat', b.etat, 'motif_refus', b.motif_refus,
                    'preuve_demandee', b.preuve_demandee_le IS NOT NULL AND b.preuve_proposee IS NULL
                        AND b.photo IS NULL AND b.source_lien IS NULL AND b.preuve_document IS NULL) ORDER BY b.created_at DESC)
                FROM governance.bad_habit b
               WHERE b.cree_par = $1 AND b.origine = 'membre' AND b.type_pratique = 'bonne' AND b.deleted_at IS NULL), '[]'),
            'gestes', (SELECT COUNT(*) FROM governance.goodways_geste g WHERE g.membre_id = $1),
            'geste_du_jour', (SELECT g.geste FROM governance.goodways_geste g
                WHERE g.membre_id = $1 AND g.jour = (NOW() AT TIME ZONE 'UTC')::DATE),
            'bravos', (SELECT COUNT(*) FROM governance.goodways_bravo v WHERE v.membre_id = $1),
            'trocs', (SELECT COUNT(*) FROM governance.goodways_troc t WHERE t.membre_id = $1 AND t.etat <> 'retire'))"
    ))
    .bind(uid)
    .fetch_one(pool)
    .await?;
    ok(v)
}

// ── Raconter ────────────────────────────────────────────────────────────────

/// Une preuve reçue. Écrite sur le disque seulement une fois le reste valide.
#[derive(Default)]
struct Envoi {
    champs: HashMap<String, String>,
    photo: Option<Vec<u8>>,
    document: Option<Vec<u8>>,
}

async fn lire_envoi(mut payload: Multipart) -> Result<Envoi, ApiErreur> {
    let mut envoi = Envoi::default();
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
        let nom = champ.content_disposition().and_then(|c| c.get_name()).unwrap_or("").to_string();
        let (max, trop) = match nom.as_str() {
            "photo" => (image_validation::TAILLE_MAX_ENTREE, "Cette photo est trop lourde."),
            "document" => (PDF_MAX, "Ce document dépasse 10 Mo."),
            _ => (TEXTE_MAX, "Texte trop long."),
        };
        let mut contenu: Vec<u8> = Vec::new();
        while let Some(morceau) = champ.next().await {
            let morceau = morceau.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
            if contenu.len() + morceau.len() > max {
                return Err(invalide(trop));
            }
            contenu.extend_from_slice(&morceau);
        }
        match nom.as_str() {
            "photo" if !contenu.is_empty() => envoi.photo = Some(contenu),
            "document" if !contenu.is_empty() => envoi.document = Some(contenu),
            "photo" | "document" => {}
            _ => {
                envoi.champs.insert(nom, String::from_utf8_lossy(&contenu).replace('\0', "").trim().to_string());
            }
        }
    }
    Ok(envoi)
}

/// Les trois formes de preuve : adresses des fichiers écrits, ou lien.
#[derive(Default, Serialize)]
struct Preuve {
    photo: Option<String>,
    document: Option<String>,
    lien: Option<String>,
}

impl Envoi {
    fn champ(&self, nom: &str) -> &str {
        self.champs.get(nom).map(String::as_str).unwrap_or("")
    }

    fn exiger_preuve(&self) -> Result<(), ApiErreur> {
        let lien = self.champ("lien");
        if !lien.is_empty() && !lien_https_valide(lien) {
            return Err(invalide("Le lien doit commencer par https://."));
        }
        if self.photo.is_none() && self.document.is_none() && lien.is_empty() {
            return Err(invalide("Il manque une preuve : une photo, un document PDF ou un lien."));
        }
        if self.document.as_ref().is_some_and(|d| !d.starts_with(b"%PDF")) {
            return Err(invalide("Le document doit être un fichier PDF."));
        }
        Ok(())
    }

    /// Photo réencodée (aucune donnée de prise de vue ne survit), document tel quel.
    async fn ranger(self, uploads: &str) -> Result<Preuve, ApiErreur> {
        let lien = Some(self.champ("lien").to_string()).filter(|l| !l.is_empty());
        let dossier = format!("{uploads}/governance/goodways");
        web::block(move || {
            let ecriture = |e: std::io::Error| ApiErreur::Upload(format!("Impossible d’écrire la preuve : {e}"));
            let mut preuve = Preuve { lien, ..Default::default() };
            let photo = self.photo.map(|p| image_validation::photo_et_vignette(&p).map_err(|e| ApiErreur::Validation(e.message()))).transpose()?;
            std::fs::create_dir_all(&dossier).map_err(ecriture)?;
            if let Some((grand, vignette)) = photo {
                let nom = Uuid::new_v4();
                std::fs::write(format!("{dossier}/{nom}-1000.jpg"), grand).map_err(ecriture)?;
                std::fs::write(format!("{dossier}/{nom}-480.jpg"), vignette).map_err(ecriture)?;
                preuve.photo = Some(format!("/uploads/governance/goodways/{nom}-1000.jpg"));
            }
            if let Some(document) = self.document {
                let nom = format!("{}.pdf", Uuid::new_v4());
                std::fs::write(format!("{dossier}/{nom}"), document).map_err(ecriture)?;
                preuve.document = Some(format!("/uploads/governance/goodways/{nom}"));
            }
            Ok(preuve)
        })
        .await
        .map_err(|e| ApiErreur::Upload(format!("Traitement interrompu : {e}")))?
    }
}

/// POST /api/goodways/recits
pub async fn raconter(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    uploads: web::Data<String>,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    limite(
        pool,
        "SELECT COUNT(*) FROM governance.bad_habit WHERE cree_par = $1 AND origine = 'membre' AND created_at > NOW() - INTERVAL '24 hours'",
        uid,
        RECITS_PAR_JOUR,
    )
    .await?;
    let envoi = lire_envoi(payload).await?;

    let recit = paragraphe(envoi.champ("recit"));
    if !(RECIT_MIN..=RECIT_MAX).contains(&recit.chars().count()) {
        return Err(invalide("Le récit doit faire entre 15 et 500 caractères."));
    }
    let ville = ligne(envoi.champ("ville"));
    if !(2..=80).contains(&ville.chars().count()) {
        return Err(invalide("Indiquez la ville."));
    }
    let code = envoi.champ("pays").to_lowercase();
    let territoire = TERRITOIRES.contains(&code.as_str()).then(|| code.clone());
    let pays: Uuid = sqlx::query_scalar("SELECT id FROM shared.pays WHERE LOWER(code_iso2) = $1 ORDER BY id LIMIT 1")
        .bind(if territoire.is_some() { "fr" } else { &code })
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| invalide("Choisissez un pays."))?;
    let effet = ligne(envoi.champ("effet"));
    if !(2..=200).contains(&effet.chars().count()) {
        return Err(invalide("Dites ce qui a changé, en 200 caractères au plus."));
    }
    let impact = match envoi.champ("portee") {
        "modeste" => "faible",
        "fort" => "fort",
        "exemplaire" => "exemplaire",
        _ => return Err(invalide("Dites jusqu’où va l’effet : modeste, fort ou exemplaire.")),
    };
    let theme = Some(envoi.champ("theme").to_string()).filter(|t| !t.is_empty());
    if theme.as_deref().is_some_and(|t| !THEMES.contains(&t)) {
        return Err(invalide("Ce thème n’existe pas."));
    }
    let libre = Some(ligne(envoi.champ("theme_libre"))).filter(|t| !t.is_empty() && theme.is_none());
    if libre.as_ref().is_some_and(|t| t.chars().count() > 40) {
        return Err(invalide("Le thème doit faire 40 caractères au plus."));
    }
    let afro = envoi.champ("afro") == "true";
    envoi.exiger_preuve()?;
    let preuve = envoi.ranger(uploads.get_ref()).await?;

    let id = Uuid::new_v4();
    let titre = titre_du_recit(&recit);
    // `limite` NULL : l'équipe l'écrit avant la parution, un CHECK l'exige.
    sqlx::query(
        "INSERT INTO governance.bad_habit
            (id, slug, type_pratique, origine, etat, titre, description_generale, details_problematique, categorie_probleme, impact,
             pays_id, ville_quartier_zone, afrodescendant, themes, theme_libre, effet, limite, photo, preuve_document, source_lien, cree_par, territoire_iso)
         VALUES ($1, 'goodways-' || $1::TEXT, 'bonne', 'membre', 'en_attente', $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $4, NULL, $12, $13, $14, $15, $16)",
    )
    .bind(id)
    .bind(&titre)
    .bind(&recit)
    .bind(&effet)
    .bind(categorie_du_theme(theme.as_deref()))
    .bind(impact)
    .bind(pays)
    .bind(&ville)
    .bind(afro)
    .bind(theme.into_iter().collect::<Vec<_>>())
    .bind(libre)
    .bind(&preuve.photo)
    .bind(&preuve.document)
    .bind(&preuve.lien)
    .bind(uid)
    .bind(territoire)
    .execute(pool)
    .await?;
    ok(json!({ "id": id, "titre": titre }))
}

/// POST /api/goodways/recits/{id}/preuve : gardée à part tant que l'équipe ne l'a pas regardée.
pub async fn ajouter_preuve(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    uploads: web::Data<String>,
    id: web::Path<Uuid>,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let id = id.into_inner();
    let libre: Option<bool> = sqlx::query_scalar(
        "SELECT preuve_proposee IS NULL FROM governance.bad_habit
          WHERE id = $1 AND cree_par = $2 AND origine = 'membre' AND type_pratique = 'bonne' AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(pool)
    .await?;
    if !libre.ok_or_else(introuvable)? {
        return Err(ApiErreur::Conflit("L’équipe regarde déjà votre preuve.".into()));
    }
    let envoi = lire_envoi(payload).await?;
    envoi.exiger_preuve()?;
    let preuve = envoi.ranger(uploads.get_ref()).await?;
    sqlx::query(
        "UPDATE governance.bad_habit SET preuve_proposee = $3::JSONB || jsonb_build_object('le', NOW()), updated_at = NOW()
          WHERE id = $1 AND cree_par = $2 AND preuve_proposee IS NULL",
    )
    .bind(id)
    .bind(uid)
    .bind(json!(preuve))
    .execute(pool)
    .await?;
    ok(json!({ "id": id }))
}

// ── Reprendre ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Reprise {
    ville: String,
    pays: String,
    qui: String,
    quand: String,
}

/// POST /api/goodways/pratiques/{ref}/reprises. Une reprise active par membre et par pratique : la reprendre la corrige.
pub async fn reprendre(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    reference: web::Path<String>,
    corps: web::Json<Reprise>,
) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let pratique = resoudre(pool, &reference, Some(uid), true).await?;
    let ville = ligne(&corps.ville);
    if !(2..=40).contains(&ville.chars().count()) {
        return Err(invalide("Indiquez la ville, en 40 caractères au plus."));
    }
    let pays = corps.pays.to_lowercase();
    let connu: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM shared.pays WHERE LOWER(code_iso2) = $1)")
        .bind(&pays)
        .fetch_one(pool)
        .await?;
    if !connu && !TERRITOIRES.contains(&pays.as_str()) {
        return Err(invalide("Choisissez un pays."));
    }
    if !matches!(corps.qui.as_str(), "famille" | "voisins" | "association" | "ecole") {
        return Err(invalide("Dites avec qui vous commencez."));
    }
    if !matches!(corps.quand.as_str(), "semaine" | "mois" | "annee") {
        return Err(invalide("Dites quand vous commencez."));
    }
    limite(
        pool,
        "SELECT COUNT(*) FROM governance.goodways_reprise WHERE membre_id = $1 AND created_at > NOW() - INTERVAL '24 hours'",
        uid,
        REPRISES_PAR_JOUR,
    )
    .await?;
    let v: Value = sqlx::query_scalar(
        "INSERT INTO governance.goodways_reprise AS r (pratique_id, membre_id, ville, pays_iso, qui, quand)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (pratique_id, membre_id) WHERE retiree_le IS NULL
         DO UPDATE SET ville = EXCLUDED.ville, pays_iso = EXCLUDED.pays_iso, qui = EXCLUDED.qui, quand = EXCLUDED.quand
         RETURNING jsonb_build_object('id', r.id, 'ville', r.ville, 'pays', r.pays_iso, 'semaines', r.semaines,
                                      'publique', r.publique_le IS NOT NULL, 'depuis', r.created_at)",
    )
    .bind(pratique)
    .bind(uid)
    .bind(&ville)
    .bind(&pays)
    .bind(&corps.qui)
    .bind(&corps.quand)
    .fetch_one(pool)
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct Semaines {
    semaines: Vec<i16>,
}

/// PUT /api/goodways/reprises/{id}
pub async fn noter_semaines(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Semaines>,
) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let mut semaines: Vec<i16> = corps.semaines.iter().copied().filter(|n| (1..=4).contains(n)).collect();
    semaines.sort_unstable();
    semaines.dedup();
    let n = sqlx::query("UPDATE governance.goodways_reprise SET semaines = $3 WHERE id = $1 AND membre_id = $2 AND retiree_le IS NULL")
        .bind(id.into_inner())
        .bind(uid)
        .bind(&semaines)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(introuvable());
    }
    ok(json!({ "semaines": semaines }))
}

/// DELETE /api/goodways/reprises/{id} : la ville quitte l'arbre tout de suite.
pub async fn retirer_reprise(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE governance.goodways_reprise SET retiree_le = NOW() WHERE id = $1 AND membre_id = $2 AND retiree_le IS NULL")
        .bind(id.into_inner())
        .bind(uid)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(introuvable());
    }
    ok(json!({ "retiree": true }))
}

// ── Les nouvelles ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Cle {
    cle: Option<String>,
}

/// La nouvelle est-elle à cette personne ? Lien signé encore valable, ou compte du membre.
async fn acces_nouvelle(pool: &PgPool, req: &HttpRequest, id: Uuid, cle: Option<&str>) -> Result<(), ApiErreur> {
    let par_lien = match cle {
        Some(c) if signature_valide(id, c) => true,
        Some(_) => return Err(ApiErreur::NonTrouve("Ce lien n’est pas valable.".into())),
        None => false,
    };
    let moi = extraire_utilisateur_id(req);
    if !par_lien && moi.is_none() {
        return Err(ApiErreur::NonAutorise("Connectez-vous pour continuer.".into()));
    }
    let frais: Option<bool> = sqlx::query_scalar(
        "SELECT COALESCE(n.relancee_le, n.envoyee_le, n.created_at) > NOW() - make_interval(days => $3)
           FROM governance.goodways_nouvelle n JOIN governance.goodways_reprise r ON r.id = n.reprise_id
          WHERE n.id = $1 AND r.retiree_le IS NULL AND ($4 OR r.membre_id = $2)",
    )
    .bind(id)
    .bind(moi)
    .bind(LIEN_JOURS)
    .bind(par_lien)
    .fetch_optional(pool)
    .await?;
    match frais {
        Some(true) => Ok(()),
        Some(false) => Err(ApiErreur::NonTrouve("Ce lien a expiré. Nous vous écrirons à la prochaine étape.".into())),
        None => Err(ApiErreur::NonTrouve("Cette reprise n’est plus suivie.".into())),
    }
}

async fn nouvelle(pool: &PgPool, id: Uuid) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('id', n.id, 'echeance', n.echeance, 'reponse', n.reponse, 'ville', r.ville, 'pays', r.pays_iso,
                'publique', r.publique_le IS NOT NULL, 'sans_courriel', r.sans_courriel, 'raison_donnee', n.raison IS NOT NULL,
                'pratique', {})
           FROM governance.goodways_nouvelle n
           JOIN governance.goodways_reprise r ON r.id = n.reprise_id
           JOIN governance.bad_habit b ON b.id = r.pratique_id
           LEFT JOIN shared.pays p ON p.id = b.pays_id
          WHERE n.id = $1",
        carte_sql()
    ))
    .bind(id)
    .fetch_one(pool)
    .await?)
}

/// GET /api/goodways/nouvelles/{id}?cle=
pub async fn lire_nouvelle(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    q: web::Query<Cle>,
) -> Result<HttpResponse, ApiErreur> {
    acces_nouvelle(pool.get_ref(), &req, *id, q.cle.as_deref()).await?;
    ok(nouvelle(pool.get_ref(), *id).await?)
}

#[derive(Deserialize)]
pub struct Reponse {
    cle: Option<String>,
    reponse: String,
}

/// POST /api/goodways/nouvelles/{id}
pub async fn repondre_nouvelle(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Reponse>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    if !matches!(corps.reponse.as_str(), "oui" | "dur" | "stop") {
        return Err(invalide("Répondez « oui », « c’est dur » ou « on a arrêté »."));
    }
    acces_nouvelle(pool, &req, id, corps.cle.as_deref()).await?;
    let mut tx = pool.begin().await?;
    let reprise: Option<Uuid> = sqlx::query_scalar(
        "UPDATE governance.goodways_nouvelle SET reponse = $2, repondu_le = NOW() WHERE id = $1 AND reponse IS NULL RETURNING reprise_id",
    )
    .bind(id)
    .bind(&corps.reponse)
    .fetch_optional(&mut *tx)
    .await?;
    let reprise = reprise.ok_or_else(|| ApiErreur::Conflit("Vous avez déjà répondu, merci !".into()))?;
    // Première réponse « oui » : la branche paraît, l'auteur de la pratique l'apprend.
    let nee: Option<(Uuid, String)> = if corps.reponse == "oui" {
        sqlx::query_as(
            "UPDATE governance.goodways_reprise SET publique_le = NOW()
              WHERE id = $1 AND publique_le IS NULL AND retiree_le IS NULL RETURNING pratique_id, ville",
        )
        .bind(reprise)
        .fetch_optional(&mut *tx)
        .await?
    } else {
        None
    };
    tx.commit().await?;
    if let Some((pratique, ville)) = nee {
        let auteur: Option<(Uuid, String)> = sqlx::query_as(
            "SELECT b.cree_par, b.titre FROM governance.bad_habit b JOIN governance.goodways_reprise r ON r.id = $2
              WHERE b.id = $1 AND b.origine = 'membre' AND b.cree_par <> r.membre_id",
        )
        .bind(pratique)
        .bind(reprise)
        .fetch_optional(pool)
        .await?;
        if let Some((auteur, titre)) = auteur {
            let message = format!("Votre bonne pratique « {titre} » a une nouvelle branche à {ville}.");
            notification::creer_notification(pool, auteur, "goodways.branche", &message, Some(&format!("{PAGE}?pratique={pratique}"))).await;
        }
    }
    ok(nouvelle(pool, id).await?)
}

#[derive(Deserialize)]
pub struct Raison {
    cle: Option<String>,
    raison: String,
    #[serde(default)]
    accord: bool,
}

/// POST /api/goodways/nouvelles/{id}/raison : une fois, dans la journée qui suit la réponse.
pub async fn donner_raison(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Raison>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    acces_nouvelle(pool, &req, id, corps.cle.as_deref()).await?;
    let raison = paragraphe(&corps.raison);
    if raison.is_empty() || raison.chars().count() > 300 {
        return Err(invalide("Écrivez 300 caractères au plus."));
    }
    let n = sqlx::query(
        "UPDATE governance.goodways_nouvelle SET raison = $2, accord_montrer = $3 AND reponse = 'stop'
          WHERE id = $1 AND reponse IS NOT NULL AND raison IS NULL AND repondu_le > NOW() - INTERVAL '24 hours'",
    )
    .bind(id)
    .bind(&raison)
    .bind(corps.accord)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiErreur::Conflit("C’est déjà noté, merci !".into()));
    }
    ok(nouvelle(pool, id).await?)
}

/// POST /api/goodways/nouvelles/{id}/arret : « Ne plus me demander ».
pub async fn arreter_courriels(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    corps: web::Json<Cle>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    acces_nouvelle(pool, &req, id, corps.cle.as_deref()).await?;
    sqlx::query("UPDATE governance.goodways_reprise SET sans_courriel = TRUE WHERE id = (SELECT reprise_id FROM governance.goodways_nouvelle WHERE id = $1)")
        .bind(id)
        .execute(pool)
        .await?;
    ok(json!({ "sans_courriel": true }))
}

// ── Bravo, geste, troc ──────────────────────────────────────────────────────

/// POST /api/goodways/pratiques/{ref}/bravo : un par membre et par pratique.
pub async fn dire_bravo(req: HttpRequest, pool: web::Data<PgPool>, reference: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let id = resoudre(pool, &reference, Some(uid), true).await?;
    let nouveau = sqlx::query("INSERT INTO governance.goodways_bravo (pratique_id, membre_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(id)
        .bind(uid)
        .execute(pool)
        .await?
        .rows_affected()
        > 0;
    if nouveau {
        let auteur: Option<(Uuid, String)> = sqlx::query_as(
            "UPDATE governance.bad_habit SET nombre_soutiens = nombre_soutiens + 1 WHERE id = $1
             RETURNING CASE WHEN origine = 'membre' AND cree_par <> $2 THEN cree_par END, titre",
        )
        .bind(id)
        .bind(uid)
        .fetch_one(pool)
        .await
        .map(|(a, t): (Option<Uuid>, String)| a.map(|a| (a, t)))?;
        if let Some((auteur, titre)) = auteur {
            if !bloques(pool, uid, auteur).await? {
                let message = format!("Bravo ! Un membre félicite votre bonne pratique « {titre} ».");
                notification::creer_notification_de(pool, auteur, uid, "goodways.bravo", &message, Some(&format!("{PAGE}?pratique={id}"))).await;
            }
        }
    }
    ok(json!({ "nouveau": nouveau }))
}

#[derive(Deserialize)]
pub struct Geste {
    geste: String,
}

/// POST /api/goodways/gestes : celui du jour (UTC) ; en changer le remplace.
pub async fn noter_geste(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<Geste>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    if !matches!(corps.geste.as_str(), "lieu" | "enfant" | "aine" | "merci" | "billet" | "artisan") {
        return Err(invalide("Ce geste n’existe pas."));
    }
    sqlx::query(
        "INSERT INTO governance.goodways_geste (membre_id, jour, geste) VALUES ($1, (NOW() AT TIME ZONE 'UTC')::DATE, $2)
         ON CONFLICT (membre_id, jour) DO UPDATE SET geste = EXCLUDED.geste",
    )
    .bind(uid)
    .bind(&corps.geste)
    .execute(pool)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM governance.goodways_geste WHERE membre_id = $1").bind(uid).fetch_one(pool).await?;
    ok(json!({ "gestes": total, "geste_du_jour": corps.geste }))
}

/// GET /api/goodways/trocs : les miens, et ceux des autres membres encore ouverts.
pub async fn lister_trocs(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    let v: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'miens', COALESCE((SELECT jsonb_agg(jsonb_build_object('id', t.id, 'don', t.don, 'voeu', t.voeu, 'etat', t.etat,
                    'membre', (SELECT jsonb_build_object('id', u.id, 'prenom', u.prenom) FROM iam.utilisateur u WHERE u.id = t.repondant_id AND u.deleted_at IS NULL))
                    ORDER BY t.created_at DESC) FROM governance.goodways_troc t WHERE t.membre_id = $1 AND t.etat <> 'retire'), '[]'),
            'ouverts', COALESCE((SELECT jsonb_agg(jsonb_build_object('id', o.id, 'don', o.don, 'voeu', o.voeu,
                    'membre', jsonb_build_object('id', o.membre_id, 'prenom', o.prenom)) ORDER BY o.created_at DESC)
                FROM (SELECT t.*, u.prenom FROM governance.goodways_troc t
                        JOIN iam.utilisateur u ON u.id = t.membre_id AND u.deleted_at IS NULL AND u.etat::TEXT = 'actif'
                       WHERE t.etat = 'ouvert' AND t.membre_id <> $1
                         AND NOT EXISTS (SELECT 1 FROM social.blocage k WHERE (k.bloqueur_id = $1 AND k.bloque_id = t.membre_id)
                                                                           OR (k.bloqueur_id = t.membre_id AND k.bloque_id = $1))
                       ORDER BY t.created_at DESC LIMIT 24) o), '[]'))",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct Troc {
    don: String,
    voeu: String,
}

fn nom_troc(cle: &str) -> Option<&'static str> {
    Some(match cle {
        "cours" => "des cours",
        "metier" => "un métier",
        "langue" => "une langue",
        "conseil" => "un conseil",
        "accueil" => "un accueil",
        "main" => "un coup de main",
        "surprise" => "une surprise",
        _ => return None,
    })
}

/// POST /api/goodways/trocs
pub async fn proposer_troc(req: HttpRequest, pool: web::Data<PgPool>, corps: web::Json<Troc>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let uid = membre_actif(pool, &req).await?;
    if nom_troc(&corps.don).is_none() || corps.don == "surprise" || nom_troc(&corps.voeu).is_none() || corps.don == corps.voeu {
        return Err(invalide("Choisissez ce que vous donnez et ce que vous cherchez."));
    }
    limite(pool, "SELECT COUNT(*) FROM governance.goodways_troc WHERE membre_id = $1 AND etat = 'ouvert'", uid, TROCS_OUVERTS)
        .await
        .map_err(|_| ApiErreur::LimiteAtteinte("Vous avez déjà cinq échanges ouverts. Retirez-en un pour en proposer un autre.".into()))?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO governance.goodways_troc (membre_id, don, voeu) VALUES ($1, $2, $3) RETURNING id")
        .bind(uid)
        .bind(&corps.don)
        .bind(&corps.voeu)
        .fetch_one(pool)
        .await?;
    ok(json!({ "id": id }))
}

/// POST /api/goodways/trocs/{id}/oui : le premier qui dit oui l'emporte, la suite se passe en messagerie.
pub async fn accepter_troc(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let (pool, id) = (pool.get_ref(), id.into_inner());
    let uid = membre_actif(pool, &req).await?;
    let absent = || ApiErreur::NonTrouve("Cet échange n’est plus ouvert.".into());
    let auteur: Uuid = sqlx::query_scalar("SELECT membre_id FROM governance.goodways_troc WHERE id = $1 AND etat = 'ouvert' AND membre_id <> $2")
        .bind(id)
        .bind(uid)
        .fetch_optional(pool)
        .await?
        .ok_or_else(absent)?;
    if bloques(pool, uid, auteur).await? {
        return Err(absent());
    }
    limite(
        pool,
        "SELECT COUNT(*) FROM governance.goodways_troc WHERE repondant_id = $1 AND accepte_le > NOW() - INTERVAL '24 hours'",
        uid,
        REPONSES_TROC_PAR_JOUR,
    )
    .await?;
    let (don, voeu): (String, String) = sqlx::query_as(
        "UPDATE governance.goodways_troc SET etat = 'accepte', repondant_id = $2, accepte_le = NOW()
          WHERE id = $1 AND etat = 'ouvert' RETURNING don, voeu",
    )
    .bind(id)
    .bind(uid)
    .fetch_optional(pool)
    .await?
    .ok_or_else(absent)?;
    let (don, voeu) = (nom_troc(&don).unwrap_or(""), nom_troc(&voeu).unwrap_or(""));
    let conversation = ecrire(pool, sse.get_ref(), uid, auteur, &format!("Je dis oui à votre échange sur Goodways : vous donnez {don}, vous cherchez {voeu}.")).await?;
    notification::creer_notification_de(
        pool,
        auteur,
        uid,
        "goodways.troc",
        "Un membre dit oui à votre échange. Répondez-lui dans la messagerie.",
        Some(&format!("{PAGE}?vue=troc")),
    )
    .await;
    ok(json!({ "conversation": conversation, "membre": auteur }))
}

/// DELETE /api/goodways/trocs/{id}
pub async fn retirer_troc(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let uid = membre_actif(pool.get_ref(), &req).await?;
    let n = sqlx::query("UPDATE governance.goodways_troc SET etat = 'retire' WHERE id = $1 AND membre_id = $2 AND etat = 'ouvert'")
        .bind(id.into_inner())
        .bind(uid)
        .execute(pool.get_ref())
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiErreur::NonTrouve("Cet échange n’est plus ouvert.".into()));
    }
    ok(json!({ "retire": true }))
}

