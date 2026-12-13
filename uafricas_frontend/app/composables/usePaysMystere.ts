/**
 * Pays mystère (feature 021) : deviner un pays caché, guidé par la distance,
 * la direction, le sens et des indices. Les essais passent par
 * `POST /api/jeu/parties/{id}/essai` ; le pays attendu n'arrive qu'avec la
 * correction, à la fin de la manche.
 */
import type { CorrectionAPI, PartieAPI } from '~/composables/useJeu'
import type { ZonePose } from '~/composables/usePoseLePays'

export interface ZoneMystereAPI {
  code: ZonePose
  libelle: string
  pays: string[]
  /** Pays mystères servables dans la zone ; sous 3, elle n'est pas jouable. */
  disponibles: number
}

export interface EssaiFauxAPI {
  numero: number
  pays: string
  nom: string
  distance_km: number
  /** « au sud-est », « à l'ouest »… */
  direction: string
  /** `null` au premier essai. */
  plus_chaud: boolean | null
  indice: string | null
  essais_restants: number
}

export interface ResultatEssaiAPI {
  termine: boolean
  essai?: EssaiFauxAPI
  correction?: CorrectionAPI
}

export const ESSAIS_MAX_MYSTERE = 6
export const MINIMUM_SERIE_MYSTERE = 3

/** Score selon l'essai où le pays est trouvé (décision du porteur). */
export const scoreSelonEssais = (n: number) => (n <= 2 ? 4 : n <= 4 ? 2 : n <= 6 ? 1 : 0)

/** Couleur d'un essai selon sa distance : du rouge (brûlant) au bleu (glacé). */
export const couleurChaleur = (km: number): string => {
  if (km < 500) return '#b91c1c'
  if (km < 1000) return '#ea580c'
  if (km < 2000) return '#f59e0b'
  if (km < 3500) return '#60a5fa'
  return '#2563eb'
}

export const usePaysMystere = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const { appelAuth } = useJeu()

  /** GET /api/jeu/mystere/zones (public). */
  const chargerZones = async (): Promise<ZoneMystereAPI[]> => {
    const res = await $fetch<{ data: ZoneMystereAPI[] | null }>(`${apiBase}/api/jeu/mystere/zones`)
    return res.data ?? []
  }

  /** POST /api/jeu/mystere/parties : 409 sous 3 pays disponibles. */
  const lancer = (zone: ZonePose) =>
    appelAuth<PartieAPI>('/mystere/parties', { method: 'POST', body: { zone } })

  /** POST /api/jeu/parties/{id}/essai */
  const essayer = (partieId: string, rang: number, pays: string) =>
    appelAuth<ResultatEssaiAPI>(`/parties/${partieId}/essai`, { method: 'POST', body: { rang, pays } })

  return { chargerZones, lancer, essayer }
}
