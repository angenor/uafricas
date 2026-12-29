//! AfroZmarket (migration 56) : carte des filières, page pays, annuaire des
//! acteurs de la ZLECAf. Lecture publique ; inscription d'un acteur par un
//! membre connecté, publiée seulement après vérification du back-office.

use actix_web::{web, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{ligne, liste};
use crate::handlers::marche::exiger_orange;
use crate::models::zlecaf::*;
use crate::services::contacts_media::{normaliser_url, texte_non_vide};
use crate::ApiResponse;

fn exiger_utilisateur_id(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".to_string()))
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse { success: true, data: Some(data), error: None })
}

/// Lit un acteur par son id (sans filtre d'état : l'appelant décide).
pub(crate) async fn charger_acteur(pool: &PgPool, id: Uuid) -> Result<ActeurRow, ApiErreur> {
    sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES}
         FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.id = $1 AND a.deleted_at IS NULL"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Acteur introuvable".into()))
}

// ─── GET /api/zlecaf/filieres ────────────────────────────────────────────────
pub async fn lister_filieres(pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let filieres = sqlx::query_as::<_, FiliereResponse>(
        "SELECT f.id, f.slug, f.nom, f.famille,
                (SELECT COUNT(*) FROM marketplace.filiere_pays fp WHERE fp.filiere_id = f.id) AS nb_pays,
                (SELECT COUNT(*) FROM marketplace.importation_pays ip WHERE ip.filiere_id = f.id) AS nb_importateurs,
                f.icone
         FROM marketplace.filiere f
         ORDER BY f.nom",
    )
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(filieres))
}

// ─── GET /api/zlecaf/carte?filiere= ──────────────────────────────────────────
/// Les pays d'Afrique, avec leur nombre de filières et d'acteurs publiés.
pub async fn carte(
    pool: web::Data<PgPool>,
    query: web::Query<CarteQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let filiere = query.filiere.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let pays = sqlx::query_as::<_, PaysCarteResponse>(
        "SELECT p.id, p.nom, upper(p.code_iso2) AS code_iso2,
                (SELECT COUNT(*) FROM marketplace.filiere_pays fp WHERE fp.pays_id = p.id) AS nb_filieres,
                (SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
                 WHERE a.pays_id = p.id AND a.etat = 'publie' AND a.deleted_at IS NULL) AS nb_acteurs,
                ($1::text IS NOT NULL AND EXISTS (
                    SELECT 1 FROM marketplace.filiere_pays fp
                    JOIN marketplace.filiere f ON f.id = fp.filiere_id
                    WHERE fp.pays_id = p.id AND f.slug = $1)) AS a_filiere,
                (SELECT fp.rang FROM marketplace.filiere_pays fp
                 JOIN marketplace.filiere f ON f.id = fp.filiere_id
                 WHERE fp.pays_id = p.id AND f.slug = $1) AS rang_filiere,
                COALESCE((SELECT lp.etat FROM marketplace.lancement_pays lp
                          WHERE lp.pays_id = p.id), 'bientot') AS lancement
         FROM shared.pays p
         WHERE p.continent = 'Afrique' AND p.actif = TRUE AND p.code_iso2 IS NOT NULL
         ORDER BY p.nom",
    )
    .bind(filiere)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(pays))
}

