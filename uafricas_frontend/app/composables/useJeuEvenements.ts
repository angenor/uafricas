/**
 * Les événements (feature 019) : Journée d'un pays et Fresque d'Afrique.
 * Mémoire des familles et défis vidéo passent par les concours (`useConcours`).
 */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type PhaseJournee = 'a_venir' | 'aujourdhui' | 'passee'

export interface JourneeAPI {
  id: string
  pays_id: string
  pays: string
  code_iso2: string | null
  jour: string
  titre: string
  accroche: string
  multiplicateur: number
  concours_id: string | null
  etat: 'brouillon' | 'publiee' | 'annulee'
}

export interface JourneeDetailAPI {
  journee: JourneeAPI
  phase: PhaseJournee
  modules: { code: string, libelle: string, icone: string | null, epreuves: number }[]
  concours: { id: string, titre: string } | null
  j_ai_joue: boolean
  joueurs: number
}

export type PhaseFresque = 'a_venir' | 'ouverte' | 'terminee' | 'annulee'

export interface FresqueAPI {
  id: string
  titre: string
  debut_at: string
  duree_heures: number
  delai_pose_s: number
  largeur: number
  hauteur: number
  etat: string
  close_at: string | null
}

export interface MoiFresqueAPI {
  peut_poser: boolean
  spectateur: boolean
  prochaine_pose_at: string | null
  poses: number
}

export interface FresqueCompleteAPI {
  fresque: FresqueAPI
  phase: PhaseFresque
  fin_at: string
  serveur_maintenant: string
  image: string
  masque: string
  curseur: number
  participants: number
  moi: MoiFresqueAPI | null
}

export interface RattrapageFresqueAPI {
  phase: PhaseFresque
  serveur_maintenant: string
  poses: { id: number, x: number, y: number, couleur: number | null }[]
  curseur: number
  recharger: boolean
  participants: number
}

/** Les 16 couleurs de la fresque, de la terre au fleuve. L'index est ce que stocke le serveur. */
export const PALETTE_FRESQUE = [
  '#FFFFFF', '#E4E4E4', '#888888', '#222222',
  '#FFA7D1', '#E50000', '#E59500', '#A06A42',
  '#E5D900', '#94E044', '#02BE01', '#00D3DD',
  '#0083C7', '#0000EA', '#CF6EE4', '#820080',
]

export const useJeuEvenements = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, {
      ...options,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) {
        return (await lancer()).data
      }
      throw e
    }
  }

  return {
    listerJournees: async () => (await appel<JourneeAPI[]>('/journees')) ?? [],
    obtenirJournee: (id: string) => appel<JourneeDetailAPI>(`/journees/${id}`),
    obtenirFresque: (id: string) => appel<FresqueCompleteAPI>(`/fresques/${id}`),
    rattraperFresque: (id: string, depuis: number) => appel<RattrapageFresqueAPI>(`/fresques/${id}/poses?depuis=${depuis}`),
    poser: (id: string, x: number, y: number, couleur: number) =>
      appel<{ prochaine_pose_at: string }>(`/fresques/${id}/poses`, { method: 'POST', body: { x, y, couleur } }),
  }
}

/** « samedi 12 décembre » : le jour J, lu en UTC comme le serveur le compte. */
export const dateJournee = (jour: string) =>
  new Date(`${jour}T12:00:00Z`).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC' })

export const messageErreurEvenement = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error ?? ''
  return brut.replace(/^(Conflit|Validation|Acces interdit|Non trouve|Limite atteinte)\s*:\s*/i, '') || 'Une erreur est survenue, réessayez.'
}
