// ════════════════════════════════════════════════════════════════════════════
// Modèles : Notifications et doublons
// ════════════════════════════════════════════════════════════════════════════

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

// ── Types de notifications Afrolang (feature 005, research Décision 10) ──
// Utilisés comme clés de `type` dans la table notifications (quelle qu'elle soit)
// centralisées ici pour éviter les typos et garantir la cohérence entre
// handlers producteurs et UI consommatrice.

pub mod afrolang {
    pub const PROPOSITION_VALIDEE: &str = "afrolang.proposition_validee";
    pub const PROPOSITION_REFUSEE: &str = "afrolang.proposition_refusee";
    pub const MODERATION_REPRISE: &str = "afrolang.moderation_reprise";
    /// Une demande de passation de modération a été ouverte (un modérateur
    /// désigné est entré ; le démarreur « placeholder » est invité à céder).
    pub const MODERATION_DEMANDE_PASSATION: &str = "afrolang.moderation_demande_passation";
    /// Un co-modérateur promu en séance a été rétrogradé participant.
    pub const MODERATION_RETIREE: &str = "afrolang.moderation_retiree";
    pub const ADHESION_DEMANDEE: &str = "afrolang.adhesion_demandee";
    pub const ADHESION_ACCEPTEE: &str = "afrolang.adhesion_acceptee";
    pub const ADHESION_REFUSEE: &str = "afrolang.adhesion_refusee";
    pub const ADHESION_GROUPE_COMPLET: &str = "afrolang.adhesion_groupe_complet";
    pub const INVITATION_RECUE: &str = "afrolang.invitation_recue";
    pub const INVITATION_REFUSEE: &str = "afrolang.invitation_refusee";
    pub const SALLE_PRIVEE_ARCHIVEE: &str = "afrolang.salle_privee_archivee";
    pub const LIEN_EXTERNE_PUBLIE: &str = "afrolang.lien_externe_publie";
    pub const LIEN_EXTERNE_REFUSE: &str = "afrolang.lien_externe_refuse";
    /// Document, vidéo ou lien retiré d'une salle ; le motif est dans le message.
    pub const PUBLICATION_RETIREE: &str = "afrolang.publication_retiree";
    /// Mot proposé au lexique : publié, ou refusé / retiré (motif dans le message).
    pub const MOT_VALIDE: &str = "afrolang.mot_valide";
    pub const MOT_REFUSE: &str = "afrolang.mot_refuse";
    /// Modérateur de salle proposé par un membre (migration 103) : accord demandé
    /// à la personne, puis désignation ou refus par l'équipe.
    pub const MODERATEUR_PROPOSE: &str = "afrolang.moderateur_propose";
    pub const MODERATEUR_DESIGNE: &str = "afrolang.moderateur_designe";
    pub const MODERATEUR_REFUSE: &str = "afrolang.moderateur_refuse";
    // Feature 001-admin-salles-publiques (US3)
    pub const ADMIN_SALLE_NOMME: &str = "afrolang.admin_salle_nomme";
    pub const ADMIN_SALLE_REVOQUE: &str = "afrolang.admin_salle_revoque";

    // Feature 001-ressources-fermeture-session
    // ── Workflow accompagnateur (US1) ──
    pub const ACCOMPAGNATEUR_RECOMMANDATION_RECUE: &str =
        "afrolang.accompagnateur.recommandation_recue";
    pub const ACCOMPAGNATEUR_ACCEPTEE: &str = "afrolang.accompagnateur.acceptee";
    pub const ACCOMPAGNATEUR_REFUSEE: &str = "afrolang.accompagnateur.refusee";
    pub const ACCOMPAGNATEUR_RETIREE: &str = "afrolang.accompagnateur.retiree";
    // ── Fermeture / réactivation administrative (US2) ──
    pub const SESSION_FERMEE_ADMIN: &str = "afrolang.session.fermee_admin";
    pub const SALLE_DESACTIVEE_ADMIN: &str = "afrolang.salle.desactivee_admin";
    pub const SALLE_REACTIVEE_ADMIN: &str = "afrolang.salle.reactivee_admin";
}

// ── Types de notifications Médias radio/télé (feature 001-refonte-tele-radio) ──
// Émis par le workflow de soumission (US4), la co-détention (US5) et la
// modération sur signalement (US7).

/// Vidéo courte d'Africalive : publiée, ou refusée / retirée / illisible (motif dans le message).
pub mod africalive {
    pub const VIDEO_PUBLIEE: &str = "africalive.video_publiee";
    pub const VIDEO_REFUSEE: &str = "africalive.video_refusee";
}

pub mod fil {
    pub const MENTION: &str = "fil.mention";
    pub const PUBLICATION_PARUE: &str = "fil.publication_parue";
    pub const PUBLICATION_REFUSEE: &str = "fil.publication_refusee";
    pub const VIDEO_ILLISIBLE: &str = "fil.video_illisible";
}

/// Africanité : statuts de 24 h et duels de défi (fil v2, étape 4).
pub mod africanite {
    pub const REACTION: &str = "africanite.reaction";
    pub const VIDEO_ILLISIBLE: &str = "africanite.video_illisible";
    pub const DUEL_RECU: &str = "africanite.duel_recu";
    pub const DUEL_ACCEPTE: &str = "africanite.duel_accepte";
    pub const DUEL_AUTRE_JOUR: &str = "africanite.duel_autre_jour";
    pub const DUEL_REFUSE: &str = "africanite.duel_refuse";
}

pub mod evenement {
    pub const RAPPEL: &str = "evenement.rappel";
}

