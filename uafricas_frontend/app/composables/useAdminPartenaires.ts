/**
 * Back-office des partenaires (migration 57) : demandes de partenariat des
 * membres, relecture des annonces du fil. Routes `/api/admin/partenaires/*` et
 * `/api/admin/publicites/*`, permission `utilisateur` (voir / modifier).
 */
import { prefixerFichiers, type EtatPublicite, type PubliciteAPI, type StatutPartenariat } from '~/composables/usePartenariat'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface DemandePartenariatAdmin {
  id: string
  statut: StatutPartenariat
  motif_refus: string | null
  type_partenariat: string | null
  description: string | null
  created_at: string
  organisation_id: string
  denomination: string
  type_organisation: string | null
  description_organisation: string | null
  numero_registre: string | null
  pays: string | null
  ville: string | null
  adresse: string | null
  email: string | null
  telephone: string | null
  site_web: string | null
  logo_url: string | null
  document_legal_url: string | null
  demandeur_nom: string | null
  demandeur_email: string | null
}

export const useAdminPartenaires = () => {
  const { adminFetch } = useAdmin()
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const donnees = async <T>(p: Promise<ApiResponse<T>>) => prefixerFichiers((await p).data, apiBase)
  const post = (url: string, body?: Record<string, unknown>) =>
    donnees(adminFetch<ApiResponse<unknown>>(url, { method: 'POST', body: body ?? {} }))

  return {
    listerDemandes: (statut: StatutPartenariat | '') =>
      donnees(adminFetch<ApiResponse<DemandePartenariatAdmin[]>>('/api/admin/partenaires/demandes', { params: { statut } })),
    accepterDemande: (id: string) => post(`/api/admin/partenaires/demandes/${id}/accepter`),
    refuserDemande: (id: string, motif: string) => post(`/api/admin/partenaires/demandes/${id}/refuser`, { motif }),

    listerPublicites: (etat: EtatPublicite | '') =>
      donnees(adminFetch<ApiResponse<PubliciteAPI[]>>('/api/admin/publicites', { params: { etat } })),
    approuverPublicite: (id: string) => post(`/api/admin/publicites/${id}/approuver`),
    refuserPublicite: (id: string, motif: string) => post(`/api/admin/publicites/${id}/refuser`, { motif }),
    suspendrePublicite: (id: string, motif: string) => post(`/api/admin/publicites/${id}/suspendre`, { motif }),
  }
}
