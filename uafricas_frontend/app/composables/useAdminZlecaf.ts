/**
 * Back-office AfroZMarket (migration 56) : vérification des acteurs inscrits
 * par les membres, filières de chaque pays. Routes `/api/admin/zlecaf/*`,
 * permission `marketplace` (voir / modifier).
 */
import type { ActeurAPI, ActeurListeAPI, EtatActeur, FiliereAPI, FilierePaysAPI } from '~/composables/useZlecaf'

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
    listerFilieres,
    filieresDuPays: async (iso2: string): Promise<FilierePaysAPI[]> => (await obtenirPays(iso2))?.filieres ?? [],
  }
}
