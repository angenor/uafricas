/**
 * « Puzzle de la carte » (feature 021, US3) : zones et records, lancement
 * d'un puzzle, fin de puzzle.
 *
 * Le chrono officiel est tenu par le serveur : il démarre au lancement et
 * s'arrête à `terminer`. Le client ne fait que compter les erreurs ; il n'y a
 * aucun score par pièce, seulement une prime de première complétion d'une zone.
 */
import type { ZonePose } from '~/composables/usePoseLePays'

export type ZonePuzzle = ZonePose

export interface RecordPuzzleAPI {
  zone: ZonePuzzle
  temps_ms: number
  erreurs: number
  atteint_at: string
}

export interface ZonePuzzleAPI {
  code: ZonePuzzle
  libelle: string
  /** Codes ISO2 en minuscules : une pièce par pays. */
  pays: string[]
  record: RecordPuzzleAPI | null
}

export interface PuzzleLanceAPI {
  id: string
  zone: ZonePuzzle
  /** Nombre de pièces. */
  pieces: number
}

export interface BilanPuzzleAPI {
  zone: ZonePuzzle
  /** Temps mesuré par le serveur, du lancement à la fin. */
  temps_ms: number
  erreurs: number
  /** `suspecte` : moins d'une seconde par pièce, ni record ni prime. */
  etat: 'terminee' | 'suspecte'
  nouveau_record: boolean
  record: RecordPuzzleAPI | null
  /** 10 la première fois qu'une zone est complétée, sinon 0. */
  prime: number
}

export const usePuzzle = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { appelAuth } = useJeu()

  /** GET /api/jeu/puzzle/records : public ; les records si le membre est connecté. */
  const chargerZones = async (): Promise<ZonePuzzleAPI[]> => {
    if (userStore.accessToken) return (await appelAuth<ZonePuzzleAPI[]>('/puzzle/records')) ?? []
    const res = await $fetch<{ data: ZonePuzzleAPI[] | null }>(`${apiBase}/api/jeu/puzzle/records`)
    return res.data ?? []
  }

  /** POST /api/jeu/puzzle/parties : démarre le chrono ; un puzzle encore ouvert est abandonné. */
  const lancer = (zone: ZonePuzzle) =>
    appelAuth<PuzzleLanceAPI>('/puzzle/parties', { method: 'POST', body: { zone } })

  /** POST /api/jeu/puzzle/parties/{id}/terminer */
  const terminer = (id: string, erreurs: number) =>
    appelAuth<BilanPuzzleAPI>(`/puzzle/parties/${id}/terminer`, { method: 'POST', body: { erreurs } })

  return { chargerZones, lancer, terminer }
}
