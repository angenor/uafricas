import type {
  ApiResponse,
  AdminBonnePratique,
  AdminBonnePratiqueDetail,
  AdminBonnePratiqueMedia,
  CreerBonnePratiqueForm,
} from '~/types/admin'

/** Catégories et impacts d'une bonne pratique (CHECK de la migration 72), pour les écrans admin. */
export const CATEGORIES_GOODHABITS = [
  { value: 'civisme', label: 'Civisme' },
  { value: 'service_public_exemplaire', label: 'Service public exemplaire' },
  { value: 'solidarite', label: 'Solidarité' },
  { value: 'innovation_sociale', label: 'Innovation sociale' },
  { value: 'initiative_citoyenne', label: 'Initiative citoyenne' },
  { value: 'leadership_exemplaire', label: 'Leadership exemplaire' },
  { value: 'transparence', label: 'Transparence' },
  { value: 'environnement', label: 'Environnement' },
  { value: 'education', label: 'Éducation' },
  { value: 'sante', label: 'Santé' },
  { value: 'autre', label: 'Autre' },
]
export const IMPACTS_GOODHABITS = [
  { value: 'faible', label: 'Modeste' },
  { value: 'fort', label: 'Fort' },
  { value: 'exemplaire', label: 'Exemplaire' },
]
export const libelleCategorieGoodhabit = (valeur: string | null) =>
  CATEGORIES_GOODHABITS.find(c => c.value === valeur)?.label ?? valeur ?? 'Non définie'
export const libelleImpactGoodhabit = (valeur: string | null) =>
  IMPACTS_GOODHABITS.find(i => i.value === valeur)?.label ?? 'Non défini'

export const useAdminGoodhabits = () => {
  const { adminFetch, listerPagine, pagination, sort, loading, error, allerPage, changerTri, reinitialiserPagination } = useAdmin()

  const bonnesPratiques = ref<AdminBonnePratique[]>([])
  const bonnePratique = ref<AdminBonnePratiqueDetail | null>(null)
  const medias = ref<AdminBonnePratiqueMedia[]>([])

  const filtres = reactive({
    recherche: '',
    categorie_probleme: '',
    impact: '',
    pays_id: '',
    etat: '',
  })

  const chargerListe = async () => {
    const params: Record<string, any> = { ...filtres }
    if (!params.categorie_probleme) delete params.categorie_probleme
    if (!params.impact) delete params.impact
    if (!params.pays_id) delete params.pays_id
    if (!params.etat) delete params.etat
    const result = await listerPagine<AdminBonnePratique>('/api/admin/goodhabits', params)
    if (result) bonnesPratiques.value = result.data
  }

  const chargerDetail = async (id: string) => {
    const response = await adminFetch<ApiResponse<AdminBonnePratiqueDetail>>(`/api/admin/goodhabits/${id}`)
    if (response.success && response.data) bonnePratique.value = response.data
    return response.data
  }

  const creer = async (form: Partial<CreerBonnePratiqueForm>) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      '/api/admin/goodhabits',
      { method: 'POST', body: form },
    )
    return response.data
  }

  const modifier = async (id: string, form: Partial<CreerBonnePratiqueForm>) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      `/api/admin/goodhabits/${id}`,
      { method: 'PUT', body: form },
    )
    return response.data
  }

  const supprimer = async (id: string) => {
    await adminFetch<ApiResponse<null>>(`/api/admin/goodhabits/${id}`, { method: 'DELETE' })
  }

  // Medias
  const chargerMedias = async (pratiqueId: string) => {
    const response = await adminFetch<ApiResponse<AdminBonnePratiqueMedia[]>>(
      `/api/admin/goodhabits/${pratiqueId}/medias`,
    )
    if (response.success && response.data) medias.value = response.data
    return response.data
  }

  const ajouterMedia = async (pratiqueId: string, media: { media_url: string; type_mime?: string; ordre?: number }) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      `/api/admin/goodhabits/${pratiqueId}/medias`,
      { method: 'POST', body: media },
    )
    return response.data
  }

  const retirerMedia = async (pratiqueId: string, mediaId: string) => {
    await adminFetch<ApiResponse<null>>(
      `/api/admin/goodhabits/${pratiqueId}/medias/${mediaId}`,
      { method: 'DELETE' },
    )
  }

  return {
    bonnesPratiques, bonnePratique, medias, filtres,
    pagination, sort, loading, error,
    chargerListe, chargerDetail, creer, modifier, supprimer,
    chargerMedias, ajouterMedia, retirerMedia,
    allerPage, changerTri, reinitialiserPagination,
  }
}
