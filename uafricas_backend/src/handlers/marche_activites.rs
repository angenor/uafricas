//! AfroZmarket v2 : ce que les membres font et disent ensemble (migration 120).
//! Remplir un camion, la route du mois, les prix, les données, l'état des
//! routes, le desk, la question du jour, les opérateurs et « Mon marché ».

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use super::marche::*;
use crate::errors::ApiErreur;
use crate::handlers::fiche_pays_social::extraire_utilisateur_id;
use crate::handlers::humantech::{membre_actif, paragraphe};
use crate::models::notification::creer_notification_de;
use crate::services::evenement_rappels::lien_https_valide;
use crate::services::marche::*;

// ── Mon marché ──────────────────────────────────────────────────────────────

/// GET /api/zlecaf/mon-marche
pub async fn mon_marche(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let mut v: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'annonces', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', a.id, 'titre', a.titre, 'etat', a.etat::TEXT, 'date', a.created_at,
                            'genre', marketplace.genre_annonce(a.type_operation::TEXT, a.sens), 'filiere', f.slug, 'de', lower(o.code_iso2), 'vers', lower(d.code_iso2)) ORDER BY a.created_at DESC), '[]')
                           FROM marketplace.annonce a LEFT JOIN marketplace.filiere f ON f.id = a.filiere_id LEFT JOIN shared.pays o ON o.id = a.pays_origine_id
                           LEFT JOIN shared.pays d ON d.id = a.pays_destination_id WHERE a.cree_par = $1 AND a.deleted_at IS NULL),
            'suivis', (SELECT COALESCE(jsonb_agg(jsonb_build_array(lower(o.code_iso2), lower(d.code_iso2)) ORDER BY s.created_at DESC), '[]')
                         FROM marketplace.suivi_route s JOIN shared.pays o ON o.id = s.de_id JOIN shared.pays d ON d.id = s.vers_id WHERE s.utilisateur_id = $1),
            'prix', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', p.id, 'filiere', f.slug, 'ville', p.ville, 'pays', lower(y.code_iso2), 'montant', p.montant, 'devise', p.devise,
                            'date', p.created_at, 'voix', (SELECT COUNT(*) FROM marketplace.prix_confirmation c WHERE c.prix_id = p.id) + 1) ORDER BY p.created_at DESC), '[]')
                       FROM marketplace.prix_releve p JOIN marketplace.filiere f ON f.id = p.filiere_id JOIN shared.pays y ON y.id = p.pays_id WHERE p.auteur_id = $1 AND p.retire_le IS NULL),
            'donnees', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', x.id, 'genre', x.genre, 'texte', x.texte, 'etat', x.etat, 'motif', x.motif_refus, 'date', x.created_at) ORDER BY x.created_at DESC), '[]')
                          FROM marketplace.donnee x WHERE x.auteur_id = $1),
            'organisations', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', a.id, 'nom', a.nom, 'type', a.type_acteur, 'etat', a.etat, 'motif', a.motif_refus, 'date', a.created_at) ORDER BY a.created_at DESC), '[]')
                          FROM marketplace.acteur_zlecaf a WHERE a.cree_par = $1 AND a.origine = 'inscription' AND a.deleted_at IS NULL),
            'camions', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', g.id, 'produit', g.produit, 'de', lower(o.code_iso2), 'vers', lower(d.code_iso2), 'tonnes', p.tonnes) ORDER BY p.created_at DESC), '[]')
                          FROM marketplace.groupe_part p JOIN marketplace.groupe g ON g.id = p.groupe_id JOIN shared.pays o ON o.id = g.de_id JOIN shared.pays d ON d.id = g.vers_id
                         WHERE p.utilisateur_id = $1 AND g.ferme_le IS NULL),
            'favoris', (SELECT COUNT(*) FROM marketplace.annonce_favori x JOIN marketplace.annonce a ON a.id = x.annonce_id WHERE x.utilisateur_id = $1 AND a.deleted_at IS NULL))",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    v["echanges"] = echanges_de(pool, moi).await?;
    ok(v)
}

async fn deux_pays(pool: &PgPool, de: &str, vers: &str) -> Result<(Uuid, Uuid), ApiErreur> {
    let (a, b) = (pays_afrique(pool, de).await?, pays_afrique(pool, vers).await?);
    if a == b {
        return Err(invalide("Choisissez deux pays différents."));
    }
    Ok((a, b))
}

