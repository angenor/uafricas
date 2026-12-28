//! Ideaforces (migration 100) : les listes de la page, les contrôles refaits
//! par le serveur, et la tournée.
//!
//! Les listes viennent de `constants/ideaforces.json`, ÉCRIT par
//! `uafricas_frontend/scripts/ideaforces-integrer.mjs` depuis la maquette :
//! ne pas le modifier à la main.
//!
//! La tournée (toutes les 10 minutes) :
//!   • ouvre la synthèse d'une idée que son auteur n'a pas relue en 14 jours ;
//!   • désigne le gagnant d'une récompense à la fin du vote, puis retire
//!     l'offre s'il n'a rien reçu 14 jours plus tard ;
//!   • relève le baromètre, une fois par mois.

use std::sync::LazyLock;

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use serde::Deserialize;
use sqlx::PgPool;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::models::notification;

pub const PAGE: &str = "/universite/gouvernance/ideaforces";
pub const JOURS_VOTE: i32 = 7;
pub const SEUIL_SYNTHESE: i32 = 300;
pub const JOURS_SYNTHESE: i32 = 14;
const SIGNALEMENTS_MIN: i64 = 3;
/// Un membre sur vingt parmi ses soutiens : un petit groupe ne fait pas taire
/// une idée très soutenue.
const SIGNALEMENTS_PART: i64 = 20;
pub const MOIS_CONFIRMATION: u32 = 12;
pub const MINIMUM_BAROMETRE: i64 = 20;
pub const JOURS_HONNEUR: i64 = 3;
pub const JOURS_REMISE: i32 = 14;
const CADENCE_SECONDES: u64 = 600;

// ── Les listes ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct Nomme {
    pub id: String,
    pub nom: String,
}
#[derive(Deserialize)]
pub struct Defi {
    pub titre: String,
    pub theme: String,
}
#[derive(Deserialize)]
pub struct Pays {
    pub code: String,
    pub nom: String,
    /// Rang dans `regions` (0 Ouest … 4 Nord).
    pub region: i16,
}
#[derive(Deserialize)]
pub struct TypeAuteur {
    pub id: String,
    pub institution: bool,
}
#[derive(Deserialize)]
pub struct Listes {
    pub themes: Vec<Nomme>,
    pub defis: Vec<Defi>,
    pub pays: Vec<Pays>,
    pub larges: Vec<String>,
    pub ailleurs: Vec<String>,
    pub types: Vec<TypeAuteur>,
    pub beneficiaires: Vec<String>,
    pub couts: Vec<String>,
    pub forces: Vec<Nomme>,
    pub pratiques: std::collections::HashMap<String, String>,
    pub outils: Vec<String>,
    pub dimensions: Vec<String>,
    pub barometre: Vec<Vec<String>>,
    pub etudes: Vec<String>,
}

pub static LISTES: LazyLock<Listes> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../constants/ideaforces.json")).expect("constants/ideaforces.json illisible")
});

impl Listes {
    pub fn theme(&self, id: &str) -> Option<&Nomme> {
        self.themes.iter().find(|t| t.id == id)
    }
    pub fn defi(&self, titre: &str) -> Option<&Defi> {
        self.defis.iter().find(|d| d.titre == titre)
    }
    pub fn pays_nomme(&self, nom: &str) -> Option<&Pays> {
        self.pays.iter().find(|p| p.nom == nom)
    }
    pub fn pays_code(&self, code: &str) -> Option<&Pays> {
        self.pays.iter().find(|p| p.code == code)
    }
    pub fn territoire_connu(&self, nom: &str) -> bool {
        self.pays_nomme(nom).is_some() || self.larges.iter().chain(&self.ailleurs).any(|t| t == nom)
    }
    pub fn est_institution(&self, type_auteur: &str) -> bool {
        self.types.iter().any(|t| t.id == type_auteur && t.institution)
    }
    /// Un pays tel que la page le nomme : « Congo » pour « République du Congo ».
    pub fn nom_pays(&self, code: Option<&str>, nom: Option<&str>) -> String {
        code.and_then(|c| self.pays_code(c)).map(|p| p.nom.clone()).or_else(|| nom.map(str::to_string)).unwrap_or_default()
    }
}

