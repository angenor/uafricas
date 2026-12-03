/**
 * Bataille des alliances, côté public et membre (feature 017, US7) : joutes
 * amicales entre deux peuples liés par une alliance à plaisanterie.
 */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type Camp = 'a' | 'b'

export interface RepliquePubliqueAPI {
  id: string
  camp: Camp
  auteur_id: string
  auteur: string
  texte: string
  audio_url: string | null
  /** Après son propre vote, ou à la clôture de la manche. */
  voix?: number
  gagnante: boolean
}

export interface MaRepliqueAPI {
  id: string
  texte: string
  audio_url: string | null
  etat: 'en_attente' | 'publiee' | 'rejetee' | 'suspendue'
  motif_rejet: string | null
}

export interface MancheJouteAPI {
  numero: number
  defi: string
  ouverte_at: string
  echeance_at: string
  etat: 'a_venir' | 'ouverte' | 'close'
  issue: 'a' | 'b' | 'egalite' | 'nulle' | null
  repliques: RepliquePubliqueAPI[]
  ma_replique: MaRepliqueAPI | null
  mon_vote: string | null
}

export interface JouteDetailAPI {
  joute: { id: string, titre: string, ouverture_at: string, duree_manche_heures: number, etat: string, close_at: string | null }
  alliance: { id: string, peuple_a: string, peuple_b: string, description: string, pays: string | null }
  mon_camp: Camp | null
  manches: MancheJouteAPI[]
  score: { a: number, b: number }
  vainqueur: Camp | null
  close: boolean
}

export interface JouteListeeAPI {
  id: string
  titre: string
  peuple_a: string
  peuple_b: string
  ouverture_at: string
  duree_manche_heures: number
  vainqueur: Camp | null
  close_at: string | null
}

/** Les règles du ton, affichées avant la première réplique (spec, cas limites). */
export const REGLES_ALLIANCE = [
  'La taquinerie reste bienveillante : on se moque avec affection, jamais avec mépris.',
  'Pas de sujet politique ou religieux qui divise, pas d\'attaque contre une personne.',
  'Chaque réplique est relue avant publication ; une réplique hors du ton est refusée avec son motif.',
  'Une réplique gagnante peut être publiée dans Codimoi à votre nom.',
]

export const useAlliances = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown> | FormData } = {},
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

  const lister = async () => (await appel<JouteListeeAPI[]>('/joutes')) ?? []
  const obtenir = (id: string) => appel<JouteDetailAPI>(`/joutes/${id}`)

  /** Soumet une réplique ; `camp` n'est lu qu'à la première réplique de la joute. */
  const soumettre = (id: string, numero: number, texte: string, camp: Camp | null, audio: File | null) => {
    const corps = new FormData()
    corps.append('numero', String(numero))
    corps.append('texte', texte)
    if (camp) corps.append('camp', camp)
    if (audio) corps.append('audio', audio)
    return appel<MaRepliqueAPI>(`/joutes/${id}/repliques`, { method: 'POST', body: corps })
  }

  /** Vote pour une réplique ; renvoie la joute à jour. */
  const voter = (id: string, numero: number, repliqueId: string) =>
    appel<JouteDetailAPI>(`/joutes/${id}/manches/${numero}/voter`, { method: 'POST', body: { replique_id: repliqueId } })

  const signaler = (repliqueId: string, motif: string) =>
    appel<{ signale: boolean }>(`/repliques/${repliqueId}/signaler`, { method: 'POST', body: { motif } })

  return { lister, obtenir, soumettre, voter, signaler }
}

/** Message d'erreur lisible, sans le préfixe technique du serveur. */
export const messageErreurAlliance = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error ?? ''
  return brut.replace(/^(Conflit|Validation|Acces interdit|Non trouve)\s*:\s*/i, '') || 'Une erreur est survenue, réessayez.'
}
