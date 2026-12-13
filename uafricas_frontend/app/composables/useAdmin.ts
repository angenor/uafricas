// Composable pour l'administration : client API admin de base
import type {
  ApiResponse,
  PaginatedResponse,
  AdminMeResponse,
  PaginationState,
  SortState,
} from '~/types/admin'

/** Tailles de page proposées sous chaque tableau. */
export const TAILLES_PAGE = [25, 50, 100]
export const TAILLE_PAGE_DEFAUT = 25

/** Bilan d'une action groupée : ce qui est passé, ce qui a été refusé et pourquoi. */
export interface BilanGroupe {
  reussis: string[]
  echecs: { id: string, erreur: string }[]
}

/**
 * Applique une action unitaire à chaque identifiant, quatre à la fois, sans
 * s'arrêter au premier refus. Sert les écrans dont l'API ne connaît que la
 * décision unitaire : chaque élément garde ainsi ses propres règles
 * (transaction, notification, journal d'audit).
 */
export async function appliquerAChacun(
  ids: string[],
  action: (id: string) => Promise<unknown>,
  parallele = 4,
): Promise<BilanGroupe> {
  const bilan: BilanGroupe = { reussis: [], echecs: [] }
  let i = 0
  const ouvrier = async () => {
    while (i < ids.length) {
      const id = ids[i++]!
      try {
        await action(id)
        bilan.reussis.push(id)
      }
      catch (e: any) {
        bilan.echecs.push({ id, erreur: e?.data?.error || e?.message || 'Refusé' })
      }
    }
  }
  await Promise.all(Array.from({ length: Math.min(parallele, ids.length) }, ouvrier))
  return bilan
}

export const useAdmin = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const router = useRouter()

  // ── Etat reactif de pagination ───────────────────────────
  // La taille de page est gardée par écran sur l'appareil : qui choisit
  // 100 lignes pour la revue les retrouve en revenant.
  const route = useRoute()
  const cleTaille = `admin-par-page:${route.path}`
  const lireTaille = (): number => {
    if (!import.meta.client) return TAILLE_PAGE_DEFAUT
    const n = Number(localStorage.getItem(cleTaille))
    return TAILLES_PAGE.includes(n) ? n : TAILLE_PAGE_DEFAUT
  }

  const pagination = reactive<PaginationState>({
    page: 1,
    parPage: lireTaille(),
    total: 0,
    totalPages: 1,
  })

  if (import.meta.client) {
    watch(() => pagination.parPage, (n) => {
      if (n === TAILLE_PAGE_DEFAUT) localStorage.removeItem(cleTaille)
      else localStorage.setItem(cleTaille, String(n))
    })
  }

  const sort = reactive<SortState>({
    column: 'created_at',
    direction: 'desc',
  })

  const loading = ref(false)
  const error = ref<string | null>(null)

  // ── Fetch avec authentification admin ────────────────────
  type HttpMethod = 'GET' | 'POST' | 'PUT' | 'DELETE' | 'PATCH'

  const adminFetch = async <T>(
    url: string,
    options: { method?: HttpMethod; body?: any; params?: Record<string, any>; headers?: Record<string, string> } = {},
  ): Promise<T> => {
    if (!userStore.accessToken) {
      throw new Error('Non authentifie')
    }

    // Construire l'URL avec les query params
    let fullUrl = url.startsWith('http') ? url : `${apiBase}${url}`
    if (options.params) {
      const searchParams = new URLSearchParams()
      for (const [key, value] of Object.entries(options.params)) {
        if (value !== undefined && value !== null && value !== '') {
          searchParams.set(key, String(value))
        }
      }
      const queryString = searchParams.toString()
      if (queryString) {
        fullUrl += `?${queryString}`
      }
    }

    const response = await $fetch<T>(fullUrl, {
      method: options.method,
      body: options.body,
      headers: {
        Authorization: `Bearer ${userStore.accessToken}`,
        // Un envoi de fichier (FormData) ne doit PAS porter ce type : le
        // navigateur pose lui-même `multipart/form-data` avec sa frontière.
        ...(options.body instanceof FormData ? {} : { 'Content-Type': 'application/json' }),
        ...(options.headers || {}),
      },
      onResponseError({ response }) {
        // Gestion centralisee des erreurs 401/403
        if (response.status === 401) {
          userStore.clearUser()
          // Conserver la page admin courante pour y revenir apres reconnexion
          const cible = router.currentRoute.value.fullPath
          navigateTo({ path: '/login', query: { redirect: cible } })
        }
        else if (response.status === 403) {
          error.value = 'Acces interdit : permissions insuffisantes'
        }
      },
    })

    return response
  }

  // ── Verifier la session admin ────────────────────────────
  const verifierSession = async (): Promise<AdminMeResponse | null> => {
    try {
      const response = await adminFetch<ApiResponse<AdminMeResponse>>(
        '/api/admin/me',
      )
      return response.data
    }
    catch {
      return null
    }
  }

  // ── Listing pagine generique ─────────────────────────────
  const listerPagine = async <T>(
    endpoint: string,
    filtres: Record<string, any> = {},
  ): Promise<PaginatedResponse<T> | null> => {
    loading.value = true
    error.value = null

    try {
      const params: Record<string, any> = {
        page: pagination.page,
        par_page: pagination.parPage,
        tri_par: sort.column,
        tri_dir: sort.direction,
        ...filtres,
      }

      const response = await adminFetch<ApiResponse<PaginatedResponse<T>>>(
        endpoint,
        { params },
      )

      if (response.success && response.data) {
        pagination.total = response.data.total
        pagination.totalPages = response.data.total_pages
        pagination.page = response.data.page
        return response.data
      }

      error.value = response.error || 'Erreur lors du chargement'
      return null
    }
    catch (e: any) {
      error.value = e?.data?.error || e?.message || 'Erreur reseau'
      return null
    }
    finally {
      loading.value = false
    }
  }

  // ── Helpers de navigation pagination ─────────────────────
  const allerPage = (page: number) => {
    pagination.page = Math.max(1, Math.min(page, pagination.totalPages))
  }

  const pageSuivante = () => {
    if (pagination.page < pagination.totalPages) {
      pagination.page++
    }
  }

  const pagePrecedente = () => {
    if (pagination.page > 1) {
      pagination.page--
    }
  }

  const changerTri = (colonne: string) => {
    if (sort.column === colonne) {
      sort.direction = sort.direction === 'asc' ? 'desc' : 'asc'
    }
    else {
      sort.column = colonne
      sort.direction = 'desc'
    }
    pagination.page = 1
  }

  const reinitialiserPagination = () => {
    pagination.page = 1
    pagination.total = 0
    pagination.totalPages = 1
  }

  return {
    appliquerAChacun,
    // Etat
    pagination,
    sort,
    loading: readonly(loading),
    error: readonly(error),

    // Client API
    adminFetch,
    verifierSession,
    listerPagine,

    // Navigation pagination
    allerPage,
    pageSuivante,
    pagePrecedente,
    changerTri,
    reinitialiserPagination,
  }
}
