//! Relecture culturelle des contes (feature 027, research R8).
//!
//! Une approbation porte sur un TEXTE : elle mémorise l'empreinte calculée par
//! `jeu.empreinte_conte`. Un conte n'est servi que si la dernière approbation
//! porte toujours l'empreinte courante (`jeu.conte_servable`). Une écriture
//! qui oublierait de renvoyer le conte en relecture ne peut donc jamais
//! publier un texte non relu.
//!
//! Les transitions (soumettre, approuver, renvoyer, publier, retirer) vivent
//! ici, partagées par le back-office et la file de relecture :
//!
//!   brouillon ─soumettre→ en_relecture ─approuver→ approuve ─publier→ publie
//!       ↑                     │                        │            │
//!       └──renvoyer (motif)───┘      modification du contenu ←──────┘
//!                                     (→ en_relecture)
//!   approuve | publie ─retirer (motif)→ retire

use sqlx::PgConnection;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::admin::jeu_conte::{ManqueSoumission, LICENCES};
use crate::models::jeu_conte::{ConteRow, RelecturePublique, CONTE_COLONNES};
use crate::services::jeu_conte::{serie_quiz, QUIZ_MIN};

/// `true` en local seulement : un auteur peut alors relire ses propres contes.
pub fn auto_relecture_permise() -> bool {
    std::env::var("CONTE_AUTO_RELECTURE").map(|v| v == "true").unwrap_or(false)
}

pub async fn conte_servable(conn: &mut PgConnection, conte_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT jeu.conte_servable($1)").bind(conte_id).fetch_one(conn).await
}

/// Le conte, s'il est servable ; 404 sinon (un conte en relecture ou retiré
/// n'existe pas pour un membre).
pub async fn exiger_servable(conn: &mut PgConnection, conte_id: Uuid) -> Result<ConteRow, ApiErreur> {
    sqlx::query_as::<_, ConteRow>(&format!(
        "SELECT {CONTE_COLONNES} FROM jeu.conte c WHERE c.id = $1 AND jeu.conte_servable(c.id)"
    ))
    .bind(conte_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))
}