/// PUT /api/zlecaf/suivis/{de}/{vers}
pub async fn suivre(req: HttpRequest, pool: web::Data<PgPool>, p: web::Path<(String, String)>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (a, b) = deux_pays(pool.get_ref(), &p.0, &p.1).await?;
    limite(pool.get_ref(), "SELECT COUNT(*) FROM marketplace.suivi_route WHERE utilisateur_id = $1", moi, 50).await?;
    sqlx::query("INSERT INTO marketplace.suivi_route (utilisateur_id, de_id, vers_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        .bind(moi).bind(a).bind(b).execute(pool.get_ref()).await?;
    ok(true)
}

/// DELETE /api/zlecaf/suivis/{de}/{vers}
pub async fn ne_plus_suivre(req: HttpRequest, pool: web::Data<PgPool>, p: web::Path<(String, String)>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    let (a, b) = deux_pays(pool.get_ref(), &p.0, &p.1).await?;
    sqlx::query("DELETE FROM marketplace.suivi_route WHERE utilisateur_id = $1 AND de_id = $2 AND vers_id = $3")
        .bind(moi).bind(a).bind(b).execute(pool.get_ref()).await?;
    ok(true)
}

// ── L'état des routes ───────────────────────────────────────────────────────

/// GET /api/zlecaf/routes : les routes dont quelqu'un a dit quelque chose.
pub async fn etats_routes(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req);
    let presse: Vec<(String, String, String, String, NaiveDate)> =
        sqlx::query_as("SELECT cle, etat, texte, source_url, releve_le FROM marketplace.route_presse").fetch_all(pool.get_ref()).await?;
    // Un officiel compte tant qu'il est vérifié ; un compte suspendu ne compte pas.
    type A = (String, String, bool, bool, Option<String>, Option<String>, chrono::DateTime<chrono::Utc>);
    let avis: Vec<A> = sqlx::query_as(
        "SELECT v.cle, v.etat, v.officiel AND marketplace.niveau_compte(v.utilisateur_id) = 2, v.utilisateur_id IS NOT DISTINCT FROM $1, v.texte, v.source_url, v.updated_at
           FROM marketplace.avis_route v WHERE marketplace.niveau_compte(v.utilisateur_id) >= 1 ORDER BY v.updated_at DESC",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    let mut cles: Vec<&String> = presse.iter().map(|p| &p.0).chain(avis.iter().map(|a| &a.0)).collect();
    cles.sort();
    cles.dedup();
    let sortie: Vec<Value> = cles
        .into_iter()
        .map(|cle| {
            let p = presse.iter().find(|p| &p.0 == cle);
            let voix: Vec<&A> = avis.iter().filter(|a| &a.0 == cle).collect();
            let (etat, sur) = etat_route(&voix.iter().map(|a| (a.1.clone(), a.2)).collect::<Vec<_>>(), p.map(|p| p.1.as_str()));
            let dit = voix.iter().find(|a| Some(&a.1) == etat.as_ref() && a.4.is_some());
            json!({
                "cle": cle, "etat": etat, "sur": sur,
                "voix": voix.iter().filter(|a| Some(&a.1) == etat.as_ref()).count(),
                "officiel": voix.iter().any(|a| a.2),
                "le_mien": voix.iter().find(|a| a.3).map(|a| &a.1),
                "texte": dit.and_then(|a| a.4.as_ref()).or(p.filter(|p| Some(&p.1) == etat.as_ref()).map(|p| &p.2)),
                "source": dit.and_then(|a| a.5.as_ref()).or(p.filter(|p| Some(&p.1) == etat.as_ref()).map(|p| &p.3)),
                "le": voix.first().map(|a| a.6.date_naive()).or(p.map(|p| p.4)),
            })
        })
        .collect();
    ok(sortie)
}

#[derive(Deserialize)]
pub struct EtatSaisie {
    etat: String,
    texte: Option<String>,
    source: Option<String>,
}

fn source_valide(s: Option<&str>) -> Result<Option<String>, ApiErreur> {
    match s.map(str::trim).filter(|s| !s.is_empty()) {
        Some(l) if lien_https_valide(l) && l.len() <= 300 => Ok(Some(l.to_string())),
        Some(_) => Err(invalide("Collez un lien complet, qui commence par https://")),
        None => Ok(None),
    }
}

/// PUT /api/zlecaf/routes/{cle} : une voix par membre, on peut changer d'avis.
pub async fn dire_etat(req: HttpRequest, pool: web::Data<PgPool>, cle: web::Path<String>, s: web::Json<EtatSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    let (a, b) = cle.split_once('-').ok_or_else(|| invalide("Route inconnue."))?;
    let cle = cle_route(a, b).ok_or_else(|| invalide("Route inconnue."))?;
    let (pa, pb) = deux_pays(pool, a, b).await?;
    if !["ouverte", "lente", "fermee"].contains(&s.etat.as_str()) {
        return Err(invalide("Dites si la route est ouverte, ralentie ou fermée."));
    }
    sqlx::query(
        "INSERT INTO marketplace.avis_route (cle, utilisateur_id, etat, texte, source_url, officiel) VALUES ($1, $2, $3, $4, $5, marketplace.est_officiel($2, $6))
         ON CONFLICT (cle, utilisateur_id) DO UPDATE SET etat = $3, texte = $4, source_url = $5, officiel = EXCLUDED.officiel, updated_at = NOW()",
    )
    .bind(&cle)
    .bind(moi)
    .bind(&s.etat)
    .bind(court(s.texte.as_deref(), 160)?)
    .bind(source_valide(s.source.as_deref())?)
    .bind(vec![pa, pb])
    .execute(pool)
    .await?;
    ok(true)
}

// ── Remplir un camion ───────────────────────────────────────────────────────

/// GET /api/zlecaf/groupes
pub async fn groupes(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', g.id, 'filiere', f.slug, 'produit', g.produit, 'de', lower(o.code_iso2), 'vers', lower(d.code_iso2), 'ville', g.ville,
                    'capacite', g.capacite, 'depart', g.depart, 'chef', {}, 'mien', g.cree_par IS NOT DISTINCT FROM $1,
                    'parts', (SELECT COALESCE(jsonb_agg(jsonb_build_object('tonnes', p.tonnes, 'moi', p.utilisateur_id IS NOT DISTINCT FROM $1, 'nom', {NOM}) ORDER BY p.created_at), '[]')
                                FROM marketplace.groupe_part p JOIN iam.utilisateur u ON u.id = p.utilisateur_id LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id WHERE p.groupe_id = g.id)) ORDER BY g.created_at DESC), '[]')
           FROM marketplace.groupe g JOIN iam.utilisateur u ON u.id = g.cree_par LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
           LEFT JOIN marketplace.filiere f ON f.id = g.filiere_id JOIN shared.pays o ON o.id = g.de_id JOIN shared.pays d ON d.id = g.vers_id
          WHERE g.ferme_le IS NULL AND (g.depart IS NULL OR g.depart >= CURRENT_DATE) AND COALESCE(c.etat, 'actif') = 'actif'",
        membre_sql()
    ))
    .bind(extraire_utilisateur_id(&req))
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct GroupeSaisie {
    filiere: Option<String>,
    produit: Option<String>,
    de: String,
    vers: String,
    ville: String,
    capacite: f64,
    tonnes: f64,
    depart: Option<NaiveDate>,
}