// ─── GET /api/zlecaf/pays/{iso2} ─────────────────────────────────────────────
pub async fn obtenir_pays(
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let iso2 = chemin.into_inner().trim().to_uppercase();
    let (id, nom, code_iso2): (Uuid, String, String) = sqlx::query_as(
        "SELECT id, nom, upper(code_iso2) FROM shared.pays
         WHERE upper(code_iso2) = $1 AND continent = 'Afrique'",
    )
    .bind(&iso2)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Pays introuvable".into()))?;

    let filieres = sqlx::query_as::<_, FilierePaysResponse>(
        "SELECT f.id, f.slug, f.nom, f.famille, fp.rang, fp.precision
         FROM marketplace.filiere_pays fp
         JOIN marketplace.filiere f ON f.id = fp.filiere_id
         WHERE fp.pays_id = $1
         ORDER BY fp.rang",
    )
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let acteurs = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES}
         FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.pays_id = $1 AND a.etat = 'publie' AND a.deleted_at IS NULL
         ORDER BY a.type_acteur, a.nom"
    ))
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let continentaux = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES}
         FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.portee = 'continental' AND a.etat = 'publie' AND a.deleted_at IS NULL
         ORDER BY a.type_acteur, a.nom
         LIMIT 50"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    let (nb_annonces,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM marketplace.annonce a
         JOIN marketplace.annonce_pays ap ON ap.annonce_id = a.id
         WHERE ap.pays_id = $1 AND a.etat = 'publiee' AND a.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool.get_ref())
    .await?;

    let importations = sqlx::query_as::<_, ImportationRow>(&format!(
        "SELECT {IMPORTATION_COLONNES}
         FROM marketplace.importation_pays ip
         JOIN marketplace.filiere f ON f.id = ip.filiere_id
         JOIN shared.pays p ON p.id = ip.pays_id
         WHERE ip.pays_id = $1
         ORDER BY ip.rang"
    ))
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let (lancement, ouvert_at): (String, Option<chrono::DateTime<chrono::Utc>>) = sqlx::query_as(
        "SELECT etat, ouvert_at FROM marketplace.lancement_pays WHERE pays_id = $1",
    )
    .bind(id)
    .fetch_optional(pool.get_ref())
    .await?
    .unwrap_or_else(|| ("bientot".into(), None));

    let referents = sqlx::query_as::<_, ReferentPublic>(
        "SELECT u.id AS utilisateur_id, btrim(concat_ws(' ', u.prenom, u.nom)) AS nom
         FROM marketplace.referent_pays r
         JOIN iam.utilisateur u ON u.id = r.utilisateur_id
         WHERE r.pays_id = $1 AND r.retire_at IS NULL AND u.deleted_at IS NULL
         ORDER BY r.created_at",
    )
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(PaysZlecafResponse {
        lancement,
        ouvert_at,
        referents,
        importations: importations.into_iter().map(ImportationRow::vers_reponse).collect(),
        nb_annonces,
        pays: PaysRef { id, nom, code_iso2 },
        filieres,
        acteurs: acteurs.into_iter().map(|a| a.vers_reponse(false)).collect(),
        acteurs_continentaux: continentaux.into_iter().map(|a| a.vers_reponse(false)).collect(),
    }))
}

// ─── GET /api/zlecaf/filieres/{slug} ─────────────────────────────────────────
/// Page d'une filière : pays producteurs (rang), pays acheteurs (valeur et
/// fournisseurs), acteurs publiés qui la déclarent, annonces rattachées.
pub async fn obtenir_filiere(
    pool: web::Data<PgPool>,
    chemin: web::Path<String>,
) -> Result<HttpResponse, ApiErreur> {
    let slug = chemin.into_inner().trim().to_lowercase();
    let (id, slug, nom, famille, icone, description): (Uuid, String, String, String, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT id, slug, nom, famille, icone, description FROM marketplace.filiere WHERE slug = $1",
        )
        .bind(&slug)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Filière introuvable".into()))?;

    let producteurs = sqlx::query_as::<_, ProducteurRow>(
        "SELECT p.id, p.nom, upper(p.code_iso2) AS code_iso2, fp.rang, fp.precision
         FROM marketplace.filiere_pays fp
         JOIN shared.pays p ON p.id = fp.pays_id
         WHERE fp.filiere_id = $1
         ORDER BY fp.rang, p.nom",
    )
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let importateurs = sqlx::query_as::<_, ImportationRow>(&format!(
        "SELECT {IMPORTATION_COLONNES}
         FROM marketplace.importation_pays ip
         JOIN marketplace.filiere f ON f.id = ip.filiere_id
         JOIN shared.pays p ON p.id = ip.pays_id
         WHERE ip.filiere_id = $1
         ORDER BY ip.valeur_musd DESC"
    ))
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let acteurs = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES}
         FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.etat = 'publie' AND a.deleted_at IS NULL
           AND EXISTS (SELECT 1 FROM marketplace.acteur_filiere af
                       WHERE af.acteur_id = a.id AND af.filiere_id = $1)
         ORDER BY a.type_acteur, a.nom
         LIMIT 60"
    ))
    .bind(id)
    .fetch_all(pool.get_ref())
    .await?;

    let (nb_offres, nb_demandes): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE sens = 'offre'), COUNT(*) FILTER (WHERE sens = 'demande')
         FROM marketplace.annonce
         WHERE filiere_id = $1 AND etat = 'publiee' AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool.get_ref())
    .await?;

    Ok(ok(FiliereDetailResponse {
        id,
        slug,
        nom,
        famille,
        icone,
        description,
        producteurs,
        importateurs: importateurs.into_iter().map(ImportationRow::vers_reponse).collect(),
        acteurs: acteurs.into_iter().map(|a| a.vers_reponse(false)).collect(),
        nb_offres,
        nb_demandes,
    }))
}