pub mod identite {
    pub const VALIDEE: &str = "identite.validee";
    pub const REFUSEE: &str = "identite.refusee";
}

pub mod media {
    pub const PROPOSITION_VALIDEE: &str = "media.proposition_validee";
    pub const PROPOSITION_REJETEE: &str = "media.proposition_rejetee";
    pub const CODETENTEUR_AJOUTE: &str = "media.codetenteur_ajoute";
    pub const CONTENU_SUSPENDU: &str = "media.contenu_suspendu";
    /// Décision de modération sur un épisode (feature 009, FR-041). Le rejet
    /// porte **toujours** son motif dans le message : sans lui, l'auteur n'a
    /// rien à corriger.
    pub const EPISODE_VALIDE: &str = "media.episode_valide";
    pub const EPISODE_REJETE: &str = "media.episode_rejete";
    /// Cible des deux notifications : l'écran de suivi de ses supports.
    pub const LIEN_MES_SUPPORTS: &str = "/mon-compte/mes-supports";
}

// ── Types de notifications Engagement (feature 007-engagement-points-badges) ──
// Émis après le commit d'un mouvement de points, **uniquement** quand quelque
// chose de nouveau s'est réellement produit : montée de niveau, badge débloqué.
// Un badge réévalué mais déjà détenu ne notifie pas (R7, R8, SC-010).

pub mod engagement {
    pub const NIVEAU_ATTEINT: &str = "engagement.niveau_atteint";
    pub const BADGE_DEBLOQUE: &str = "engagement.badge_debloque";
    /// Un membre a reçu un cadeau virtuel (feature 008). Émise **après le
    /// COMMIT** de la transaction comptable, comme les deux précédentes.
    pub const CADEAU_RECU: &str = "engagement.cadeau_recu";
    /// Cible commune des deux notifications : l'espace « Mon engagement ».
    pub const LIEN_ESPACE: &str = "/mon-compte/engagement";
}

// ── Types de notifications du jeu (feature 013-activites-ludiques) ───────────
// Les distinctions et la réputation gagnées au jeu passent par les
// notifications d'engagement ci-dessus (`BADGE_DEBLOQUE`) : rien à doubler ici.
// Un duel DIRECT n'émet pas `DUEL_A_VOUS`, les deux joueurs sont devant l'écran.

#[allow(dead_code)] // constantes émises au fil des paliers (duels, signalements)
/// AfroZmarket : référents et revendications des fiches publiques (migration 67).
pub mod marche {
    pub const REVENDICATION_RECUE: &str = "marche.revendication_recue";
    pub const REVENDICATION_ACCEPTEE: &str = "marche.revendication_acceptee";
    pub const REVENDICATION_REFUSEE: &str = "marche.revendication_refusee";
    pub const FICHE_DECIDEE: &str = "marche.fiche_decidee";
    pub const REFERENT_NOMME: &str = "marche.referent_nomme";
}

pub mod jeu {
    pub const DUEL_PROPOSE: &str = "jeu.duel_propose";
    pub const DUEL_ACCEPTE: &str = "jeu.duel_accepte";
    pub const DUEL_REFUSE: &str = "jeu.duel_refuse";
    pub const DUEL_A_VOUS: &str = "jeu.duel_a_vous";
    pub const DUEL_TERMINE: &str = "jeu.duel_termine";
    pub const SIGNALEMENT_TRAITE: &str = "jeu.signalement_traite";
    pub const GAINS_ANNULES: &str = "jeu.gains_annules";
    /// Espace du membre : score, historique, signalements.
    pub const LIEN_ESPACE: &str = "/mon-compte/activites";
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: Uuid,
    pub destinataire_id: Uuid,
    #[serde(rename = "type")]
    pub type_: String,
    pub message: String,
    pub lien_action: Option<String>,
    pub lu: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct FusionDoublonDto {
    pub personne_a_garder_id: Uuid,
    pub personne_a_supprimer_id: Uuid,
    pub nom: String,
    pub prenoms: Option<String>,
    pub genre: Option<String>,
    pub naissance_annee: Option<i16>,
    pub naissance_mois: Option<i16>,
    pub naissance_jour: Option<i16>,
    pub naissance_lieu: Option<String>,
    pub deces_annee: Option<i16>,
    pub deces_mois: Option<i16>,
    pub deces_jour: Option<i16>,
    pub deces_lieu: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IgnorerDoublonDto {
    pub personne_a_id: Uuid,
    pub personne_b_id: Uuid,
}

/// Comme `creer_notification`, avec le membre à l'origine : la cloche montre
/// son visage (fil v2, étape 10).
pub async fn creer_notification_de(
    pool: &PgPool,
    destinataire_id: Uuid,
    acteur_id: Uuid,
    type_notif: &str,
    message: &str,
    lien_action: Option<&str>,
) {
    let _ = sqlx::query(
        "INSERT INTO arbre_genealogique.notifications (destinataire_id, type, message, lien_action, acteur_id)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(destinataire_id)
    .bind(type_notif)
    .bind(message)
    .bind(lien_action)
    .bind(acteur_id)
    .execute(pool)
    .await;
}

/// Crée une notification de façon non-bloquante (fire-and-forget)
pub async fn creer_notification(
    pool: &PgPool,
    destinataire_id: Uuid,
    type_notif: &str,
    message: &str,
    lien_action: Option<&str>,
) {
    let _ = sqlx::query(
        "INSERT INTO arbre_genealogique.notifications (destinataire_id, type, message, lien_action)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(destinataire_id)
    .bind(type_notif)
    .bind(message)
    .bind(lien_action)
    .execute(pool)
    .await;
}
