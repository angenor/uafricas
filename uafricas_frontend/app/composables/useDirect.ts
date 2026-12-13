/**
 * Le direct (feature 018) : Match en direct (deux pays, un chrono, une barre de
 * score) et Grand Quiz (questions pour tous en même temps, à élimination).
 *
 * L'état se RELIT à intervalle court (3 s pour un match, 1 s pour un quiz) :
 * un petit JSON, sans WebSocket. Le chrono se recale sur `serveur_maintenant`,
 * jamais sur l'horloge du téléphone.
 */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type CampDirect = 'a' | 'b'
export type PhaseMatch = 'a_venir' | 'en_cours' | 'sprint' | 'termine' | 'annule'
export type PhaseQuiz = 'attente' | 'question' | 'revelation' | 'termine' | 'annule'

export interface PaysBrefAPI { id: string, nom: string, code_iso2: string | null }

export interface MatchPublicAPI {
  id: string
  titre: string
  theme: string
  format: 'pays' | 'createurs'
  debut_at: string
  fin_at: string
  sprint_at: string
  pays_a: PaysBrefAPI
  pays_b: PaysBrefAPI
  createur_a: string | null
  createur_b: string | null
}

export interface EtatMatchAPI {
  phase: PhaseMatch
  serveur_maintenant: string
  debut_at: string
  fin_at: string
  sprint_at: string
  points_a: number
  points_b: number
  soutiens_a: number
  soutiens_b: number
  vainqueur: CampDirect | null
  mon_camp: CampDirect | null
}

export interface MatchDetailAPI { match: MatchPublicAPI, etat: EtatMatchAPI }

export interface JetonDirectAPI { url: string, jeton: string, salle: string, peut_publier: boolean }

export interface ResultatQuizAPI {
  vainqueurs: { nom: string, pays: string | null }[]
  pays: { pays: string, survivants: number, bonnes: number }[]
}

export interface EtatQuizAPI {
  phase: PhaseQuiz
  serveur_maintenant: string
  id: string
  titre: string
  debut_at: string
  nombre_questions: number
  numero: number
  fin_phase_at: string | null
  question?: { enonce: string, propositions: string[] }
  revelation?: { bonne_reponse: number, part_correcte: number, survivants: number, neutralisee: boolean }
  survivants_par_pays: { pays: string, survivants: number }[]
  inscrits: number
  moi: { inscrit: boolean, elimine_a: number | null, repondu: boolean, correcte: boolean | null } | null
  resultat?: ResultatQuizAPI
}

export interface QuizListeAPI {
  id: string
  titre: string
  debut_at: string
  nombre_questions: number
  duree_question_s: number
  pause_s: number
  close_at: string | null
  inscrits: number
}

export const useDirect = () => {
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
    listerMatchs: async () => (await appel<MatchDetailAPI[]>('/directs')) ?? [],
    obtenirMatch: (id: string) => appel<MatchDetailAPI>(`/directs/${id}`),
    etatMatch: (id: string) => appel<EtatMatchAPI>(`/directs/${id}/etat`),
    voter: (id: string, camp: CampDirect) => appel<EtatMatchAPI>(`/directs/${id}/voter`, { method: 'POST', body: { camp } }),
    jeton: (id: string) => appel<JetonDirectAPI>(`/directs/${id}/jeton`),
    listerQuiz: async () => (await appel<QuizListeAPI[]>('/quiz')) ?? [],
    etatQuiz: (id: string) => appel<EtatQuizAPI>(`/quiz/${id}/etat`),
    inscrire: (id: string) => appel<EtatQuizAPI>(`/quiz/${id}/inscription`, { method: 'POST' }),
    repondre: (id: string, numero: number, proposition: number) =>
      appel<{ enregistree: boolean }>(`/quiz/${id}/repondre`, { method: 'POST', body: { numero, proposition } }),
  }
}

/**
 * Horloge recalée sur le serveur : `decalage` = heure serveur − heure locale,
 * mesuré à chaque lecture d'état. `maintenant` avance chaque seconde (ou plus
 * vite si `pasMs` le demande) pour faire tourner les chronos entre deux lectures.
 */
export const useHorlogeServeur = (pasMs = 250) => {
  const decalage = ref(0)
  const maintenant = ref(Date.now())
  let minuteur: ReturnType<typeof setInterval> | null = null
  onMounted(() => { minuteur = setInterval(() => { maintenant.value = Date.now() + decalage.value }, pasMs) })
  onBeforeUnmount(() => { if (minuteur) clearInterval(minuteur) })
  const recaler = (serveur: string) => {
    decalage.value = new Date(serveur).getTime() - Date.now()
    maintenant.value = Date.now() + decalage.value
  }
  /** Secondes restantes jusqu'à `iso`, jamais négatives. */
  const restant = (iso: string | null | undefined) =>
    iso ? Math.max(0, Math.ceil((new Date(iso).getTime() - maintenant.value) / 1000)) : 0
  return { maintenant, recaler, restant }
}

/** « 4:05 », « 0:09 ». Au-delà d'une heure : « 2 h 05 ». */
export const formatChrono = (s: number) => {
  if (s >= 3600) return `${Math.floor(s / 3600)} h ${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}`
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

/** Drapeau emoji depuis un code ISO2 (repli : rien). */
export const drapeau = (iso: string | null | undefined) =>
  iso && iso.length === 2 ? String.fromCodePoint(...[...iso.toUpperCase()].map(c => 0x1F1E6 + c.charCodeAt(0) - 65)) : ''

export const messageErreurDirect = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error ?? ''
  return brut.replace(/^(Conflit|Validation|Acces interdit|Non trouve)\s*:\s*/i, '') || 'Une erreur est survenue, réessayez.'
}
