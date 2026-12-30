// Composable du domaine messagerie : conversations, messages, compteur de
// non-lus, état global alimenté en temps réel par le flux SSE (US3).
import type { MembreLightAPI } from '~/composables/useAmis'
import { useUserStore } from '~/stores/user'

// ──────────────────────────────────────────────────────────────
// Types (alignés sur contracts/api.md)
// ──────────────────────────────────────────────────────────────

export interface ExtraitMessageAPI {
  extrait: string
  created_at: string
  /** Le dernier message vient de moi : « Vous : … ». */
  de_moi?: boolean
  /** Photo, voix ou animal (migration 93) ; absent = texte. */
  genre?: 'photo' | 'voix' | 'animal'
}

export interface AnnonceContexteAPI {
  id: string
  titre: string
  slug: string | null
}

export interface ConversationAPI {
  conversation_id: string
  ami: MembreLightAPI
  dernier_message?: ExtraitMessageAPI
  non_lus: number
  /** Pays de résidence de l'ami (ISO2) : son heure locale. */
  iso2?: string | null
  /** Présence tenue par le serveur (un flux temps réel ouvert). */
  en_ligne?: boolean
  vu_at?: string | null
  verrouillee: boolean
  annonce?: AnnonceContexteAPI
}

/** Un ami et sa présence (`GET /api/messagerie/amis`). */
export interface AmiPresenceAPI extends MembreLightAPI {
  iso2: string | null
  en_ligne: boolean
  vu_at: string | null
}

export interface ResultatRechercheAPI {
  ami_id: string
  message_id: string
  extrait: string
  created_at: string
}

export interface MessageAPI {
  id: string
  expediteur_id: string
  contenu: string | null
  supprime: boolean
  created_at: string
  lu_at: string | null
  /** Réponse à un statut d'Africanité (fil v2, étape 4) : rappel du défi. */
  africanite?: { defi: string | null }
  /** Réactions des deux membres (fil v2, étape 8) : un animal par membre. */
  reactions?: ReactionMessageAPI[]
  /** Photo, voix ou animal (migration 93) ; absent = texte. */
  genre?: 'photo' | 'voix' | 'animal'
  animal?: string
  /** Adresse signée pour moi seul (12 h), relative à l'API. */
  media_url?: string
  duree_s?: number
  /** Le message cité (migration 94) : un extrait, jamais un fichier. */
  reponse_a?: CitationMessageAPI
}

export interface TraductionMessageAPI {
  traduction: string
  /** « du wolof », dans la langue demandée. */
  langue_source: string
  deja_traduit: boolean
}

export interface CitationMessageAPI {
  id: string
  expediteur_id: string
  extrait: string
  genre: 'texte' | 'photo' | 'voix' | 'animal' | 'supprime'
}

export interface ReactionMessageAPI {
  membre_id: string
  animal: string
}

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

// Évènements SSE (discriminés par `type`)
export interface EvenementSse {
  type: 'message' | 'message_supprime' | 'non_lus' | 'demande_recue' | 'demande_acceptee' | 'reaction' | 'messages_lus' | 'ecrit' | 'groupe_afroconnect'
  conversation_id?: string
  message?: MessageAPI
  message_id?: string
  non_lus?: number
  demande_id?: string
  demandeur?: MembreLightAPI
  utilisateur?: MembreLightAPI
  membre_id?: string
  animal?: string | null
  /** `messages_lus` : l'ami qui a lu, et quand. */
  lecteur_id?: string
  /** `groupe_afroconnect` : le groupe où un message vient d'arriver. */
  groupe_id?: string
  lu_at?: string
  /** `ecrit` : l'ami en train d'écrire. */
  auteur_id?: string
}

/** Pas plus d'un signal « écrit » toutes les 3 s par conversation. */
const dernierSignalEcriture = new Map<string, number>()
const minuteriesEcrit = new Map<string, ReturnType<typeof setTimeout>>()

