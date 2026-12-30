import type { InjectionKey, Ref } from 'vue'

/**
 * Les douze animaux du fil (note « Le fil AfricanS v2 », partie 7), dans
 * l'ordre de la ronde. Même liste que `services/reaction.rs` et que le CHECK
 * de la migration 82 : les trois se tiennent.
 */
export const ANIMAUX = [
  'jaime', 'jadore', 'fierte', 'rire', 'emerveille', 'tendresse',
  'bravo', 'bizarre', 'triste', 'pasaime', 'force', 'recueil',
] as const
export type Animal = typeof ANIMAUX[number]

/** Animaux arrivés récemment : un point orange les signale dans la ronde. */
export const ANIMAUX_NOUVEAUX: readonly Animal[] = ['force', 'recueil']

/** Ronde sobre d'un lieu de mémoire ou d'un avis de recherche. */
export const RONDES_SOBRES = {
  memoire: ['triste', 'recueil', 'force'],
  personne: ['tendresse', 'force'],
  merci: ['bravo', 'jadore', 'tendresse', 'force'],
} as const satisfies Record<string, readonly Animal[]>
export type Sobre = keyof typeof RONDES_SOBRES

export interface ResumeReactions {
  /** Réactions données, « J'aime pas » jamais compté. */
  total: number
  /** Les trois animaux les plus donnés. */
  tetes: Animal[]
  /** La réaction du lecteur, servie à lui seul. */
  mien: Animal | null
}

export interface CibleReaction { type: string, id: string }

/** Ce qu'une carte du fil donne à ses réactions (fourni par `CarteDuFil`). */
export interface ContexteReactions {
  cible: CibleReaction
  sobre: Sobre | null
  resume: Ref<ResumeReactions>
}

export const CLE_REACTIONS_FIL: InjectionKey<ContexteReactions> = Symbol('reactions-fil')

export const RESUME_VIDE: ResumeReactions = { total: 0, tetes: [], mien: null }

export const rondeDe = (sobre: Sobre | null): readonly Animal[] => (sobre ? RONDES_SOBRES[sobre] : ANIMAUX)

/**
 * Les trois animaux montrés sous la carte : les trois premiers de la ronde ;
 * si le lecteur en a choisi un autre, il prend la troisième place (note,
 * partie 7), pour qu'il voie toujours ce qu'il a donné.
 */
export function animauxRapides(ronde: readonly Animal[], mien: Animal | null): Animal[] {
  const trois = ronde.slice(0, 3)
  if (!mien || trois.includes(mien)) return [...trois]
  return [...trois.slice(0, 2), mien]
}
