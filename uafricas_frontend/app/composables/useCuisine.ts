/**
 * En cuisine (feature 029) : un plat = une recette des fiches pays mise en jeu.
 * Routes : `GET /api/jeu/cuisine`, `GET /api/jeu/cuisine/{slug}`,
 * `GET /api/jeu/cuisine/ingredients[/{slug}]` (publiques,
 * jeton joint s'il existe), `POST /api/jeu/cuisine/{slug}/epreuve` (membre).
 */
import type { PartieAPI } from '~/composables/useJeu'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type RegionOrigine = 'afrique' | 'ameriques' | 'asie' | 'proche_orient' | 'europe' | 'local'

export const LIBELLES_REGION: Record<RegionOrigine, string> = {
  afrique: 'Afrique',
  ameriques: 'Amériques',
  asie: 'Asie',
  proche_orient: 'Proche-Orient',
  europe: 'Europe',
  local: 'Produit local',
}

/** Une pastille par région d'origine, aux jetons du carnet (étal et fiches). */
export const PASTILLES_REGION: Record<RegionOrigine, string> = {
  afrique: 'bg-af-vert',
  ameriques: 'bg-af-chocolat',
  asie: 'bg-af-indigo',
  proche_orient: 'bg-af-or',
  europe: 'bg-af-atone',
  local: 'bg-af-bordure',
}

export interface PlatResumeAPI {
  slug: string
  titre: string
  pays: { iso: string, nom: string }
  photo: string | null
  accroche: string
  epreuves_jouables: number
  maitrise: boolean | null
}

export interface IngredientEtalAPI {
  slug: string
  nom: string
  region: RegionOrigine
  origine: string
  /** Photo servie par le frontend (`/medias-cuisine/…`), seed 025. */
  photo_url: string | null
  dans_le_plat: boolean
}

export interface IngredientResumeAPI {
  slug: string
  nom: string
  region: RegionOrigine
  photo_url: string | null
}

/** La fiche d'un ingrédient (migration 65). Producteurs : ISO2 majuscules. */
export interface IngredientFicheAPI {
  slug: string
  nom: string
  region: RegionOrigine
  origine: string
  photo_url: string | null
  credit_photo: string | null
  source_photo_url: string | null
  nom_scientifique: string | null
  noms_locaux: string[]
  climat: string | null
  producteurs: string[]
  proprietes: string | null
  usages: string | null
  sources: string[]
  plats: { slug: string, titre: string, pays_iso: string | null, pays_nom: string }[]
}

export interface PlatDetailAPI {
  slug: string
  titre: string
  pays: { iso: string, nom: string }
  accroche: string
  photo: string | null
  credit_photo: string | null
  source_photo: string | null
  histoire: string | null
  etapes: string[]
  lien_recette: string
  etal: IngredientEtalAPI[]
  epreuves_jouables: number
}

/** « Marché fait » : préférence de confort, gardée dans ce navigateur. */
const CLE_MARCHES = 'uafricas.cuisine.marches'

export const lireMarches = (): Set<string> => {
  try {
    return new Set(JSON.parse(localStorage.getItem(CLE_MARCHES) ?? '[]') as string[])
  }
  catch {
    return new Set()
  }
}

export const noterMarche = (slug: string) => {
  try {
    const s = lireMarches()
    s.add(slug)
    localStorage.setItem(CLE_MARCHES, JSON.stringify([...s]))
  }
  catch { /* navigation privée : sans conséquence */ }
}

export const useCuisine = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  const appel = async <T>(chemin: string, method: 'GET' | 'POST' = 'GET'): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, { method, headers: entetes() })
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

  return {
    lister: () => appel<PlatResumeAPI[]>('/cuisine'),
    obtenir: (slug: string) => appel<PlatDetailAPI>(`/cuisine/${encodeURIComponent(slug)}`),
    listerIngredients: () => appel<IngredientResumeAPI[]>('/cuisine/ingredients'),
    obtenirIngredient: (slug: string) => appel<IngredientFicheAPI>(`/cuisine/ingredients/${encodeURIComponent(slug)}`),
    passerEpreuve: (slug: string) => appel<PartieAPI>(`/cuisine/${encodeURIComponent(slug)}/epreuve`, 'POST'),
  }
}
