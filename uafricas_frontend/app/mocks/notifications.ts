// ════════════════════════════════════════════════════════════════════════════
// Mock : Notifications et suggestions intelligentes
// ════════════════════════════════════════════════════════════════════════════

/**
 * Type de notification : chaîne libre (la colonne est un VARCHAR). Les types
 * connus, avec icône et couleur, sont recensés dans `TYPES_NOTIFICATION` plus
 * bas ; tout autre type retombe sur la cloche et le libellé générique.
 */
export type TypeNotification = string

export interface Notification {
  id: string
  type: TypeNotification
  message: string
  lien_action?: string
  lu: boolean
  created_at: string
}

export interface DoublonPotentiel {
  personne_a: { id: string; nom: string; prenoms?: string; naissance_annee?: number; naissance_lieu?: string }
  personne_b: { id: string; nom: string; prenoms?: string; naissance_annee?: number; naissance_lieu?: string }
  score: number
}

export interface SuggestionProactive {
  type: 'parents_manquants' | 'date_manquante' | 'branche_courte'
  personneId: string
  personneNom: string
  message: string
  action: string
  priorite: number
}

export interface FusionDoublonDto {
  personne_a_garder_id: string
  personne_a_supprimer_id: string
  nom: string
  prenoms?: string
  genre?: string
  naissance?: { annee?: number; mois?: number; jour?: number }
  naissance_lieu?: string
  deces?: { annee?: number; mois?: number; jour?: number }
  deces_lieu?: string
}

/**
 * Les types que le backend sait émettre (`arbre_genealogique.notifications`,
 * table générique de fait, + les types d'Afroconnect), avec leur icône et leur
 * couleur. Le libellé se lit par `cleTypeNotification` (module i18n `social`).
 * Un type absent de cette table reste affichable : cloche générique, libellé
 * « Notification » — jamais le nom technique.
 */
