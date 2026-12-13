//! Back-office du Tour d'Afrique (feature 020).
//! - `GET /api/admin/jeu/tour/couverture` : épreuves servables par pays et par
//!   type, statut « prêt » ou « bientôt ». Dit où saisir ou dériver en priorité.

use actix_web::{web, HttpResponse};
use sqlx::PgPool;

use crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2;
use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::jeu_tour::{Couverture, CouverturePays, ParType, ResumeCouverture};
use crate::services::jeu::SERVABLE_SQL;
use crate::services::jeu_tour::SEUIL_PRET;
use crate::{verifier_permission, ApiResponse};

pub async fn couverture(admin: AdminUtilisateur, pool: web::Data<PgPool>) -> Result<HttpResponse, ApiErreur> {
    verifier_permission!(admin, "jeu", "gerer");

    let codes: Vec<String> = PAYS_AFRICAINS_ISO2.iter().map(|c| c.to_string()).collect();
    // Même définition que le plateau : servables rattachées au pays (`e.pays_id`).
    let lignes: Vec<(Option<String>, String, i64, i64, i64, i64)> = sqlx::query_as(&format!(
        "SELECT LOWER(p.code_iso2), p.nom,
                COUNT(s.id) FILTER (WHERE s.type_reponse = 'choix'),
                COUNT(s.id) FILTER (WHERE s.type_reponse = 'carte'),
                COUNT(s.id) FILTER (WHERE s.type_reponse = 'ordre'),
                COUNT(s.id) FILTER (WHERE s.type_reponse = 'paires')
           FROM shared.pays p
           LEFT JOIN (SELECT e.id, e.pays_id, e.type_reponse {SERVABLE_SQL}) s ON s.pays_id = p.id
          WHERE LOWER(p.code_iso2) = ANY($1)
          GROUP BY p.id, p.code_iso2, p.nom
          ORDER BY p.nom"
    ))
    .bind(&codes)
    .fetch_all(pool.get_ref())
    .await?;

    let pays: Vec<CouverturePays> = lignes
        .into_iter()
        .map(|(iso, nom, choix, carte, ordre, paires)| {
            let total = choix + carte + ordre + paires;
            CouverturePays {
                iso: iso.unwrap_or_default(),
                nom,
                total,
                par_type: ParType { choix, carte, ordre, paires },
                statut: if total >= SEUIL_PRET { "pret" } else { "bientot" },
            }
        })
        .collect();
    let prets = pays.iter().filter(|p| p.statut == "pret").count() as i64;
    let resume = ResumeCouverture { prets, bientot: pays.len() as i64 - prets };

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(Couverture { seuil: SEUIL_PRET, pays, resume }),
        error: None,
    }))
}
