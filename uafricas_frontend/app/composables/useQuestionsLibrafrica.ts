/**
 * Librafrica, étape 6 : les questions d'ici, « Trouver mon sujet », « Me
 * prévenir ». Le serveur dit quel travail répond : même pays et même domaine.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

export interface QuestionLibrafrica {
  id: string, pays: string, lieu: string | null, domaine: string, metier: string, texte: string
  aussi: number, moi_aussi: boolean, mienne: boolean
  /** Qui l'étudie, pendant un an. `id` : seulement si c'est moi. */
  reserve: { id: string | null, par: string | null, moi: boolean, jusqu_au: string } | null
  reponse: CarteLibrafrica | null
}
export interface QuestionsLibrafrica {
  questions: QuestionLibrafrica[]
  pages: number
  comptes: { toutes: number, avec: number, sans: number }
}
export interface TerrainLibrafrica {
  ici: number
  a_prolonger: CarteLibrafrica | null
  ailleurs: CarteLibrafrica | null
  question: { id: string, texte: string } | null
  /** Combien d'autres membres ont réservé ce croisement. */
  autres: number
  mien: { id: string, jusqu_au: string } | null
}
export type GenreAlerte = 'recherche' | 'pays'
export interface AlerteLibrafrica { id: string, genre: GenreAlerte, valeur: string }
export interface SuivisLibrafrica {
  questions: { id: string, texte: string, pays: string, domaine: string, aussi: number, masquee: boolean }[]
  sujets: { id: string, pays: string, domaine: string, jusqu_au: string, question: string | null }[]
  alertes: AlerteLibrafrica[]
}

export function useQuestionsLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const userStore = useUserStore()
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })
  const oter = (chemin: string) => appel(chemin, { method: 'DELETE' })
  const lireSuivis = () => appel<SuivisLibrafrica>('/suivis')
  const suite = (q: Record<string, string>) => new URLSearchParams(Object.entries(q).filter(([, v]) => v)).toString()

  // Mes alertes, lues une fois par compte : chaque bouton « Me prévenir » y regarde.
  const memoire = useState<{ de: string, liste: AlerteLibrafrica[] } | null>('librafrica-alertes', () => null)
  const moi = () => userStore.user?.id ?? ''
  const alertes = computed(() => (memoire.value?.de === moi() ? memoire.value.liste : []))
  async function chargerAlertes() {
    if (!moi() || memoire.value?.de === moi()) return
    const de = moi()
    memoire.value = { de, liste: [] }
    try { memoire.value = { de, liste: (await lireSuivis()).alertes } }
    catch { memoire.value = null }
  }
  const trouverAlerte = (genre: GenreAlerte, valeur: string) =>
    alertes.value.find(a => a.genre === genre && platLibrafrica(a.valeur) === platLibrafrica(valeur).split(/\s+/).join(' '))
  async function alerter(genre: GenreAlerte, valeur: string) {
    const a = await poster<AlerteLibrafrica>('/alertes', { genre, valeur })
    memoire.value = { de: moi(), liste: [...alertes.value.filter(x => x.id !== a.id), a] }
  }
  async function nePlusAlerter(id: string) {
    await oter(`/alertes/${id}`)
    memoire.value = { de: moi(), liste: alertes.value.filter(x => x.id !== id) }
  }

  return {
    chargerQuestions: (q: { reponse?: string, pays?: string, page?: string }) => appel<QuestionsLibrafrica>(`/questions?${suite(q as Record<string, string>)}`),
    proches: (q: string, pays = '', domaine = '') => appel<CarteLibrafrica[]>(`/questions/proches?${suite({ q, pays, domaine })}`),
    poser: (body: { pays: string, lieu: string, domaine: string, metier: string, texte: string }) => poster<QuestionLibrafrica>('/questions', body),
    retirerQuestion: (id: string) => oter(`/questions/${id}`),
    aussi: (id: string) => poster<{ aussi: number }>(`/questions/${id}/aussi`),
    signalerQuestion: (id: string) => poster<{ masquee: boolean }>(`/questions/${id}/signalements`),
    chargerTerrain: (pays: string, domaine: string) => appel<TerrainLibrafrica>(`/sujets?${suite({ pays, domaine })}`),
    reserver: (body: { pays: string, domaine: string } | { question: string }) => poster<{ id: string, jusqu_au: string }>('/sujets', body),
    rendre: (id: string) => oter(`/sujets/${id}`),
    lireSuivis, chargerAlertes, trouverAlerte, alerter, nePlusAlerter,
  }
}
