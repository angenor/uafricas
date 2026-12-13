//! Décors du Tour d'Afrique en voyage (feature 025).
//!
//! Lecture du décor **publié** d'un pays, avec ses replis (data-model) :
//! photo → drapeau, son → silence, salut → « Bienvenue ! », habitants
//! manquants → habitant générique, souvenirs → aucun. Un décor en brouillon
//! est servi comme absent.
//!
//! Anti-fuite (research R1) : l'arrivée ne porte ni souvenirs ni langue du
//! salut ; ils sont lus par le bilan d'étape et le carnet.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::jeu_tour_decor::{
    DecorArrivee, DecorRow, Habitant, HabitantRang, MediaCredite, PhotoDecor, SalutDecor, Souvenir,
};

/// Habitants d'un décor : trois, qui se relaient.
pub const HABITANTS_PAR_DECOR: i16 = 3;

/// Rang de l'habitant qui pose l'épreuve de rang `r` (1 à 5) : 1, 2, 3, 1, 2.
pub fn habitant_du_rang(r: i16) -> i16 {
    ((r.max(1) - 1) % HABITANTS_PAR_DECOR) + 1
}

/// Souvenirs gagnés par une partie qui fait passer la meilleure note de
/// `avant` à `apres` étoiles : le rang k est gagné avec k étoiles.
pub fn souvenirs_gagnes(souvenirs: &[Souvenir], avant: i16, apres: i16) -> Vec<Souvenir> {
    souvenirs.iter().filter(|s| s.rang > avant && s.rang <= apres).cloned().collect()
}

/// Le décor publié et non supprimé du pays, s'il existe.
pub async fn decor_publie(conn: &mut PgConnection, pays_id: Uuid) -> Result<Option<DecorRow>, sqlx::Error> {
    sqlx::query_as::<_, DecorRow>(
        "SELECT id, pays_id, photo_url, photo_alternative, photo_credit, photo_source_url,
                site_touristique_id, son_url, son_credit, son_source_url,
                salut, salut_traduction, salut_langue, etat
           FROM jeu.decor_pays
          WHERE pays_id = $1 AND deleted_at IS NULL AND etat = 'publie'",
    )
    .bind(pays_id)
    .fetch_optional(conn)
    .await
}

/// Site touristique montré par la photo du décor publié : ses épreuves sont
/// écartées des étapes de ce pays (FR-013b).
pub async fn site_du_decor(conn: &mut PgConnection, pays_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    Ok(decor_publie(conn, pays_id).await?.and_then(|d| d.site_touristique_id))
}

/// Souvenirs du décor publié du pays, par rang.
pub async fn souvenirs_publies(conn: &mut PgConnection, pays_id: Uuid) -> Result<Vec<Souvenir>, sqlx::Error> {
    sqlx::query_as::<_, Souvenir>(
        "SELECT s.rang, s.nom, s.image_url, s.alternative, s.credit, s.source_url
           FROM jeu.decor_souvenir s
           JOIN jeu.decor_pays d ON d.id = s.decor_id
          WHERE d.pays_id = $1 AND d.deleted_at IS NULL AND d.etat = 'publie'
          ORDER BY s.rang",
    )
    .bind(pays_id)
    .fetch_all(conn)
    .await
}

