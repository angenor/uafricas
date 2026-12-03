//! Fresque d'Afrique (feature 019, US4) : une carte du continent en pixels,
//! peinte par la communauté pendant quelques jours.
//!
//! Deux tables : `pixel_fresque`, l'état courant d'une case, et
//! `pose_fresque`, le journal de chaque pose. Le journal sert le délai entre
//! deux poses, le rattrapage des spectateurs (`id > curseur`) et l'audit. Un
//! effacement par l'administration est une pose « vide » journalisée : les
//! spectateurs le rattrapent comme une autre.

use chrono::{DateTime, Duration, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_evenement::*;
use crate::services::{engagement, jeu as moteur};

/// Au-delà, un spectateur en retard recharge l'image entière.
pub const RATTRAPAGE_MAX: i64 = 5000;
const CHIFFRES: &[u8; 16] = b"0123456789abcdef";

pub fn fin(f: &FresqueRow) -> DateTime<Utc> {
    f.debut_at + Duration::hours(i64::from(f.duree_heures))
}

pub fn phase(f: &FresqueRow, maintenant: DateTime<Utc>) -> &'static str {
    if f.etat == "annulee" {
        "annulee"
    } else if maintenant < f.debut_at {
        "a_venir"
    } else if maintenant >= fin(f) {
        "terminee"
    } else {
        "ouverte"
    }
}

pub async fn charger(conn: &mut PgConnection, id: Uuid, publiee_seulement: bool) -> Result<Option<FresqueRow>, sqlx::Error> {
    sqlx::query_as::<_, FresqueRow>(&format!(
        "SELECT {COLONNES_FRESQUE} FROM jeu.fresque
          WHERE id = $1 AND deleted_at IS NULL{}",
        if publiee_seulement { " AND etat IN ('publiee', 'annulee')" } else { "" }
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

async fn masque(conn: &mut PgConnection, id: Uuid) -> Result<Vec<u8>, sqlx::Error> {
    sqlx::query_scalar("SELECT masque FROM jeu.fresque WHERE id = $1").bind(id).fetch_one(conn).await
}

async fn participants(conn: &mut PgConnection, id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COUNT(DISTINCT auteur_id) FROM jeu.pose_fresque WHERE fresque_id = $1 AND NOT effacement",
    )
    .bind(id)
    .fetch_one(conn)
    .await
}

/// Le membre peut-il poser ? Spectateur si son compte est né après l'ouverture.
async fn moi(conn: &mut PgConnection, f: &FresqueRow, uid: Uuid) -> Result<MoiFresque, sqlx::Error> {
    let (cree, actif): (DateTime<Utc>, bool) = sqlx::query_as(
        "SELECT created_at, etat::text = 'actif' AND deleted_at IS NULL FROM iam.utilisateur WHERE id = $1",
    )
    .bind(uid)
    .fetch_one(&mut *conn)
    .await?;
    let (derniere, poses): (Option<DateTime<Utc>>, i64) = sqlx::query_as(
        "SELECT MAX(pose_at), COUNT(*) FROM jeu.pose_fresque WHERE fresque_id = $1 AND auteur_id = $2 AND NOT effacement",
    )
    .bind(f.id)
    .bind(uid)
    .fetch_one(&mut *conn)
    .await?;
    let spectateur = cree >= f.debut_at;
    let prochaine = derniere.map(|d| d + Duration::seconds(i64::from(f.delai_pose_s))).filter(|p| *p > Utc::now());
    Ok(MoiFresque {
        peut_poser: actif && !spectateur && phase(f, Utc::now()) == "ouverte",
        spectateur,
        prochaine_pose_at: prochaine,
        poses,
    })
}

/// La fresque entière : image, silhouette, curseur du journal.
pub async fn complete(pool: &PgPool, id: Uuid, lecteur: Option<Uuid>) -> Result<FresqueComplete, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let f = charger(&mut conn, id, true).await?.ok_or_else(|| ApiErreur::NonTrouve("Fresque introuvable".into()))?;
    let (w, h) = (f.largeur as usize, f.hauteur as usize);
    let mut image = vec![b'.'; w * h];
    // Le curseur est lu AVANT les pixels : une pose arrivée entre les deux sera
    // relue au rattrapage, jamais perdue.
    let curseur: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(id), 0) FROM jeu.pose_fresque WHERE fresque_id = $1")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    let pixels: Vec<(i16, i16, i16)> = sqlx::query_as("SELECT x, y, couleur FROM jeu.pixel_fresque WHERE fresque_id = $1")
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    for (x, y, c) in pixels {
        let i = y as usize * w + x as usize;
        if i < image.len() {
            image[i] = CHIFFRES[(c & 15) as usize];
        }
    }
    let masque: String = masque(&mut conn, id).await?.iter().map(|b| if *b == 1 { '1' } else { '0' }).collect();
    let moi = match lecteur {
        Some(uid) => Some(moi(&mut conn, &f, uid).await?),
        None => None,
    };
    let maintenant = Utc::now();
    Ok(FresqueComplete {
        phase: phase(&f, maintenant),
        fin_at: fin(&f),
        serveur_maintenant: maintenant,
        image: String::from_utf8(image).unwrap_or_default(),
        masque,
        curseur,
        participants: participants(&mut conn, id).await?,
        moi,
        fresque: f,
    })
}