// ─── GET /api/zlecaf/acteurs ─────────────────────────────────────────────────
/// Annuaire public. `?pays=` remonte aussi les acteurs continentaux : un
/// transporteur qui couvre toute l'Afrique dessert aussi ce pays.
pub async fn lister_acteurs(
    pool: web::Data<PgPool>,
    query: web::Query<ActeurQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let page = query.page.unwrap_or(1).max(1);
    let par_page = query.par_page.unwrap_or(20).clamp(1, 200);

    let type_acteur = query
        .type_acteur
        .as_deref()
        .filter(|t| TYPES_ACTEUR.contains(t));
    let pays = query.pays.as_deref().map(|p| p.trim().to_uppercase()).filter(|p| p.len() == 2);
    let filiere = query.filiere.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let recherche = query
        .recherche
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    // Tous les filtres sont liés ; un NULL n'applique pas le critère.
    let filtre = "a.etat = 'publie' AND a.deleted_at IS NULL
        AND ($1::text IS NULL OR a.type_acteur = $1)
        AND ($2::text IS NULL OR upper(p.code_iso2) = $2 OR a.portee = 'continental' OR a.zone = 'afrique' OR a.union_code = ANY($5))
        AND ($3::text IS NULL OR EXISTS (
            SELECT 1 FROM marketplace.acteur_filiere af
            JOIN marketplace.filiere f ON f.id = af.filiere_id
            WHERE af.acteur_id = a.id AND f.slug = $3))
        AND ($4::text IS NULL OR lower(a.nom) LIKE $4 OR lower(a.description) LIKE $4 OR lower(COALESCE(a.metier_libre, '')) LIKE $4)
        AND ($6::text IS NULL OR EXISTS (
            SELECT 1 FROM marketplace.acteur_route ar JOIN shared.pays x ON x.id = ar.de_id JOIN shared.pays y ON y.id = ar.vers_id
            WHERE ar.acteur_id = a.id AND lower(x.code_iso2) || '-' || lower(y.code_iso2) = $6))";
    let unions: Vec<String> = pays.as_deref().map(unions_du_pays).unwrap_or_default();
    let trajet = match (query.de.as_deref(), query.vers.as_deref()) {
        (Some(a), Some(b)) => Some(format!("{}-{}", a.trim().to_lowercase(), b.trim().to_lowercase())),
        _ => None,
    };

    let total: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id WHERE {filtre}"
    ))
    .bind(type_acteur)
    .bind(pays.as_deref())
    .bind(filiere)
    .bind(recherche.as_deref())
    .bind(&unions)
    .bind(trajet.as_deref())
    .fetch_one(pool.get_ref())
    .await?;

    let lignes = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES} FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE {filtre}
         ORDER BY (a.portee = 'continental'), a.nom
         LIMIT $7 OFFSET $8"
    ))
    .bind(type_acteur)
    .bind(pays.as_deref())
    .bind(filiere)
    .bind(recherche.as_deref())
    .bind(&unions)
    .bind(trajet.as_deref())
    .bind(par_page)
    .bind((page - 1) * par_page)
    .fetch_all(pool.get_ref())
    .await?;

    Ok(ok(ActeurListeResponse {
        acteurs: lignes.into_iter().map(|a| a.vers_reponse(false)).collect(),
        total,
        page,
        par_page,
    }))
}

