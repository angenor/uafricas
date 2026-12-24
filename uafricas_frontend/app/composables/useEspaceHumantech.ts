/**
 * « Mon espace Humantech » (`/mon-compte/humantech`) : répondre aux demandes de
 * rencontre et suivre ses récits. La maquette de Humantech ne dessine pas ces
 * écrans ; les routes sont `GET /api/humantech/rencontres/moi`,
 * `POST /api/humantech/rencontres/{id}/{accepter|decliner|annuler}`,
 * `GET /api/humantech/recits/moi`, `DELETE /api/humantech/recits/{id}` et
 * `GET /api/humantech/rencontres/{id}/salle` (visio à deux, comme les rendez-vous).
 */
import type { SalleAPI } from '~/composables/useRendezVous'
import { useUserStore } from '~/stores/user'

export type StatutRencontre = 'demandee' | 'acceptee' | 'refusee' | 'annulee'

export interface RencontreHumantech {
  id: string
  /** `recue` : on me la demande (je suis la bibliothèque vivante). */
  sens: 'recue' | 'envoyee'
  personne: string
  personneId: string
  photo: string | null
  sujet: string
  format: string
  duree: string
  jour: string
  heure: string
  fuseau: string
  debut: string
  mot: string | null
  reponse: string | null
  statut: StatutRencontre
  reponduLe: string | null
  passee: boolean
  /** « En visio » ou « Veillée en direct » : la rencontre a sa salle de visio. */
  enLigne: boolean
  dureeMin: number
}

export interface MonRecitHumantech {
  id: string
  titre: string
  sujet: string | null
  langue: string | null
  type: 'audio' | 'video'
  duree: number
  statut: 'en_attente' | 'valide' | 'refuse'
  motif: string | null
  date: string
  /** Adresse complète pour l'écouter, nulle si le fichier est effacé. */
  adresse: string | null
}

export type DecisionRencontre = 'accepter' | 'decliner' | 'annuler'

export function useEspaceHumantech() {
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string

  /** Appel authentifié ; le jeton d'accès (15 minutes) est renouvelé une fois sur un 401. */
  async function appeler<T>(methode: 'GET' | 'POST' | 'DELETE', chemin: string, corps?: object): Promise<T> {
    const envoyer = () => $fetch<{ data: T }>(`${apiBase}/api/humantech${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      // Nginx de production répond 400 à un POST sans corps.
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try {
      return (await envoyer()).data
    }
    catch (e: unknown) {
      const statut = (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await envoyer()).data
      throw e
    }
  }

  const listerRencontres = () => appeler<RencontreHumantech[]>('GET', '/rencontres/moi')

  const repondre = (id: string, decision: DecisionRencontre, mot = '') =>
    appeler<{ id: string, statut: StatutRencontre }>('POST', `/rencontres/${id}/${decision}`, { mot })

  const listerRecits = async () => {
    const recits = await appeler<MonRecitHumantech[]>('GET', '/recits/moi')
    return recits.map(r => ({ ...r, adresse: r.adresse ? apiBase + r.adresse : null }))
  }

  const retirerRecit = (id: string) => appeler<{ id: string }>('DELETE', `/recits/${id}`)

  /** La configuration de la salle ; le serveur refait tous les contrôles. */
  const obtenirSalle = async (id: string): Promise<SalleAPI> => {
    try {
      return await appeler<SalleAPI>('GET', `/rencontres/${id}/salle`)
    }
    catch (e) {
      // Sans message du serveur, la salle affiche son propre texte traduit
      // (elle ne lit le message que d'une Error).
      const message = messageErreur(e)
      throw message ? new Error(message) : { indisponible: true }
    }
  }

  /** Le message du serveur pour une demande refusée (déjà rédigé pour le membre), sinon rien. */
  function messageErreur(e: unknown): string | null {
    const erreur = e as { statusCode?: number, data?: { error?: string } }
    // Une erreur du serveur (5xx) ne se montre pas telle quelle.
    if (!erreur?.statusCode || erreur.statusCode >= 500) return null
    const texte = erreur.data?.error
    return texte ? texte.replace(/^[A-Z][a-z ]+: /, '') : null
  }

  return { listerRencontres, repondre, listerRecits, retirerRecit, obtenirSalle, messageErreur }
}
