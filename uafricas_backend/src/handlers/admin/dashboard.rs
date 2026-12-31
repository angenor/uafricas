use actix_web::{web, HttpResponse};
use sqlx::PgPool;

use crate::errors::ApiErreur;
use crate::middleware::admin::AdminUtilisateur;
use crate::models::admin::dashboard::{
    ActiviteRecenteItem, AujourdhuiAdmin, FileATraiter, RendezVousAdmin, SemaineAdmin, StatsRow, TendancePoint, TendancesQueryParams, TendancesResponse,
};
use crate::ApiResponse;

/// Requete CTE unique pour agreger toutes les stats du dashboard
const STATS_SQL: &str = "
WITH
  u_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'actif') as actifs,
      COUNT(*) FILTER (WHERE etat::text = 'en_attente') as en_attente,
      COUNT(*) FILTER (WHERE etat::text = 'suspendu') as suspendus
    FROM iam.utilisateur WHERE deleted_at IS NULL
  ),
  org_stats AS (
    SELECT COUNT(*) as total
    FROM iam.organisation WHERE deleted_at IS NULL
  ),
  ann_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'publiee') as publiees,
      COUNT(*) FILTER (WHERE etat::text = 'en_attente') as en_attente,
      COUNT(*) FILTER (WHERE etat::text = 'expiree') as expirees
    FROM marketplace.annonce WHERE deleted_at IS NULL
  ),
  prog_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text IN ('publie', 'en_cours')) as actifs
    FROM exchange.programme WHERE deleted_at IS NULL
  ),
  cand_stats AS (
    SELECT COUNT(*) FILTER (WHERE statut::text IN ('soumise', 'en_revue')) as en_attente
    FROM exchange.candidature
  ),
  innov_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'publie') as publiees
    FROM innovation.innovation WHERE deleted_at IS NULL
  ),
  proj_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'approuve') as approuves,
      COUNT(*) FILTER (WHERE etat::text = 'en_revue') as en_revue,
      COUNT(*) FILTER (WHERE etat::text = 'soumis') as soumis
    FROM innovation.projet WHERE deleted_at IS NULL
  ),
  afri_stats AS (
    SELECT COUNT(*) as total
    FROM innovation.africantive WHERE deleted_at IS NULL
  ),
  cc_stats AS (
    SELECT COUNT(*) as total
    FROM culture.centre_culturel
  ),
  codi_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE type::text = 'proverbe_adage') as proverbe_adage,
      COUNT(*) FILTER (WHERE type::text = 'citation') as citation,
      COUNT(*) FILTER (WHERE type::text = 'ressource_historique') as ressource_historique,
      COUNT(*) FILTER (WHERE type::text = 'bonne_pratique') as bonne_pratique
    FROM culture.codimoi WHERE deleted_at IS NULL AND etat <> 'prive'
  ),
  sess_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'en_cours') as en_cours
    FROM afrolang.session
  ),
  evt_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'publie' AND date_heure_debut > NOW()) as a_venir
    FROM media_content.evenement WHERE deleted_at IS NULL
  ),
  evt_insc AS (
    SELECT COUNT(*) as total
    FROM media_content.evenement_inscription
  ),
  mooc_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE etat::text = 'en_cours') as en_cours
    FROM media_content.mooc WHERE deleted_at IS NULL
  ),
  mooc_insc AS (
    SELECT COUNT(*) as total
    FROM media_content.mooc_inscription
  ),
  livre_stats AS (
    SELECT COUNT(*) as total
    FROM media_content.livre WHERE deleted_at IS NULL
  ),
  radio_stats AS (
    SELECT COUNT(*) as total
    FROM media_content.station_radio WHERE deleted_at IS NULL
  ),
  tv_stats AS (
    SELECT COUNT(*) as total
    FROM media_content.chaine_tv WHERE deleted_at IS NULL
  ),
  fc_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE verdict::text = 'vrai') as vrai,
      COUNT(*) FILTER (WHERE verdict::text = 'faux') as faux,
      COUNT(*) FILTER (WHERE verdict::text = 'partiellement_vrai') as partiellement_vrai,
      COUNT(*) FILTER (WHERE verdict::text = 'trompeur') as trompeur,
      COUNT(*) FILTER (WHERE verdict::text = 'non_verifie') as non_verifie
    FROM governance.factcheck WHERE deleted_at IS NULL AND NOT (origine = 'africans' AND etat = 'brouillon')
  ),
  bh_stats AS (
    SELECT
      COUNT(*) as total,
      COUNT(*) FILTER (WHERE impact = 'faible') as faible,
      COUNT(*) FILTER (WHERE impact = 'fort') as fort,
      COUNT(*) FILTER (WHERE impact = 'exemplaire') as exemplaire
    FROM governance.bad_habit WHERE deleted_at IS NULL AND type_pratique = 'bonne'
  ),
  if_stats AS (
    SELECT COUNT(*) as total
    FROM governance.idea_force WHERE deleted_at IS NULL
  ),
  fp_stats AS (
    SELECT COUNT(*) as total
    FROM country_profile.fiche_pays
  ),
  contrib_stats AS (
    SELECT COUNT(*) FILTER (WHERE etat::text = 'en_attente') as en_attente
    FROM country_profile.contribution_fiche WHERE deleted_at IS NULL
  ),
  audit_stats AS (
    SELECT
      COUNT(*) FILTER (WHERE created_at >= CURRENT_DATE) as aujourd_hui,
      COUNT(*) FILTER (WHERE created_at >= CURRENT_DATE - INTERVAL '7 days') as cette_semaine
    FROM shared.audit_log
  )