// ─── Saisie membre ───────────────────────────────────────────────────────────

/// Valide et normalise une saisie ; renvoie la saisie nettoyée.
pub(crate) async fn valider_saisie(pool: &PgPool, s: &ActeurSaisie) -> Result<(), ApiErreur> {
    if !TYPES_ACTEUR.contains(&s.type_acteur.as_str()) {
        return Err(ApiErreur::Validation("Type d'acteur invalide.".into()));
    }
    let nom = s.nom.trim();
    if nom.is_empty() || nom.chars().count() > 200 {
        return Err(ApiErreur::Validation("Le nom est requis (200 caractères au plus).".into()));
    }
    let description = s.description.trim().chars().count();
    if !(20..=3000).contains(&description) {
        return Err(ApiErreur::Validation(
            "La description doit compter entre 20 et 3 000 caractères.".into(),
        ));
    }
    match s.portee.as_str() {
        "national" => {
            let Some(pays_id) = s.pays_id else {
                return Err(ApiErreur::Validation("Choisissez le pays de l'acteur.".into()));
            };
            let africain: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM shared.pays WHERE id = $1 AND continent = 'Afrique')",
            )
            .bind(pays_id)
            .fetch_one(pool)
            .await?;
            if !africain {
                return Err(ApiErreur::Validation("Le pays doit être un pays d'Afrique.".into()));
            }
        }
        "continental" => {
            if !TYPES_CONTINENTAUX.contains(&s.type_acteur.as_str()) {
                return Err(ApiErreur::Validation(
                    "Seuls un vendeur, un transporteur ou un transitaire opèrent dans toute l'Afrique.".into(),
                ));
            }
        }
        _ => return Err(ApiErreur::Validation("Portée invalide.".into())),
    }
    if texte_non_vide(s.telephone.as_deref()).is_none()
        && texte_non_vide(s.email.as_deref()).is_none()
        && texte_non_vide(s.site_web.as_deref()).is_none()
    {
        return Err(ApiErreur::Validation(
            "Indiquez au moins un contact : téléphone, e-mail ou site web.".into(),
        ));
    }
    if let Some(email) = texte_non_vide(s.email.as_deref()) {
        if !email.contains('@') || email.len() > 254 {
            return Err(ApiErreur::Validation("Adresse e-mail invalide.".into()));
        }
    }
    if s.type_acteur == "autre_metier" && ligne(s.metier_libre.as_deref().unwrap_or("")).is_empty() {
        return Err(ApiErreur::Validation("Écrivez votre métier.".into()));
    }
    let zone = s.zone.as_deref().unwrap_or("pays");
    if !["pays", "region", "afrique"].contains(&zone)
        || (zone == "region") != s.union_code.as_deref().is_some_and(|u| UNIONS.contains(&u))
    {
        return Err(ApiErreur::Validation("Choisissez où vous travaillez : un pays, une région ou toute l'Afrique.".into()));
    }
    if s.modes.iter().any(|m| !["route", "mer", "air", "froid"].contains(&m.as_str())) || s.routes.len() > 12 {
        return Err(ApiErreur::Validation("Douze trajets au plus, par la route, la mer, l'air ou le froid.".into()));
    }
    if s.filieres.len() > 10 {
        return Err(ApiErreur::Validation("Dix filières au plus.".into()));
    }
    if !s.filieres.is_empty() {
        let connues: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM marketplace.filiere WHERE id = ANY($1)",
        )
        .bind(&s.filieres)
        .fetch_one(pool)
        .await?;
        if connues as usize != s.filieres.iter().collect::<std::collections::HashSet<_>>().len() {
            return Err(ApiErreur::Validation("Filière inconnue.".into()));
        }
    }
    Ok(())
}

