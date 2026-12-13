/**
 * « Pose le pays » (feature 020) : combinaisons zone × indice, lancement
 * d'une série. La série se joue ensuite par les appels de partie de `useJeu`
 * (suivante, repondre) : la correction reste tenue par le serveur.
 */
import type { PartieAPI, RecordPoseAPI } from '~/composables/useJeu'

export type ZonePose = 'afrique' | 'nord' | 'ouest' | 'centre' | 'est' | 'australe'
export type IndicePose = 'nom' | 'capitale' | 'drapeau' | 'silhouette'

export interface ZonePoseAPI {
  code: ZonePose
  libelle: string
  /** Codes ISO2 en minuscules. */
  pays: string[]
}

export interface CombinaisonPoseAPI {
  zone: ZonePose
  indice: IndicePose
  /** Sous 3, la combinaison n'est pas jouable. */
  disponibles: number
  /** Questions d'une série : min(10, disponibles). */
  taille: number
  record: RecordPoseAPI | null
}

export interface CombinaisonsPoseAPI {
  zones: ZonePoseAPI[]
  combinaisons: CombinaisonPoseAPI[]
}

export const LIBELLES_INDICE: Record<IndicePose, { libelle: string, aide: string, icone: string }> = {
  nom: { libelle: 'Par le nom', aide: '« Où se trouve le Ghana ? »', icone: 'fa-solid fa-location-dot' },
  capitale: { libelle: 'Par la capitale', aide: '« Dont la capitale est Accra »', icone: 'fa-solid fa-landmark' },
  drapeau: { libelle: 'Par le drapeau', aide: 'Le drapeau seul, sans le nom', icone: 'fa-solid fa-flag' },
  silhouette: { libelle: 'Par la silhouette', aide: 'L\'ombre du pays, parmi quatre noms', icone: 'fa-solid fa-shapes' },
}

export const MINIMUM_SERIE_POSE = 3

/** « 48,2 s » ou « 1 min 12 s ». */
export const formaterTemps = (ms: number): string => {
  const s = ms / 1000
  if (s < 60) return `${s.toFixed(1).replace('.', ',')} s`
  return `${Math.floor(s / 60)} min ${String(Math.round(s % 60)).padStart(2, '0')} s`
}

export const usePoseLePays = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { appelAuth } = useJeu()

  /** GET /api/jeu/pose/combinaisons : public ; les records si le membre est connecté. */
  const chargerCombinaisons = async (): Promise<CombinaisonsPoseAPI | null> => {
    if (userStore.accessToken) return appelAuth<CombinaisonsPoseAPI>('/pose/combinaisons')
    const res = await $fetch<{ data: CombinaisonsPoseAPI | null }>(`${apiBase}/api/jeu/pose/combinaisons`)
    return res.data
  }

  /** POST /api/jeu/pose/parties : 409 sous 3 épreuves disponibles. */
  const lancer = (zone: ZonePose, indice: IndicePose) =>
    appelAuth<PartieAPI>('/pose/parties', { method: 'POST', body: { zone, indice } })

  return { chargerCombinaisons, lancer }
}
