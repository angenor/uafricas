// Composable admin : langues et traductions de l'interface publique (feature 015-i18n).
// Contrat d'API : specs/015-i18n/plan.md, section « Admin ». Permission serveur `i18n.gerer`.
import { useAdmin } from '~/composables/useAdmin'
import type { ApiResponse, PaginatedResponse } from '~/types/admin'

export type DirectionLangue = 'ltr' | 'rtl'
export type StatutTraduction = 'toutes' | 'manquantes' | 'traduites'

/** Langue vue du back-office, avec sa couverture de traduction */
export interface AdminLangue {
  code: string
  libelle: string
  libelle_natif: string
  direction: DirectionLangue
  actif: boolean
  est_defaut: boolean
  ordre: number
  total_cles: number
  traduites: number
  /** Pourcentage 0–100, une décimale */
  couverture: number
}

export interface CreerLangueForm {
  code: string
  libelle: string
  libelle_natif: string
  direction: DirectionLangue
  actif: boolean
  ordre: number
}

/** Le code est l'identifiant : il n'est pas modifiable */
export type ModifierLangueForm = Omit<CreerLangueForm, 'code'>

export interface AdminModuleTraduction {
  module: string
  total: number
}

export interface AdminCleTraduction {
  cle: string
  module: string
  description: string | null
  /** Texte français d'origine (référence) */
  valeur_source: string
  /** Valeur française servie : COALESCE(traduction fr, valeur_source) */
  valeur_fr: string
  /** Traduction dans la langue demandée, `null` si manquante */
  valeur: string | null
  updated_at: string | null
}

export interface FiltresCles {
  langue: string
  module?: string
  statut?: StatutTraduction
  q?: string
}

export interface ResultatEnregistrement {
  mis_a_jour: number
  supprimees: number
}

export interface ResultatImport {
  crees: number
  mis_a_jour: number
  ignores: number
  inconnues: string[]
}

/** Taille maximale d'un lot accepté par `PUT /traductions/{langue}` */
export const TAILLE_MAX_LOT = 500

/** Extrait le message d'erreur d'une réponse `$fetch` en échec (enveloppe `ApiResponse`) */
export const messageErreurApi = (e: unknown, defaut = 'L\'opération a échoué.'): string => {
  const err = e as { data?: { error?: string; message?: string }; message?: string }
  return err?.data?.error || err?.data?.message || err?.message || defaut
}

/** Paramètres nommés `{xxx}` d'un message vue-i18n, triés et dédoublonnés.
 *  Les littéraux `{'@'}` ne sont pas des paramètres et sont exclus. */
export const parametresMessage = (texte: string | null | undefined): string[] => {
  if (!texte) return []
  const trouves = new Set<string>()
  for (const m of texte.matchAll(/\{\s*([A-Za-z_][A-Za-z0-9_]*)\s*\}/g)) {
    trouves.add(m[1]!)
  }
  return [...trouves].sort()
}

