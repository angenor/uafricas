/**
 * Ligues hebdomadaires, série d'activité et titres de module (feature 017).
 * Le jeton se lit dans le store, jamais dans `localStorage`.
 */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type ZoneLigue = 'montee' | 'maintien' | 'descente'

export interface DivisionAPI {
  code: string
  libelle: string
  rang: number
}

export interface TableauJoueurAPI {
  ligue: {
    id: string
    division: DivisionAPI
    rang: number
    effectif: number
    score_semaine: number
    zone: ZoneLigue
    fin_semaine: string
  } | null
  semaine_precedente: { division: string, rang: number, resultat: ZoneLigue } | null
  serie: { jours: number, meilleure: number, gels: number, joue_aujourdhui: boolean }
  griot: { utilisateur_id: string, auteur: string, replique: string, joute: string } | null
}

export interface LigneLigueAPI {
  rang: number
  utilisateur_id: string
  nom: string
  pays: string | null
  score: number
  zone: ZoneLigue
  moi: boolean
}

export interface LigueDetailAPI {
  id: string
  semaine: string
  division: DivisionAPI
  fin_semaine: string
  membres: LigneLigueAPI[]
}

export interface TitresModuleAPI {
  champion: { utilisateur_id: string, nom: string, score: number } | null
  legende: { utilisateur_id: string, nom: string, jours: number } | null
}

export interface TitreMembreAPI {
  titre: 'champion' | 'legende' | 'griot'
  module: string | null
  libelle: string
}

/** Libellés des zones, du point de vue du joueur. */
export const LIBELLES_ZONE: Record<ZoneLigue, string> = {
  montee: 'Zone de montée',
  maintien: 'Maintien',
  descente: 'Zone de descente',
}

export const LIBELLES_RESULTAT: Record<ZoneLigue, string> = {
  montee: 'Montée',
  maintien: 'Maintien',
  descente: 'Descente',
}

export const useLigue = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(chemin: string): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, {
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number, statusCode?: number })?.status
        ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) {
        return (await lancer()).data
      }
      throw e
    }
  }

  /** Tableau du joueur connecté ; `null` pour un visiteur. */
  const monTableau = async (): Promise<TableauJoueurAPI | null> =>
    userStore.accessToken ? appel<TableauJoueurAPI>('/moi/tableau') : null

  const obtenirLigue = (id: string) => appel<LigueDetailAPI>(`/ligues/${id}`)
  const titresModule = (code: string) => appel<TitresModuleAPI>(`/modules/${code}/titres`)
  const titresMembre = async (id: string) => (await appel<TitreMembreAPI[]>(`/titres/${id}`)) ?? []

  return { monTableau, obtenirLigue, titresModule, titresMembre }
}
