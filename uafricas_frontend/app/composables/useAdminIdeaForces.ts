import type {
  ApiResponse,
  AdminIdeaForce,
  AdminIdeaForceDetail,
  AdminIdeaForceMedia,
  CreerIdeaForceForm,
} from '~/types/admin'

/** Catégories d’une idée force : les mêmes 14 que côté serveur (`CATEGORIES_IDEE_FORCE`). */
export const CATEGORIES_IDEE_FORCE = [
  { value: 'amelioration_gouvernance', label: 'Gouvernance' },
  { value: 'education_formation', label: 'Éducation' },
  { value: 'sante_publique', label: 'Santé' },
  { value: 'emploi_jeunes', label: 'Emploi' },
  { value: 'environnement', label: 'Environnement' },
  { value: 'transport', label: 'Transport' },
  { value: 'union_africains', label: 'Union des Africains' },
  { value: 'infrastructures', label: 'Infrastructures' },
  { value: 'retour_cerveaux', label: 'Retour des cerveaux' },
  { value: 'union_diaspora', label: 'Union de la diaspora' },
  { value: 'lutte_corruption', label: 'Lutte contre la corruption' },
  { value: 'urbanisation_durable', label: 'Urbanisation durable' },
  { value: 'acces_energie', label: 'Accès à l’énergie' },
  { value: 'autre', label: 'Autre' },
]

export const libelleCategorieIdeeForce = (cat: string | null): string =>
  CATEGORIES_IDEE_FORCE.find(c => c.value === cat)?.label ?? (cat || 'Non défini')

export const useAdminIdeaForces = () => {
  const { adminFetch, listerPagine, pagination, sort, loading, error, allerPage, changerTri, reinitialiserPagination } = useAdmin()

  const ideaForces = ref<AdminIdeaForce[]>([])
  const ideaForceDetail = ref<AdminIdeaForceDetail | null>(null)
  const medias = ref<AdminIdeaForceMedia[]>([])

  const filtres = reactive({
    recherche: '',
    categorie_proposition: '',
    urgence: '',
    pays_id: '',
    etat: '',
  })

  const chargerListe = async () => {
    const params: Record<string, any> = { ...filtres }
    if (!params.categorie_proposition) delete params.categorie_proposition
    if (!params.urgence) delete params.urgence
    if (!params.pays_id) delete params.pays_id
    if (!params.etat) delete params.etat
    const result = await listerPagine<AdminIdeaForce>('/api/admin/idea-forces', params)
    if (result) ideaForces.value = result.data
  }

  const chargerDetail = async (id: string) => {
    const response = await adminFetch<ApiResponse<AdminIdeaForceDetail>>(`/api/admin/idea-forces/${id}`)
    if (response.success && response.data) ideaForceDetail.value = response.data
    return response.data
  }

  const creer = async (form: Partial<CreerIdeaForceForm>) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      '/api/admin/idea-forces',
      { method: 'POST', body: form },
    )
    return response.data
  }

  const modifier = async (id: string, form: Partial<CreerIdeaForceForm>) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      `/api/admin/idea-forces/${id}`,
      { method: 'PUT', body: form },
    )
    return response.data
  }

  const supprimer = async (id: string) => {
    await adminFetch<ApiResponse<null>>(`/api/admin/idea-forces/${id}`, { method: 'DELETE' })
  }

  // Medias
  const chargerMedias = async (ideaForceId: string) => {
    const response = await adminFetch<ApiResponse<AdminIdeaForceMedia[]>>(
      `/api/admin/idea-forces/${ideaForceId}/medias`,
    )
    if (response.success && response.data) medias.value = response.data
    return response.data
  }

  const ajouterMedia = async (ideaForceId: string, media: { media_url: string; type_mime?: string; ordre?: number }) => {
    const response = await adminFetch<ApiResponse<{ id: string }>>(
      `/api/admin/idea-forces/${ideaForceId}/medias`,
      { method: 'POST', body: media },
    )
    return response.data
  }

  const retirerMedia = async (ideaForceId: string, mediaId: string) => {
    await adminFetch<ApiResponse<null>>(
      `/api/admin/idea-forces/${ideaForceId}/medias/${mediaId}`,
      { method: 'DELETE' },
    )
  }

  return {
    ideaForces, ideaForceDetail, medias, filtres,
    pagination, sort, loading, error,
    chargerListe, chargerDetail, creer, modifier, supprimer,
    chargerMedias, ajouterMedia, retirerMedia,
    allerPage, changerTri, reinitialiserPagination,
  }
}