SELECT
  u_stats.total       as utilisateurs_total,
  u_stats.actifs      as utilisateurs_actifs,
  u_stats.en_attente  as utilisateurs_en_attente,
  u_stats.suspendus   as utilisateurs_suspendus,
  org_stats.total     as organisations_total,
  ann_stats.total     as annonces_total,
  ann_stats.publiees  as annonces_publiees,
  ann_stats.en_attente as annonces_en_attente,
  ann_stats.expirees  as annonces_expirees,
  prog_stats.total    as programmes_total,
  prog_stats.actifs   as programmes_actifs,
  cand_stats.en_attente as candidatures_en_attente,
  innov_stats.total   as innovations_total,
  innov_stats.publiees as innovations_publiees,
  proj_stats.total    as projets_total,
  proj_stats.approuves as projets_approuves,
  proj_stats.en_revue as projets_en_revue,
  proj_stats.soumis   as projets_soumis,
  afri_stats.total    as africantives_total,
  cc_stats.total      as centres_culturels_total,
  codi_stats.total    as codimoi_total,
  codi_stats.proverbe_adage as codimoi_proverbe_adage,
  codi_stats.citation as codimoi_citation,
  codi_stats.ressource_historique as codimoi_ressource_historique,
  codi_stats.bonne_pratique as codimoi_bonne_pratique,
  sess_stats.total    as sessions_total,
  sess_stats.en_cours as sessions_en_cours,
  evt_stats.total     as evenements_total,
  evt_stats.a_venir   as evenements_a_venir,
  evt_insc.total      as evenements_inscrits_total,
  mooc_stats.total    as moocs_total,
  mooc_insc.total     as moocs_inscrits_total,
  mooc_stats.en_cours as moocs_en_cours,
  livre_stats.total   as livres_total,
  radio_stats.total   as stations_radio,
  tv_stats.total      as chaines_tv,
  fc_stats.total      as factchecks_total,
  fc_stats.vrai       as factchecks_vrai,
  fc_stats.faux       as factchecks_faux,
  fc_stats.partiellement_vrai as factchecks_partiellement_vrai,
  fc_stats.trompeur   as factchecks_trompeur,
  fc_stats.non_verifie as factchecks_non_verifie,
  bh_stats.total      as goodhabits_total,
  bh_stats.faible     as goodhabits_faible,
  bh_stats.fort       as goodhabits_fort,
  bh_stats.exemplaire as goodhabits_exemplaire,
  if_stats.total      as idea_forces_total,
  fp_stats.total      as fiches_pays_total,
  contrib_stats.en_attente as contributions_en_attente,
  audit_stats.aujourd_hui as audit_actions_aujourd_hui,
  audit_stats.cette_semaine as audit_actions_cette_semaine
FROM u_stats, org_stats, ann_stats, prog_stats, cand_stats, innov_stats,
     proj_stats, afri_stats, cc_stats, codi_stats, sess_stats, evt_stats,
     evt_insc, mooc_stats, mooc_insc, livre_stats, radio_stats, tv_stats,
     fc_stats, bh_stats, if_stats, fp_stats, contrib_stats, audit_stats