/// Les 14 catégories de l'ancien formulaire (celui du fil et du back-office).
pub fn theme_de_categorie(categorie: &str) -> &'static str {
    match categorie {
        "amelioration_gouvernance" => "administration",
        "education_formation" => "education",
        "sante_publique" => "sante",
        "emploi_jeunes" => "travail",
        "environnement" => "environnement",
        "transport" => "transport",
        "union_africains" => "unite",
        "infrastructures" => "infrastructures",
        "retour_cerveaux" | "union_diaspora" => "diasporas",
        "lutte_corruption" => "police",
        "urbanisation_durable" => "communes",
        "acces_energie" => "eau",
        _ => "autres",
    }
}

pub fn categorie_de_theme(theme: &str) -> &'static str {
    match theme {
        "police" => "lutte_corruption",
        "finances" | "communes" | "administration" | "citoyennete" | "papiers" | "paix" => "amelioration_gouvernance",
        "unite" | "circulation" => "union_africains",
        "sante" => "sante_publique",
        "eau" => "acces_energie",
        "education" | "sciences" => "education_formation",
        "travail" => "emploi_jeunes",
        "foncier" => "urbanisation_durable",
        "infrastructures" => "infrastructures",
        "environnement" => "environnement",
        "transport" => "transport",
        "diasporas" => "union_diaspora",
        _ => "autre",
    }
}

// ── Contrôles refaits ───────────────────────────────────────────────────────

/// Un numéro de téléphone (huit chiffres, un séparateur au plus entre deux) ou
/// une adresse de courriel : tout le monde les verrait.
pub fn coordonnees(texte: &str) -> bool {
    let (mut chiffres, mut separe) = (0, false);
    for c in texte.chars() {
        if c.is_ascii_digit() {
            chiffres += 1;
            separe = false;
            if chiffres >= 8 {
                return true;
            }
        } else if chiffres > 0 && !separe && (c.is_whitespace() || c == '.' || c == '-') {
            separe = true;
        } else if c == '+' && chiffres > 0 {
            // « +221 77… » : le signe ne coupe pas la suite.
        } else {
            chiffres = 0;
            separe = false;
        }
    }
    texte.split_whitespace().any(|mot| {
        mot.match_indices('@').any(|(i, _)| {
            i > 0
                && mot[i + 1..].match_indices('.').any(|(j, _)| {
                    j > 0 && mot[i + 1 + j + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).count() >= 2
                })
        })
    })
}

/// Mots simples : minuscules sans accent.
pub fn simple(texte: &str) -> String {
    texte.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect::<String>().to_lowercase()
}

/// `DOMAINES_OFFICIELS` de la maquette. Point de départ, à vérifier pays par
/// pays : certaines extensions peuvent être achetées par un particulier.
pub fn domaine_officiel(domaine: &str) -> bool {
    let d = domaine.to_lowercase();
    let dans = |racine: &str| d == racine || d.ends_with(&format!(".{racine}"));
    let morceaux: Vec<&str> = d.split('.').collect();
    if morceaux.len() < 2 || morceaux.iter().any(|m| m.is_empty()) {
        return false;
    }
    let (extension, avant) = (morceaux[morceaux.len() - 1], morceaux[morceaux.len() - 2]);
    let deux_lettres = extension.len() == 2 && extension.chars().all(|c| c.is_ascii_lowercase());
    (deux_lettres && matches!(avant, "gouv" | "gov" | "gob"))
        || (avant == "go" && matches!(extension, "ke" | "tz" | "ug"))
        || dans("gouv.qc.ca")
        || dans("gc.ca")
        || matches!(extension, "gov" | "int")
        || dans("africanunion.org")
        || dans("un.org")
}

