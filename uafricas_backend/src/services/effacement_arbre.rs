// ════════════════════════════════════════════════════════════════════════════
// Service : effacement réel dans l'arbre généalogique
// ════════════════════════════════════════════════════════════════════════════
//
// La page promet « tout effacer » : ici, les lignes quittent la base et les
// photos quittent le disque. Une personne encore rattachée à l'arbre d'un autre
// membre reste chez lui ; seul le rattachement effacé disparaît.
//
// Le journal d'audit garde l'action et sa date, sans les noms. Les documents du
// coffre familial restent dans le coffre, détachés de la personne.

use sqlx::PgConnection;
use uuid::Uuid;

const PREFIXE_PHOTO: &str = "/uploads/personnes/";

/// Efface des rattachements et ce qui en dépend. Renvoie les adresses des photos
/// à retirer du disque, UNE FOIS la transaction validée (`retirer_photos`).
pub async fn effacer_rattachements(conn: &mut PgConnection, rattachements: &[Uuid]) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query(
        "DELETE FROM arbre_genealogique.demandes_contact WHERE suggestion_id IN
            (SELECT id FROM arbre_genealogique.suggestions_correspondance
             WHERE rattachement_a_id = ANY($1) OR rattachement_b_id = ANY($1))",
    )
    .bind(rattachements)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM arbre_genealogique.suggestions_correspondance
         WHERE rattachement_a_id = ANY($1) OR rattachement_b_id = ANY($1)",
    )
    .bind(rattachements)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM arbre_genealogique.doublons_ignores di USING arbre_genealogique.rattachements r
         WHERE r.id = ANY($1) AND di.arbre_id = r.arbre_id AND r.personne_id IN (di.personne_a_id, di.personne_b_id)",
    )
    .bind(rattachements)
    .execute(&mut *conn)
    .await?;

    // Les liens familiaux partent avec leur rattachement (ON DELETE CASCADE).
    let personnes: Vec<Uuid> = sqlx::query_scalar(
        "DELETE FROM arbre_genealogique.rattachements WHERE id = ANY($1) RETURNING personne_id",
    )
    .bind(rattachements)
    .fetch_all(&mut *conn)
    .await?;

    let effacees: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "DELETE FROM arbre_genealogique.personnes p
         WHERE p.id = ANY($1)
           AND NOT EXISTS (SELECT 1 FROM arbre_genealogique.rattachements r WHERE r.personne_id = p.id)
         RETURNING p.id, p.photo_url",
    )
    .bind(&personnes)
    .fetch_all(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE shared.audit_log SET ancien_etat = NULL, nouvel_etat = NULL
         WHERE schema_name = 'arbre_genealogique' AND table_name = 'personnes' AND record_id = ANY($1)",
    )
    .bind(effacees.iter().map(|(id, _)| *id).collect::<Vec<Uuid>>())
    .execute(&mut *conn)
    .await?;

    Ok(effacees.into_iter().filter_map(|(_, photo)| photo).collect())
}

/// Nom du fichier d'une photo de l'arbre, ou `None` si l'adresse désigne autre chose.
pub fn fichier_photo(photo_url: &str) -> Option<&str> {
    let nom = photo_url.split('?').next()?.strip_prefix(PREFIXE_PHOTO)?;
    (!nom.is_empty() && !nom.starts_with('.') && !nom.contains(['/', '\\'])).then_some(nom)
}

/// Retire les photos du disque. Un fichier déjà absent n'est pas une erreur.
pub fn retirer_photos(upload_dir: &str, photos: &[String]) {
    for nom in photos.iter().filter_map(|p| fichier_photo(p)) {
        let chemin = format!("{upload_dir}/personnes/{nom}");
        if let Err(e) = std::fs::remove_file(&chemin) {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::error!("Photo de l'arbre non effacée ({chemin}) : {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fichier_photo;

    #[test]
    fn seules_les_photos_de_l_arbre_sont_designees() {
        assert_eq!(fichier_photo("/uploads/personnes/a.jpg?j=x"), Some("a.jpg"));
        for refusee in ["/uploads/avatars/a.jpg", "/uploads/personnes/", "/uploads/personnes/../a", "/uploads/personnes/..", "/uploads/personnes/..\\a"] {
            assert_eq!(fichier_photo(refusee), None, "{refusee}");
        }
    }
}
