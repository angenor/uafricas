/**
 * Back-office AfroZmarket (migration 56) : vérification des acteurs inscrits
 * par les membres, filières de chaque pays. Routes `/api/admin/zlecaf/*`,
 * permission `marketplace` (voir / modifier).
 */
import type { ActeurAPI, ActeurListeAPI, EtatActeur, EtatRevendication, FiliereAPI, FilierePaysAPI, Lancement, RevendicationAPI } from '~/composables/useZlecaf'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface PaysFilieresAdmin {
  id: string
  nom: string
  code_iso2: string
  nb_filieres: number
}

/** Un pays et son lancement (migration 67). */
export interface LancementAdmin {
  id: string
  nom: string
  code_iso2: string
  lancement: Lancement
  ouvert_at: string | null
  nb_publies: number
  nb_en_attente: number
  nb_revendications: number
  referents: Array<{ id: string, utilisateur_id: string, nom: string, email: string, depuis: string }>
}

export const useAdminZlecaf = () => {
  const { adminFetch } = useAdmin()
  const { listerFilieres, obtenirPays } = useZlecaf()

  const donnees = async <T>(p: Promise<ApiResponse<T>>) => (await p).data

  return {
    listerActeurs: (etat: EtatActeur | '', page = 1) =>
      donnees(adminFetch<ApiResponse<ActeurListeAPI>>('/api/admin/zlecaf/acteurs', { params: { etat, page, par_page: 20 } })),
    publier: (id: string) =>
      donnees(adminFetch<ApiResponse<ActeurAPI>>(`/api/admin/zlecaf/acteurs/${id}/publier`, { method: 'POST', body: {} })),
    refuser: (id: string, motif: string) =>
      donnees(adminFetch<ApiResponse<ActeurAPI>>(`/api/admin/zlecaf/acteurs/${id}/refuser`, { method: 'POST', body: { motif } })),
    suspendre: (id: string, motif: string) =>
      donnees(adminFetch<ApiResponse<ActeurAPI>>(`/api/admin/zlecaf/acteurs/${id}/suspendre`, { method: 'POST', body: { motif } })),
    listerPays: () => donnees(adminFetch<ApiResponse<PaysFilieresAdmin[]>>('/api/admin/zlecaf/pays')),
    remplacerFilieres: (iso2: string, filieres: Array<{ filiere_id: string, precision: string | null }>) =>
      donnees(adminFetch<ApiResponse<{ nb_filieres: number }>>(`/api/admin/zlecaf/pays/${iso2}/filieres`, { method: 'PUT', body: { filieres } })),
    creerFiliere: (nom: string, famille: string) =>
      donnees(adminFetch<ApiResponse<FiliereAPI>>('/api/admin/zlecaf/filieres', { method: 'POST', body: { nom, famille } })),
    listerLancement: () => donnees(adminFetch<ApiResponse<LancementAdmin[]>>('/api/admin/zlecaf/lancement')),
    changerLancement: (iso2: string, etat: Lancement) =>
      donnees(adminFetch<ApiResponse<{ etat: Lancement }>>(`/api/admin/zlecaf/lancement/${iso2}`, { method: 'PUT', body: { etat } })),
    nommerReferent: (iso2: string, email: string) =>
      donnees(adminFetch<ApiResponse<{ id: string }>>(`/api/admin/zlecaf/lancement/${iso2}/referents`, { method: 'POST', body: { email } })),
    retirerReferent: (id: string) =>
      donnees(adminFetch<ApiResponse<{ id: string }>>(`/api/admin/zlecaf/referents/${id}`, { method: 'DELETE' })),
    listerRevendications: (etat: EtatRevendication | '') =>
      donnees(adminFetch<ApiResponse<RevendicationAPI[]>>('/api/admin/zlecaf/revendications', { params: { etat } })),
    accepterRevendication: (id: string) =>
      donnees(adminFetch<ApiResponse<RevendicationAPI>>(`/api/admin/zlecaf/revendications/${id}/accepter`, { method: 'POST', body: {} })),
    refuserRevendication: (id: string, motif: string) =>
      donnees(adminFetch<ApiResponse<RevendicationAPI>>(`/api/admin/zlecaf/revendications/${id}/refuser`, { method: 'POST', body: { motif } })),
    listerFilieres,
    filieresDuPays: async (iso2: string): Promise<FilierePaysAPI[]> => (await obtenirPays(iso2))?.filieres ?? [],
  }
}