/// POST /api/zlecaf/groupes : celui qui ouvre met la première part.
pub async fn creer_groupe(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<GroupeSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    limite(pool, "SELECT COUNT(*) FROM marketplace.groupe WHERE cree_par = $1 AND ferme_le IS NULL AND (depart IS NULL OR depart >= CURRENT_DATE)", moi, 5).await?;
    let fil = filiere(pool, s.filiere.as_deref()).await?;
    let produit = court(s.produit.as_deref(), 40)?.or_else(|| fil.as_ref().map(|f| f.1.clone())).ok_or_else(|| invalide("Choisissez un produit, ou écrivez-le."))?;
    let (a, b) = deux_pays(pool, &s.de, &s.vers).await?;
    let ville = court(Some(&s.ville), 80)?.ok_or_else(|| invalide("Écrivez la ville de départ."))?;
    if !(1.0..=1000.0).contains(&s.capacite) || !(0.1..=s.capacite).contains(&s.tonnes) {
        return Err(invalide("Votre part doit tenir dans le camion."));
    }
    if s.depart.is_some_and(|d| d < chrono::Utc::now().date_naive()) {
        return Err(invalide("Choisissez une date de départ à venir."));
    }
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO marketplace.groupe (filiere_id, produit, de_id, vers_id, ville, capacite, depart, cree_par) VALUES ($1, $2, $3, $4, $5, $6::FLOAT8::NUMERIC, $7, $8) RETURNING id",
    )
    .bind(fil.map(|f| f.0)).bind(produit).bind(a).bind(b).bind(ville).bind(s.capacite).bind(s.depart).bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO marketplace.groupe_part (groupe_id, utilisateur_id, tonnes) VALUES ($1, $2, $3::FLOAT8::NUMERIC)").bind(id).bind(moi).bind(s.tonnes).execute(&mut *tx).await?;
    tx.commit().await?;
    ok(json!({ "id": id }))
}

#[derive(Deserialize)]
pub struct PartSaisie {
    tonnes: f64,
}

/// PUT /api/zlecaf/groupes/{id}/part
pub async fn prendre_part(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<PartSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    if !(0.1..=1000.0).contains(&s.tonnes) {
        return Err(invalide("Écrivez votre part en tonnes."));
    }
    let mut tx = pool.begin().await?;
    // Le camion est verrouillé : deux membres ne prennent pas la même place.
    let g: Option<(Uuid, String)> = sqlx::query_as("SELECT cree_par, produit FROM marketplace.groupe WHERE id = $1 AND ferme_le IS NULL AND (depart IS NULL OR depart >= CURRENT_DATE) FOR UPDATE")
        .bind(*id)
        .fetch_optional(&mut *tx)
        .await?;
    let (chef, produit) = g.ok_or_else(|| ApiErreur::NonTrouve("Ce camion est parti.".into()))?;
    let reste: f64 = sqlx::query_scalar(
        "SELECT (g.capacite - COALESCE((SELECT SUM(p.tonnes) FROM marketplace.groupe_part p WHERE p.groupe_id = g.id AND p.utilisateur_id <> $2), 0))::FLOAT8 FROM marketplace.groupe g WHERE g.id = $1",
    )
    .bind(*id).bind(moi)
    .fetch_one(&mut *tx)
    .await?;
    if s.tonnes > reste + 1e-6 {
        return Err(ApiErreur::Conflit(format!("Il reste {reste} tonnes dans ce camion.")));
    }
    sqlx::query("INSERT INTO marketplace.groupe_part (groupe_id, utilisateur_id, tonnes) VALUES ($1, $2, $3::FLOAT8::NUMERIC) ON CONFLICT (groupe_id, utilisateur_id) DO UPDATE SET tonnes = EXCLUDED.tonnes")
        .bind(*id).bind(moi).bind(s.tonnes)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    if chef != moi {
        creer_notification_de(pool, chef, moi, "marche.camion", &format!("Un membre rejoint votre camion « {produit} »."), Some("/marche-africain/activites/camions")).await;
    }
    ok(json!({ "chef": chef }))
}

/// DELETE /api/zlecaf/groupes/{id}/part
pub async fn rendre_part(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("DELETE FROM marketplace.groupe_part WHERE groupe_id = $1 AND utilisateur_id = $2").bind(*id).bind(moi).execute(pool.get_ref()).await?;
    ok(true)
}

