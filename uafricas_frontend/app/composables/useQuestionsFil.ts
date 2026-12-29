import type { ProfilQuestion } from '~/utils/questionsFil'

export interface TrouvaillesQuestion { total: number, trouvailles: { libelle: string, lien: string }[] }

/**
 * Questions d'engagement du fil : gestes, recherche « Vérifier », profil choisi.
 * Un visiteur répond sans que rien ne parte ; seule la recherche va au serveur.
 */
export function useQuestionsFil() {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(method: 'GET' | 'POST' | 'PUT', chemin: string, body?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api${chemin}`, {
      method,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      body,
    })
    try { return (await lancer()).data }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  return {
    /** Note un geste. Pour un vote, rend les voix ; sinon rien d'utile. */
    geste: async (cle: string, geste: 'vue' | 'reponse' | 'ouvrir' | 'moins', choix?: number) =>
      userStore.isAuthenticated ? appel<{ voix?: number[] }>('POST', `/fil/questions/${cle}/gestes`, { geste, choix }) : {},
    chercher: (cle: string, q: string) => appel<TrouvaillesQuestion>('GET', `/fil/questions/${cle}/chercher?q=${encodeURIComponent(q)}`),
    lireProfils: () => appel<{ profils: ProfilQuestion[] | null }>('GET', '/moi/questions/profils'),
    choisirProfils: (profils: ProfilQuestion[]) => appel('PUT', '/moi/questions/profils', { profils }),
  }
}
