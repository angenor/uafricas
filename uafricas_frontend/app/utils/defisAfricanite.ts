import type { Animal } from '~/utils/reactionsFil'

/**
 * Les quatre défis d'Africanité (maquette v2, `DEFIS` ; note, partie 9). Le
 * serveur ne connaît que leur identifiant et décide du défi du jour ; titres,
 * sens et aide vivent dans `accueil.africanite.defis.<id>`.
 * Décision n° 13 : textes à faire relire par l'équipe éditoriale puis par un
 * référent culturel.
 */
export const DEFIS_AFRICANITE = [
  { id: 'mode', animal: 'bizarre' },
  { id: 'nappy', animal: 'fierte' },
  { id: 'village', animal: 'force' },
  { id: 'ancetre', animal: 'jadore' },
] as const satisfies readonly { id: string, animal: Animal }[]

export type DefiAfricanite = typeof DEFIS_AFRICANITE[number]['id']

export const animalDuDefi = (id: DefiAfricanite): Animal =>
  DEFIS_AFRICANITE.find(d => d.id === id)?.animal ?? 'jadore'

/** Défi du jour pour l'AFFICHAGE seulement, calculé comme le serveur
 *  (`services/africanite.rs::defi_du_jour` : jours depuis 1970, en UTC, modulo 4).
 *  Le serveur reste seul juge de ce qu'un statut relève. */
export const defiDuJourAffiche = (maintenant = Date.now()): DefiAfricanite =>
  DEFIS_AFRICANITE[((Math.floor(maintenant / 86_400_000) % 4) + 4) % 4]!.id
