/**
 * Africanité : les statuts de 24 heures (spec 012, puis fil v2, étape 4).
 *
 * Le serveur renvoie les statuts DÉJÀ GROUPÉS par auteur et ordonnés (moi,
 * puis ceux qui ont du nouveau). Il décide qui voit quoi (amis sans blocage),
 * le défi du jour, et signe les adresses des fichiers pour ce lecteur seul.
 */
import type { ResumeReactions } from '~/utils/reactionsFil'
import type { DefiAfricanite } from '~/utils/defisAfricanite'

export type FormeAfricanite = 'image' | 'video' | 'texte'

export interface AfricaniteAPI {
  id: string
  forme: FormeAfricanite
  media_url: string | null
  vignette_url: string | null
  texte: string | null
  couleur_fond: string | null
  legende: string | null
  defi: DefiAfricanite | null
  duree_s: number | null
  /** Vidéo en conversion : visible de l'auteur seul. */
  en_preparation: boolean
  duel_id: string | null
  expire_at: string
  created_at: string
  vue: boolean
  /** Servi à l'auteur seul. */
  nombre_vues?: number
  reactions: ResumeReactions
}

export interface AuteurAfricanitesAPI {
  auteur_id: string
  nom: string
  prenom: string
  photo_url: string | null
  est_moi: boolean
  a_du_nouveau: boolean
  /** A relevé le défi du jour : l'étoile de la rangée. */
  defi_du_jour: boolean
  africanites: AfricaniteAPI[]
}

export interface MembreDuel { id: string, prenom: string | null, nom: string | null, photo_url: string | null }

export interface JoueurDuel extends MembreDuel {
  photo_url_duel: string | null
  a_poste: boolean
  voix: number | null
}

export interface DuelAPI {
  id: string
  defi: DefiAfricanite
  etat: 'attente' | 'fixe' | 'refuse' | 'annule'
  phase: 'attente' | 'a_venir' | 'en_cours' | 'termine' | 'clos'
  mon_role: 'lanceur' | 'adversaire' | 'invite' | 'votant'
  lanceur: MembreDuel
  adversaire: MembreDuel | null
  ouvert_a_tous: boolean
  quand: string | null
  propose_par: string
  mot: string | null
  debut_at: string | null
  fin_at: string | null
  a_repondre: boolean
  peut_poster: boolean
  peut_voter: boolean
  mon_vote: string | null
  joueurs: JoueurDuel[]
}

export interface DefiDuJourAPI {
  defi: DefiAfricanite
  fin_at: string
  moi_releve: boolean
  amis: (MembreDuel & { image_url: string | null })[]
}

export interface EnvoiAfricanite {
  fichier: File
  forme: 'image' | 'video'
  legende?: string
  defi?: DefiAfricanite | null
  duelId?: string | null
}

/** Poids d'une vidéo, comme le serveur (100 Mo). */
export const VIDEO_POIDS_MAX_AFRICANITE = 100 * 1024 * 1024
export const LEGENDE_MAX_AFRICANITE = 90

export function useAfricanite() {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t } = useI18n()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  /** Chemin relatif servi par le backend → URL absolue. */
  const resoudreMedia = (url: string | null | undefined): string | null => {
    if (!url) return null
    return url.startsWith('http') ? url : `${apiBase}${url}`
  }

  const appel = async <T>(methode: 'GET' | 'POST' | 'PUT' | 'DELETE', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/africanites${chemin}`, {
      method: methode,
      headers: entetes(),
      // Nginx de production refuse un POST sans corps.
      body: methode === 'GET' ? undefined : (corps ?? {}),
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

  /** Le message d'erreur du serveur, sans son préfixe technique. */
  const messageDe = (e: unknown, repli: string): string => {
    const brut = (e as { data?: { error?: string } })?.data?.error ?? ''
    return brut.replace(/^[^:]{1,30}:\s*/, '') || repli
  }

  /** Vide en cas d'échec : la rangée se rend quoi qu'il arrive. */
  const listerAfricanites = async (): Promise<AuteurAfricanitesAPI[]> => {
    if (!userStore.isAuthenticated) return []
    try {
      return await appel<AuteurAfricanitesAPI[]>('GET', '')
    }
    catch (e) {
      console.error('Erreur listerAfricanites:', e)
      return []
    }
  }

  /**
   * Publie une photo ou une vidéo. `XMLHttpRequest` pour la progression : une
   * vidéo de 100 Mo sur un réseau mobile prend du temps.
   */
  const publier = async (envoi: EnvoiAfricanite, surProgression: (p: number) => void): Promise<{ en_preparation: boolean }> => {
    await refreshAccessToken()
    const corps = new FormData()
    corps.append('forme', envoi.forme)
    if (envoi.legende?.trim()) corps.append('legende', envoi.legende.trim())
    if (envoi.defi) corps.append('defi', envoi.defi)
    if (envoi.duelId) corps.append('duel_id', envoi.duelId)
    // Le fichier en dernier : le serveur lit la forme avant le média.
    corps.append('media', envoi.fichier)
    return await new Promise((resolve, reject) => {
      const xhr = new XMLHttpRequest()
      xhr.open('POST', `${apiBase}/api/africanites/media`)
      for (const [cle, valeur] of Object.entries(entetes())) xhr.setRequestHeader(cle, valeur)
      xhr.upload.onprogress = (e) => { if (e.lengthComputable) surProgression(Math.floor((e.loaded / e.total) * 100)) }
      xhr.onerror = () => reject(new Error(t('accueil.africanite.erreurs.envoi')))
      xhr.onload = () => {
        let r: { data?: { en_preparation: boolean }, error?: string } = {}
        try { r = JSON.parse(xhr.responseText) }
        catch { /* réponse du serveur web, sans JSON */ }
        if (xhr.status >= 200 && xhr.status < 300 && r.data) return resolve(r.data)
        if (xhr.status === 413) return reject(new Error(t('accueil.africanite.erreurs.trop_lourde')))
        reject(new Error((r.error ?? '').replace(/^[^:]{1,30}:\s*/, '') || t('accueil.africanite.erreurs.envoi')))
      }
      xhr.send(corps)
    })
  }

  /** Best-effort : l'anneau se corrigera au rechargement suivant. */
  const marquerVue = async (africaniteId: string): Promise<void> => {
    try { await appel('POST', `/${africaniteId}/vue`) }
    catch (e) { console.error('Erreur marquerVue:', e) }
  }

  return {
    resoudreMedia,
    messageDe,
    listerAfricanites,
    publier,
    marquerVue,
    retirer: (id: string) => appel<object>('DELETE', `/${id}`),
    repondre: (id: string, texte: string) => appel<{ conversation_id: string }>('POST', `/${id}/reponse`, { texte }),
    defiDuJour: () => appel<DefiDuJourAPI>('GET', '/defi'),
    duels: () => appel<{ mes: DuelAPI[], a_voter: DuelAPI[] }>('GET', '/duels'),
    lancerDuel: (corps: { defi: DefiAfricanite, ami_id: string | null, quand: string | null, mot: string | null }) =>
      appel<{ id: string }>('POST', '/duels', corps),
    deciderDuel: (id: string, action: 'accepter' | 'autre_jour' | 'refuser' | 'annuler', quand?: string) =>
      appel<object>('PUT', `/duels/${id}`, { action, quand: quand ?? null }),
    voterDuel: (id: string, pour: string) => appel<object>('POST', `/duels/${id}/vote`, { pour }),
  }
}