/// Deux doutes : l'adresse n'est pas officielle, ou elle ne ressemble pas au nom écrit.
pub fn doute_institution(nom: &str, domaine: &str) -> &'static str {
    const COMMUNS: [&str; 16] = [
        "mairie", "commune", "ville", "ministere", "republique", "direction", "gouvernement", "departement", "national",
        "nationale", "agence", "conseil", "region", "pour", "dans", "avec",
    ];
    if !domaine_officiel(domaine) {
        return "L’adresse n’est pas officielle.";
    }
    let adresse: String = simple(domaine).chars().filter(char::is_ascii_lowercase).collect();
    let nom = simple(nom);
    let reconnu = nom
        .split(|c: char| !c.is_ascii_lowercase())
        .any(|m| m.len() > 3 && !COMMUNS.contains(&m) && adresse.contains(m));
    if reconnu { "" } else { "Le nom ne se retrouve pas dans l’adresse." }
}

/// Nombre de signalements qui cache un contenu.
pub fn seuil_signalements(soutiens: i32) -> i64 {
    SIGNALEMENTS_MIN.max((i64::from(soutiens) + SIGNALEMENTS_PART - 1) / SIGNALEMENTS_PART)
}

// ── Périodes ────────────────────────────────────────────────────────────────

/// Du lundi au dimanche pour un concours, le mois entier pour une consultation.
pub fn periode(genre: &str, jour: NaiveDate) -> (NaiveDate, NaiveDate) {
    if genre == "concours" {
        let lundi = jour - Days::new(u64::from(jour.weekday().num_days_from_monday()));
        (lundi, lundi + Days::new(6))
    } else {
        let premier = premier_du_mois(jour);
        let suivant = premier + chrono::Months::new(1);
        (premier, suivant - Days::new(1))
    }
}

pub fn premier_du_mois(jour: NaiveDate) -> NaiveDate {
    jour - Days::new(u64::from(jour.day0()))
}

// ── La synthèse d'une idée ──────────────────────────────────────────────────

/// Les six forces, une par ligne, comme la page les résume : celles de
/// l'auteur, sinon la première ajoutée par un membre.
pub async fn resume(pool: &PgPool, idee: Uuid) -> Result<String, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct Sien {
        probleme: String,
        solution: String,
        pas: Option<Vec<String>>,
        cout: Option<String>,
        exemple: Option<String>,
        limite: Option<String>,
    }
    let i: Sien = sqlx::query_as(
        "SELECT description_generale AS probleme, details_proposition AS solution, modalites_operationnelles AS pas,
                ressources_necessaires AS cout, exemple, limite
           FROM governance.idea_force WHERE id = $1",
    )
    .bind(idee)
    .fetch_one(pool)
    .await?;
    let ajouts: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT ON (force) force, texte FROM governance.ideaforces_commentaire
          WHERE idee_id = $1 AND NOT cache AND force IS NOT NULL AND force <> 'aide' ORDER BY force, created_at",
    )
    .bind(idee)
    .fetch_all(pool)
    .await?;
    let lignes: Vec<String> = LISTES
        .forces
        .iter()
        .filter_map(|f| {
            let sien = match f.id.as_str() {
                "probleme" => Some(i.probleme.clone()),
                "solution" => Some(i.solution.clone()),
                "pas" => i.pas.as_ref().map(|p| p.join(", ")),
                "cout" => i.cout.clone(),
                "exemple" => i.exemple.as_ref().map(|e| LISTES.pratiques.get(e).unwrap_or(e).clone()),
                _ => i.limite.clone(),
            };
            sien.filter(|t| !t.trim().is_empty())
                .or_else(|| ajouts.iter().find(|(force, _)| *force == f.id).map(|(_, t)| t.clone()))
                .map(|t| format!("{} : {}.", f.nom, t.trim().trim_end_matches('.')))
        })
        .collect();
    Ok(lignes.join("\n"))
}

// ── La tournée ──────────────────────────────────────────────────────────────