/// Les unions dont un pays est membre (`constants/pays_unions.json`).
pub(crate) fn unions_du_pays(iso: &str) -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct P {
        pays: String,
        unions: Vec<String>,
    }
    serde_json::from_str::<Vec<P>>(include_str!("../constants/pays_unions.json"))
        .unwrap_or_default()
        .into_iter()
        .find(|p| p.pays.eq_ignore_ascii_case(iso))
        .map(|p| p.unions)
        .unwrap_or_default()
}

/// Ce que la migration 120 ajoute à une fiche : métier libre, licence, zone,
/// modes de transport, trajets et produits écrits à la main.
pub(crate) async fn ecrire_complement(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    acteur_id: Uuid,
    s: &ActeurSaisie,
) -> Result<(), ApiErreur> {
    let borne = |v: Option<&str>| Some(ligne(v.unwrap_or("")).chars().take(40).collect::<String>()).filter(|t| !t.is_empty());
    let zone = s.zone.as_deref().unwrap_or("pays");
    sqlx::query(
        "UPDATE marketplace.acteur_zlecaf SET metier_libre = $2, licence = $3, zone = $4, union_code = $5, modes = $6, produits_libres = $7 WHERE id = $1",
    )
    .bind(acteur_id)
    .bind(borne(s.metier_libre.as_deref()))
    .bind(borne(s.licence.as_deref()))
    .bind(zone)
    .bind(s.union_code.as_deref().filter(|_| zone == "region"))
    .bind(liste(&s.modes, 4, 5))
    .bind(liste(&s.produits_libres, 5, 40))
    .execute(&mut **tx)
    .await?;
    sqlx::query("DELETE FROM marketplace.acteur_route WHERE acteur_id = $1").bind(acteur_id).execute(&mut **tx).await?;
    let (de, vers): (Vec<String>, Vec<String>) = s.routes.iter().map(|(a, b)| (a.to_lowercase(), b.to_lowercase())).unzip();
    sqlx::query(
        "INSERT INTO marketplace.acteur_route (acteur_id, de_id, vers_id)
         SELECT $1, x.id, y.id FROM unnest($2::text[], $3::text[]) AS r(de, vers)
           JOIN shared.pays x ON lower(x.code_iso2) = r.de AND x.continent = 'Afrique'
           JOIN shared.pays y ON lower(y.code_iso2) = r.vers AND y.continent = 'Afrique'
          WHERE x.id <> y.id ON CONFLICT DO NOTHING",
    )
    .bind(acteur_id)
    .bind(de)
    .bind(vers)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn ecrire_filieres(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    acteur_id: Uuid,
    filieres: &[Uuid],
) -> Result<(), ApiErreur> {
    sqlx::query("DELETE FROM marketplace.acteur_filiere WHERE acteur_id = $1")
        .bind(acteur_id)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO marketplace.acteur_filiere (acteur_id, filiere_id)
         SELECT $1, unnest($2::uuid[]) ON CONFLICT DO NOTHING",
    )
    .bind(acteur_id)
    .bind(filieres)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

// ─── POST /api/zlecaf/acteurs ────────────────────────────────────────────────
pub async fn inscrire_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<ActeurSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    exiger_orange(pool.get_ref(), utilisateur_id).await?;
    valider_saisie(pool.get_ref(), &body).await?;

    let en_cours: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM marketplace.acteur_zlecaf
         WHERE cree_par = $1 AND etat = 'en_attente' AND deleted_at IS NULL",
    )
    .bind(utilisateur_id)
    .fetch_one(pool.get_ref())
    .await?;
    if en_cours >= 5 {
        return Err(ApiErreur::Validation(
            "Cinq fiches attendent déjà une vérification : patientez avant d'en ajouter.".into(),
        ));
    }

    let pays_id = if body.portee == "national" { body.pays_id } else { None };
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO marketplace.acteur_zlecaf
            (type_acteur, nom, description, portee, pays_id, ville, adresse,
             telephone, email, site_web, cree_par)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING id",
    )
    .bind(&body.type_acteur)
    .bind(body.nom.trim())
    .bind(body.description.trim())
    .bind(&body.portee)
    .bind(pays_id)
    .bind(texte_non_vide(body.ville.as_deref()))
    .bind(texte_non_vide(body.adresse.as_deref()))
    .bind(texte_non_vide(body.telephone.as_deref()))
    .bind(texte_non_vide(body.email.as_deref()))
    .bind(normaliser_url(body.site_web.as_deref()))
    .bind(utilisateur_id)
    .fetch_one(&mut *tx)
    .await?;
    ecrire_filieres(&mut tx, id, &body.filieres).await?;
    ecrire_complement(&mut tx, id, &body).await?;
    tx.commit().await?;

    let acteur = charger_acteur(pool.get_ref(), id).await?;
    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(acteur.vers_reponse(true)),
        error: None,
    }))
}

