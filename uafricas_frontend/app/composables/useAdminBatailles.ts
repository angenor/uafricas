/**
 * Back-office des batailles photo « Qui l'emporte ? » (feature 016) :
 * création, file de photos, publication et suivi des manches.
 * Les interfaces reprennent les DTO de `models/jeu_bataille.rs`.
 */
import type { ApiResponse, PaginatedResponse } from '~/types/admin'

export type EtatBataille = 'brouillon' | 'publiee' | 'suspendue' | 'terminee'
export type TypeSourcePhoto = 'recette_culinaire' | 'site_touristique' | 'personnalite_connue'
export type IssueManche = 'tenant' | 'challenger' | 'egalite' | 'sans_voix' | 'annulee'

export const LIBELLES_ETAT_BATAILLE: Record<EtatBataille, string> = {
  brouillon: 'Brouillon',
  publiee: 'Publiée',
  suspendue: 'Suspendue',
  terminee: 'Terminée',
}

export const CLASSES_ETAT_BATAILLE: Record<EtatBataille, string> = {
  brouillon: 'badge-ghost',
  publiee: 'badge-success',
  suspendue: 'badge-warning',
  terminee: 'badge-info',
}

export const LIBELLES_TYPE_SOURCE: Record<TypeSourcePhoto, string> = {
  recette_culinaire: 'Recette culinaire',
  site_touristique: 'Site touristique',
  personnalite_connue: 'Personnalité connue',
}

export const LIBELLES_ISSUE: Record<IssueManche, string> = {
  tenant: 'Tenant',
  challenger: 'Challenger',
  egalite: 'Égalité',
  sans_voix: 'Sans voix',
  annulee: 'Annulée',
}

export const libelleIssue = (issue: string | null | undefined) =>
  issue ? (LIBELLES_ISSUE[issue as IssueManche] ?? issue) : 'En cours'

/** `BatailleRow`. */
export interface BatailleAPI {
  id: string
  titre: string
  question: string
  duree_manche_heures: number
  projet_servi: number | null
  etat: EtatBataille
  champion_id: string | null
  terminee_at: string | null
  cree_par: string
  created_at: string
  updated_at: string
}

/** `PhotoAdmin` : `PhotoBatailleRow` aplatie + `presentable`. */
export interface PhotoBatailleAPI {
  id: string
  bataille_id: string
  libelle: string
  type_source: TypeSourcePhoto | null
  source_id: string | null
  image_url: string
  vignette_url: string
  rang: number
  a_concouru: boolean
  elo: number
  manches_jouees: number
  manches_gagnees: number
  serie: number
  retiree_at: string | null
  created_at: string
  presentable: boolean
}

/** `MancheRow`. */
export interface MancheAPI {
  id: string
  bataille_id: string
  numero: number
  tenant_id: string
  challenger_id: string
  ouverte_at: string
  echeance_at: string
  close_at: string | null
  issue: IssueManche | null
  gagnant_id: string | null
  voix_tenant: number
  voix_challenger: number
}

/** `BatailleAdmin`. */
export interface BatailleAdminAPI {
  bataille: BatailleAPI
  photos: PhotoBatailleAPI[]
  manche: MancheAPI | null
}

/** `BatailleAdminListee`. */
export interface BatailleAdminListeeAPI {
  id: string
  titre: string
  etat: EtatBataille
  projet_servi: number | null
  photos: number
  manche_numero: number | null
  voix_manche: number | null
  created_at: string
}

/** `SourcePhoto`. */
export interface SourcePhotoAPI {
  type_source: TypeSourcePhoto
  source_id: string
  libelle: string
  pays: string | null
  image_url: string
}

/** `LigneClassement`. */
export interface LigneClassementBatailleAPI {
  photo_id: string
  libelle: string
  vignette_url: string
  elo: number
  manches_jouees: number
  manches_gagnees: number
  serie: number
}

/** `LigneHistorique`. */
export interface LigneHistoriqueBatailleAPI {
  numero: number
  tenant: string
  challenger: string
  issue: IssueManche | null
  voix_tenant: number
  voix_challenger: number
  close_at: string | null
}

/** `SuiviBataille`. */
export interface SuiviBatailleAPI {
  manche: MancheAPI | null
  voix_comptees: number
  voix_ecartees: number
  classement: LigneClassementBatailleAPI[]
  historique: LigneHistoriqueBatailleAPI[]
}

/** `BatailleRequest`. */
export interface BatailleForm {
  titre: string
  question: string
  duree_manche_heures: number | null
  projet_servi: number | null
}

export const useAdminBatailles = () => {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/jeu/batailles'

  const lister = async (filtres: { etat?: EtatBataille | '', q?: string, page?: number, par_page?: number } = {}) =>
    (await adminFetch<ApiResponse<PaginatedResponse<BatailleAdminListeeAPI>>>(base, { params: filtres })).data

  const obtenir = async (id: string) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}`)).data

  const creer = async (form: BatailleForm) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(base, { method: 'POST', body: form })).data

  const modifier = async (id: string, form: BatailleForm) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}`, { method: 'PUT', body: form })).data

  const supprimer = async (id: string) =>
    adminFetch<ApiResponse<{ id: string }>>(`${base}/${id}`, { method: 'DELETE' })

  const changerEtat = async (id: string, action: 'publier' | 'suspendre' | 'reprendre') =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}/${action}`, { method: 'POST' })).data

  const publier = (id: string) => changerEtat(id, 'publier')
  const suspendre = (id: string) => changerEtat(id, 'suspendre')
  const reprendre = (id: string) => changerEtat(id, 'reprendre')

  /** Photo d'une fiche : le serveur copie l'image. */
  const ajouterPhotoSource = async (id: string, source: { type_source: TypeSourcePhoto, source_id: string, libelle: string }) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}/photos`, { method: 'POST', body: source })).data

  /** Dépôt d'un fichier : multipart `libelle` + `fichier`. */
  const deposerPhoto = async (id: string, fichier: File, libelle: string) => {
    const corps = new FormData()
    corps.append('libelle', libelle)
    corps.append('fichier', fichier)
    return (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}/photos`, { method: 'POST', body: corps })).data
  }

  /** `ids` : exactement les photos qui n'ont pas encore concouru, dans le nouvel ordre. */
  const reordonner = async (id: string, ids: string[]) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}/photos/ordre`, { method: 'PUT', body: { ids } })).data

  const retirerPhoto = async (id: string, photoId: string) =>
    (await adminFetch<ApiResponse<BatailleAdminAPI>>(`${base}/${id}/photos/${photoId}`, { method: 'DELETE' })).data

  const suivi = async (id: string) =>
    (await adminFetch<ApiResponse<SuiviBatailleAPI>>(`${base}/${id}/suivi`)).data

  const sources = async (type: TypeSourcePhoto, q?: string) =>
    (await adminFetch<ApiResponse<SourcePhotoAPI[]>>(`${base}/sources`, { params: { type, q } })).data ?? []

  return {
    lister, obtenir, creer, modifier, supprimer,
    publier, suspendre, reprendre,
    ajouterPhotoSource, deposerPhoto, reordonner, retirerPhoto,
    suivi, sources,
  }
}

/** Message d'erreur lisible depuis une réponse d'API d'administration. */
export const messageErreurBataille = (e: unknown, defaut = 'L\'opération a échoué.') => {
  const err = e as { data?: { error?: string } }
  const brut = err?.data?.error
  if (!brut) return defaut
  return brut.replace(/^(Validation|Conflit|Non trouvé|Non trouve|NonTrouve|Accès interdit|Upload) ?: ?/, '')
}