/// DELETE /api/zlecaf/groupes/{id} : le chef ferme son camion.
pub async fn fermer_groupe(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("UPDATE marketplace.groupe SET ferme_le = NOW() WHERE id = $1 AND cree_par = $2 AND ferme_le IS NULL").bind(*id).bind(moi).execute(pool.get_ref()).await?;
    ok(true)
}

// ── La route du mois ────────────────────────────────────────────────────────

/// GET /api/zlecaf/route-du-mois. La route est choisie au premier lecteur du
/// mois, parmi les places à prendre, et ne change plus.
pub async fn route_du_mois(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    sqlx::query(
        "INSERT INTO marketplace.route_mois (mois, de_id, vers_id, filiere_id)
         SELECT date_trunc('month', NOW())::DATE, x.de, x.vers, x.fil FROM (
            SELECT fp.pays_id AS de, ip.pays_id AS vers, ip.filiere_id AS fil, md5(a.code_iso2 || b.code_iso2 || f.slug || to_char(NOW(), 'YYYY-MM')) AS h
              FROM marketplace.importation_pays ip
              JOIN marketplace.filiere f ON f.id = ip.filiere_id AND f.famille IN ('agriculture', 'peche_elevage', 'industrie') AND f.slug <> 'automobile'
              JOIN marketplace.filiere_pays fp ON fp.filiere_id = ip.filiere_id AND fp.pays_id <> ip.pays_id AND fp.rang <= 5
              JOIN shared.pays a ON a.id = fp.pays_id JOIN shared.pays b ON b.id = ip.pays_id
             WHERE ip.valeur_musd BETWEEN 8 AND 400
               AND COALESCE((SELECT (e->>'part')::INT FROM jsonb_array_elements(ip.fournisseurs) e WHERE e->>'iso3' = a.code_iso3), 0) <= 35
               AND lower(least(a.code_iso2, b.code_iso2) || '-' || greatest(a.code_iso2, b.code_iso2)) <> ALL($1)
               AND NOT EXISTS (SELECT 1 FROM marketplace.route_mois r WHERE r.de_id = fp.pays_id AND r.vers_id = ip.pays_id)
             ORDER BY h LIMIT 1) x
         ON CONFLICT (mois) DO NOTHING",
    )
    .bind(ROUTES_SENSIBLES.map(String::from).to_vec())
    .execute(pool)
    .await?;
    let v: Option<Value> = sqlx::query_scalar(&format!(
        "SELECT jsonb_build_object('mois', r.mois, 'de', lower(o.code_iso2), 'vers', lower(d.code_iso2), 'filiere', f.slug,
            'fin', (r.mois + INTERVAL '1 month' - INTERVAL '1 day')::DATE,
            'roles', (SELECT COALESCE(jsonb_object_agg(l.role, {} || jsonb_build_object('moi', l.utilisateur_id IS NOT DISTINCT FROM $1)), '{{}}')
                        FROM marketplace.route_mois_role l JOIN iam.utilisateur u ON u.id = l.utilisateur_id LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
                       WHERE l.mois = r.mois AND COALESCE(c.etat, 'actif') = 'actif'))
           FROM marketplace.route_mois r JOIN shared.pays o ON o.id = r.de_id JOIN shared.pays d ON d.id = r.vers_id JOIN marketplace.filiere f ON f.id = r.filiere_id
          WHERE r.mois = date_trunc('month', NOW())::DATE",
        membre_sql()
    ))
    .bind(extraire_utilisateur_id(&req))
    .fetch_optional(pool)
    .await?;
    ok(v)
}