// ─── PUT /api/zlecaf/acteurs/{id} ────────────────────────────────────────────
/// Toute modification repasse par la vérification : un acteur publié qui
/// change de nom ou de téléphone est revu comme une nouvelle fiche.
pub async fn modifier_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<ActeurSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let actuel = charger_acteur(pool.get_ref(), id).await?;
    if actuel.cree_par != utilisateur_id {
        return Err(ApiErreur::AccesInterdit("Cette fiche ne vous appartient pas.".into()));
    }
    if actuel.etat == "suspendu" {
        return Err(ApiErreur::Validation(
            "Cette fiche est suspendue par la modération.".into(),
        ));
    }
    valider_saisie(pool.get_ref(), &body).await?;

    let pays_id = if body.portee == "national" { body.pays_id } else { None };
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE marketplace.acteur_zlecaf SET
            type_acteur = $2, nom = $3, description = $4, portee = $5, pays_id = $6,
            ville = $7, adresse = $8, telephone = $9, email = $10, site_web = $11,
            etat = 'en_attente', motif_refus = NULL, valide_par = NULL, valide_at = NULL,
            updated_at = NOW()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&body.type_acteur)
    .bind(body.nom.trim())
    .bind(body.description.trim())
    .bind(&body.portee)
    .bind(pays_id)
    .bind(texte_non_vide(body.ville.as_deref()))
    .bind(texte_non_vide(body.adresse.as_deref()))
    .bind(texte_non_vide(body.telephone.as_deref()))
    .bind(texte_non_vide(body.email.as_deref()))
    .bind(normaliser_url(body.site_web.as_deref()))
    .execute(&mut *tx)
    .await?;
    ecrire_filieres(&mut tx, id, &body.filieres).await?;
    ecrire_complement(&mut tx, id, &body).await?;
    tx.commit().await?;

    let acteur = charger_acteur(pool.get_ref(), id).await?;
    Ok(ok(acteur.vers_reponse(true)))
}

// ─── DELETE /api/zlecaf/acteurs/{id} ─────────────────────────────────────────
pub async fn retirer_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let id = chemin.into_inner();
    let actuel = charger_acteur(pool.get_ref(), id).await?;
    if actuel.cree_par != utilisateur_id {
        return Err(ApiErreur::AccesInterdit("Cette fiche ne vous appartient pas.".into()));
    }
    sqlx::query("UPDATE marketplace.acteur_zlecaf SET deleted_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool.get_ref())
        .await?;
    Ok(ok(serde_json::json!({ "id": id })))
}