/// Les poses arrivées depuis `depuis`, dans l'ordre du journal.
pub async fn rattraper(pool: &PgPool, id: Uuid, depuis: i64) -> Result<RattrapageFresque, ApiErreur> {
    let mut conn = pool.acquire().await?;
    let f = charger(&mut conn, id, true).await?.ok_or_else(|| ApiErreur::NonTrouve("Fresque introuvable".into()))?;
    let poses = sqlx::query_as::<_, PoseFresque>(
        "SELECT id, x, y, couleur FROM jeu.pose_fresque WHERE fresque_id = $1 AND id > $2 ORDER BY id LIMIT $3",
    )
    .bind(id)
    .bind(depuis)
    .bind(RATTRAPAGE_MAX)
    .fetch_all(&mut *conn)
    .await?;
    let recharger = poses.len() as i64 >= RATTRAPAGE_MAX;
    let curseur = poses.last().map_or(depuis, |p| p.id);
    Ok(RattrapageFresque {
        phase: phase(&f, Utc::now()),
        serveur_maintenant: Utc::now(),
        poses: if recharger { Vec::new() } else { poses },
        curseur,
        recharger,
        participants: participants(&mut conn, id).await?,
    })
}

/// Pose un pixel : fresque ouverte, case dans la silhouette, compte né avant
/// l'ouverture, délai respecté. Le verrou consultatif par (fresque, membre) fait
/// qu'un double clic ne passe pas deux fois le contrôle du délai.
pub async fn poser(pool: &PgPool, uid: Uuid, id: Uuid, x: i16, y: i16, couleur: i16) -> Result<PoseAcceptee, ApiErreur> {
    if !(0..=15).contains(&couleur) {
        return Err(ApiErreur::Validation("Couleur inconnue".into()));
    }
    let mut tx = pool.begin().await?;
    let f = charger(&mut tx, id, true).await?.ok_or_else(|| ApiErreur::NonTrouve("Fresque introuvable".into()))?;
    if phase(&f, Utc::now()) != "ouverte" {
        return Err(ApiErreur::Conflit("La fresque n'est pas ouverte".into()));
    }
    if x < 0 || y < 0 || x >= f.largeur || y >= f.hauteur {
        return Err(ApiErreur::Validation("Hors de la fresque".into()));
    }
    let dedans: bool = sqlx::query_scalar("SELECT get_byte(masque, $2) = 1 FROM jeu.fresque WHERE id = $1")
        .bind(id)
        .bind(i32::from(y) * i32::from(f.largeur) + i32::from(x))
        .fetch_one(&mut *tx)
        .await?;
    if !dedans {
        return Err(ApiErreur::Validation("On ne peint qu'à l'intérieur du continent".into()));
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text || $2::text, 19))")
        .bind(id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    let m = moi(&mut tx, &f, uid).await?;
    if m.spectateur {
        return Err(ApiErreur::AccesInterdit("Votre compte a été créé après l'ouverture : vous pouvez regarder la fresque".into()));
    }
    if !m.peut_poser {
        return Err(ApiErreur::AccesInterdit("Votre compte ne peut pas peindre la fresque".into()));
    }
    if let Some(p) = m.prochaine_pose_at {
        return Err(ApiErreur::LimiteAtteinte(format!(
            "Prochain pixel dans {} s",
            (p - Utc::now()).num_seconds().max(1)
        )));
    }
    sqlx::query("INSERT INTO jeu.pose_fresque (fresque_id, x, y, couleur, auteur_id) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(x)
        .bind(y)
        .bind(couleur)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO jeu.pixel_fresque (fresque_id, x, y, couleur, auteur_id) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (fresque_id, x, y) DO UPDATE SET couleur = EXCLUDED.couleur, auteur_id = EXCLUDED.auteur_id, pose_at = NOW()",
    )
    .bind(id)
    .bind(x)
    .bind(y)
    .bind(couleur)
    .bind(uid)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    if m.poses == 0 {
        engagement::attribuer(pool, uid, "jeu_fresque_pixel", Some("fresque"), Some(id), &format!("fresque:{id}:{uid}")).await;
    }
    moteur::noter_activite(pool, uid).await;
    Ok(PoseAcceptee { prochaine_pose_at: Utc::now() + Duration::seconds(i64::from(f.delai_pose_s)) })
}

