/**
 * Back-office du Tour d'Afrique (feature 020) : couverture des 55 pays de la
 * carte en épreuves jouables. Route `/api/admin/jeu/tour/couverture`, gardée
 * par la permission `jeu.gerer`.
 *
 * Un pays est « prêt » dès qu'il compte au moins `seuil` épreuves jouables
 * rattachées à lui ; en dessous, il est « bientôt » et le Tour ne le propose pas.
 */
import type { ApiResponse } from '~/types/admin'

export type StatutPaysTour = 'pret' | 'bientot'

export const LIBELLES_STATUT_TOUR: Record<StatutPaysTour, string> = {
  pret: 'Prêt',
  bientot: 'Bientôt',
}

export const CLASSES_STATUT_TOUR: Record<StatutPaysTour, string> = {
  pret: 'badge-success',
  bientot: 'badge-warning',
}

/** Décompte des épreuves jouables d'un pays, par type de réponse. */
export interface ParTypeTour {
  choix: number
  carte: number
  ordre: number
  paires: number
}

export interface PaysCouvertureTour {
  /** Code ISO2 en minuscules. */
  iso: string
  nom: string
  total: number
  par_type: ParTypeTour
  statut: StatutPaysTour
}

export interface ResumeCouvertureTour {
  prets: number
  bientot: number
}

export interface CouvertureTour {
  seuil: number
  pays: PaysCouvertureTour[]
  resume: ResumeCouvertureTour
}

export const useAdminTour = () => {
  const { adminFetch } = useAdmin()

  const chargerCouverture = async (): Promise<CouvertureTour> => {
    const res = await adminFetch<ApiResponse<CouvertureTour>>('/api/admin/jeu/tour/couverture')
    if (!res.data) throw new Error(res.error ?? 'Couverture indisponible.')
    return res.data
  }

  return { chargerCouverture }
}