export const useAdminTraductions = () => {
  const {
    adminFetch, listerPagine, pagination, sort, loading, error,
    allerPage, reinitialiserPagination,
  } = useAdmin()

  // Écran de travail : 50 clés par page
  pagination.parPage = 50

  const base = '/api/admin/i18n'

  /** Déballe l'enveloppe `ApiResponse` ; lève si `success` est faux */
  const deballer = <T>(r: ApiResponse<T>): T => {
    if (!r.success) throw new Error(r.error || 'Erreur inconnue')
    return r.data as T
  }

  // ── Langues ─────────────────────────────────────────────
  const listerLangues = async (): Promise<AdminLangue[]> =>
    deballer(await adminFetch<ApiResponse<AdminLangue[]>>(`${base}/langues`)) ?? []

  const creerLangue = async (form: CreerLangueForm) =>
    deballer(await adminFetch<ApiResponse<AdminLangue>>(`${base}/langues`, { method: 'POST', body: form }))

  const modifierLangue = async (code: string, form: ModifierLangueForm) =>
    deballer(await adminFetch<ApiResponse<AdminLangue>>(
      `${base}/langues/${encodeURIComponent(code)}`, { method: 'PUT', body: form },
    ))

  const supprimerLangue = async (code: string) => {
    await adminFetch<ApiResponse<null>>(`${base}/langues/${encodeURIComponent(code)}`, { method: 'DELETE' })
  }

  // ── Modules ─────────────────────────────────────────────
  const listerModules = async (): Promise<AdminModuleTraduction[]> =>
    deballer(await adminFetch<ApiResponse<AdminModuleTraduction[]>>(`${base}/modules`)) ?? []

  // ── Clés (paginées) ─────────────────────────────────────
  /** Utilise l'état `pagination` partagé (page, par_page). Pas de tri côté serveur. */
  const listerCles = (filtres: FiltresCles): Promise<PaginatedResponse<AdminCleTraduction> | null> =>
    listerPagine<AdminCleTraduction>(`${base}/cles`, {
      langue: filtres.langue,
      module: filtres.module || undefined,
      statut: filtres.statut && filtres.statut !== 'toutes' ? filtres.statut : undefined,
      q: filtres.q?.trim() || undefined,
      tri_par: undefined,
      tri_dir: undefined,
    })

  /** Enregistrement en lot. Valeur vide ou `null` ⇒ suppression (repli sur le français).
   *  Lève en 400 si les paramètres `{xxx}` diffèrent du français (détail dans `error`). */
  const enregistrerTraductions = async (
    langue: string,
    traductions: { cle: string; valeur: string | null }[],
  ): Promise<ResultatEnregistrement> => {
    const total: ResultatEnregistrement = { mis_a_jour: 0, supprimees: 0 }
    for (let i = 0; i < traductions.length; i += TAILLE_MAX_LOT) {
      const lot = traductions.slice(i, i + TAILLE_MAX_LOT)
      const r = deballer(await adminFetch<ApiResponse<ResultatEnregistrement>>(
        `${base}/traductions/${encodeURIComponent(langue)}`,
        { method: 'PUT', body: { traductions: lot } },
      ))
      total.mis_a_jour += r?.mis_a_jour ?? 0
      total.supprimees += r?.supprimees ?? 0
    }
    return total
  }

  const modifierDescriptionCle = async (cle: string, description: string | null) =>
    deballer(await adminFetch<ApiResponse<AdminCleTraduction>>(
      `${base}/cles/${encodeURIComponent(cle)}`, { method: 'PUT', body: { description } },
    ))

  // ── Export / import ─────────────────────────────────────
  /** Dictionnaire plat `{ cle: valeur }` (manquantes à `""` si demandé) */
  const exporterLangue = async (langue: string, inclureManquantes = true): Promise<Record<string, string>> => {
    const r = await adminFetch<ApiResponse<Record<string, string>> | Record<string, string>>(
      `${base}/export/${encodeURIComponent(langue)}`,
      { params: { inclure_manquantes: inclureManquantes ? 'true' : 'false' } },
    )
    // Enveloppe habituelle attendue ; tolère un dictionnaire nu.
    if (r && typeof r === 'object' && 'success' in r && 'data' in r) {
      return deballer(r as ApiResponse<Record<string, string>>) ?? {}
    }
    return r as Record<string, string>
  }

  const importerLangue = async (langue: string, messages: Record<string, string>, ecraser: boolean) =>
    deballer(await adminFetch<ApiResponse<ResultatImport>>(
      `${base}/import/${encodeURIComponent(langue)}`,
      { method: 'POST', body: { messages, ecraser } },
    ))

  return {
    pagination, sort, loading, error,
    allerPage, reinitialiserPagination,
    listerLangues, creerLangue, modifierLangue, supprimerLangue,
    listerModules,
    listerCles, enregistrerTraductions, modifierDescriptionCle,
    exporterLangue, importerLangue,
  }
}