export const TYPES_NOTIFICATION: Record<string, { icone: string, couleur: string }> = {
  'matching': { icone: 'users', couleur: 'text-[var(--color-custom-green)]' },
  'collaboration': { icone: 'user-plus', couleur: 'text-blue-600' },
  'invitation': { icone: 'envelope', couleur: 'text-amber-600' },
  'contact': { icone: 'address-book', couleur: 'text-purple-600' },
  'systeme': { icone: 'bell', couleur: 'text-stone-500' },
  'evenement_direct_demarre': { icone: 'video', couleur: 'text-red-600' },
  'engagement.niveau_atteint': { icone: 'medal', couleur: 'text-amber-600' },
  'engagement.badge_debloque': { icone: 'award', couleur: 'text-[var(--color-custom-chocolat)]' },
  'engagement.cadeau_recu': { icone: 'gift', couleur: 'text-[var(--color-custom-chocolat)]' },
  'jeu.duel_propose': { icone: 'hand-fist', couleur: 'text-[var(--color-custom-chocolat)]' },
  'jeu.duel_accepte': { icone: 'hand-fist', couleur: 'text-[var(--color-custom-green)]' },
  'jeu.duel_refuse': { icone: 'hand-fist', couleur: 'text-stone-500' },
  'jeu.duel_a_vous': { icone: 'gamepad', couleur: 'text-[var(--color-custom-chocolat)]' },
  'jeu.duel_termine': { icone: 'trophy', couleur: 'text-amber-600' },
  'jeu.signalement_traite': { icone: 'flag', couleur: 'text-stone-500' },
  'jeu.gains_annules': { icone: 'circle-exclamation', couleur: 'text-red-600' },
  'jeu.participation_acceptee': { icone: 'circle-check', couleur: 'text-[var(--color-custom-green)]' },
  'jeu.participation_rejetee': { icone: 'circle-xmark', couleur: 'text-red-600' },
  'jeu.participation_suspendue': { icone: 'flag', couleur: 'text-red-600' },
  'jeu.concours_resultats': { icone: 'trophy', couleur: 'text-amber-600' },
  'jeu.concours_laureat': { icone: 'medal', couleur: 'text-[var(--color-custom-chocolat)]' },
  'jeu.concours_annule': { icone: 'ban', couleur: 'text-stone-500' },
  // Ligues entre amis et rappels du jeu (feature 024)
  'jeu_ligue': { icone: 'ranking-star', couleur: 'text-[var(--color-custom-chocolat)]' },
  'jeu_serie': { icone: 'fire', couleur: 'text-orange-500' },
  'jeu_tournoi': { icone: 'trophy', couleur: 'text-amber-600' },
  'media.proposition_validee': { icone: 'tv', couleur: 'text-[var(--color-custom-green)]' },
  'media.proposition_rejetee': { icone: 'tv', couleur: 'text-red-600' },
  'media.codetenteur_ajoute': { icone: 'user-plus', couleur: 'text-blue-600' },
  'media.contenu_suspendu': { icone: 'flag', couleur: 'text-red-600' },
  'media.episode_valide': { icone: 'circle-check', couleur: 'text-[var(--color-custom-green)]' },
  'media.episode_rejete': { icone: 'circle-xmark', couleur: 'text-red-600' },
  'afrolang.proposition_validee': { icone: 'circle-check', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.proposition_refusee': { icone: 'circle-xmark', couleur: 'text-red-600' },
  'afrolang.moderation_reprise': { icone: 'user-shield', couleur: 'text-blue-600' },
  'afrolang.moderation_demande_passation': { icone: 'user-shield', couleur: 'text-amber-600' },
  'afrolang.moderation_retiree': { icone: 'user-minus', couleur: 'text-stone-500' },
  'afrolang.adhesion_demandee': { icone: 'user-plus', couleur: 'text-amber-600' },
  'afrolang.adhesion_acceptee': { icone: 'user-check', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.adhesion_refusee': { icone: 'user-xmark', couleur: 'text-red-600' },
  'afrolang.adhesion_groupe_complet': { icone: 'users', couleur: 'text-stone-500' },
  'afrolang.invitation_recue': { icone: 'envelope', couleur: 'text-amber-600' },
  'afrolang.invitation_refusee': { icone: 'envelope', couleur: 'text-stone-500' },
  'afrolang.salle_privee_archivee': { icone: 'lock', couleur: 'text-stone-500' },
  'afrolang.lien_externe_publie': { icone: 'link', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.lien_externe_refuse': { icone: 'link', couleur: 'text-red-600' },
  'afrolang.publication_retiree': { icone: 'flag', couleur: 'text-red-600' },
  'afrolang.mot_valide': { icone: 'book-open', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.mot_refuse': { icone: 'book-open', couleur: 'text-red-600' },
  'afrolang.moderateur_propose': { icone: 'user-plus', couleur: 'text-amber-600' },
  'afrolang.moderateur_designe': { icone: 'user-shield', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.moderateur_refuse': { icone: 'user-xmark', couleur: 'text-red-600' },
  'africalive.video_publiee': { icone: 'video', couleur: 'text-[var(--color-custom-green)]' },
  'africalive.video_refusee': { icone: 'video', couleur: 'text-red-600' },
  'identite.validee': { icone: 'id-card', couleur: 'text-[var(--color-custom-green)]' },
  'identite.refusee': { icone: 'id-card', couleur: 'text-red-600' },
  'afrolang.admin_salle_nomme': { icone: 'user-shield', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.admin_salle_revoque': { icone: 'user-shield', couleur: 'text-stone-500' },
  'afrolang.accompagnateur.recommandation_recue': { icone: 'chalkboard-user', couleur: 'text-amber-600' },
  'afrolang.accompagnateur.acceptee': { icone: 'chalkboard-user', couleur: 'text-[var(--color-custom-green)]' },
  'afrolang.accompagnateur.refusee': { icone: 'chalkboard-user', couleur: 'text-red-600' },
  'afrolang.accompagnateur.retiree': { icone: 'chalkboard-user', couleur: 'text-stone-500' },
  'afrolang.session.fermee_admin': { icone: 'circle-stop', couleur: 'text-red-600' },
  'afrolang.salle.desactivee_admin': { icone: 'ban', couleur: 'text-red-600' },
  'afrolang.salle.reactivee_admin': { icone: 'circle-check', couleur: 'text-[var(--color-custom-green)]' },
  'rdv_propose': { icone: 'calendar-plus', couleur: 'text-[var(--color-custom-chocolat)]' },
  'rdv_accepte': { icone: 'calendar-check', couleur: 'text-[var(--color-custom-green)]' },
  'rdv_refuse': { icone: 'calendar-xmark', couleur: 'text-red-600' },
  'rdv_contre_propose': { icone: 'calendar-days', couleur: 'text-amber-600' },
  'rdv_annule': { icone: 'calendar-xmark', couleur: 'text-stone-500' },
  'afripulse_approuvee': { icone: 'earth-africa', couleur: 'text-[var(--color-custom-green)]' },
  'afripulse_rejetee': { icone: 'earth-africa', couleur: 'text-red-600' },
  'afripulse_moderation': { icone: 'earth-africa', couleur: 'text-amber-600' },
  'afripulse_retrait': { icone: 'earth-africa', couleur: 'text-stone-500' },
  'nouvelle_correspondance': { icone: 'magnifying-glass', couleur: 'text-[var(--color-custom-green)]' },
  'reponse_publique': { icone: 'comment', couleur: 'text-blue-600' },
  'acceptation_contact': { icone: 'user-check', couleur: 'text-[var(--color-custom-green)]' },
  'coordonnees_partagees': { icone: 'address-book', couleur: 'text-purple-600' },
  'correspondance_archivee': { icone: 'folder-open', couleur: 'text-stone-500' },
  'avis_suspendu': { icone: 'flag', couleur: 'text-red-600' },
  'demande_retrait': { icone: 'flag', couleur: 'text-amber-600' },
}

/** Clé i18n du libellé d'un type. Le point des types pointés (`media.*`,
 *  `afrolang.accompagnateur.*`…) devient `_` : vue-i18n lirait un point comme
 *  un niveau d'imbrication. Type inconnu ⇒ libellé générique. */
export const cleTypeNotification = (type: string): string =>
  TYPES_NOTIFICATION[type]
    ? `social.notifications.types.${type.replace(/\./g, '_')}`
    : 'social.notifications.types.defaut'

export const iconeNotification = (type: string): string =>
  TYPES_NOTIFICATION[type]?.icone ?? 'bell'

export const couleurNotification = (type: string): string =>
  TYPES_NOTIFICATION[type]?.couleur ?? 'text-stone-500'
