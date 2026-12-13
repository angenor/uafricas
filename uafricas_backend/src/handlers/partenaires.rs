//! Partenaires et bailleurs (migration 57) : demande de partenariat par un
//! membre, page publique des partenaires, espace du partenaire, publicités du
//! fil d'actualité. Toute demande et toute publicité passent par l'équipe
//! avant de paraître.

use std::collections::HashMap;
use std::io::Cursor;

use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse};
use chrono::Utc;
use futures_util::StreamExt;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::models::partenaire::*;
use crate::services::contacts_media::{normaliser_url, texte_non_vide};
use crate::services::image_validation::photo_et_vignette;
use crate::ApiResponse;

fn exiger_utilisateur_id(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".to_string()))
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

// ─── Lecture du multipart ────────────────────────────────────────────────────

/// Un champ de formulaire : texte ou fichier (octets en mémoire).
struct Champ {
    fichier: bool,
    octets: Vec<u8>,
}

/// Lit tout le formulaire en mémoire, borné à `max_total` octets. Un champ
/// répété (`pays`) garde toutes ses valeurs.
async fn lire_formulaire(
    mut payload: Multipart,
    max_total: usize,
) -> Result<HashMap<String, Vec<Champ>>, ApiErreur> {
    let mut champs: HashMap<String, Vec<Champ>> = HashMap::new();
    let mut total = 0usize;
    while let Some(item) = payload.next().await {
        let mut field = item.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
        let cd = field.content_disposition().cloned();
        let nom = cd.as_ref().and_then(|c| c.get_name().map(str::to_string)).unwrap_or_default();
        let fichier = cd.as_ref().and_then(|c| c.get_filename()).is_some();
        let mut octets = Vec::new();
        while let Some(chunk) = field.next().await {
            let data = chunk.map_err(|e| ApiErreur::Upload(format!("Lecture du formulaire : {e}")))?;
            total += data.len();
            if total > max_total {
                return Err(ApiErreur::Upload("Envoi trop volumineux.".into()));
            }
            octets.extend_from_slice(&data);
        }
        champs.entry(nom).or_default().push(Champ { fichier, octets });
    }
    Ok(champs)
}

fn texte(champs: &HashMap<String, Vec<Champ>>, nom: &str) -> Option<String> {
    champs
        .get(nom)
        .and_then(|v| v.iter().find(|c| !c.fichier))
        .and_then(|c| String::from_utf8(c.octets.clone()).ok())
        .and_then(|s| texte_non_vide(Some(&s)))
}

fn fichier<'a>(champs: &'a HashMap<String, Vec<Champ>>, nom: &str) -> Option<&'a [u8]> {
    champs
        .get(nom)
        .and_then(|v| v.iter().find(|c| c.fichier && !c.octets.is_empty()))
        .map(|c| c.octets.as_slice())
}

fn ecrire(upload_dir: &str, sous_dossier: &str, extension: &str, octets: &[u8]) -> Result<String, ApiErreur> {
    let dossier = format!("{upload_dir}/{sous_dossier}");
    std::fs::create_dir_all(&dossier)
        .map_err(|e| ApiErreur::Upload(format!("Création du dossier : {e}")))?;
    let nom = format!("{}.{extension}", Uuid::new_v4());
    std::fs::write(format!("{dossier}/{nom}"), octets)
        .map_err(|e| ApiErreur::Upload(format!("Écriture du fichier : {e}")))?;
    Ok(format!("/uploads/{sous_dossier}/{nom}"))
}

/// Logo : décodé puis réencodé en PNG (la transparence survit, les métadonnées
/// non), 600 px de côté au plus.
fn reencoder_logo(octets: &[u8]) -> Result<Vec<u8>, ApiErreur> {
    if octets.len() > 5 * 1024 * 1024 {
        return Err(ApiErreur::Validation("Le logo dépasse 5 Mo.".into()));
    }
    match image::guess_format(octets) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        _ => return Err(ApiErreur::Validation("Le logo doit être une image JPEG, PNG ou WebP.".into())),
    }
    let img = image::load_from_memory(octets)
        .map_err(|_| ApiErreur::Validation("Le logo ne se lit pas.".into()))?;
    let img = if img.width() > 600 || img.height() > 600 { img.thumbnail(600, 600) } else { img };
    let mut sortie = Vec::new();
    img.write_to(&mut Cursor::new(&mut sortie), image::ImageFormat::Png)
        .map_err(|_| ApiErreur::Validation("Le logo ne se lit pas.".into()))?;
    Ok(sortie)
}