export const useMessagerie = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()

  // État global partagé (SSR-safe)
  const conversations = useState<ConversationAPI[]>('messagerie:conversations', () => [])
  const nonLusTotal = useState<number>('messagerie:nonlus', () => 0)
  const conversationOuverte = useState<string | null>('messagerie:ouverte', () => null)
  const messages = useState<MessageAPI[]>('messagerie:messages', () => [])
  const chargementMessages = useState<boolean>('messagerie:chargement', () => false)
  // Signal d'ouverture programmatique de la fenêtre flottante sur un ami précis
  // (ex. bouton « Envoyer un message » depuis /codi-moi). La fenêtre l'observe.
  const demandeOuverture = useState<MembreLightAPI | null>('messagerie:demande-ouverture', () => null)
  const groupeAfroconnect = useState<string | null>('afroconnect:groupe', () => null)
  const amisPresence = useState<AmiPresenceAPI[]>('messagerie:amis', () => [])

  const authHeaders = (): Record<string, string> => {
    if (userStore.accessToken) return { Authorization: `Bearer ${userStore.accessToken}` }
    return {}
  }

  const recalculerNonLus = () => {
    nonLusTotal.value = conversations.value.reduce((acc, c) => acc + c.non_lus, 0)
  }

  // ── Appels API ──────────────────────────────────────────────

  const listerConversations = async (): Promise<void> => {
    try {
      const r = await $fetch<ApiResponse<ConversationAPI[]>>(
        `${apiBase}/api/messagerie/conversations`,
        { headers: authHeaders() },
      )
      if (r.success && r.data) {
        conversations.value = r.data
        recalculerNonLus()
      }
    }
    catch (e) {
      console.error('Erreur listerConversations:', e)
    }
  }

  /** Mes amis et leur présence : « N amis en ligne », le rail des visages. */
  const listerAmisPresence = async (): Promise<void> => {
    try {
      const r = await $fetch<ApiResponse<AmiPresenceAPI[]>>(`${apiBase}/api/messagerie/amis`, { headers: authHeaders() })
      if (r.success && r.data) amisPresence.value = r.data
    }
    catch (e) {
      console.error('Erreur listerAmisPresence:', e)
    }
  }

  /** Cherche dans mes messages (2 lettres au moins, côté serveur). */
  const rechercherMessages = async (q: string): Promise<ResultatRechercheAPI[]> => {
    if (q.trim().length < 2) return []
    try {
      const r = await $fetch<ApiResponse<ResultatRechercheAPI[]>>(`${apiBase}/api/messagerie/recherche`, { headers: authHeaders(), query: { q: q.trim() } })
      return r.success && r.data ? r.data : []
    }
    catch {
      return []
    }
  }

  const obtenirNonLus = async (): Promise<void> => {
    try {
      const r = await $fetch<ApiResponse<{ total: number }>>(
        `${apiBase}/api/messagerie/non-lus`,
        { headers: authHeaders() },
      )
      if (r.success && r.data) nonLusTotal.value = r.data.total
    }
    catch (e) {
      console.error('Erreur obtenirNonLus:', e)
    }
  }

  const listerMessages = async (amiId: string, avant?: string): Promise<MessageAPI[]> => {
    try {
      const params = new URLSearchParams()
      if (avant) params.set('avant', avant)
      const qs = params.toString()
      const r = await $fetch<ApiResponse<MessageAPI[]>>(
        `${apiBase}/api/messagerie/conversations/${amiId}/messages${qs ? `?${qs}` : ''}`,
        { headers: authHeaders() },
      )
      return r.success && r.data ? r.data : []
    }
    catch (e) {
      console.error('Erreur listerMessages:', e)
      return []
    }
  }

  /** Amis en train d'écrire (« … écrit ») : identifiant → vrai. */
  const ecritPar = useState<Record<string, boolean>>('messagerie:ecrit', () => ({}))

  const signalerEcriture = (amiId: string): void => {
    const maintenant = Date.now()
    if (maintenant - (dernierSignalEcriture.get(amiId) ?? 0) < 3000) return
    dernierSignalEcriture.set(amiId, maintenant)
    $fetch(`${apiBase}/api/messagerie/conversations/${amiId}/ecrit`, {
      method: 'POST', headers: { 'Content-Type': 'application/json', ...authHeaders() }, body: {},
    }).catch(() => { /* sans conséquence */ })
  }

  // ── Traduction d'un message (API Claude, fermée sans clé côté serveur) ──
  const traductionOuverte = useState<boolean | null>('messagerie:traduction', () => null)
  const chargerEtatTraduction = async (): Promise<void> => {
    if (traductionOuverte.value !== null) return
    try {
      const r = await $fetch<ApiResponse<{ ouverte: boolean }>>(`${apiBase}/api/messagerie/traduction`, { headers: authHeaders() })
      traductionOuverte.value = !!r.data?.ouverte
    }
    catch {
      traductionOuverte.value = false
    }
  }
  /** Rien n'est gardé côté serveur ; l'appelant garde la traduction le temps de la fenêtre. */
  const traduireMessage = async (messageId: string, vers: string): Promise<TraductionMessageAPI | 'plafond' | null> => {
    try {
      const r = await $fetch<ApiResponse<TraductionMessageAPI>>(`${apiBase}/api/messagerie/messages/${messageId}/traduction`, {
        method: 'POST', headers: { 'Content-Type': 'application/json', ...authHeaders() }, body: { vers },
      })
      return r.data ?? null
    }
    catch (e) {
      return (e as { statusCode?: number })?.statusCode === 429 ? 'plafond' : null
    }
  }

  const envoyerMessage = async (amiId: string, contenu: string, reponseA?: string): Promise<MessageAPI | null> => {
    try {
      const r = await $fetch<ApiResponse<{ message: MessageAPI }>>(
        `${apiBase}/api/messagerie/conversations/${amiId}/messages`,
        {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', ...authHeaders() },
          body: reponseA ? { contenu, reponse_a: reponseA } : { contenu },
        },
      )
      if (r.success && r.data) {
        // Ajout optimiste (le SSE renverra le même message → dédup par id)
        ajouterMessageSiAbsent(r.data.message)
        return r.data.message
      }
      return null
    }
    catch (e) {
      console.error('Erreur envoyerMessage:', e)
      return null
    }
  }

  /** Un des douze animaux, envoyé seul. */
  const envoyerAnimal = async (amiId: string, animal: string): Promise<MessageAPI | null> => {
    try {
      const r = await $fetch<ApiResponse<{ message: MessageAPI }>>(
        `${apiBase}/api/messagerie/conversations/${amiId}/messages`,
        { method: 'POST', headers: { 'Content-Type': 'application/json', ...authHeaders() }, body: { animal } },
      )
      if (r.success && r.data) {
        ajouterMessageSiAbsent(r.data.message)
        return r.data.message
      }
      return null
    }
    catch (e) {
      console.error('Erreur envoyerAnimal:', e)
      return null
    }
  }

  /**
   * Une photo ou un message vocal. Le serveur réencode, retire les
   * métadonnées et range le fichier hors des dépôts publics. Rend le message,
   * ou le texte d'erreur du serveur.
   */
  const envoyerMedia = async (amiId: string, genre: 'photo' | 'voix', fichier: Blob, nomFichier: string, legende = ''): Promise<MessageAPI | string> => {
    const corps = new FormData()
    corps.append('genre', genre)
    if (legende) corps.append('legende', legende)
    corps.append('fichier', fichier, nomFichier)
    try {
      const r = await $fetch<ApiResponse<{ message: MessageAPI }>>(
        `${apiBase}/api/messagerie/conversations/${amiId}/medias`,
        { method: 'POST', headers: authHeaders(), body: corps },
      )
      if (r.success && r.data) {
        ajouterMessageSiAbsent(r.data.message)
        return r.data.message
      }
      return r.error || ''
    }
    catch (e: any) {
      return e?.data?.error || ''
    }
  }

  const marquerLue = async (amiId: string): Promise<void> => {
    try {
      await $fetch<ApiResponse<unknown>>(
        `${apiBase}/api/messagerie/conversations/${amiId}/lu`,
        { method: 'POST', headers: authHeaders() },
      )
      const conv = conversations.value.find(c => c.ami.id === amiId)
      if (conv) {
        conv.non_lus = 0
        recalculerNonLus()
      }
    }
    catch (e) {
      console.error('Erreur marquerLue:', e)
    }
  }

  const supprimerMessage = async (messageId: string): Promise<void> => {
    try {
      await $fetch<ApiResponse<unknown>>(
        `${apiBase}/api/messagerie/messages/${messageId}`,
        { method: 'DELETE', headers: authHeaders() },
      )
      // Le SSE marquera le message supprimé ; mise à jour optimiste locale
      marquerMessageSupprime(messageId)
    }
    catch (e) {
      console.error('Erreur supprimerMessage:', e)
    }
  }

  // ── Gestion de la conversation ouverte ──────────────────────

  const ouvrirConversation = async (amiId: string): Promise<void> => {
    conversationOuverte.value = amiId
    chargementMessages.value = true
    messages.value = await listerMessages(amiId)
    chargementMessages.value = false
    await marquerLue(amiId)
  }

  const fermerConversation = (): void => {
    conversationOuverte.value = null
    messages.value = []
  }

  /** Demande l'ouverture de la fenêtre flottante sur la conversation d'un ami. */
  const demanderOuverture = (ami: MembreLightAPI): void => {
    demandeOuverture.value = ami
  }

  // ── Helpers internes ────────────────────────────────────────

  const amiDeConversation = (conversationId: string): string | undefined =>
    conversations.value.find(c => c.conversation_id === conversationId)?.ami.id

  const ajouterMessageSiAbsent = (msg: MessageAPI) => {
    if (!messages.value.some(m => m.id === msg.id)) {
      messages.value = [...messages.value, msg]
    }
  }

