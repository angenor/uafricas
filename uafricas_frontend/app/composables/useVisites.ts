/**
 * Visites guidées de sites africains (feature 023).
 *
 * Le serveur juge tout : où sont les détails, quand le quiz part, combien
 * d'étoiles. Ce composable ne fait que transmettre. En particulier, un point
 * « à trouver » n'a ni `u`, ni `v`, ni libellé, ni explication : ils
 * n'arrivent qu'une fois le point trouvé ou passé.
 */
import type { PresentationAPI } from '~/composables/useJeu'

export interface PaysCourtAPI { iso: string, nom: string }
export interface SiteCourtAPI { id: string, nom: string, fiche_pays_id: string }

export interface VisiteListeAPI {
  id: string
  slug: string
  titre: string
  accroche: string | null
  vignette_url: string | null
  pays: PaysCourtAPI
  region: string | null
  site: SiteCourtAPI
  duree_minutes: number
  difficulte: number
  nombre_arrets: number
  mes_etoiles: number | null
}

export interface ListeVisitesAPI {
  par_pays: Record<string, number>
  visites: VisiteListeAPI[]
}

export interface VisitePresentationAPI {
  id: string
  slug: string
  titre: string
  accroche: string | null
  introduction: string
  vignette_url: string | null
  pays: PaysCourtAPI
  site: SiteCourtAPI
  duree_minutes: number
  difficulte: number
  nombre_arrets: number
  nombre_quiz: number
  ma_tentative: { id: string, etat: string, arrets_franchis: number } | null
  terminee: boolean
}

export type StatutArret = 'franchi' | 'courant' | 'a_venir'
export type StatutPoint = 'a_trouver' | 'trouve' | 'passe'

export interface PointServiAPI {
  id: string
  indice: string
  obligatoire: boolean
  statut: StatutPoint
  libelle?: string
  explication?: string
  u?: number
  v?: number
}

export interface CreditArretAPI {
  arret: string
  auteur: string | null
  licence_libelle: string | null
  source_url: string | null
}

export interface ArretCourantAPI {
  id: string
  ordre: number
  titre: string
  narration: string
  nature: 'panorama' | 'photo'
  media_url: string
  largeur: number
  hauteur: number
  texte_alternatif: string
  vue_u: number | null
  vue_v: number | null
  points: PointServiAPI[]
  essais_manques: number
  indices_renforces: Array<{ point_id: string, texte: string }>
  passer_dispo: boolean
  quiz: { present: boolean, servi: boolean, repondu: boolean, rang: number | null }
  resolu: boolean
  credit: CreditArretAPI | null
}

export interface EtatTentativeAPI {
  tentative_id: string
  visite_id: string
  slug: string
  etat: 'en_cours' | 'terminee'
  partie_id: string | null
  arrets: Array<{ id: string, ordre: number, titre: string, statut: StatutArret }>
  arret_courant: ArretCourantAPI | null
}

export interface ResultatViseeAPI {
  trouve: boolean
  point: { id: string, libelle: string, explication: string, u: number, v: number } | null
  etat: EtatTentativeAPI
}

export interface BilanVisiteAPI {
  visite_id: string
  slug: string
  titre: string
  etoiles: number
  bonnes: number
  comptees: number
  gain: { prime_completion: number, prime_etoiles: number, total: number }
  premiere_completion: boolean
  meilleures_etoiles: number
  credits: CreditArretAPI[]
  site: SiteCourtAPI
}

export interface FiltresVisites {
  pays?: string | null
  region?: string | null
  difficulte?: number | null
}

export const useVisites = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  /** Appel au jeu, jeton joint s'il existe, rejoué une fois après rafraîchissement sur 401. */
  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown>, query?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, { ...options, headers: entetes() })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number, statusCode?: number })?.status
        ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const poster = <T>(chemin: string, body?: Record<string, unknown>) => appel<T>(chemin, { method: 'POST', body })

  return {
    lister: (filtres: FiltresVisites = {}) =>
      appel<ListeVisitesAPI>('/visites', {
        query: Object.fromEntries(Object.entries(filtres).filter(([, v]) => v != null && v !== '')),
      }),
    presentation: (slug: string) => appel<VisitePresentationAPI>(`/visites/${encodeURIComponent(slug)}`),
    visiteDuSite: (siteId: string) => appel<string | null>(`/sites/${siteId}/visite`),
    commencer: (visiteId: string) => poster<EtatTentativeAPI>(`/visites/${visiteId}/tentatives`),
    viser: (tid: string, arret: string, u: number, v: number) =>
      poster<ResultatViseeAPI>(`/visites/tentatives/${tid}/arrets/${arret}/viser`, { u, v }),
    passer: (tid: string, arret: string, point: string) =>
      poster<EtatTentativeAPI>(`/visites/tentatives/${tid}/arrets/${arret}/points/${point}/passer`),
    servirQuiz: (tid: string, arret: string) =>
      poster<{ presentation: PresentationAPI, etat: EtatTentativeAPI }>(`/visites/tentatives/${tid}/arrets/${arret}/quiz`),
    franchir: (tid: string, arret: string) =>
      poster<EtatTentativeAPI>(`/visites/tentatives/${tid}/arrets/${arret}/franchir`),
    terminer: (tid: string) => poster<BilanVisiteAPI>(`/visites/tentatives/${tid}/terminer`),
  }
}
