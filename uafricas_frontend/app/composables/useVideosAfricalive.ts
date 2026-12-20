import { useUserStore } from '~/stores/user'

export type EtatVideoAfricalive = 'en_attente' | 'publie' | 'refuse'

/** DTO de `GET /api/africalive/videos` (et des écrans du back-office). */
export interface VideoAfricaliveAPI {
  id: string
  titre: string
  description: string
  /** Identifiant de thème (`utils/themesAfricalive`). */
  theme: string
  theme_autre: string | null
  pays: string | null
  ville: string | null
  /** Fichier de la plateforme ou adresse YouTube ; absente pendant la conversion. */
  video_url: string | null
  vignette_url: string | null
  duree_ms: number | null
  traitement: 'en_cours' | 'pret'
  etat: EtatVideoAfricalive
  motif_refus: string | null
  auteur_id: string | null
  auteur_nom: string | null
  auteur_photo_url: string | null
  africantive_id: string | null
  africantive_titre: string | null
  created_at: string
  decide_at: string | null
}

export interface FiltresVideos {
  recherche?: string
  theme?: string
  pays?: string
  africantive?: string
  page?: number
  par_page?: number
}

export interface DepotVideo {
  titre: string
  description: string
  theme: string
  theme_autre?: string
  pays?: string
  ville?: string
  africantive_id?: string
  youtube_url?: string
  fichier?: File | null
}

interface Page<T> { data: T[], total: number, page: number, par_page: number, total_pages: number }
interface ApiResponse<T> { success: boolean, data: T | null, error: string | null }

/** Mêmes bornes que le serveur (`services/video.rs`), qui a le dernier mot. */
export const VIDEO_POIDS_MAX = 300 * 1024 * 1024
export const VIDEO_DUREE_MAX_S = 301

/** « 2:05 » */
export const dureeVideo = (ms: number | null): string => {
  if (!ms) return ''
  const s = Math.round(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

/** Vidéos courtes d'Africalive, seules ou rattachées à une initiative. */
export const useVideosAfricalive = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t } = useI18n()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  const absolu = (url: string | null) => (url?.startsWith('/') ? `${apiBase}${url}` : url)
  const resoudre = (v: VideoAfricaliveAPI): VideoAfricaliveAPI => ({
    ...v,
    video_url: absolu(v.video_url),
    vignette_url: absolu(v.vignette_url),
    auteur_photo_url: absolu(v.auteur_photo_url),
  })

  const lister = async (filtres: FiltresVideos = {}): Promise<Page<VideoAfricaliveAPI>> => {
    const query = Object.fromEntries(Object.entries(filtres).filter(([, v]) => v))
    const r = await $fetch<ApiResponse<Page<VideoAfricaliveAPI>>>(`${apiBase}/api/africalive/videos`, { query })
    return { ...r.data!, data: r.data!.data.map(resoudre) }
  }

  const obtenir = async (id: string): Promise<VideoAfricaliveAPI> => {
    const r = await $fetch<ApiResponse<VideoAfricaliveAPI>>(`${apiBase}/api/africalive/videos/${id}`, { headers: entetes() })
    return resoudre(r.data!)
  }

  const listerMiennes = async (): Promise<VideoAfricaliveAPI[]> => {
    const r = await $fetch<ApiResponse<VideoAfricaliveAPI[]>>(`${apiBase}/api/africalive/videos/moi`, { headers: entetes() })
    return r.data!.map(resoudre)
  }

  const supprimer = (id: string) =>
    $fetch(`${apiBase}/api/africalive/videos/${id}`, { method: 'DELETE', headers: entetes() })

  /**
   * Envoie une vidéo. `XMLHttpRequest` et non `$fetch` : 300 Mo sur un réseau
   * mobile demandent une progression, que `fetch` ne donne pas. Rejette avec un
   * message lisible.
   */
  const deposer = async (depot: DepotVideo, surProgression: (pourcent: number) => void): Promise<void> => {
    // Le jeton vit 15 minutes : le renouveler avant un envoi qui peut durer.
    if (depot.fichier) await refreshAccessToken()

    const corps = new FormData()
    const { fichier, ...textes } = depot
    for (const [cle, valeur] of Object.entries(textes)) if (valeur) corps.append(cle, valeur)
    if (fichier) corps.append('video', fichier)

    await new Promise<void>((resolve, reject) => {
      const xhr = new XMLHttpRequest()
      xhr.open('POST', `${apiBase}/api/africalive/videos`)
      for (const [cle, valeur] of Object.entries(entetes())) xhr.setRequestHeader(cle, valeur)
      xhr.upload.onprogress = (e) => {
        if (e.lengthComputable) surProgression(Math.floor((e.loaded / e.total) * 100))
      }
      xhr.onerror = () => reject(new Error(t('africalive.erreurs.envoi')))
      xhr.onload = () => {
        if (xhr.status >= 200 && xhr.status < 300) return resolve()
        let message = ''
        try { message = (JSON.parse(xhr.responseText) as ApiResponse<unknown>).error ?? '' }
        catch { /* réponse du serveur web, sans JSON */ }
        // « Validation: … » : le préfixe technique ne se montre pas.
        reject(new Error(message.replace(/^[^:]{1,30}:\s*/, '') || t('africalive.erreurs.envoi')))
      }
      xhr.send(corps)
    })
  }

  return { lister, obtenir, listerMiennes, supprimer, deposer, resoudre }
}
