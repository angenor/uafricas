/**
 * Proposer un modérateur pour une salle publique d'AfroLang (migration 111).
 *
 * Un membre se propose, ou propose un autre membre qui doit d'abord donner son
 * accord ; l'équipe tranche ensuite salle par salle. Accepter désigne la
 * personne comme modérateur attitré (`/admin/afrolang/suggestions-moderateur`).
 */
import { useUserStore } from '~/stores/user'

export interface SuggestionModerateur {
  id: string
  salle_id: string
  salle_titre: string
  candidat_id: string
  candidat_nom: string
  auteur_nom: string | null
  pour_moi: boolean
  par_moi: boolean
  motivation: string
  disponibilite: string | null
  etat: 'accord' | 'en_attente' | 'acceptee' | 'refusee' | 'declinee'
  motif_refus: string | null
  created_at: string
}

export interface MembreTrouve {
  id: string
  nom: string
  prenom: string
  photoUrl: string | null
  ville: string | null
  pays: string | null
}

/** Bornes de saisie : celles de `handlers/afrolang_moderation.rs`. */
export const LIMITES_MODERATION = { motivationMin: 20, motivation: 600, salles: 5 } as const

/** Pas encore tranchée : ni refaite, ni reproposée pour la même salle. */
export const suggestionEnCours = (s: SuggestionModerateur) => s.etat === 'accord' || s.etat === 'en_attente'

export const useModerationAfrolang = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appeler = async <T>(chemin: string, options: Record<string, unknown> = {}): Promise<T> => {
    const envoyer = () => $fetch<{ data: T | null }>(`${apiBase}/api${chemin}`, {
      ...options,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    try {
      return (await envoyer()).data as T
    }
    catch (e: unknown) {
      // Un formulaire resté ouvert dépasse vite les 15 minutes du jeton.
      if ((e as { status?: number }).status !== 401 || !(await refreshAccessToken())) throw e
      return (await envoyer()).data as T
    }
  }

  return {
    listerMiennes: () => appeler<SuggestionModerateur[]>('/afrolang/moderation/suggestions'),
    proposer: (corps: { candidat_id?: string, salles: string[], motivation: string, disponibilite?: string }) =>
      appeler<{ ids: string[] }>('/afrolang/moderation/suggestions', { method: 'POST', body: corps }),
    // Tout envoi porte un corps : Nginx refuse un POST vide en production.
    repondre: (id: string, accepte: boolean, disponibilite?: string) =>
      appeler<{ id: string }>(`/afrolang/moderation/suggestions/${id}/repondre`, { method: 'POST', body: { accepte, disponibilite } }),
    retirer: (id: string) => appeler<{ id: string }>(`/afrolang/moderation/suggestions/${id}`, { method: 'DELETE' }),
    chercherMembres: async (recherche: string) =>
      (await appeler<{ membres: MembreTrouve[] }>('/utilisateurs', { query: { recherche, par_page: 8 } })).membres,
  }
}
