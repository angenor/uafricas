/**
 * Événements, fil v2 étape 5 (note, partie 10) : comment suivre à distance,
 * « Me prévenir », désabonnement de l'e-mail de rappel.
 * Le serveur fixe l'auteur et les droits : seul l'auteur change le suivi.
 */
import type { SuiviEvenement } from '~/utils/suiviEvenement'

export interface RappelEvenement { actif: boolean, par_email: boolean }

export function useSuiviEvenement() {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  const appel = async <T>(methode: 'POST' | 'PUT' | 'DELETE', chemin: string, corps?: object): Promise<T> => {
    // Nginx de production refuse un POST sans corps : toujours un corps.
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/evenements${chemin}`, { method: methode, headers: entetes(), body: corps ?? {} })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const messageDe = (e: unknown, repli: string): string =>
    ((e as { data?: { error?: string } })?.data?.error ?? '').replace(/^[^:]{1,30}:\s*/, '') || repli

  return {
    messageDe,
    definirSuivi: (id: string, suivi: SuiviEvenement, lien?: string) =>
      appel<{ suivi: SuiviEvenement, lien_en_ligne: string | null }>('PUT', `/${id}/suivi`, { suivi, lien: lien || null }),
    poserRappel: (id: string, parEmail = false) => appel<RappelEvenement>('POST', `/${id}/rappel`, { par_email: parEmail }),
    retirerRappel: (id: string) => appel<RappelEvenement>('DELETE', `/${id}/rappel`),
    desabonner: (jeton: string) => appel<{ titre: string }>('POST', '/rappels/desabonnement', { jeton }),
  }
}