/// PUT /api/zlecaf/route-du-mois/{role} : un rôle par membre, un membre par rôle.
pub async fn prendre_role(req: HttpRequest, pool: web::Data<PgPool>, role: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    if !["vend", "ach", "tra", "tri", "lan"].contains(&role.as_str()) {
        return Err(invalide("Rôle inconnu."));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM marketplace.route_mois_role WHERE mois = date_trunc('month', NOW())::DATE AND utilisateur_id = $1").bind(moi).execute(&mut *tx).await?;
    let n = sqlx::query(
        "INSERT INTO marketplace.route_mois_role (mois, role, utilisateur_id) SELECT mois, $1, $2 FROM marketplace.route_mois WHERE mois = date_trunc('month', NOW())::DATE ON CONFLICT DO NOTHING",
    )
    .bind(role.as_str()).bind(moi)
    .execute(&mut *tx)
    .await?;
    if n.rows_affected() == 0 {
        return Err(ApiErreur::Conflit("Ce rôle vient d’être pris.".into()));
    }
    tx.commit().await?;
    ok(true)
}

/// DELETE /api/zlecaf/route-du-mois/{role}
pub async fn rendre_role(req: HttpRequest, pool: web::Data<PgPool>, role: web::Path<String>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("DELETE FROM marketplace.route_mois_role WHERE mois = date_trunc('month', NOW())::DATE AND role = $1 AND utilisateur_id = $2")
        .bind(role.as_str()).bind(moi).execute(pool.get_ref()).await?;
    ok(true)
}

// ── Combien ça coûte chez vous ? ────────────────────────────────────────────

#[derive(Deserialize)]
pub struct FiliereQuery {
    filiere: Option<String>,
}

/// GET /api/zlecaf/prix?filiere= : les prix confirmés, et ce qui attend des voix.
/// Un prix isolé se montre sans son montant : on demande « Est-ce juste ? » à ceux
/// qui sont sur place, sans publier un chiffre que personne n'a vérifié.
pub async fn prix(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<FiliereQuery>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req);
    let v: Value = sqlx::query_scalar(
        "WITH l AS (SELECT p.*, f.slug, lower(y.code_iso2) AS iso, (SELECT COUNT(*) FROM marketplace.prix_confirmation c WHERE c.prix_id = p.id) AS n,
                        EXISTS (SELECT 1 FROM marketplace.prix_confirmation c WHERE c.prix_id = p.id AND c.utilisateur_id = $2) AS dit
                      FROM marketplace.prix_releve p JOIN marketplace.filiere f ON f.id = p.filiere_id JOIN shared.pays y ON y.id = p.pays_id
                     WHERE p.retire_le IS NULL AND p.created_at > NOW() - INTERVAL '6 months' AND ($1::TEXT IS NULL OR f.slug = $1)
                       AND marketplace.niveau_compte(p.auteur_id) >= 1)
         SELECT jsonb_build_object(
            'releves', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', z.id, 'filiere', z.slug, 'ville', z.ville, 'pays', z.iso, 'montant', z.montant, 'devise', z.devise, 'date', z.created_at, 'voix', z.n + 1)), '[]')
                          FROM (SELECT DISTINCT ON (slug, iso, lower(ville)) * FROM l WHERE n >= $3 ORDER BY slug, iso, lower(ville), created_at DESC) z),
            'a_confirmer', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', id, 'filiere', slug, 'ville', ville, 'pays', iso, 'voix', n + 1, 'mien', auteur_id IS NOT DISTINCT FROM $2, 'dit', dit,
                                'montant', CASE WHEN $2::UUID IS NOT NULL THEN montant END, 'devise', devise) ORDER BY created_at DESC), '[]') FROM l WHERE n < $3),
            'filieres', (SELECT COALESCE(jsonb_agg(DISTINCT f.slug), '[]') FROM marketplace.prix_releve p JOIN marketplace.filiere f ON f.id = p.filiere_id
                          WHERE p.retire_le IS NULL AND (SELECT COUNT(*) FROM marketplace.prix_confirmation c WHERE c.prix_id = p.id) >= $3))",
    )
    .bind(q.filiere.as_deref().filter(|f| !f.is_empty()))
    .bind(moi)
    .bind(CONFIRMATIONS_PRIX)
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct PrixSaisie {
    filiere: String,
    pays: String,
    ville: String,
    montant: f64,
    devise: String,
}

/// POST /api/zlecaf/prix
pub async fn donner_prix(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<PrixSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    limite(pool, "SELECT COUNT(*) FROM marketplace.prix_releve WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'", moi, 20).await?;
    let (f, _) = filiere(pool, Some(&s.filiere)).await?.ok_or_else(|| invalide("Choisissez un produit."))?;
    let p = pays_afrique(pool, &s.pays).await?;
    let ville = court(Some(&s.ville), 80)?.ok_or_else(|| invalide("Écrivez la ville du marché."))?;
    if !(s.montant > 0.0 && s.montant < 1e9) {
        return Err(invalide("Écrivez le prix d’un kilo."));
    }
    let devise = s.devise.trim().to_uppercase();
    if devise.len() != 3 || !devise.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(invalide("Choisissez une monnaie."));
    }
    let id: Uuid = sqlx::query_scalar("INSERT INTO marketplace.prix_releve (filiere_id, pays_id, ville, montant, devise, auteur_id) VALUES ($1, $2, $3, $4::FLOAT8::NUMERIC, $5, $6) RETURNING id")
        .bind(f).bind(p).bind(ville).bind(s.montant).bind(devise).bind(moi)
        .fetch_one(pool)
        .await?;
    ok(json!({ "id": id }))
}

/// POST /api/zlecaf/prix/{id}/confirmer
pub async fn confirmer_prix(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_orange(pool.get_ref(), &req).await?;
    let n = sqlx::query("INSERT INTO marketplace.prix_confirmation (prix_id, utilisateur_id) SELECT id, $2 FROM marketplace.prix_releve WHERE id = $1 AND auteur_id <> $2 AND retire_le IS NULL ON CONFLICT DO NOTHING")
        .bind(*id).bind(moi).execute(pool.get_ref()).await?;
    if n.rows_affected() == 0 {
        return Err(invalide("Vous avez déjà donné votre avis sur ce prix."));
    }
    ok(true)
}

/// DELETE /api/zlecaf/prix/{id}
pub async fn retirer_prix(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let moi = membre_actif(pool.get_ref(), &req).await?;
    sqlx::query("UPDATE marketplace.prix_releve SET retire_le = NOW() WHERE id = $1 AND auteur_id = $2 AND retire_le IS NULL").bind(*id).bind(moi).execute(pool.get_ref()).await?;
    ok(true)
}

// ── Partager une donnée ─────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct DonneesQuery {
    de: Option<String>,
    vers: Option<String>,
    filiere: Option<String>,
}