/// La dernière approbation du conte : relecteur, qualité, date.
pub async fn derniere_approbation(
    conn: &mut PgConnection,
    conte_id: Uuid,
) -> Result<Option<RelecturePublique>, sqlx::Error> {
    let ligne: Option<(String, String, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT relecteur_nom, qualite, created_at FROM jeu.relecture_conte
          WHERE conte_id = $1 AND decision = 'approuve'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(conte_id)
    .fetch_optional(conn)
    .await?;
    Ok(ligne.map(|(relecteur, qualite, date)| RelecturePublique { relecteur, qualite, date }))
}

// ─── Transitions (US3) ───────────────────────────────────────────────────────

/// État courant du conte, verrouillé pour la durée de la transaction.
pub async fn etat_verrouille(conn: &mut PgConnection, conte_id: Uuid) -> Result<(String, Option<Uuid>), ApiErreur> {
    sqlx::query_as::<_, (String, Option<Uuid>)>(
        "SELECT etat, cree_par FROM jeu.conte WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(conte_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))
}

/// Une écriture de CONTENU est refusée pendant la relecture (le relecteur doit
/// lire ce qu'il approuve) et sur un conte retiré. Sur un conte approuvé ou
/// publié, elle le renvoie en relecture (FR-038) : il n'est plus servi aux
/// nouveaux lecteurs jusqu'à la nouvelle approbation.
pub async fn avant_ecriture_contenu(conn: &mut PgConnection, conte_id: Uuid) -> Result<(), ApiErreur> {
    let (etat, _) = etat_verrouille(&mut *conn, conte_id).await?;
    match etat.as_str() {
        "en_relecture" => Err(ApiErreur::Conflit(
            "Ce conte est en relecture : attendez la décision du relecteur avant de le modifier".into(),
        )),
        "retire" => Err(ApiErreur::Conflit("Ce conte est retiré : il ne se modifie plus".into())),
        "approuve" | "publie" => {
            sqlx::query("UPDATE jeu.conte SET etat = 'en_relecture', updated_at = NOW() WHERE id = $1")
                .bind(conte_id)
                .execute(&mut *conn)
                .await?;
            Ok(())
        }
        _ => {
            sqlx::query("UPDATE jeu.conte SET updated_at = NOW() WHERE id = $1")
                .bind(conte_id)
                .execute(&mut *conn)
                .await?;
            Ok(())
        }
    }
}

fn vide(v: &Option<String>) -> bool {
    v.as_deref().map(str::trim).unwrap_or("").is_empty()
}

/// Tout ce qui manque pour soumettre le conte à la relecture (FR-002, FR-003,
/// FR-008, FR-013). Vide : le conte peut partir en relecture.
pub async fn manques_soumission(conn: &mut PgConnection, conte_id: Uuid) -> Result<Vec<ManqueSoumission>, ApiErreur> {
    #[derive(sqlx::FromRow)]
    struct Provenance {
        titre: String,
        couverture_url: Option<String>,
        morale: Option<String>,
        morales_leurres: Vec<String>,
        proverbe_id: Option<Uuid>,
        peuple: Option<String>,
        langue: Option<String>,
        region: Option<String>,
        type_source: Option<String>,
        references_sources: Option<String>,
        auteur_reecriture: Option<String>,
        conteur: Option<String>,
        collecteur: Option<String>,
        date_collecte: Option<chrono::NaiveDate>,
        consentement_atteste: bool,
        licence_texte: Option<String>,
        contexte_recit: Option<String>,
    }
    let c = sqlx::query_as::<_, Provenance>(
        "SELECT titre, couverture_url, morale, morales_leurres, proverbe_id, peuple, langue, region,
                type_source, references_sources, auteur_reecriture, conteur, collecteur, date_collecte,
                consentement_atteste, licence_texte, contexte_recit
           FROM jeu.conte WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(conte_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))?;

    let mut m = Vec::new();
    let mut manque = |objet: &str, champ: &str| m.push(ManqueSoumission { objet: objet.into(), champ: champ.into() });

    if c.titre.trim().is_empty() { manque("conte", "titre"); }
    if vide(&c.couverture_url) { manque("conte", "couverture_url"); }
    if vide(&c.morale) { manque("conte", "morale"); }
    let leurres = c.morales_leurres.iter().filter(|l| !l.trim().is_empty()).count();
    if !(2..=3).contains(&leurres) { manque("conte", "morales_leurres"); }
    if vide(&c.peuple) { manque("conte", "peuple"); }
    if vide(&c.langue) { manque("conte", "langue"); }
    if vide(&c.contexte_recit) { manque("conte", "contexte_recit"); }
    match c.licence_texte.as_deref() {
        Some(l) if LICENCES.contains(&l) => {}
        _ => manque("conte", "licence_texte"),
    }
    match c.type_source.as_deref() {
        Some("collecte_orale") => {
            if vide(&c.conteur) { manque("conte", "conteur"); }
            if vide(&c.collecteur) { manque("conte", "collecteur"); }
            if c.date_collecte.is_none() { manque("conte", "date_collecte"); }
            if !c.consentement_atteste { manque("conte", "consentement_atteste"); }
        }
        Some("reecriture") => {
            if vide(&c.auteur_reecriture) { manque("conte", "auteur_reecriture"); }
            if vide(&c.references_sources) { manque("conte", "references_sources"); }
        }
        Some("archive") => {
            if vide(&c.references_sources) { manque("conte", "references_sources"); }
        }
        _ => manque("conte", "type_source"),
    }
    let nb_pays: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM jeu.conte_pays WHERE conte_id = $1")
        .bind(conte_id)
        .fetch_one(&mut *conn)
        .await?;
    if nb_pays == 0 && vide(&c.region) { manque("conte", "pays"); }
    if let Some(pid) = c.proverbe_id {
        let proverbe: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM culture.codimoi
                            WHERE id = $1 AND type = 'proverbe_adage' AND deleted_at IS NULL)",
        )
        .bind(pid)
        .fetch_one(&mut *conn)
        .await?;
        if !proverbe { manque("conte", "proverbe_id"); }
    }

    #[derive(sqlx::FromRow)]
    struct SceneVerif {
        fond_url: Option<String>,
        credit_auteur: Option<String>,
        licence: Option<String>,
        avec_pari: bool,
        avant: i64,
        apres: i64,
        details: i64,
        personnages: i64,
    }
    let scenes = sqlx::query_as::<_, SceneVerif>(
        "SELECT s.fond_url, s.credit_auteur, s.licence,
                EXISTS(SELECT 1 FROM jeu.pari_conte p WHERE p.scene_id = s.id) AS avec_pari,
                (SELECT COUNT(*) FROM jeu.fragment_conte f WHERE f.scene_id = s.id AND f.moment = 'avant_pari') AS avant,
                (SELECT COUNT(*) FROM jeu.fragment_conte f WHERE f.scene_id = s.id AND f.moment = 'apres_pari') AS apres,
                (SELECT COUNT(*) FROM jeu.detail_conte d WHERE d.scene_id = s.id) AS details,
                (SELECT COUNT(*) FROM jeu.scene_personnage sp WHERE sp.scene_id = s.id) AS personnages
           FROM jeu.scene_conte s
          WHERE s.conte_id = $1 AND s.deleted_at IS NULL
          ORDER BY s.ordre",
    )
    .bind(conte_id)
    .fetch_all(&mut *conn)
    .await?;
    if !(5..=8).contains(&scenes.len()) { manque("conte", "scenes (5 à 8)"); }
    if scenes.iter().map(|s| s.personnages).sum::<i64>() == 0 { manque("conte", "personnages"); }
    for (i, s) in scenes.iter().enumerate() {
        let objet = format!("scène {}", i + 1);
        if vide(&s.fond_url) { manque(&objet, "fond_url"); }
        if vide(&s.credit_auteur) { manque(&objet, "credit_auteur"); }
        match s.licence.as_deref() {
            Some(l) if LICENCES.contains(&l) => {}
            _ => manque(&objet, "licence"),
        }
        if s.avant == 0 { manque(&objet, "narration"); }
        if s.avec_pari && s.apres == 0 { manque(&objet, "suite après le pari"); }
        if !s.avec_pari && s.apres > 0 { manque(&objet, "pari (des fragments le suivent)"); }
        if s.details > 3 { manque(&objet, "détails (3 au plus)"); }
    }
    Ok(m)
}

