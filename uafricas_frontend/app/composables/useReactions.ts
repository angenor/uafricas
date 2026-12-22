import type { Animal, CibleReaction, ResumeReactions } from '~/utils/reactionsFil'

/**
 * Réagir avec les douze animaux (`/api/reactions`, fil v2 étape 2). Le serveur
 * fixe le membre, vérifie que l'animal est permis et que le contenu est publié,
 * crédite l'auteur ; il renvoie le résumé à jour.
 */
export const useReactions = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const envoyer = async <T>(methode: 'PUT' | 'DELETE' | 'POST', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api${chemin}`, {
      method: methode,
      // Nginx de production refuse un envoi sans corps : `{}` à défaut.
      body: corps ?? {},
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const chemin = (c: CibleReaction) => `/reactions/${encodeURIComponent(c.type)}/${encodeURIComponent(c.id)}`

  return {
    poser: (c: CibleReaction, animal: Animal) => envoyer<ResumeReactions>('PUT', chemin(c), { animal }),
    retirer: (c: CibleReaction) => envoyer<ResumeReactions>('DELETE', chemin(c)),
    proposer: (sentiment: string, animal: string) =>
      envoyer<object>('POST', '/animaux/propositions', { sentiment, animal: animal || null }),
  }
}
