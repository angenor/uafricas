/**
 * AfroLang, étape 2 : les rencontres à heure fixe (migration 79).
 *
 * Une rencontre se tient dans une salle privée créée pour elle. Entrer : le
 * serveur vérifie l'heure et la place (`POST …/entrer`), puis la salle en direct
 * de la maquette s'ouvre sur `/afrolang#/salle/{id}` et redemande elle-même le
 * jeton de la salle (`app/afrolang-pont/salle.js`).
 * Le code d'une rencontre privée n'est rendu qu'à sa création : la page le garde
 * le temps de l'onglet (`sessionStorage`) pour que le guide le donne.
 */
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface Rencontre {
  id: string
  code: string
  langue: string
  type: 'cours' | 'causerie' | 'atelier' | 'pratique'
  pour: 'adultes' | 'enfants' | 'tous' | null
  titre: string
  niveau: string
  debut: number
  duree: number
  places: number
  pris: number
  prive: boolean
  annulee: boolean
  finie: boolean
  guide: string
  guide_photo: string
  suis_guide: boolean
  ma_place: boolean
}

interface Entree {
  salle_privee_id: string
  jeton: string
  expire_at: string
}

/** Minutes avant l'heure où l'on peut entrer (`OUVERTURE_AVANT_MIN`, `afrolang_espace.rs`). */
export const OUVERTURE_AVANT_MIN = 10

const CLE_CODE = (id: string) => `afrolang-code-${id}`

/** Message du serveur, sans le préfixe technique (« Conflit: … »). */
export const messageErreurRencontre = (e: unknown): string | null => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut?.replace(/^(Conflit|Validation|Acces interdit|Non trouve|Non autorise|Limite atteinte|Erreur base de donnees)\s*:\s*/, '') || null
}

export const garderCodeRencontre = (id: string, code: string) => {
  try { sessionStorage.setItem(CLE_CODE(id), code) } catch { /* stockage bloqué */ }
}

export const lireCodeRencontre = (id: string): string => {
  try { return sessionStorage.getItem(CLE_CODE(id)) || '' } catch { return '' }
}

export const useRencontres = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()

  const appeler = async <T>(chemin: string, options: Record<string, unknown> = {}): Promise<T> => {
    const r = await $fetch<ApiResponse<T>>(`${apiBase}/api/afrolang/espace${chemin}`, {
      ...options,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    return r.data as T
  }

  return {
    lire: (id: string) => appeler<Rencontre>(`/rencontres/${id}`),
    reserver: (id: string) => appeler<object>(`/moi/reservations/${id}`, { method: 'PUT' }),
    rendre: (id: string) => appeler<object>(`/moi/reservations/${id}`, { method: 'DELETE' }),
    annuler: (id: string) => appeler<object>(`/salles/${id}`, { method: 'DELETE' }),
    rejoindre: (code: string) =>
      appeler<{ id: string, code: string, titre: string }>('/rencontres/code', { method: 'POST', body: { code } }),
    /** Vérifie qu'on peut entrer maintenant, puis rend l'adresse de la salle en direct. */
    entrer: async (id: string): Promise<string> => {
      await appeler<Entree>(`/rencontres/${id}/entrer`, { method: 'POST' })
      return `/afrolang#/salle/${id}`
    },
  }
}
