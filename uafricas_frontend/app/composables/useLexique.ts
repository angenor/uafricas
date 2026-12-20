/**
 * Lexique collaboratif d'Afrolang (migration 70).
 *
 * Une entrée = une signification et ses mots validés, toutes langues réunies.
 * Un mot se propose, se valide et se refuse seul, dans sa langue. Les langues
 * proposées sont celles des salles publiques (`useAfrolang().listerLangues`).
 */
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface PageLexique<T> {
  data: T[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

export interface MotLexique {
  id: string
  langue: string
  mot: string
  prononciation: string | null
  exemple: string | null
}

export interface EntreeLexique {
  signification: string
  mots: MotLexique[]
}

export interface LangueLexique {
  langue: string
  nombre: number
}

export interface MaPropositionLexique extends MotLexique {
  signification: string
  etat: 'en_attente' | 'valide' | 'refuse'
  motif_refus: string | null
  created_at: string
}

export interface MotPropose {
  langue: string
  mot: string
  prononciation: string
  exemple: string
}

/** Bornes de saisie : celles de `handlers/afrolang_lexique.rs`. */
export const LIMITES_LEXIQUE = { signification: 200, mot: 100, prononciation: 100, exemple: 300, mots: 10 } as const

/** Message du serveur, sans le préfixe technique (« Conflit: … »). */
export const messageErreurLexique = (e: unknown): string | null => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut?.replace(/^(Conflit|Validation|Acces interdit|Non trouve|Non autorise|Limite atteinte)\s*:\s*/, '') || null
}

export const useLexique = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()

  const appeler = async <T>(chemin: string, options: Record<string, unknown> = {}): Promise<T> => {
    const r = await $fetch<ApiResponse<T>>(`${apiBase}/api/afrolang/lexique${chemin}`, {
      ...options,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    return r.data as T
  }

  return {
    lister: (query: { recherche?: string, langue?: string, page?: number, par_page?: number }) =>
      appeler<PageLexique<EntreeLexique>>('', { query }),
    listerLanguesPresentes: () => appeler<LangueLexique[]>('/langues'),
    listerMesMots: (page: number) =>
      appeler<PageLexique<MaPropositionLexique>>('/moi', { query: { page, par_page: 20 } }),
    proposer: (signification: string, mots: MotPropose[]) =>
      appeler<{ ids: string[] }>('', { method: 'POST', body: { signification, mots } }),
    retirer: (id: string) => appeler<{ id: string }>(`/mots/${id}`, { method: 'DELETE' }),
  }
}