pub fn demarrer(pool: PgPool) {
    tokio::spawn(async move {
        let mut intervalle = tokio::time::interval(std::time::Duration::from_secs(CADENCE_SECONDES));
        loop {
            intervalle.tick().await;
            if let Err(e) = tournee(&pool, Utc::now()).await {
                log::error!("Ideaforces : tournée en échec : {e}");
            }
        }
    });
}

/// Rejouable : chaque étape change l'état par un `UPDATE … WHERE` avant de prévenir.
pub async fn tournee(pool: &PgPool, maintenant: DateTime<Utc>) -> Result<(), sqlx::Error> {
    syntheses(pool, maintenant).await?;
    designer_gagnants(pool, maintenant).await?;
    retirer_offres(pool, maintenant).await?;
    if relever_barometre(pool, maintenant).await? {
        log::info!("Ideaforces : baromètre relevé pour {}", premier_du_mois(maintenant.date_naive()));
    }
    Ok(())
}

async fn syntheses(pool: &PgPool, maintenant: DateTime<Utc>) -> Result<(), sqlx::Error> {
    let dues: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM governance.idea_force
          WHERE etape = 'synthese' AND synthese_avant <= $1 AND etat = 'publie' AND deleted_at IS NULL",
    )
    .bind(maintenant)
    .fetch_all(pool)
    .await?;
    for (id,) in dues {
        let texte = resume(pool, id).await?;
        let auteur: Option<(Uuid, String)> = sqlx::query_as(
            "UPDATE governance.idea_force SET etape = 'consulter', synthese = $2
              WHERE id = $1 AND etape = 'synthese' RETURNING cree_par, titre",
        )
        .bind(id)
        .bind(&texte)
        .fetch_optional(pool)
        .await?;
        if let Some((auteur, titre)) = auteur {
            notification::creer_notification(
                pool,
                auteur,
                "ideaforces.synthese_ouverte",
                &format!("La synthèse de votre idée « {titre} » est ouverte à tous."),
                Some(&format!("{PAGE}/idee/{id}")),
            )
            .await;
        }
    }
    Ok(())
}

#[derive(sqlx::FromRow)]
struct Offre {
    id: Uuid,
    membre_id: Uuid,
    sponsor: String,
    lot: String,
    cible: String,
    rendez_vous_id: Option<Uuid>,
    created_at: DateTime<Utc>,
}