// ─── GET /api/zlecaf/acteurs/miens ───────────────────────────────────────────
pub async fn mes_acteurs(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let lignes = sqlx::query_as::<_, ActeurRow>(&format!(
        "SELECT {ACTEUR_COLONNES} FROM marketplace.acteur_zlecaf a
         LEFT JOIN shared.pays p ON p.id = a.pays_id
         WHERE a.cree_par = $1 AND a.deleted_at IS NULL
         ORDER BY a.updated_at DESC"
    ))
    .bind(utilisateur_id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes.into_iter().map(|a| a.vers_reponse(true)).collect::<Vec<_>>()))
}

// ─── GET /api/zlecaf/acteurs/{id} ────────────────────────────────────────────
/// Une fiche publiée pour tous ; une fiche non publiée pour son auteur seulement.
pub async fn obtenir_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let acteur = charger_acteur(pool.get_ref(), chemin.into_inner()).await?;
    let auteur = extraire_utilisateur_id(&req) == Some(acteur.cree_par);
    if acteur.etat != "publie" && !auteur {
        return Err(ApiErreur::NonTrouve("Acteur introuvable".into()));
    }
    Ok(ok(acteur.vers_reponse(auteur)))
}

// ─── POST /api/zlecaf/acteurs/{id}/revendiquer ───────────────────────────────
/// « C'est mon organisation » : demande de reprise d'une fiche publique.
/// Tranchée par un référent du pays de la fiche, ou par l'équipe.
pub async fn revendiquer_acteur(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<RevendicationSaisie>,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let acteur = charger_acteur(pool.get_ref(), chemin.into_inner()).await?;
    if acteur.origine != "publique" || acteur.etat != "publie" {
        return Err(ApiErreur::Validation(
            "Seule une fiche publique, relevée par l'équipe, peut être revendiquée.".into(),
        ));
    }
    let fonction = body.fonction.trim();
    if fonction.is_empty() || fonction.chars().count() > 120 {
        return Err(ApiErreur::Validation(
            "Indiquez votre fonction dans l'organisation (120 caractères au plus).".into(),
        ));
    }
    let message = body.message.trim();
    if !(20..=2000).contains(&message.chars().count()) {
        return Err(ApiErreur::Validation(
            "Expliquez en 20 à 2 000 caractères comment vérifier votre lien avec l'organisation.".into(),
        ));
    }
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO marketplace.revendication_acteur (acteur_id, demandeur_id, fonction, message)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (acteur_id, demandeur_id) WHERE etat = 'en_attente' DO NOTHING
         RETURNING id",
    )
    .bind(acteur.id)
    .bind(utilisateur_id)
    .bind(fonction)
    .bind(message)
    .fetch_optional(pool.get_ref())
    .await?;
    let Some(id) = id else {
        return Err(ApiErreur::Validation(
            "Votre demande pour cette fiche est déjà en cours d'examen.".into(),
        ));
    };

    // Prévenir les référents du pays ; sans référent, la file de l'équipe suffit.
    if let Some(pays_id) = acteur.pays_id {
        let referents: Vec<Uuid> = sqlx::query_scalar(
            "SELECT utilisateur_id FROM marketplace.referent_pays
             WHERE pays_id = $1 AND retire_at IS NULL",
        )
        .bind(pays_id)
        .fetch_all(pool.get_ref())
        .await?;
        for r in referents {
            crate::models::notification::creer_notification(
                pool.get_ref(),
                r,
                crate::models::notification::marche::REVENDICATION_RECUE,
                &format!("Un membre revendique la fiche « {} ».", acteur.nom),
                Some("/marche-africain/referent?onglet=revendications"),
            )
            .await;
        }
    }

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "id": id, "etat": "en_attente" })),
        error: None,
    }))
}

// ─── GET /api/zlecaf/revendications/miennes ──────────────────────────────────
pub async fn mes_revendications(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let utilisateur_id = exiger_utilisateur_id(&req)?;
    let lignes = sqlx::query_as::<_, RevendicationResponse>(&format!(
        "SELECT {REVENDICATION_COLONNES} FROM {REVENDICATION_FROM}
         WHERE r.demandeur_id = $1
         ORDER BY r.created_at DESC
         LIMIT 50"
    ))
    .bind(utilisateur_id)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(ok(lignes))
}