";

/// GET /api/admin/dashboard/stats
pub async fn obtenir_stats(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    admin.exiger_administrateur()?;

    let row = sqlx::query_as::<_, StatsRow>(STATS_SQL)
        .fetch_one(pool.get_ref())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(row.to_dashboard_stats()),
        error: None,
    }))
}

/// GET /api/admin/dashboard/activite-recente
pub async fn lister_activite_recente(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    admin.exiger_administrateur()?;

    let items = sqlx::query_as::<_, ActiviteRecenteItem>(
        "SELECT
           a.id, a.action, a.schema_name, a.table_name, a.record_id,
           a.created_at,
           u.nom || ' ' || u.prenom AS utilisateur_nom,
           a.utilisateur_id
         FROM shared.audit_log a
         LEFT JOIN iam.utilisateur u ON a.utilisateur_id = u.id
         ORDER BY a.created_at DESC
         LIMIT 20"
    )
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(items),
        error: None,
    }))
}

/// GET /api/admin/dashboard/tendances?periode=7j|30j|90j
pub async fn obtenir_tendances(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
    params: web::Query<TendancesQueryParams>,
) -> Result<HttpResponse, ApiErreur> {
    admin.exiger_administrateur()?;

    let (jours, periode_label) = match params.periode.as_deref() {
        Some("30j") => (30, "30j"),
        Some("90j") => (90, "90j"),
        _ => (7, "7j"),
    };

    // Inscriptions utilisateurs par jour
    let inscriptions = sqlx::query_as::<_, TendancePoint>(&format!(
        "SELECT d::date as jour, COUNT(u.id)::BIGINT as total
         FROM generate_series(CURRENT_DATE - INTERVAL '{jours} days', CURRENT_DATE, '1 day') d
         LEFT JOIN iam.utilisateur u
           ON u.created_at::date = d::date AND u.deleted_at IS NULL
         GROUP BY d::date
         ORDER BY d::date"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    // Annonces publiees par jour
    let annonces = sqlx::query_as::<_, TendancePoint>(&format!(
        "SELECT d::date as jour, COUNT(a.id)::BIGINT as total
         FROM generate_series(CURRENT_DATE - INTERVAL '{jours} days', CURRENT_DATE, '1 day') d
         LEFT JOIN marketplace.annonce a
           ON a.created_at::date = d::date AND a.deleted_at IS NULL
         GROUP BY d::date
         ORDER BY d::date"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    // Evenements crees par jour
    let evenements = sqlx::query_as::<_, TendancePoint>(&format!(
        "SELECT d::date as jour, COUNT(e.id)::BIGINT as total
         FROM generate_series(CURRENT_DATE - INTERVAL '{jours} days', CURRENT_DATE, '1 day') d
         LEFT JOIN media_content.evenement e
           ON e.created_at::date = d::date AND e.deleted_at IS NULL
         GROUP BY d::date
         ORDER BY d::date"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    // Contributions fiches pays par jour
    let contributions = sqlx::query_as::<_, TendancePoint>(&format!(
        "SELECT d::date as jour, COUNT(c.id)::BIGINT as total
         FROM generate_series(CURRENT_DATE - INTERVAL '{jours} days', CURRENT_DATE, '1 day') d
         LEFT JOIN country_profile.contribution_fiche c
           ON c.created_at::date = d::date AND c.deleted_at IS NULL
         GROUP BY d::date
         ORDER BY d::date"
    ))
    .fetch_all(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(TendancesResponse {
            periode: periode_label.to_string(),
            inscriptions_utilisateurs: inscriptions,
            annonces_publiees: annonces,
            evenements,
            contributions_pays: contributions,
        }),
        error: None,
    }))
}

/// Files de modération : une ligne par file, même vide (le client grise une
/// file à jour au lieu de la cacher). Chaque sous-requête compte ce qui attend
/// UNE DÉCISION d'un administrateur, pas un total : un contenu suspendu par ses
/// signalements est compté, un contenu suspendu à la main ne l'est pas.
const A_TRAITER_SQL: &str = "
SELECT cle, nombre, plus_ancien FROM (
  SELECT 'epreuves' AS cle, COUNT(*) AS nombre, MIN(created_at) AS plus_ancien
    FROM jeu.epreuve WHERE etat = 'candidate'
  UNION ALL SELECT 'signalements_jeu', COUNT(*), MIN(created_at)
    FROM jeu.signalement_epreuve WHERE etat = 'en_attente'
  UNION ALL SELECT 'contes', COUNT(*), MIN(updated_at)
    FROM jeu.conte WHERE etat = 'en_relecture'
  UNION ALL SELECT 'participations', COUNT(*), MIN(created_at)
    FROM jeu.participation WHERE etat = 'en_attente'
  UNION ALL SELECT 'repliques', COUNT(*), MIN(created_at)
    FROM jeu.replique WHERE etat = 'en_attente'
  UNION ALL SELECT 'acteurs_zlecaf', COUNT(*), MIN(updated_at)
    FROM marketplace.acteur_zlecaf WHERE etat = 'en_attente'
  UNION ALL SELECT 'marche_comptes', COUNT(*), MIN(suspendu_le)
    FROM marketplace.compte_membre WHERE etat = 'suspendu'
  UNION ALL SELECT 'marche_seconds', COUNT(*), MIN(signe_le)
    FROM marketplace.verification WHERE etat = 'acceptee' AND second_requis AND second_avis IS NULL
  UNION ALL SELECT 'marche_donnees', COUNT(*), MIN(created_at)
    FROM marketplace.donnee WHERE etat = 'en_attente'
  UNION ALL SELECT 'marche_desk', COUNT(*), MIN(created_at) FROM (
    SELECT q.created_at FROM marketplace.desk_question q WHERE q.masque_le IS NULL
       AND NOT EXISTS (SELECT 1 FROM marketplace.desk_reponse r WHERE r.question_id = q.id AND r.du_desk)
    UNION ALL SELECT created_at FROM marketplace.alerte_desk WHERE traitee_le IS NULL) z
  UNION ALL SELECT 'annonces', COUNT(*), MIN(created_at)
    FROM marketplace.annonce WHERE etat::text = 'en_attente' AND deleted_at IS NULL
  UNION ALL SELECT 'partenariats', COUNT(*), MIN(created_at)
    FROM iam.partenariat WHERE statut = 'en_attente'
  UNION ALL SELECT 'publicites', COUNT(*), MIN(created_at)
    FROM iam.publicite WHERE etat = 'en_attente'
  UNION ALL SELECT 'experts', COUNT(*), MIN(created_at)
    FROM iam.expertise WHERE statut::text = 'en_attente'
  UNION ALL SELECT 'identites', COUNT(*), MIN(p.created_at)
    FROM iam.piece_identite p
    JOIN iam.utilisateur u ON u.id = p.utilisateur_id AND u.deleted_at IS NULL
   WHERE p.etat = 'en_attente'
  UNION ALL SELECT 'bibliotheques', COUNT(*), MIN(created_at)
    FROM iam.demande_biblio_humaine WHERE statut::text = 'en_attente'
  UNION ALL SELECT 'contributions', COUNT(*), MIN(created_at)
    FROM country_profile.contribution_fiche WHERE etat::text = 'en_attente' AND deleted_at IS NULL
  UNION ALL SELECT 'afripulse_envois', COUNT(*), MIN(created_at)
    FROM (
      SELECT created_at FROM country_profile.afripulse_contribution WHERE statut = 'attente'
      UNION ALL SELECT created_at FROM country_profile.afripulse_avis WHERE statut = 'attente'
      UNION ALL SELECT created_at FROM country_profile.afripulse_promotion WHERE statut = 'attente'
    ) a
  UNION ALL SELECT 'contributions_signalees', COUNT(*), MIN(m)
    FROM (
      SELECT updated_at AS m FROM country_profile.site_touristique WHERE suspendu
      UNION ALL SELECT updated_at FROM country_profile.recette_culinaire WHERE suspendu
      UNION ALL SELECT updated_at FROM country_profile.personnalite_connue WHERE suspendu
      UNION ALL SELECT updated_at FROM country_profile.savoir_pratique WHERE suspendu
      UNION ALL SELECT created_at FROM country_profile.secteur_developpement WHERE suspendu
    ) s
  UNION ALL SELECT 'episodes', COUNT(*), MIN(created_at)
    FROM (
      SELECT created_at FROM media_content.episode_tele WHERE etat = 'en_attente'
      UNION ALL SELECT created_at FROM media_content.episode_radio WHERE etat = 'en_attente'
    ) e
  UNION ALL SELECT 'propositions_medias', COUNT(*), MIN(created_at)
    FROM media_content.proposition_media WHERE statut::text = 'en_attente'
  UNION ALL SELECT 'medias_signales', COUNT(*), MIN(updated_at)
    FROM (
      SELECT updated_at FROM media_content.chaine_tv WHERE etat = 'suspendu' AND nombre_signalements > 0
      UNION ALL SELECT updated_at FROM media_content.station_radio WHERE etat = 'suspendu' AND nombre_signalements > 0
      UNION ALL SELECT updated_at FROM media_content.emission_tele WHERE etat = 'suspendu' AND nombre_signalements > 0
      UNION ALL SELECT updated_at FROM media_content.emission_radio WHERE etat = 'suspendu' AND nombre_signalements > 0
      UNION ALL SELECT updated_at FROM media_content.episode_tele WHERE etat = 'suspendu' AND nombre_signalements > 0
      UNION ALL SELECT updated_at FROM media_content.episode_radio WHERE etat = 'suspendu' AND nombre_signalements > 0
    ) m
  UNION ALL SELECT 'propositions_afrolang', COUNT(*), MIN(created_at)
    FROM afrolang.proposition_salle WHERE statut::text = 'en_attente'
  UNION ALL SELECT 'liens_afrolang', COUNT(*), MIN(created_at)
    FROM afrolang.ressource_salle
   WHERE type = 'lien_externe' AND etat = 'en_attente_validation' AND deleted_at IS NULL
  UNION ALL SELECT 'mots_lexique', COUNT(*), MIN(created_at)
    FROM afrolang.mot_lexique WHERE etat = 'en_attente'
  UNION ALL SELECT 'suggestions_moderateur', COUNT(*), MIN(soumise_at)
    FROM afrolang.suggestion_moderateur WHERE etat = 'en_attente'
  UNION ALL SELECT 'videos_africalive', COUNT(*), MIN(created_at)
    FROM media_content.video_africalive
   WHERE etat = 'en_attente' AND traitement = 'pret' AND deleted_at IS NULL
  UNION ALL SELECT 'afrodiapertise_envois', COUNT(*), MIN(created_at)
    FROM (
      SELECT created_at FROM exchange.offre_emploi WHERE statut = 'attente' AND deleted_at IS NULL
      UNION ALL SELECT created_at FROM exchange.programme WHERE etat::text = 'en_attente_validation' AND deleted_at IS NULL
    ) a
  UNION ALL SELECT 'afrodiapertise_signalements', COUNT(*), MIN(created_at)
    FROM exchange.signalement_fiche WHERE etat = 'nouveau'
  UNION ALL SELECT 'humantech_recits', COUNT(*), MIN(created_at)
    FROM iam.humantech_recit WHERE statut = 'en_attente' AND deleted_at IS NULL
  UNION ALL SELECT 'humantech_signalements', COUNT(*), MIN(premier)
    FROM (
      SELECT MIN(s.created_at) AS premier FROM iam.humantech_signalement s
        JOIN iam.humantech_demande d ON d.id = s.demande_id AND d.etat <> 'retiree' AND d.deleted_at IS NULL
       WHERE s.traite_le IS NULL GROUP BY s.demande_id
    ) h
  UNION ALL SELECT 'candidatures', COUNT(*), MIN(created_at)
    FROM exchange.candidature WHERE statut::text IN ('soumise', 'en_revue')
  UNION ALL SELECT 'factcheck_signales', COUNT(*), MIN(updated_at)
    FROM governance.factcheck WHERE etat = 'suspendu' AND nombre_signalements > 0
  UNION ALL SELECT 'sujets_factcheck', COUNT(*), MIN(updated_at)
    FROM governance.factcheck WHERE origine = 'membre' AND relecture = 'en_attente' AND deleted_at IS NULL
  UNION ALL SELECT 'goodways', COUNT(*), MIN(COALESCE((preuve_proposee->>'le')::TIMESTAMPTZ, created_at))
    FROM governance.bad_habit
   WHERE origine = 'membre' AND type_pratique = 'bonne' AND deleted_at IS NULL AND (etat = 'en_attente' OR preuve_proposee IS NOT NULL)
  UNION ALL SELECT 'signalements_retrouve_amis', COUNT(*), MIN(created_at)
    FROM retrouve_amis.signalement WHERE etat::text = 'en_attente'
  UNION ALL SELECT 'afroconnect_fiches', COUNT(*), MIN(le) FROM (
        SELECT created_at AS le FROM retrouve_amis.baobab_fiche WHERE propose_par IS NOT NULL AND NOT verifie AND refuse_le IS NULL
        UNION ALL SELECT s.created_at FROM retrouve_amis.baobab_souvenir s JOIN retrouve_amis.baobab_fiche f ON f.id = s.fiche_id AND f.verifie WHERE s.etat = 'en_attente'
        UNION ALL SELECT created_at FROM retrouve_amis.baobab_photo WHERE etat = 'en_attente') af
  UNION ALL SELECT 'codimoi_souvenirs', COUNT(*), MIN(created_at)
    FROM culture.codimoi WHERE etat = 'relecture' AND deleted_at IS NULL
  UNION ALL SELECT 'codimoi_signalements', COUNT(*), MIN(premier)
    FROM (SELECT MIN(created_at) AS premier FROM culture.codimoi_signalement WHERE etat = 'ouvert' GROUP BY cible, cible_id) cs
  UNION ALL SELECT 'codimoi_corrections', COUNT(*), MIN(created_at)
    FROM culture.codimoi_correction WHERE etat = 'ouverte'
  UNION ALL SELECT 'publications_fil', COUNT(*), MIN(created_at)
    FROM social.publication WHERE etat IN ('relecture', 'suspendue') AND deleted_at IS NULL
) f";

/// Permissions dont l'une suffit à ouvrir l'écran d'une file. Une clé inconnue
/// n'est servie à personne : l'oublier ici se voit tout de suite.
fn permissions_de_la_file(cle: &str) -> &'static [(&'static str, &'static str)] {
    match cle {
        "epreuves" | "signalements_jeu" | "participations" | "repliques" => &[("jeu", "gerer")],
        "contes" => &[("conte", "relire")],
        "acteurs_zlecaf" | "annonces" | "marche_comptes" | "marche_seconds" | "marche_donnees" | "marche_desk" => &[("marketplace", "voir")],
        "partenariats" | "publicites" => &[("utilisateur", "voir")],
        "experts" => &[("expertise", "voir")],
        "identites" => &[("identite", "verifier")],
        "bibliotheques" | "humantech_recits" | "humantech_signalements" => &[("bibliotheque_humaine", "voir")],
        "contributions" | "contributions_signalees" | "afripulse_envois" => {
            &[("fiche_pays", "moderer"), ("fiche_pays", "gerer")]
        }
        "episodes" | "propositions_medias" | "medias_signales" => &[("media", "voir")],
        "propositions_afrolang" => &[("afrolang", "voir")],
        "liens_afrolang" | "mots_lexique" => &[("afrolang_publication", "moderer"), ("afrolang", "modifier")],
        "suggestions_moderateur" => &[("afrolang", "modifier")],
        "videos_africalive" => &[("evenement", "modifier")],
        "candidatures" => &[("programme", "voir")],
        // Même règle que `afrodiapertise::peut_verifier`.
        "afrodiapertise_envois" | "afrodiapertise_signalements" => &[("expertise", "valider"), ("programme", "modifier")],
        "factcheck_signales" | "sujets_factcheck" | "goodways" => &[("gouvernance", "voir")],
        "signalements_retrouve_amis" | "afroconnect_fiches" => &[("retrouve_amis", "voir")],
        "codimoi_souvenirs" | "codimoi_signalements" | "codimoi_corrections" => &[("codimoi", "moderer")],
        "publications_fil" => &[("publication", "moderer")],
        _ => &[],
    }
}

/// GET /api/admin/a-traiter
///
/// Ne sert que les files que le compte peut ouvrir : un modérateur d'Afripulse
/// ne voit ni le nombre ni l'existence des autres.
pub async fn lister_a_traiter(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    let mut files = sqlx::query_as::<_, FileATraiter>(A_TRAITER_SQL)
        .fetch_all(pool.get_ref())
        .await?;
    files.retain(|f| admin.a_une_permission(permissions_de_la_file(&f.cle)));

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(files),
        error: None,
    }))
}