/// GET /api/zlecaf/donnees : les publiées pour tous, les relues pour les membres
/// qui peuvent les confirmer.
pub async fn donnees(req: HttpRequest, pool: web::Data<PgPool>, q: web::Query<DonneesQuery>) -> Result<HttpResponse, ApiErreur> {
    let t = |v: &Option<String>| v.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(str::to_lowercase);
    let v: Value = sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(l.j), '[]') FROM (SELECT jsonb_build_object('id', x.id, 'genre', x.genre, 'texte', x.texte, 'source', x.source, 'filiere', f.slug,
                'de', lower(o.code_iso2), 'vers', lower(d.code_iso2), 'etat', x.etat, 'le', COALESCE(x.publiee_le, x.relue_le),
                'auteur', CASE WHEN x.montrer_nom THEN {NOM} END, 'mienne', x.auteur_id IS NOT DISTINCT FROM $1,
                'dit', EXISTS (SELECT 1 FROM marketplace.donnee_confirmation k WHERE k.donnee_id = x.id AND k.utilisateur_id = $1),
                'voix', (SELECT COUNT(*) FROM marketplace.donnee_confirmation k WHERE k.donnee_id = x.id)) AS j
           FROM marketplace.donnee x JOIN iam.utilisateur u ON u.id = x.auteur_id LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
           LEFT JOIN marketplace.filiere f ON f.id = x.filiere_id LEFT JOIN shared.pays o ON o.id = x.de_id LEFT JOIN shared.pays d ON d.id = x.vers_id
          WHERE (x.etat = 'publiee' OR (x.etat = 'relue' AND $1::UUID IS NOT NULL))
            AND ($2::TEXT IS NULL OR $2 IN (lower(o.code_iso2), lower(d.code_iso2))) AND ($3::TEXT IS NULL OR $3 IN (lower(o.code_iso2), lower(d.code_iso2)))
            AND ($4::TEXT IS NULL OR f.slug = $4)
          ORDER BY x.etat = 'publiee' DESC, x.created_at DESC LIMIT 60) l"
    ))
    .bind(extraire_utilisateur_id(&req)).bind(t(&q.de)).bind(t(&q.vers)).bind(t(&q.filiere))
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

#[derive(Deserialize)]
pub struct DonneeSaisie {
    genre: String,
    texte: String,
    #[serde(default)]
    source: String,
    filiere: Option<String>,
    de: Option<String>,
    vers: Option<String>,
    #[serde(default)]
    montrer_nom: bool,
}

/// POST /api/zlecaf/donnees
pub async fn partager_donnee(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<DonneeSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    limite(pool, "SELECT COUNT(*) FROM marketplace.donnee WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'", moi, 10).await?;
    if !["quantite", "prix", "transport", "regle", "autre", "correction"].contains(&s.genre.as_str()) {
        return Err(invalide("Dites ce que vous partagez."));
    }
    let texte = paragraphe(&s.texte);
    if !(5..=400).contains(&texte.chars().count()) {
        return Err(invalide("Écrivez votre information en 400 caractères au plus."));
    }
    let source = court(Some(&s.source), 300)?.ok_or_else(|| invalide("Dites d’où vient l’information : sans source, elle ne peut pas paraître."))?;
    let fil = filiere(pool, s.filiere.as_deref()).await?;
    sqlx::query("INSERT INTO marketplace.donnee (genre, texte, source, filiere_id, de_id, vers_id, auteur_id, montrer_nom) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)")
        .bind(&s.genre).bind(texte).bind(source).bind(fil.map(|f| f.0))
        .bind(pays_facultatif(pool, s.de.as_deref()).await?).bind(pays_facultatif(pool, s.vers.as_deref()).await?)
        .bind(moi).bind(s.montrer_nom)
        .execute(pool)
        .await?;
    ok(true)
}

/// POST /api/zlecaf/donnees/{id}/confirmer
pub async fn confirmer_donnee(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_orange(pool, &req).await?;
    let mut tx = pool.begin().await?;
    let l: Option<(Uuid, Vec<Option<Uuid>>)> =
        sqlx::query_as("SELECT auteur_id, ARRAY[de_id, vers_id] FROM marketplace.donnee WHERE id = $1 AND etat = 'relue' FOR UPDATE").bind(*id).fetch_optional(&mut *tx).await?;
    let (auteur, pays) = l.ok_or_else(|| ApiErreur::NonTrouve("Cette information n’attend pas de confirmation.".into()))?;
    if auteur == moi {
        return Err(invalide("Deux autres personnes doivent confirmer."));
    }
    sqlx::query("INSERT INTO marketplace.donnee_confirmation (donnee_id, utilisateur_id) VALUES ($1, $2) ON CONFLICT DO NOTHING").bind(*id).bind(moi).execute(&mut *tx).await?;
    let pays: Vec<Uuid> = pays.into_iter().flatten().collect();
    let publiee: Option<Uuid> = sqlx::query_scalar(
        "UPDATE marketplace.donnee x SET etat = 'publiee', publiee_le = NOW()
          WHERE x.id = $1 AND ((SELECT COUNT(*) FROM marketplace.donnee_confirmation k WHERE k.donnee_id = x.id) >= $2 OR marketplace.est_officiel($3, $4)) RETURNING x.id",
    )
    .bind(*id).bind(CONFIRMATIONS_DONNEE).bind(moi).bind(pays)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    if publiee.is_some() {
        creer_notification_de(pool, auteur, moi, "marche.donnee", "Votre information est confirmée : elle paraît sur AfroZmarket.", Some("/marche-africain/mon-marche")).await;
    }
    ok(json!({ "publiee": publiee.is_some() }))
}

