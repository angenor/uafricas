/**
 * Jeux joués dans la carte du fil (fil v2, étape 6 ; note, partie 11).
 * La question arrive sans sa réponse ; la correction ne vient qu'avec l'envoi.
 */
export interface QuestionLangueAPI { epreuve_id: string, enonce: string, tuiles: string[] }
export interface CorrectionLangueAPI { juste: boolean, requis: string[], toleres: string[], explication: string | null, deja: boolean }
export interface IngredientMarcheAPI { slug: string, nom: string, photo_url: string | null, credit_photo: string | null }
export interface MarcheCuisineAPI { slug: string, titre: string, pays_iso: string | null, etal: IngredientMarcheAPI[] }
export interface IngredientCorrigeAPI { slug: string, nom: string, origine: string | null }
export interface CorrectionCuisineAPI { pret: boolean, cles: IngredientCorrigeAPI[], intrus_choisis: IngredientCorrigeAPI[] }

export function useJeuxFil() {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(methode: 'GET' | 'POST', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/fil/jeux${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try { return (await lancer()).data }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }
  const q = (sauf?: string | null) => (sauf ? `?sauf=${encodeURIComponent(sauf)}` : '')
  const resoudreMedia = (url: string | null | undefined) => (!url ? null : url.startsWith('http') || url.startsWith('/medias') || url.startsWith('/fil') ? url : `${apiBase}${url}`)

  return {
    resoudreMedia,
    questionLangue: (sauf?: string | null) => appel<QuestionLangueAPI | null>('GET', `/langue${q(sauf)}`),
    repondreLangue: (id: string, pays: string[]) => appel<CorrectionLangueAPI>('POST', `/langue/${id}`, { pays }),
    marcheCuisine: (sauf?: string | null) => appel<MarcheCuisineAPI | null>('GET', `/cuisine${q(sauf)}`),
    verifierPanier: (slug: string, ingredients: string[]) => appel<CorrectionCuisineAPI>('POST', `/cuisine/${slug}`, { ingredients }),
  }
}
