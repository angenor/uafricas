/**
 * « Aujourd'hui pour vous », la colonne de droite du fil (fil v2, étape 7).
 * Les encarts du jour viennent du serveur ; épingler, masquer, retirer et
 * « Garder » s'écrivent sur le compte, donc survivent à une reconnexion.
 */

export type EncartId = 'defi' | 'direct' | 'mot' | 'proverbe' | 'vrai_ou_faux' | 'idee' | 'recette' | 'amis'
export type ModeEncart = 'chaque_jour' | 'selon_jour' | 'retire'

export const ENCARTS_AUJOURDHUI: EncartId[] = ['defi', 'direct', 'mot', 'proverbe', 'vrai_ou_faux', 'idee', 'recette', 'amis']
export const MODES_ENCART: ModeEncart[] = ['chaque_jour', 'selon_jour', 'retire']

export interface EncartAPI {
  id: EncartId
  epingle: boolean
  donnee: Record<string, any>
}

export interface AujourdhuiAPI {
  jour: string
  encarts: EncartAPI[]
  reglages: { id: EncartId, mode: ModeEncart }[]
  pays_residence: { id: string, nom: string } | null
}

export function useAujourdhui() {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(methode: 'GET' | 'PUT' | 'DELETE', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      // Nginx de production refuse un envoi sans corps : toujours un objet.
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try { return (await lancer()).data }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const resoudreMedia = (url: string | null | undefined) =>
    (!url ? null : url.startsWith('http') || url.startsWith('/medias') ? url : `${apiBase}${url}`)

  return {
    resoudreMedia,
    lire: (envie?: string | null) =>
      appel<AujourdhuiAPI>('GET', `/fil/aujourdhui${envie && envie !== 'tout' ? `?envie=${encodeURIComponent(envie)}` : ''}`),
    regler: (id: EncartId, choix: { mode?: ModeEncart, masquer?: boolean }) =>
      appel<unknown>('PUT', `/moi/encarts/${id}`, choix),
    garder: (type: 'proverbe', id: string, oui: boolean) =>
      appel<{ garde: boolean }>(oui ? 'PUT' : 'DELETE', `/moi/gardes/${type}/${id}`),
    changerPays: (paysId: string) =>
      appel<unknown>('PUT', '/auth/profil', { pays_residence_id: paysId }),
    listerPays: async () => (await $fetch<{ data: { id: string, nom: string }[] }>(`${apiBase}/api/pays`)).data,
  }
}