/// Document légal : PDF, ou image réencodée (sans métadonnées). 10 Mo au plus.
fn enregistrer_document(upload_dir: &str, octets: &[u8]) -> Result<String, ApiErreur> {
    if octets.len() > 10 * 1024 * 1024 {
        return Err(ApiErreur::Validation("Le document dépasse 10 Mo.".into()));
    }
    if octets.starts_with(b"%PDF-") {
        return ecrire(upload_dir, "partenaires/documents", "pdf", octets);
    }
    let (grand, _) = photo_et_vignette(octets)
        .map_err(|_| ApiErreur::Validation("Le document doit être un PDF ou une image.".into()))?;
    ecrire(upload_dir, "partenaires/documents", "jpg", &grand)
}

// ─── POST /api/partenariats ──────────────────────────────────────────────────
/// Demande de partenariat d'un membre (formulaire « Devenir partenaire »).
/// L'organisation et le partenariat naissent en attente.
pub async fn demander_partenariat(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let champs = lire_formulaire(payload, 16 * 1024 * 1024).await?;

    let denomination = texte(&champs, "denomination")
        .ok_or_else(|| ApiErreur::Validation("Indiquez le nom de l'organisation.".into()))?;
    if denomination.chars().count() > 350 {
        return Err(ApiErreur::Validation("Nom de l'organisation trop long.".into()));
    }
    let type_partenariat = texte(&champs, "type_partenariat")
        .filter(|t| TYPES_PARTENARIAT.contains(&t.as_str()))
        .ok_or_else(|| ApiErreur::Validation("Choisissez le type de partenariat.".into()))?;
    let description = texte(&champs, "description_partenariat")
        .ok_or_else(|| ApiErreur::Validation("Décrivez le partenariat envisagé.".into()))?;
    let type_organisation = texte(&champs, "type_organisation");
    let email = texte(&champs, "email");
    let telephone = texte(&champs, "telephone");
    if email.is_none() && telephone.is_none() {
        return Err(ApiErreur::Validation("Indiquez un e-mail ou un téléphone de contact.".into()));
    }

    let deja: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM iam.partenariat WHERE demandeur_id = $1 AND statut = 'en_attente'",
    )
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;
    if deja > 0 {
        return Err(ApiErreur::Conflit(
            "Une demande est déjà en cours d'examen : l'équipe vous répond avant d'en recevoir une autre.".into(),
        ));
    }

    let pays_id: Option<Uuid> = match texte(&champs, "pays") {
        Some(nom) => sqlx::query_scalar("SELECT id FROM shared.pays WHERE lower(nom) = lower($1) LIMIT 1")
            .bind(nom)
            .fetch_optional(pool.get_ref())
            .await?,
        None => None,
    };

    let logo_url = match fichier(&champs, "logo") {
        Some(o) => Some(ecrire(upload_dir.get_ref(), "partenaires/logos", "png", &reencoder_logo(o)?)?),
        None => None,
    };
    let document_url = match fichier(&champs, "document_legal") {
        Some(o) => Some(enregistrer_document(upload_dir.get_ref(), o)?),
        None => None,
    };

    let mut tx = pool.begin().await?;
    let organisation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.organisation
            (denomination, type_organisation, pays_id, email, telephone, adresse, ville,
             site_web, logo_url, description, document_legal_url, numero_registre, etat, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'en_attente', $13)
         RETURNING id",
    )
    .bind(&denomination)
    .bind(&type_organisation)
    .bind(pays_id)
    .bind(&email)
    .bind(&telephone)
    .bind(texte(&champs, "adresse"))
    .bind(texte(&champs, "ville"))
    .bind(normaliser_url(texte(&champs, "site_web").as_deref()))
    .bind(&logo_url)
    .bind(texte(&champs, "description_organisation"))
    .bind(&document_url)
    .bind(texte(&champs, "numero_registre"))
    .bind(utilisateur_id)
    .fetch_one(&mut *tx)
    .await?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.partenariat
            (organisation_id, type_partenariat, description, actif, statut, demandeur_id)
         VALUES ($1, $2, $3, FALSE, 'en_attente', $4)
         RETURNING id",
    )
    .bind(organisation_id)
    .bind(&type_partenariat)
    .bind(&description)
    .bind(utilisateur_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({
            "id": id,
            "statut": "en_attente",
            "organisation": { "id": organisation_id, "denomination": denomination },
            "type_partenariat": type_partenariat,
        })),
        error: None,
    }))
}