/// À la fin du vote : l'idée (ou l'avis) la plus soutenue. Le sponsor ne peut
/// pas gagner sa propre récompense ; à égalité, la première publiée.
async fn designer_gagnants(pool: &PgPool, maintenant: DateTime<Utc>) -> Result<(), sqlx::Error> {
    let offres: Vec<Offre> = sqlx::query_as(
        "SELECT id, membre_id, sponsor, lot, cible, rendez_vous_id, created_at FROM governance.ideaforces_sponsor
          WHERE etat = 'promis' AND echeance IS NULL AND vote_fin <= $1",
    )
    .bind(maintenant)
    .fetch_all(pool)
    .await?;
    for o in offres {
        let sur_defi = !matches!(o.cible.as_str(), "concours" | "consultation");
        let gagnant: Option<(Uuid, Option<Uuid>)> = if o.cible == "consultation" {
            sqlx::query_as(
                "SELECT a.membre_id, NULL::UUID FROM governance.ideaforces_avis a
                   JOIN governance.ideaforces_soutien s ON s.cible_type = 'avis' AND s.cible_id = a.id
                  WHERE a.rendez_vous_id = $1 AND NOT a.cache AND a.membre_id <> $2
                  GROUP BY a.id ORDER BY COUNT(*) DESC, a.created_at LIMIT 1",
            )
            .bind(o.rendez_vous_id)
            .bind(o.membre_id)
            .fetch_optional(pool)
            .await?
        } else {
            // Un concours compte tous les soutiens de l'idée ; un défi, ceux
            // reçus depuis l'annonce de la récompense.
            sqlx::query_as(
                "SELECT i.cree_par, i.id FROM governance.idea_force i
                   JOIN governance.ideaforces_soutien s ON s.cible_type = 'idee' AND s.cible_id = i.id
                  WHERE i.etat = 'publie' AND i.deleted_at IS NULL AND i.cree_par <> $1
                    AND CASE WHEN $2 THEN i.sujet = $3 AND s.created_at >= $4 ELSE i.rendez_vous_id = $5 END
                  GROUP BY i.id ORDER BY COUNT(*) DESC, i.created_at LIMIT 1",
            )
            .bind(o.membre_id)
            .bind(sur_defi)
            .bind(&o.cible)
            .bind(o.created_at)
            .bind(o.rendez_vous_id)
            .fetch_optional(pool)
            .await?
        };
        let Some((gagnant, idee)) = gagnant else {
            // Sur un défi, le vote continue une semaine de plus, un mois au plus.
            if sur_defi && maintenant - o.created_at < chrono::Duration::days(28) {
                sqlx::query("UPDATE governance.ideaforces_sponsor SET vote_fin = $2 WHERE id = $1 AND etat = 'promis'")
                    .bind(o.id)
                    .bind(maintenant + chrono::Duration::days(i64::from(JOURS_VOTE)))
                    .execute(pool)
                    .await?;
                continue;
            }
            let close = sqlx::query("UPDATE governance.ideaforces_sponsor SET etat = 'sans_gagnant' WHERE id = $1 AND etat = 'promis'")
                .bind(o.id)
                .execute(pool)
                .await?;
            if close.rows_affected() == 1 {
                notification::creer_notification(
                    pool,
                    o.membre_id,
                    "ideaforces.sans_gagnant",
                    &format!("Personne n’a gagné votre récompense « {} ». Vous n’avez rien à remettre.", o.lot),
                    Some(&format!("{PAGE}/recompenses")),
                )
                .await;
            }
            continue;
        };
        let pose = sqlx::query(
            "UPDATE governance.ideaforces_sponsor
                SET gagnant_id = $2, idee_id = $3, echeance = $4::timestamptz + make_interval(days => $5)
              WHERE id = $1 AND etat = 'promis' AND echeance IS NULL",
        )
        .bind(o.id)
        .bind(gagnant)
        .bind(idee)
        .bind(maintenant)
        .bind(JOURS_REMISE)
        .execute(pool)
        .await?;
        if pose.rows_affected() == 1 {
            notification::creer_notification_de(
                pool,
                gagnant,
                o.membre_id,
                "ideaforces.recompense_gagnee",
                &format!("Vous gagnez « {} », offert par {}. Confirmez quand vous l’aurez reçu.", o.lot, o.sponsor),
                Some(&format!("{PAGE}/recompenses")),
            )
            .await;
            notification::creer_notification_de(
                pool,
                o.membre_id,
                gagnant,
                "ideaforces.gagnant_designe",
                &format!("Le gagnant de « {} » est connu. Écrivez-lui et remettez-la sous {JOURS_REMISE} jours.", o.lot),
                Some(&format!("/profil/{gagnant}")),
            )
            .await;
        }
    }
    Ok(())
}

async fn retirer_offres(pool: &PgPool, maintenant: DateTime<Utc>) -> Result<(), sqlx::Error> {
    let retirees: Vec<(Uuid, String)> = sqlx::query_as(
        "UPDATE governance.ideaforces_sponsor SET etat = 'retire'
          WHERE etat = 'promis' AND echeance <= $1 RETURNING membre_id, lot",
    )
    .bind(maintenant)
    .fetch_all(pool)
    .await?;
    for (membre, lot) in retirees {
        notification::creer_notification(
            pool,
            membre,
            "ideaforces.recompense_retiree",
            &format!("Le gagnant n’a pas confirmé avoir reçu « {lot} ». L’annonce est retirée et vous ne pouvez plus en proposer."),
            Some(&format!("{PAGE}/recompenses")),
        )
        .await;
    }
    Ok(())
}