/// Les trois habitants du décor, le générique comblant les rangs vides.
async fn habitants(conn: &mut PgConnection, decor_id: Option<Uuid>) -> Result<Vec<HabitantRang>, sqlx::Error> {
    let choisis: Vec<(i16, Uuid, String, String, String, String, Option<String>)> = match decor_id {
        Some(id) => {
            sqlx::query_as(
                "SELECT dh.rang, h.id, h.nom, h.illustration_url, h.alternative, h.credit, h.source_url
                   FROM jeu.decor_habitant dh
                   JOIN jeu.habitant h ON h.id = dh.habitant_id AND h.deleted_at IS NULL
                  WHERE dh.decor_id = $1
                  ORDER BY dh.rang",
            )
            .bind(id)
            .fetch_all(&mut *conn)
            .await?
        }
        None => Vec::new(),
    };
    let generique: Option<Habitant> = sqlx::query_as(
        "SELECT id, nom, illustration_url, alternative, credit, source_url
           FROM jeu.habitant WHERE generique AND deleted_at IS NULL",
    )
    .fetch_optional(&mut *conn)
    .await?;

    let mut liste = Vec::new();
    for rang in 1..=HABITANTS_PAR_DECOR {
        let habitant = choisis
            .iter()
            .find(|c| c.0 == rang)
            .map(|c| Habitant {
                id: c.1,
                nom: c.2.clone(),
                illustration_url: c.3.clone(),
                alternative: c.4.clone(),
                credit: c.5.clone(),
                source_url: c.6.clone(),
            })
            .or_else(|| generique.clone());
        if let Some(habitant) = habitant {
            liste.push(HabitantRang { rang, habitant });
        }
    }
    Ok(liste)
}

/// L'arrivée dans un pays, replis appliqués. `iso` en minuscules.
pub async fn arrivee(
    conn: &mut PgConnection,
    pays_id: Uuid,
    iso: &str,
    nom: &str,
) -> Result<DecorArrivee, sqlx::Error> {
    let decor = decor_publie(&mut *conn, pays_id).await?;
    let souvenirs_a_gagner: i64 = match &decor {
        Some(d) => sqlx::query_scalar("SELECT COUNT(*) FROM jeu.decor_souvenir WHERE decor_id = $1")
            .bind(d.id)
            .fetch_one(&mut *conn)
            .await?,
        None => 0,
    };
    let habitants = habitants(&mut *conn, decor.as_ref().map(|d| d.id)).await?;

    let photo = decor.as_ref().and_then(|d| {
        Some(PhotoDecor {
            url: d.photo_url.clone()?,
            alternative: d.photo_alternative.clone()?,
            credit: d.photo_credit.clone()?,
            source_url: d.photo_source_url.clone(),
        })
    });
    let son = decor.as_ref().and_then(|d| {
        Some(MediaCredite { url: d.son_url.clone()?, credit: d.son_credit.clone()?, source_url: d.son_source_url.clone() })
    });
    let salut = decor
        .as_ref()
        .and_then(|d| Some(SalutDecor { texte: d.salut.clone()?, traduction: Some(d.salut_traduction.clone()?) }))
        .unwrap_or(SalutDecor { texte: "Bienvenue !".into(), traduction: None });

    Ok(DecorArrivee {
        iso: iso.to_string(),
        nom: nom.to_string(),
        photo,
        drapeau_url: format!("/medias-jeu/drapeaux/{iso}.svg"),
        son,
        salut,
        habitants,
        souvenirs_a_gagner,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn souvenir(rang: i16) -> Souvenir {
        Souvenir {
            rang,
            nom: format!("souvenir {rang}"),
            image_url: String::new(),
            alternative: String::new(),
            credit: String::new(),
            source_url: None,
        }
    }

    #[test]
    fn les_habitants_se_relaient() {
        let rangs: Vec<i16> = (1..=5).map(habitant_du_rang).collect();
        assert_eq!(rangs, vec![1, 2, 3, 1, 2]);
    }

    #[test]
    fn une_etoile_vaut_un_souvenir() {
        let s = [souvenir(1), souvenir(2), souvenir(3)];
        assert_eq!(souvenirs_gagnes(&s, 0, 2).iter().map(|x| x.rang).collect::<Vec<_>>(), vec![1, 2]);
        // Améliorer de 2 à 3 étoiles n'offre que le 3ᵉ.
        assert_eq!(souvenirs_gagnes(&s, 2, 3).iter().map(|x| x.rang).collect::<Vec<_>>(), vec![3]);
        // Rejouer sans faire mieux n'offre rien.
        assert!(souvenirs_gagnes(&s, 3, 3).is_empty());
        assert!(souvenirs_gagnes(&s, 2, 1).is_empty());
        // Un décor à un seul souvenir.
        assert_eq!(souvenirs_gagnes(&s[..1], 0, 3).len(), 1);
    }
}