/// Efface une zone : chaque case peinte devient vide, par une pose journalisée.
pub async fn effacer(pool: &PgPool, admin: Uuid, id: Uuid, zone: &EffacementRequest) -> Result<i64, ApiErreur> {
    let mut tx = pool.begin().await?;
    charger(&mut tx, id, false).await?.ok_or_else(|| ApiErreur::NonTrouve("Fresque introuvable".into()))?;
    let (x1, y1) = (zone.x, zone.y);
    let (x2, y2) = (zone.x.saturating_add(zone.largeur), zone.y.saturating_add(zone.hauteur));
    let effacees: Vec<(i16, i16)> = sqlx::query_as(
        "DELETE FROM jeu.pixel_fresque WHERE fresque_id = $1 AND x >= $2 AND x < $3 AND y >= $4 AND y < $5
         RETURNING x, y",
    )
    .bind(id)
    .bind(x1)
    .bind(x2)
    .bind(y1)
    .bind(y2)
    .fetch_all(&mut *tx)
    .await?;
    for (x, y) in &effacees {
        sqlx::query("INSERT INTO jeu.pose_fresque (fresque_id, x, y, couleur, auteur_id, effacement) VALUES ($1, $2, $3, NULL, $4, TRUE)")
            .bind(id)
            .bind(x)
            .bind(y)
            .bind(admin)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(effacees.len() as i64)
}

/// La carte du fil : une fresque ouverte, ou qui s'ouvre dans les 24 h.
pub async fn carte(pool: &PgPool) -> Result<Option<CarteFresque>, sqlx::Error> {
    let f = sqlx::query_as::<_, FresqueRow>(&format!(
        "SELECT {COLONNES_FRESQUE} FROM jeu.fresque
          WHERE deleted_at IS NULL AND etat = 'publiee'
            AND debut_at < NOW() + INTERVAL '24 hours'
            AND debut_at + make_interval(hours => duree_heures) > NOW()
          ORDER BY debut_at LIMIT 1"
    ))
    .fetch_optional(pool)
    .await?;
    let Some(f) = f else { return Ok(None) };
    let mut conn = pool.acquire().await?;
    Ok(Some(CarteFresque {
        phase: phase(&f, Utc::now()),
        fin_at: fin(&f),
        participants: participants(&mut conn, f.id).await?,
        fresque: f,
    }))
}

/// Fresques publiées : à venir, ouvertes et passées (consultables sans limite).
pub async fn lister(pool: &PgPool) -> Result<Vec<FresqueRow>, sqlx::Error> {
    sqlx::query_as::<_, FresqueRow>(&format!(
        "SELECT {COLONNES_FRESQUE} FROM jeu.fresque
          WHERE deleted_at IS NULL AND etat = 'publiee' ORDER BY debut_at DESC LIMIT 20"
    ))
    .fetch_all(pool)
    .await
}

/// Contrôle une silhouette reçue : `largeur × hauteur` lettres `0`/`1`, au moins
/// une case peignable.
pub fn decoder_masque(texte: &str, largeur: i16, hauteur: i16) -> Result<Vec<u8>, ApiErreur> {
    let attendu = largeur as usize * hauteur as usize;
    let octets: Vec<u8> = texte
        .bytes()
        .map(|b| match b {
            b'0' => Ok(0u8),
            b'1' => Ok(1u8),
            _ => Err(ApiErreur::Validation("Silhouette : des 0 et des 1 seulement".into())),
        })
        .collect::<Result<_, _>>()?;
    if octets.len() != attendu {
        return Err(ApiErreur::Validation(format!("Silhouette : {attendu} cases attendues, {} reçues", octets.len())));
    }
    if !octets.contains(&1) {
        return Err(ApiErreur::Validation("Silhouette vide".into()));
    }
    Ok(octets)
}