// ── Les opérateurs de paiement ──────────────────────────────────────────────

/// GET /api/zlecaf/operateurs?pays=
pub async fn operateurs(pool: web::Data<PgPool>, q: web::Query<PaysQuery>) -> Result<HttpResponse, ApiErreur> {
    let v: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(jsonb_build_object('id', o.id, 'nom', o.nom, 'genre', o.genre, 'pays', to_jsonb(o.pays), 'nb_pays', o.nb_pays, 'source', o.source_url,
                    'valides', (SELECT COALESCE(jsonb_object_agg(lower(p.code_iso2), v.expire_le::DATE), '{}') FROM marketplace.operateur_validation v JOIN shared.pays p ON p.id = v.pays_id
                                 WHERE v.operateur_id = o.id AND v.retire_le IS NULL AND v.expire_le > NOW())) ORDER BY o.nom), '[]')
           FROM marketplace.operateur o WHERE o.retire_le IS NULL AND ($1::TEXT IS NULL OR lower($1) = ANY(o.pays) OR o.pays = '{}')",
    )
    .bind(q.pays.as_deref().filter(|p| !p.is_empty()))
    .fetch_one(pool.get_ref())
    .await?;
    ok(v)
}

// ── Le desk ─────────────────────────────────────────────────────────────────

/// GET /api/zlecaf/desk : les questions publiques, et les privées de leur auteur.
/// Le desk, lui, lit tout.
pub async fn desk(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let moi = extraire_utilisateur_id(&req);
    let suis_desk = match moi {
        Some(m) => est_desk(pool.get_ref(), m).await?,
        None => false,
    };
    ok(json!({ "desk": suis_desk, "questions": lire_desk(pool.get_ref(), moi, suis_desk, false).await? }))
}

pub async fn lire_desk(pool: &PgPool, moi: Option<Uuid>, suis_desk: bool, sans_reponse: bool) -> Result<Value, ApiErreur> {
    Ok(sqlx::query_scalar(&format!(
        "SELECT COALESCE(jsonb_agg(l.j), '[]') FROM (SELECT jsonb_build_object('id', q.id, 'texte', q.texte, 'prive', q.prive, 'le', q.created_at, 'auteur', {membre}, 'mienne', q.auteur_id IS NOT DISTINCT FROM $1,
                'reponses', (SELECT COALESCE(jsonb_agg(jsonb_build_object('id', r.id, 'texte', r.texte, 'desk', r.du_desk, 'le', r.created_at,
                                'auteur', (SELECT {membre} FROM iam.utilisateur u LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id WHERE u.id = r.auteur_id)) ORDER BY r.created_at), '[]')
                               FROM marketplace.desk_reponse r WHERE r.question_id = q.id AND r.masque_le IS NULL)) AS j
           FROM marketplace.desk_question q JOIN iam.utilisateur u ON u.id = q.auteur_id LEFT JOIN marketplace.compte_membre c ON c.utilisateur_id = u.id
          WHERE q.masque_le IS NULL AND (NOT q.prive OR q.auteur_id = $1 OR $2)
            AND (NOT $3 OR NOT EXISTS (SELECT 1 FROM marketplace.desk_reponse r WHERE r.question_id = q.id AND r.du_desk AND r.masque_le IS NULL))
          ORDER BY q.created_at DESC LIMIT 50) l",
        membre = membre_sql()
    ))
    .bind(moi).bind(suis_desk).bind(sans_reponse)
    .fetch_one(pool)
    .await?)
}

#[derive(Deserialize)]
pub struct QuestionSaisie {
    texte: String,
    #[serde(default)]
    prive: bool,
}

/// POST /api/zlecaf/desk. Écrire en privé au desk ne demande qu'un compte ; une
/// question publique demande un contact confirmé.
pub async fn demander_desk(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<QuestionSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = if s.prive { membre_actif(pool, &req).await? } else { membre_orange(pool, &req).await? };
    limite(pool, "SELECT COUNT(*) FROM marketplace.desk_question WHERE auteur_id = $1 AND created_at > NOW() - INTERVAL '24 hours'", moi, 10).await?;
    let t = paragraphe(&s.texte);
    if !(5..=1500).contains(&t.chars().count()) {
        return Err(invalide("Écrivez votre question en 5 à 1 500 caractères."));
    }
    sqlx::query("INSERT INTO marketplace.desk_question (auteur_id, texte, prive) VALUES ($1, $2, $3)").bind(moi).bind(t).bind(s.prive).execute(pool).await?;
    ok(true)
}