/// brouillon → en_relecture, ou la liste de ce qui manque.
pub async fn soumettre(conn: &mut PgConnection, conte_id: Uuid) -> Result<Result<(), Vec<ManqueSoumission>>, ApiErreur> {
    let (etat, _) = etat_verrouille(&mut *conn, conte_id).await?;
    if etat != "brouillon" {
        return Err(ApiErreur::Conflit("Seul un brouillon se soumet à la relecture".into()));
    }
    let manques = manques_soumission(&mut *conn, conte_id).await?;
    if !manques.is_empty() {
        return Ok(Err(manques));
    }
    sqlx::query("UPDATE jeu.conte SET etat = 'en_relecture', updated_at = NOW() WHERE id = $1")
        .bind(conte_id)
        .execute(&mut *conn)
        .await?;
    Ok(Ok(()))
}

/// Une décision de relecture : `approuve` ou `renvoye` (FR-036, FR-037).
pub async fn decider(
    conn: &mut PgConnection,
    conte_id: Uuid,
    relecteur_id: Uuid,
    relecteur_nom: &str,
    qualite: &str,
    approuve: bool,
    motif: Option<&str>,
    atteste_non_sacre: bool,
) -> Result<(), ApiErreur> {
    let (etat, cree_par) = etat_verrouille(&mut *conn, conte_id).await?;
    if etat != "en_relecture" {
        return Err(ApiErreur::Conflit("Ce conte n'attend pas de relecture".into()));
    }
    if qualite.trim().is_empty() {
        return Err(ApiErreur::Validation("Indiquez votre qualité (conteur, chercheur, membre de la communauté…)".into()));
    }
    if approuve && cree_par == Some(relecteur_id) && !auto_relecture_permise() {
        return Err(ApiErreur::AccesInterdit("Un auteur ne relit pas son propre conte".into()));
    }
    if approuve && !atteste_non_sacre {
        return Err(ApiErreur::Validation(
            "Attestez que ce conte n'est ni sacré ni initiatique et peut être dit publiquement".into(),
        ));
    }
    let motif = motif.map(str::trim).filter(|m| !m.is_empty());
    if !approuve && motif.is_none() {
        return Err(ApiErreur::Validation("Un renvoi porte un motif lisible par l'auteur".into()));
    }
    if approuve {
        // La provenance est relue à nouveau : un conte approuvé doit la porter.
        let manques = manques_soumission(&mut *conn, conte_id).await?;
        if !manques.is_empty() {
            return Err(ApiErreur::Validation("Le conte n'est plus complet : renvoyez-le à son auteur".into()));
        }
    }
    sqlx::query(
        "INSERT INTO jeu.relecture_conte
            (conte_id, relecteur_id, relecteur_nom, qualite, decision, motif, atteste_non_sacre, empreinte)
         VALUES ($1, $2, $3, $4, $5, $6, $7, jeu.empreinte_conte($1))",
    )
    .bind(conte_id)
    .bind(relecteur_id)
    .bind(relecteur_nom)
    .bind(qualite.trim())
    .bind(if approuve { "approuve" } else { "renvoye" })
    .bind(motif)
    .bind(approuve && atteste_non_sacre)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE jeu.conte SET etat = $2, updated_at = NOW() WHERE id = $1")
        .bind(conte_id)
        .bind(if approuve { "approuve" } else { "brouillon" })
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// approuve → publie : l'approbation porte sur le texte actuel et le quiz a
/// au moins `QUIZ_MIN` épreuves servables (FR-017, R3).
pub async fn publier(conn: &mut PgConnection, conte_id: Uuid) -> Result<(), ApiErreur> {
    let (etat, _) = etat_verrouille(&mut *conn, conte_id).await?;
    if etat != "approuve" {
        return Err(ApiErreur::Conflit("Seul un conte approuvé se publie".into()));
    }
    let a_jour: bool = sqlx::query_scalar(
        "SELECT COALESCE((SELECT r.empreinte FROM jeu.relecture_conte r
                           WHERE r.conte_id = $1 AND r.decision = 'approuve'
                           ORDER BY r.created_at DESC, r.id DESC LIMIT 1) = jeu.empreinte_conte($1), FALSE)",
    )
    .bind(conte_id)
    .fetch_one(&mut *conn)
    .await?;
    if !a_jour {
        return Err(ApiErreur::Conflit("La relecture ne porte plus sur ce texte : resoumettez-le".into()));
    }
    let quiz = serie_quiz(&mut *conn, conte_id).await?.len();
    if quiz < QUIZ_MIN {
        return Err(ApiErreur::Conflit(format!(
            "Il faut au moins {QUIZ_MIN} questions jouables pour publier ({quiz} pour l'instant) : dérivez et revoyez les épreuves du conte"
        )));
    }
    sqlx::query("UPDATE jeu.conte SET etat = 'publie', publie_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(conte_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// approuve | publie → retire. Avec le motif `source` (la source a retiré son
/// accord, FR-040), les enregistrements de voix sont SUPPRIMÉS du disque et
/// leurs adresses effacées ; le texte reste en base pour l'historique.
/// Renvoie les fichiers supprimés.
pub async fn retirer(
    conn: &mut PgConnection,
    conte_id: Uuid,
    motif: &str,
    upload_dir: &str,
) -> Result<Vec<String>, ApiErreur> {
    if !["source", "contenu", "autre"].contains(&motif) {
        return Err(ApiErreur::Validation("Motif attendu : source, contenu ou autre".into()));
    }
    let (etat, _) = etat_verrouille(&mut *conn, conte_id).await?;
    if !["approuve", "publie", "en_relecture"].contains(&etat.as_str()) {
        return Err(ApiErreur::Conflit("Seul un conte approuvé, publié ou en relecture se retire".into()));
    }
    let mut supprimes = Vec::new();
    if motif == "source" {
        let urls: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT u FROM jeu.fragment_conte f
               JOIN jeu.scene_conte s ON s.id = f.scene_id
              CROSS JOIN LATERAL (VALUES (f.audio_url), (f.audio_langue_url)) v(u)
              WHERE s.conte_id = $1",
        )
        .bind(conte_id)
        .fetch_all(&mut *conn)
        .await?;
        for url in urls.into_iter().flatten() {
            // Seuls les fichiers du conte, sous uploads/jeu/contes/, sont touchés.
            if let Some(relatif) = url.strip_prefix("/uploads/jeu/contes/") {
                if !relatif.contains('/') && !relatif.contains("..") {
                    let chemin = format!("{upload_dir}/jeu/contes/{relatif}");
                    if std::fs::remove_file(&chemin).is_ok() {
                        supprimes.push(url);
                    }
                }
            }
        }
        sqlx::query(
            "UPDATE jeu.fragment_conte f
                SET audio_url = NULL, audio_langue_url = NULL, credit_voix = NULL, licence_voix = NULL
               FROM jeu.scene_conte s
              WHERE s.id = f.scene_id AND s.conte_id = $1",
        )
        .bind(conte_id)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query("UPDATE jeu.conte SET etat = 'retire', motif_retrait = $2, updated_at = NOW() WHERE id = $1")
        .bind(conte_id)
        .bind(motif)
        .execute(&mut *conn)
        .await?;
    Ok(supprimes)
}
