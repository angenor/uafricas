/**
 * Les Découvertes (feature 028) : l'atelier des inventeurs.
 * Routes : `GET /api/jeu/decouvertes`, `GET /api/jeu/decouvertes/{slug}` (publiques,
 * jeton joint s'il existe), `POST /api/jeu/decouvertes/{slug}/epreuve` (membre).
 */
import type { PartieAPI } from '~/composables/useJeu'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type DomaineDecouverte =
  | 'mathematiques' | 'metallurgie' | 'architecture' | 'savoir'
  | 'medecine' | 'chimie' | 'energie' | 'datation' | 'telecommunications'

export const LIBELLES_DOMAINE: Record<DomaineDecouverte, string> = {
  mathematiques: 'Mathématiques',
  metallurgie: 'Métallurgie',
  architecture: 'Architecture',
  savoir: 'Transmettre le savoir',
  medecine: 'Médecine',
  chimie: 'Chimie',
  energie: 'Énergie',
  datation: 'Dater le passé',
  telecommunications: 'Télécommunications',
}

export interface DecouverteResumeAPI {
  slug: string
  titre: string
  objet: string
  domaine: DomaineDecouverte
  epoque: string
  annee_tri: number
  schema_url: string
  schema_alt: string
  nb_etapes: number
  epreuves_jouables: number
  /** `null` sans compte. */
  comprise: boolean | null
}

export interface EtapeDecouverteAPI {
  ordre: number
  titre: string
  texte: string
  description_schema: string
}

export interface DecouverteDetailAPI {
  slug: string
  titre: string
  objet: string
  accroche: string
  domaine: DomaineDecouverte
  epoque: string
  schema_url: string
  schema_alt: string
  etapes: EtapeDecouverteAPI[]
  revelation: {
    auteur: string
    /** Pays d'Afrique ; pour un afro-descendant, son pays de naissance (`iso` vide). */
    pays: { iso: string, nom: string }
    texte: string
    lien_personnalite: string | null
    /** Fiche Afripulse du pays, absente pour un afro-descendant. */
    lien_pays: string | null
    afro_descendant: boolean
  }
  sources: { titre: string, url: string }[]
  epreuves_jouables: number
}

/** « Parcourue » : préférence de confort, gardée dans ce navigateur (FR-014). */
const CLE_PARCOURUES = 'uafricas.decouvertes.parcourues'

export const lireParcourues = (): Set<string> => {
  try {
    return new Set(JSON.parse(localStorage.getItem(CLE_PARCOURUES) ?? '[]') as string[])
  }
  catch {
    return new Set()
  }
}

export const noterParcourue = (slug: string) => {
  try {
    const s = lireParcourues()
    s.add(slug)
    localStorage.setItem(CLE_PARCOURUES, JSON.stringify([...s]))
  }
  catch { /* navigation privée : sans conséquence */ }
}

export const useAtelierDecouvertes = () => {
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
    lister: () => appel<DecouverteResumeAPI[]>('/decouvertes'),
    obtenir: (slug: string) => appel<DecouverteDetailAPI>(`/decouvertes/${encodeURIComponent(slug)}`),
    /** Ouvre une partie des épreuves de la découverte ; la page enchaîne sur `/activites/partie/{id}`. */
    passerEpreuve: (slug: string) => appel<PartieAPI>(`/decouvertes/${encodeURIComponent(slug)}/epreuve`, 'POST'),
  }
}