/// Un relevé par mois. Rend vrai s'il vient d'être fait.
pub async fn relever_barometre(pool: &PgPool, maintenant: DateTime<Utc>) -> Result<bool, sqlx::Error> {
    let mois = premier_du_mois(maintenant.date_naive());
    let mut tx = pool.begin().await?;
    let nouveau = sqlx::query("INSERT INTO governance.ideaforces_barometre_mois (mois) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(mois)
        .execute(&mut *tx)
        .await?
        .rows_affected()
        == 1;
    if nouveau {
        sqlx::query(
            "INSERT INTO governance.ideaforces_barometre_point (mois, question, region, pays, notes)
             SELECT $1, question, region, pays,
                    ARRAY[COUNT(*) FILTER (WHERE note = 1), COUNT(*) FILTER (WHERE note = 2), COUNT(*) FILTER (WHERE note = 3),
                          COUNT(*) FILTER (WHERE note = 4), COUNT(*) FILTER (WHERE note = 5)]::INT[]
               FROM governance.ideaforces_barometre GROUP BY question, region, pays",
        )
        .bind(mois)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(nouveau)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listes_completes() {
        assert_eq!(LISTES.pays.len(), 54);
        assert!(LISTES.defis.iter().all(|d| LISTES.theme(&d.theme).is_some()));
        assert!(LISTES.pays.iter().all(|p| (0..5).contains(&p.region)));
        assert!(LISTES.territoire_connu("Toute l’Afrique") && LISTES.territoire_connu("Haïti") && !LISTES.territoire_connu("Atlantide"));
        assert_eq!(LISTES.nom_pays(Some("CD"), Some("République Démocratique du Congo")), "RD Congo");
        for t in &LISTES.themes {
            assert!(LISTES.theme(theme_de_categorie(categorie_de_theme(&t.id))).is_some());
        }
    }

    #[test]
    fn coordonnees_reconnues() {
        for t in ["Appelez le +221 77 123 45 67", "77.123.45.67.8", "ecrire a awa@exemple.sn svp", "12345678"] {
            assert!(coordonnees(t), "{t}");
        }
        for t in ["En 2024, 300 écoles", "Le budget 2024 - 2025 baisse", "@awa", "awa@ici", "50 000 F par an", "de 10 à 20 %"] {
            assert!(!coordonnees(t), "{t}");
        }
    }

    #[test]
    fn domaines_officiels() {
        for d in ["ville.gouv.sn", "gouv.sn", "treasury.gov.gh", "lands.go.ke", "ville.gouv.qc.ca", "who.int", "au.africanunion.org", "state.gov"] {
            assert!(domaine_officiel(d), "{d}");
        }
        for d in ["gmail.com", "gouv-sn.com", "fauxgouv.sn", "gouv.sn.com", "go.com", "notun.org", "", "gov"] {
            assert!(!domaine_officiel(d), "{d}");
        }
        assert_eq!(doute_institution("Mairie de Thiès", "thies.gouv.sn"), "");
        assert!(!doute_institution("Mairie de Dakar", "thies.gouv.sn").is_empty());
        assert!(!doute_institution("Mairie de Thiès", "thies.sn").is_empty());
    }

    #[test]
    fn seuils_et_periodes() {
        assert_eq!((seuil_signalements(0), seuil_signalements(60), seuil_signalements(61), seuil_signalements(300)), (3, 3, 4, 15));
        let j = |a, m, d| NaiveDate::from_ymd_opt(a, m, d).unwrap();
        assert_eq!(periode("concours", j(2026, 12, 25)), (j(2026, 12, 21), j(2026, 12, 27)));
        assert_eq!(periode("consultation", j(2026, 12, 25)), (j(2026, 12, 1), j(2026, 12, 31)));
        assert_eq!(periode("consultation", j(2028, 2, 29)), (j(2028, 2, 1), j(2028, 2, 29)));
    }
}