/** Pose (ou retire, `null`) la réaction d'un membre sur un message de la liste ouverte. */
  const poserReaction = (messageId: string, membreId: string, animal: string | null) => {
    messages.value = messages.value.map((m) => {
      if (m.id !== messageId) return m
      const autres = (m.reactions ?? []).filter(r => r.membre_id !== membreId)
      return { ...m, reactions: animal ? [...autres, { membre_id: membreId, animal }] : autres }
    })
  }

  /** PUT /api/messagerie/messages/{id}/reaction : l'autre la reçoit par le flux, sans recharger. */
  const reagirMessage = async (messageId: string, animal: string | null): Promise<boolean> => {
    const moi = userStore.user?.id
    if (!moi) return false
    const avant = messages.value.find(m => m.id === messageId)?.reactions?.find(r => r.membre_id === moi)?.animal ?? null
    poserReaction(messageId, moi, animal)
    try {
      await $fetch<ApiResponse<unknown>>(`${apiBase}/api/messagerie/messages/${messageId}/reaction`, {
        method: 'PUT', headers: authHeaders(), body: { animal },
      })
      return true
    }
    catch (e) {
      console.error('Erreur reagirMessage:', e)
      poserReaction(messageId, moi, avant)
      return false
    }
  }

  const marquerMessageSupprime = (messageId: string) => {
    messages.value = messages.value.map(m =>
      m.id === messageId ? { ...m, contenu: null, supprime: true } : m,
    )
  }

  // ── Dispatch des évènements SSE ──────────────────────────────

  const gererEvenement = async (evt: EvenementSse): Promise<void> => {
    const moi = userStore.user?.id
    switch (evt.type) {
      case 'message': {
        if (!evt.conversation_id || !evt.message) break
        const amiId = amiDeConversation(evt.conversation_id)
        const estOuverte = amiId && conversationOuverte.value === amiId
        const conv = conversations.value.find(c => c.conversation_id === evt.conversation_id)

        if (!conv) {
          // Conversation inconnue (nouvel ami) → resynchroniser la liste
          await listerConversations()
        }
        else {
          conv.dernier_message = {
            extrait: evt.message.contenu ?? '',
            created_at: evt.message.created_at,
            de_moi: evt.message.expediteur_id === moi,
          }
          // Remonter la conversation en tête
          conversations.value = [
            conv,
            ...conversations.value.filter(c => c.conversation_id !== evt.conversation_id),
          ]
        }

        if (evt.message.expediteur_id !== moi && ecritPar.value[evt.message.expediteur_id]) {
          const { [evt.message.expediteur_id]: _, ...reste } = ecritPar.value
          ecritPar.value = reste
        }
        if (estOuverte) {
          ajouterMessageSiAbsent(evt.message)
          if (amiId) await marquerLue(amiId)
        }
        else if (conv && evt.message.expediteur_id !== moi) {
          conv.non_lus += 1
        }
        recalculerNonLus()
        break
      }
      case 'reaction': {
        if (evt.message_id && evt.membre_id) poserReaction(evt.message_id, evt.membre_id, evt.animal ?? null)
        break
      }
      case 'message_supprime': {
        if (evt.message_id) marquerMessageSupprime(evt.message_id)
        break
      }
      case 'non_lus': {
        const conv = conversations.value.find(c => c.conversation_id === evt.conversation_id)
        if (conv && typeof evt.non_lus === 'number') {
          conv.non_lus = evt.non_lus
          recalculerNonLus()
        }
        break
      }
      case 'messages_lus': {
        // « Vu » : mes messages de cette conversation sont lus.
        if (evt.lecteur_id && conversationOuverte.value === evt.lecteur_id) {
          const quand = evt.lu_at ?? new Date().toISOString()
          messages.value = messages.value.map(m =>
            m.expediteur_id === moi && !m.lu_at ? { ...m, lu_at: quand } : m)
        }
        break
      }
      case 'ecrit': {
        const qui = evt.auteur_id
        if (!qui) break
        ecritPar.value = { ...ecritPar.value, [qui]: true }
        clearTimeout(minuteriesEcrit.get(qui))
        minuteriesEcrit.set(qui, setTimeout(() => {
          const { [qui]: _, ...reste } = ecritPar.value
          ecritPar.value = reste
        }, 5000))
        break
      }
      case 'groupe_afroconnect': {
        // Un message dans un groupe d'Afroconnect : la page du groupe relit.
        if (evt.groupe_id) groupeAfroconnect.value = `${evt.groupe_id}:${Date.now()}`
        break
      }
      case 'demande_acceptee': {
        // Un nouvel ami → recharger la liste pour faire apparaître sa conversation
        await listerConversations()
        break
      }
      case 'demande_recue':
        // Pas d'impact messagerie (géré par les notifications relationnelles)
        break
    }
  }

  return {
    ecritPar,
    signalerEcriture,
    traductionOuverte,
    chargerEtatTraduction,
    traduireMessage,
    reagirMessage,
    amisPresence,
    listerAmisPresence,
    rechercherMessages,
    conversations,
    nonLusTotal,
    conversationOuverte,
    messages,
    chargementMessages,
    demandeOuverture,
    envoyerAnimal,
    envoyerMedia,
    listerConversations,
    obtenirNonLus,
    listerMessages,
    envoyerMessage,
    marquerLue,
    supprimerMessage,
    ouvrirConversation,
    fermerConversation,
    demanderOuverture,
    gererEvenement,
  }
}
