// ════════════════════════════════════════════════════════════════════════════
// Composable : Notifications (la cloche, fil v2, étape 10)
// ════════════════════════════════════════════════════════════════════════════
//
// Le serveur réunit les trois magasins (générique, demandes d'amitié,
// Africonnect) dans `GET /api/notifications/cloche` : filtres, « Plus tard »,
// réglages et compteur y sont calculés, jamais ici.

import { ref } from 'vue'
import { useUserStore } from '~/stores/user'
import type { FusionDoublonDto } from '~/mocks/notifications'

interface ApiResponse<T> { success: boolean; data: T | null; error: string | null }

export type SourceNotification = 'arbre' | 'amitie' | 'africonnect'
export type FamilleNotification = 'jeu' | 'amis' | 'applications'
export type FiltreCloche = 'tout' | 'non_lues' | FamilleNotification

export interface NotificationCloche {
  id: string
  source: SourceNotification
  type: string
  famille: FamilleNotification
  message: string | null
  lien_action: string | null
  lu: boolean
  quand: string
  acteur?: { id: string, prenom: string, nom: string, photo_url: string | null }
  demande_id?: string
  demande_en_attente: boolean
}

export interface ReglagesNotifications {
  jeu: boolean
  amis: boolean
  applications: boolean
  courriel: boolean
}

/** Phrases d'Africonnect, composées à l'affichage (la table ne stocke qu'un type). */
const TYPES_AFRICONNECT = [
  'nouvelle_correspondance', 'reponse_publique', 'acceptation_contact', 'coordonnees_partagees',
  'correspondance_archivee', 'avis_suspendu', 'demande_retrait',
]

/** Clé i18n de la phrase d'une notification sans message stocké. */
export const cleMessageCloche = (n: NotificationCloche): string | null => {
  if (n.message) return null
  if (n.source === 'amitie') return n.type === 'demande_acceptee' ? 'social.amis.notif_demande_acceptee' : 'social.amis.notif_demande_recue'
  if (n.source === 'africonnect') {
    return TYPES_AFRICONNECT.includes(n.type) ? `social.notifications.africonnect.${n.type}` : 'social.notifications.africonnect.defaut'
  }
  return null
}

/** Où mène une notification. */
export const lienCloche = (n: NotificationCloche): string | null =>
  n.lien_action ?? (n.source === 'amitie' ? '/mon-compte/amis' : null)

const nbNonLues = ref(0)

export const useNotifications = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const enTete = () => ({ Authorization: `Bearer ${userStore.accessToken}` })
  // Tout POST porte un corps : Nginx de production répond 400 à un POST vide.
  const poster = <T>(route: string) =>
    $fetch<ApiResponse<T>>(`${apiBase}${route}`, { method: 'POST', headers: enTete(), body: {} })

  const compteurNonLues = async () => {
    try {
      const r = await $fetch<ApiResponse<{ non_lues: number }>>(`${apiBase}/api/notifications/cloche/compteur`, { headers: enTete() })
      nbNonLues.value = r.data?.non_lues ?? 0
    }
    catch {
      // Compte absent ou jeton expiré : la cloche garde son dernier chiffre.
    }
    return nbNonLues.value
  }

  const listerCloche = async (filtre: FiltreCloche = 'tout', page = 1) => {
    const r = await $fetch<ApiResponse<{ notifications: NotificationCloche[], non_lues: number, suite: boolean }>>(
      `${apiBase}/api/notifications/cloche`,
      { headers: enTete(), query: { filtre, page } },
    )
    if (r.data) nbNonLues.value = r.data.non_lues
    return r.data ?? { notifications: [], non_lues: 0, suite: false }
  }

  const marquerLue = async (n: NotificationCloche) => {
    if (n.lu) return
    await poster(`/api/notifications/cloche/${n.source}/${n.id}/lire`)
    n.lu = true
    nbNonLues.value = Math.max(0, nbNonLues.value - 1)
  }

  /** « Plus tard » : la notification revient dans 24 h, non lue. */
  const plusTard = async (n: NotificationCloche) => {
    await poster(`/api/notifications/cloche/${n.source}/${n.id}/plus-tard`)
    if (!n.lu) nbNonLues.value = Math.max(0, nbNonLues.value - 1)
  }

  const toutMarquerLu = async () => {
    await poster('/api/notifications/cloche/tout-lire')
    nbNonLues.value = 0
  }

  /** « Accepter » sur place : une demande d'amitié ou un duel proposé. */
  const accepter = async (n: NotificationCloche) => {
    if (n.source === 'amitie' && n.demande_id) {
      await poster(`/api/amities/demandes/${n.demande_id}/accepter`)
    }
    else {
      const duel = n.lien_action?.match(/^\/activites\/duels\/([0-9a-f-]{36})$/)?.[1]
      if (!duel) throw new Error('rien à accepter')
      await poster(`/api/jeu/duels/${duel}/accepter`)
    }
    await marquerLue(n)
  }

  const lireReglages = async () =>
    (await $fetch<ApiResponse<ReglagesNotifications>>(`${apiBase}/api/notifications/reglages`, { headers: enTete() })).data

  const enregistrerReglages = async (r: ReglagesNotifications) =>
    (await $fetch<ApiResponse<ReglagesNotifications>>(`${apiBase}/api/notifications/reglages`, { method: 'PUT', headers: enTete(), body: r })).data

  const detecterDoublons = async () =>
    $fetch<ApiResponse<any>>(`${apiBase}/api/arbre/doublons`, { headers: enTete() })

  const ignorerDoublon = async (a: string, b: string) =>
    $fetch<ApiResponse<any>>(`${apiBase}/api/arbre/doublons/ignorer`, { method: 'POST', headers: enTete(), body: { personne_a_id: a, personne_b_id: b } })

  const fusionnerDoublons = async (dto: FusionDoublonDto) =>
    $fetch<ApiResponse<any>>(`${apiBase}/api/arbre/doublons/fusionner`, { method: 'POST', headers: enTete(), body: dto })

  return {
    nbNonLues, compteurNonLues, listerCloche, marquerLue, plusTard, toutMarquerLu, accepter,
    lireReglages, enregistrerReglages,
    detecterDoublons, ignorerDoublon, fusionnerDoublons,
  }
}