// ─── GET /api/partenaires ────────────────────────────────────────────────────
/// Les partenaires acceptés, pour la page publique.
pub async fn lister_partenaires(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let partenaires = sqlx::query_as::<_, PartenairePublic>(
        "SELECT DISTINCT ON (o.id)
                o.id, o.denomination, o.type_organisation, p.type_partenariat,
                COALESCE(o.description, p.description) AS description,
                o.logo_url, o.site_web, o.ville, sp.nom AS pays,
                COALESCE(p.date_debut, p.decide_at::date, p.created_at::date) AS depuis
         FROM iam.partenariat p
         JOIN iam.organisation o ON o.id = p.organisation_id AND o.deleted_at IS NULL
         LEFT JOIN shared.pays sp ON sp.id = o.pays_id
         WHERE p.statut = 'actif' AND p.actif = TRUE
           AND (p.date_fin IS NULL OR p.date_fin >= CURRENT_DATE)
         ORDER BY o.id, p.created_at",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(partenaires))
}

// ─── GET /api/partenariats/miens ─────────────────────────────────────────────
pub async fn mes_partenariats(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let lignes = sqlx::query_as::<_, MonPartenariatRow>(
        "SELECT p.id, p.statut, p.motif_refus, p.type_partenariat, o.denomination, o.logo_url, p.created_at
         FROM iam.partenariat p
         JOIN iam.organisation o ON o.id = p.organisation_id
         WHERE p.demandeur_id = $1
         ORDER BY p.created_at DESC",
    )
    .bind(utilisateur_id)
    .fetch_all(pool.get_ref())
    .await?;

    let ids: Vec<Uuid> = lignes.iter().map(|l| l.id).collect();
    let publicites = sqlx::query_as::<_, PubliciteRow>(&format!(
        "SELECT {PUBLICITE_COLONNES}
         FROM iam.publicite pub
         JOIN iam.partenariat p ON p.id = pub.partenariat_id
         JOIN iam.organisation o ON o.id = p.organisation_id
         WHERE pub.partenariat_id = ANY($1) AND pub.deleted_at IS NULL
         ORDER BY pub.created_at DESC"
    ))
    .bind(&ids)
    .fetch_all(pool.get_ref())
    .await?;

    let mut par_partenariat: HashMap<Uuid, Vec<PubliciteRow>> = HashMap::new();
    for p in publicites {
        par_partenariat.entry(p.partenariat_id).or_default().push(p);
    }
    let reponse: Vec<MonPartenariat> = lignes
        .into_iter()
        .map(|l| MonPartenariat {
            publicites: par_partenariat.remove(&l.id).unwrap_or_default(),
            id: l.id,
            statut: l.statut,
            motif_refus: l.motif_refus,
            type_partenariat: l.type_partenariat,
            denomination: l.denomination,
            logo_url: l.logo_url,
            created_at: l.created_at,
        })
        .collect();
    Ok(ok(reponse))
}

// ─── POST /api/publicites ────────────────────────────────────────────────────
/// Dépôt d'une publicité par un partenaire accepté ; elle attend la relecture.
pub async fn deposer_publicite(
    pool: web::Data<PgPool>,
    upload_dir: web::Data<String>,
    req: HttpRequest,
    payload: Multipart,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let champs = lire_formulaire(payload, 16 * 1024 * 1024).await?;

    let partenariat_id = texte(&champs, "partenariat_id")
        .and_then(|s| Uuid::parse_str(&s).ok())
        .ok_or_else(|| ApiErreur::Validation("Partenariat manquant.".into()))?;
    let accepte: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM iam.partenariat
                       WHERE id = $1 AND demandeur_id = $2 AND statut = 'actif' AND actif = TRUE)",
    )
    .bind(partenariat_id)
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;
    if !accepte {
        return Err(ApiErreur::AccesInterdit(
            "Seul un partenaire accepté peut proposer une publicité.".into(),
        ));
    }

    let titre = texte(&champs, "titre").ok_or_else(|| ApiErreur::Validation("Indiquez un titre.".into()))?;
    if titre.chars().count() > 90 {
        return Err(ApiErreur::Validation("Le titre compte 90 caractères au plus.".into()));
    }
    let texte_pub = texte(&champs, "texte").ok_or_else(|| ApiErreur::Validation("Rédigez le texte.".into()))?;
    if texte_pub.chars().count() > 280 {
        return Err(ApiErreur::Validation("Le texte compte 280 caractères au plus.".into()));
    }
    let lien = normaliser_url(texte(&champs, "lien_url").as_deref())
        .filter(|l| l.len() <= 500 && l.contains('.'))
        .ok_or_else(|| ApiErreur::Validation("Indiquez l'adresse du lien.".into()))?;
    let bouton = texte(&champs, "libelle_bouton").unwrap_or_else(|| "En savoir plus".into());
    if bouton.chars().count() > 30 {
        return Err(ApiErreur::Validation("Le libellé du bouton compte 30 caractères au plus.".into()));
    }

    let date = |nom: &str| {
        texte(&champs, nom).and_then(|s| chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok())
    };
    let debut = date("date_debut").ok_or_else(|| ApiErreur::Validation("Date de début invalide.".into()))?;
    let fin = date("date_fin").ok_or_else(|| ApiErreur::Validation("Date de fin invalide.".into()))?;
    if debut < Utc::now().date_naive() {
        return Err(ApiErreur::Validation("La diffusion ne peut pas commencer dans le passé.".into()));
    }
    if fin < debut || (fin - debut).num_days() > DUREE_MAX_PUBLICITE_JOURS {
        return Err(ApiErreur::Validation("La diffusion dure de 1 à 90 jours.".into()));
    }

    let toute_afrique = texte(&champs, "toute_afrique").map(|v| v == "true").unwrap_or(true);
    let pays: Vec<Uuid> = champs
        .get("pays")
        .map(|v| {
            v.iter()
                .filter_map(|c| String::from_utf8(c.octets.clone()).ok())
                .filter_map(|s| Uuid::parse_str(s.trim()).ok())
                .collect()
        })
        .unwrap_or_default();
    if !toute_afrique {
        if pays.is_empty() || pays.len() > 55 {
            return Err(ApiErreur::Validation("Choisissez au moins un pays.".into()));
        }
        let connus: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM shared.pays WHERE id = ANY($1) AND continent = 'Afrique'",
        )
        .bind(&pays)
        .fetch_one(pool.get_ref())
        .await?;
        if connus as usize != pays.iter().collect::<std::collections::HashSet<_>>().len() {
            return Err(ApiErreur::Validation("Pays inconnu.".into()));
        }
    }

    let en_attente: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM iam.publicite
         WHERE partenariat_id = $1 AND etat = 'en_attente' AND deleted_at IS NULL",
    )
    .bind(partenariat_id)
    .fetch_one(pool.get_ref())
    .await?;
    if en_attente >= MAX_PUBLICITES_EN_ATTENTE {
        return Err(ApiErreur::Validation(
            "Trois publicités attendent déjà la relecture : patientez avant d'en proposer une autre.".into(),
        ));
    }

    let image_url = match fichier(&champs, "image") {
        Some(o) => {
            let (grand, _) = photo_et_vignette(o)
                .map_err(|_| ApiErreur::Validation("L'image doit être un JPEG, PNG ou WebP de 15 Mo au plus.".into()))?;
            Some(ecrire(upload_dir.get_ref(), "partenaires/publicites", "jpg", &grand)?)
        }
        None => None,
    };

    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO iam.publicite
            (partenariat_id, titre, texte, image_url, lien_url, libelle_bouton,
             date_debut, date_fin, toute_afrique, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING id",
    )
    .bind(partenariat_id)
    .bind(&titre)
    .bind(&texte_pub)
    .bind(&image_url)
    .bind(&lien)
    .bind(&bouton)
    .bind(debut)
    .bind(fin)
    .bind(toute_afrique)
    .bind(utilisateur_id)
    .fetch_one(&mut *tx)
    .await?;
    if !toute_afrique {
        sqlx::query(
            "INSERT INTO iam.publicite_pays (publicite_id, pays_id)
             SELECT $1, unnest($2::uuid[]) ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(&pays)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id, "etat": "en_attente" })),
        error: None,
    }))
}

