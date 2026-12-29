/**
 * Librafrica, étape 12 : « Avant de lancer une étude ». Les études des voisins,
 * les projets annoncés, et le cahier des charges, qui reste sur l'appareil.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

export interface ChiffreLibrafrica { nom: string, valeur: string }
export interface EtudeLibrafrica extends CarteLibrafrica {
  id: string
  commandee_par: string | null
  a_reprendre: string[]
  a_refaire: string[]
  chiffres: ChiffreLibrafrica[]
  conseils: string[]
  joignable: boolean
}
export interface AnnonceLibrafrica { id: string, qui: string, pays: string, associes: string[], mois: string, mienne: boolean, demandee: boolean }
export interface ProjetsLibrafrica {
  comptes: Record<string, number>
  etudes: EtudeLibrafrica[]
  recherches: CarteLibrafrica[]
  annonces: AnnonceLibrafrica[]
}
export interface ApportLibrafrica { projet: string | null, a_reprendre: string[], a_refaire: string[], chiffres: ChiffreLibrafrica[] }
export interface CahierLibrafrica { reprendre: string[], refaire: string[] }

const CLE = 'librafrica-cahiers'

export function useProjetsLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })
  return {
    lireProjets: (projet = '') => appel<ProjetsLibrafrica>(`/projets${projet ? `?projet=${encodeURIComponent(projet)}` : ''}`),
    annoncer: (body: { qui: string, projet: string, pays: string, associes: string[], mois: string }) => poster<{ id: string }>('/annonces', body),
    joindre: (id: string) => poster<{ conversation: string }>(`/annonces/${id}/contact`),
    ecrireAuteur: (livre: string, texte: string) => poster<{ conversation: string }>(`/titres/${livre}/message`, { texte }),
    lireApport: (livre: string) => appel<ApportLibrafrica & { commande: boolean, noms: Record<string, string[]> }>(`/titres/${livre}/projet`),
    ecrireApport: (livre: string, body: ApportLibrafrica) => appel(`/titres/${livre}/projet`, { method: 'PUT', body }),
  }
}

/** Un cahier par projet, gardé sur cet appareil : rien ne part au serveur. */
export function useCahierLibrafrica(projet: Ref<string>) {
  const tous = useState<Record<string, CahierLibrafrica>>('librafrica-cahiers', () => ({}))
  onMounted(() => {
    try {
      const lu = JSON.parse(localStorage.getItem(CLE) ?? '{}') as Record<string, Partial<CahierLibrafrica>>
      const liste = (x: unknown) => (Array.isArray(x) ? x.filter((y): y is string => typeof y === 'string') : [])
      tous.value = Object.fromEntries(Object.entries(lu ?? {}).map(([k, c]) => [k, { reprendre: liste(c?.reprendre), refaire: liste(c?.refaire) }]))
    }
    catch { /* Un cahier illisible repart de zéro. */ }
  })
  const cahier = computed<CahierLibrafrica>(() => tous.value[projet.value] ?? { reprendre: [], refaire: [] })
  const garder = (c: CahierLibrafrica) => {
    tous.value = { ...tous.value, [projet.value]: c }
    try { localStorage.setItem(CLE, JSON.stringify(tous.value)) }
    catch { /* Stockage fermé : le cahier tient le temps de la visite. */ }
  }
  const basculer = (liste: keyof CahierLibrafrica, ligne: string) => {
    const l = cahier.value[liste]
    garder({ ...cahier.value, [liste]: l.includes(ligne) ? l.filter(x => x !== ligne) : [...l, ligne] })
  }
  return { cahier, garder, basculer }
}