const SEMAINE_SQL: &str = "
SELECT
  (SELECT COUNT(*) FROM iam.utilisateur
    WHERE deleted_at IS NULL AND created_at >= NOW() - INTERVAL '7 days') AS inscriptions,
  (SELECT COUNT(*) FROM iam.utilisateur
    WHERE deleted_at IS NULL AND created_at >= NOW() - INTERVAL '14 days'
      AND created_at < NOW() - INTERVAL '7 days') AS inscriptions_precedente,
  (SELECT COUNT(*) FROM jeu.partie
    WHERE created_at >= NOW() - INTERVAL '7 days') AS parties,
  (SELECT COUNT(*) FROM governance.factcheck
    WHERE deleted_at IS NULL AND etat = 'publie' AND origine <> 'africans'
      AND created_at >= NOW() - INTERVAL '7 days') AS factchecks_publies";

/// Rendez-vous des 14 prochains jours. La journée d'un pays se tient le jour
/// entier (UTC) : elle reste affichée tant que ce jour n'est pas fini.
const A_VENIR_SQL: &str = "
SELECT * FROM (
  SELECT 'journee' AS genre,
         COALESCE(NULLIF(j.titre, ''), 'Journée : ' || p.nom) AS titre,
         (j.jour::timestamp AT TIME ZONE 'UTC') AS quand,
         '/admin/activites/journees/' || j.id AS lien
    FROM jeu.journee_pays j JOIN shared.pays p ON p.id = j.pays_id
   WHERE j.etat = 'publiee'
     AND j.jour >= (NOW() AT TIME ZONE 'UTC')::date
     AND j.jour <= (NOW() AT TIME ZONE 'UTC')::date + 14
  UNION ALL
  SELECT 'quiz', q.titre, q.debut_at, '/admin/activites/quiz/' || q.id
    FROM jeu.grand_quiz q
   WHERE q.deleted_at IS NULL AND q.etat = 'publie' AND q.close_at IS NULL
     AND q.debut_at > NOW() AND q.debut_at <= NOW() + INTERVAL '14 days'
  UNION ALL
  SELECT 'direct', m.titre, m.debut_at, '/admin/activites/directs/' || m.id
    FROM jeu.match_direct m
   WHERE m.deleted_at IS NULL AND m.etat = 'publie' AND m.close_at IS NULL
     AND m.debut_at > NOW() AND m.debut_at <= NOW() + INTERVAL '14 days'
  UNION ALL
  SELECT 'saison', 'Fin de la saison ' || s.nom, s.fin_at, '/admin/activites/saisons'
    FROM jeu.saison s
   WHERE s.cloturee_at IS NULL
     AND s.fin_at > NOW() AND s.fin_at <= NOW() + INTERVAL '14 days'
  UNION ALL
  SELECT 'concours', 'Ouverture du vote : ' || c.titre, c.vote_debut, '/admin/activites/concours/' || c.id
    FROM jeu.concours c
   WHERE c.etat = 'actif'
     AND c.vote_debut > NOW() AND c.vote_debut <= NOW() + INTERVAL '14 days'
  UNION ALL
  SELECT 'concours', 'Fin du vote : ' || c.titre, c.vote_fin, '/admin/activites/concours/' || c.id
    FROM jeu.concours c
   WHERE c.etat = 'actif'
     AND c.vote_fin > NOW() AND c.vote_fin <= NOW() + INTERVAL '14 days'
  UNION ALL
  SELECT 'evenement', e.titre, e.date_heure_debut, '/admin/evenements/' || e.id
    FROM media_content.evenement e
   WHERE e.deleted_at IS NULL AND e.etat = 'publie'
     AND e.date_heure_debut > NOW() AND e.date_heure_debut <= NOW() + INTERVAL '14 days'
) r
ORDER BY quand
LIMIT 8";

/// GET /api/admin/aujourdhui
pub async fn obtenir_aujourdhui(
    admin: AdminUtilisateur,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiErreur> {
    admin.exiger_administrateur()?;

    let semaine = sqlx::query_as::<_, SemaineAdmin>(SEMAINE_SQL)
        .fetch_one(pool.get_ref())
        .await?;
    let a_venir = sqlx::query_as::<_, RendezVousAdmin>(A_VENIR_SQL)
        .fetch_all(pool.get_ref())
        .await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(AujourdhuiAdmin { semaine, a_venir }),
        error: None,
    }))
}