// ─── DELETE /api/publicites/{id} ─────────────────────────────────────────────
/// Le partenaire retire sa publicité (elle quitte le fil immédiatement).
pub async fn retirer_publicite(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let res = sqlx::query(
        "UPDATE iam.publicite SET etat = 'retiree', updated_at = NOW()
         WHERE id = $1 AND cree_par = $2 AND deleted_at IS NULL AND etat <> 'retiree'",
    )
    .bind(id)
    .bind(utilisateur_id)
    .execute(pool.get_ref())
    .await?;
    if res.rows_affected() == 0 {
        return Err(ApiErreur::NonTrouve("Publicité introuvable".into()));
    }
    Ok(ok(serde_json::json!({ "id": id, "etat": "retiree" })))
}

// ─── GET /api/publicites/fil ─────────────────────────────────────────────────
/// Publicités à intercaler dans le fil : approuvées, dans leurs dates, d'un
/// partenaire toujours actif, et visant toute l'Afrique ou le pays de
/// résidence du membre. Un visiteur sans compte ne voit que les premières.
pub async fn publicites_du_fil(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let pays_id: Option<Uuid> = match extraire_utilisateur_id(&req) {
        Some(uid) => sqlx::query_scalar("SELECT pays_residence_id FROM iam.utilisateur WHERE id = $1")
            .bind(uid)
            .fetch_optional(pool.get_ref())
            .await?
            .flatten(),
        None => None,
    };

    let publicites = sqlx::query_as::<_, PubliciteFil>(
        "SELECT pub.id, pub.titre, pub.texte, pub.image_url, pub.lien_url, pub.libelle_bouton,
                o.denomination AS organisation, o.logo_url
         FROM iam.publicite pub
         JOIN iam.partenariat p ON p.id = pub.partenariat_id
         JOIN iam.organisation o ON o.id = p.organisation_id AND o.deleted_at IS NULL
         WHERE pub.etat = 'approuvee' AND pub.deleted_at IS NULL
           AND CURRENT_DATE BETWEEN pub.date_debut AND pub.date_fin
           AND p.statut = 'actif' AND p.actif = TRUE
           AND (pub.toute_afrique OR ($1::uuid IS NOT NULL AND EXISTS (
                SELECT 1 FROM iam.publicite_pays pp
                WHERE pp.publicite_id = pub.id AND pp.pays_id = $1)))
         ORDER BY random()
         LIMIT $2",
    )
    .bind(pays_id)
    .bind(PUBLICITES_PAR_FIL)
    .fetch_all(pool.get_ref())
    .await?;

    if !publicites.is_empty() {
        let ids: Vec<Uuid> = publicites.iter().map(|p| p.id).collect();
        sqlx::query("UPDATE iam.publicite SET nb_affichages = nb_affichages + 1 WHERE id = ANY($1)")
            .bind(&ids)
            .execute(pool.get_ref())
            .await?;
    }
    Ok(ok(publicites))
}

// ─── POST /api/publicites/{id}/clic ──────────────────────────────────────────
pub async fn noter_clic(
    pool: web::Data<PgPool>,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    sqlx::query(
        "UPDATE iam.publicite SET nb_clics = nb_clics + 1
         WHERE id = $1 AND etat = 'approuvee' AND deleted_at IS NULL",
    )
    .bind(chemin.into_inner())
    .execute(pool.get_ref())
    .await?;
    Ok(ok(serde_json::json!({})))
}
