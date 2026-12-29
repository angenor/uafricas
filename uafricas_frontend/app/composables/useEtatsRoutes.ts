import { cleRoute } from '~/marche/calculs'

/** L'état d'une route, dit par ses usagers (`GET /api/zlecaf/routes`). */
export interface EtatDeRoute { cle: string, etat: 'ouverte' | 'lente' | 'fermee' | null, sur: boolean, voix: number, officiel: boolean, le_mien: string | null, texte: string | null, source: string | null, le: string | null }

export const useEtatsRoutes = () => {
  const { appel } = useMarche()
  const { data, refresh } = useAsyncData('azm-etats-routes', () => appel<EtatDeRoute[]>('GET', '/routes'), { server: false })
  useRelireConnecte(refresh)
  return { rafraichir: refresh, etat: (a: string, b: string) => data.value?.find(r => r.cle === cleRoute(a, b)) ?? null }
}