/// POST /api/zlecaf/desk/{id}/reponses
pub async fn repondre_desk(req: HttpRequest, pool: web::Data<PgPool>, id: web::Path<Uuid>, s: web::Json<TexteSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let moi = membre_actif(pool, &req).await?;
    let suis_desk = est_desk(pool, moi).await?;
    let q: Option<(Uuid, bool)> = sqlx::query_as("SELECT auteur_id, prive FROM marketplace.desk_question WHERE id = $1 AND masque_le IS NULL").bind(*id).fetch_optional(pool).await?;
    let (auteur, _) = q.filter(|(a, prive)| !prive || suis_desk || *a == moi).ok_or_else(|| ApiErreur::NonTrouve("Question introuvable.".into()))?;
    if !suis_desk {
        exiger_orange(pool, moi).await?;
    }
    limite(pool, "SELECT COUNT(*) FROM marketplace.desk_reponse WHERE auteur_id = $1 AND NOT du_desk AND created_at > NOW() - INTERVAL '24 hours'", moi, 30).await?;
    let t = paragraphe(&s.texte);
    if !(2..=1500).contains(&t.chars().count()) {
        return Err(invalide("Écrivez votre réponse en 1 500 caractères au plus."));
    }
    sqlx::query("INSERT INTO marketplace.desk_reponse (question_id, auteur_id, texte, du_desk) VALUES ($1, $2, $3, $4)").bind(*id).bind(moi).bind(t).bind(suis_desk).execute(pool).await?;
    if auteur != moi {
        creer_notification_de(pool, auteur, moi, "marche.desk", if suis_desk { "Le desk ZLECAf a répondu à votre question." } else { "Un membre a répondu à votre question." }, Some("/marche-africain/guide#questions")).await;
    }
    ok(true)
}

// ── La question du jour ─────────────────────────────────────────────────────

/// Une filière que plus de cinq pays achètent, dont le premier acheteur dépasse
/// 8 M$ ; elle change chaque jour. Choix : les rangs 1, 3 et 6. La bonne réponse
/// ne part jamais avant la réponse.
async fn question(pool: &PgPool) -> Result<Option<(Uuid, String, Vec<(String, f64)>)>, ApiErreur> {
    let l: Vec<(Uuid, String, String, f64)> = sqlx::query_as(
        "WITH r AS (SELECT ip.filiere_id, ip.pays_id, ip.valeur_musd::FLOAT8 AS v, ROW_NUMBER() OVER (PARTITION BY ip.filiere_id ORDER BY ip.valeur_musd DESC, ip.pays_id) AS rg,
                           COUNT(*) OVER (PARTITION BY ip.filiere_id) AS n FROM marketplace.importation_pays ip),
              c AS (SELECT f.id, f.slug, ROW_NUMBER() OVER (ORDER BY md5(f.slug)) - 1 AS i, COUNT(*) OVER () AS total
                      FROM marketplace.filiere f JOIN r ON r.filiere_id = f.id AND r.rg = 1 AND r.n > 5 AND r.v > 8)
         SELECT c.id, c.slug, lower(p.code_iso2), r.v FROM c JOIN r ON r.filiere_id = c.id AND r.rg IN (1, 3, 6) JOIN shared.pays p ON p.id = r.pays_id
          WHERE c.i = (CURRENT_DATE - DATE '2026-01-01') % c.total ORDER BY r.rg",
    )
    .fetch_all(pool)
    .await?;
    if l.len() != 3 {
        return Ok(None);
    }
    Ok(Some((l[0].0, l[0].1.clone(), l.into_iter().map(|x| (x.2, x.3)).collect())))
}

/// GET /api/zlecaf/question-du-jour
pub async fn question_du_jour(req: HttpRequest, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    let Some((fil, slug, choix)) = question(pool.get_ref()).await? else { return ok(Value::Null) };
    let mut pays: Vec<&String> = choix.iter().map(|c| &c.0).collect();
    pays.sort();
    let repondu: Option<bool> = match extraire_utilisateur_id(&req) {
        Some(m) => sqlx::query_scalar("SELECT juste FROM marketplace.quiz_reponse WHERE utilisateur_id = $1 AND filiere_id = $2 AND jour = CURRENT_DATE").bind(m).bind(fil).fetch_optional(pool.get_ref()).await?,
        None => None,
    };
    ok(json!({ "filiere": slug, "choix": pays, "juste": repondu, "reponses": repondu.map(|_| &choix) }))
}

#[derive(Deserialize)]
pub struct ReponseSaisie {
    pays: String,
}

/// POST /api/zlecaf/question-du-jour : une erreur ne retire rien ; un visiteur joue sans compte.
pub async fn repondre_question(req: HttpRequest, pool: web::Data<PgPool>, s: web::Json<ReponseSaisie>) -> Result<HttpResponse, ApiErreur> {
    let pool = pool.get_ref();
    let (fil, _, choix) = question(pool).await?.ok_or_else(|| ApiErreur::NonTrouve("Pas de question aujourd’hui.".into()))?;
    if !choix.iter().any(|c| c.0 == s.pays) {
        return Err(invalide("Choisissez une des trois réponses."));
    }
    let mut juste = choix[0].0 == s.pays;
    let mut bonnes = 0i64;
    if let Some(m) = extraire_utilisateur_id(&req) {
        sqlx::query("INSERT INTO marketplace.quiz_reponse (utilisateur_id, filiere_id, juste) SELECT id, $2, $3 FROM iam.utilisateur WHERE id = $1 ON CONFLICT DO NOTHING").bind(m).bind(fil).bind(juste).execute(pool).await?;
        // La première réponse du jour compte seule.
        juste = sqlx::query_scalar("SELECT juste FROM marketplace.quiz_reponse WHERE utilisateur_id = $1 AND filiere_id = $2 AND jour = CURRENT_DATE").bind(m).bind(fil).fetch_optional(pool).await?.unwrap_or(juste);
        bonnes = sqlx::query_scalar("SELECT COUNT(*) FROM marketplace.quiz_reponse WHERE utilisateur_id = $1 AND juste").bind(m).fetch_one(pool).await?;
    }
    ok(json!({ "juste": juste, "reponses": choix, "bonnes": bonnes }))
}
