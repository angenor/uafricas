/**
 * Contes du terroir, la veillée du griot (feature 027).
 *
 * Le serveur juge tout et garde deux secrets : la vraie suite d'un pari (et
 * les fragments qui la racontent) n'arrive qu'après le choix ; la position
 * d'un détail caché qu'après sa trouvaille. Ce composable ne fait que
 * transmettre. Le quiz final se joue par les routes ordinaires des parties
 * (`useJeu().suivante / repondre / declarerInjouable`).
 */

export interface PaysConteAPI { iso: string, nom: string, principal: boolean }

export interface CreditAPI {
  objet: 'decor' | 'silhouette' | 'voix'
  libelle: string
  auteur: string
  licence: string | null
  source: string | null
}

export interface PersonnageAPI {
  id: string
  nom: string
  nom_langue: string | null
  langue: string | null
  trait: string
  symbolique: string
  tradition: string | null
  silhouette_url: string | null
  largeur: number | null
  hauteur: number | null
  u: number
  v: number
  echelle: number
  miroir: boolean
}

/** Une case illustrée (format webtoon, migration 66) : jamais de texte dedans. */
export interface CaseConteAPI {
  url: string
  largeur: number
  hauteur: number
  alt: string
}

export interface FragmentAPI {
  ordre: number
  moment: 'avant_pari' | 'apres_pari'
  texte: string
  texte_langue: string | null
  audio_url: string | null
  audio_langue_url: string | null
  /** Vide quand le conte n'est pas encore illustré en cases. */
  cases?: CaseConteAPI[]
}

export interface DetailServiAPI {
  id: string
  indice: string
  indice_renforce?: string
  trouve: boolean
  passe: boolean
  position?: { u: number, v: number }
  libelle?: string
  explication?: string
}

export interface PariServiAPI {
  question: string
  suites: string[]
  /** Rang (1…n) de la vraie suite : absent tant que le membre n'a pas parié. */
  vraie?: number
  mon_choix: number | null
}

export interface SceneAPI {
  id: string
  rang: number
  total: number
  titre: string
  texte_alternatif: string
  couches: { fond: string | null, milieu: string | null, avant: string | null }
  largeur: number
  hauteur: number
  personnages: PersonnageAPI[]
  fragments: FragmentAPI[]
  savez_vous: { texte: string, mot: string | null, traduction: string | null } | null
  pari: PariServiAPI | null
  /** Absents en veillée : on n'y cherche pas les détails. */
  details?: DetailServiAPI[]
  essais_manques?: number
  peut_passer?: boolean
  franchie: boolean
  credits: CreditAPI[]
}

export interface ConteListeAPI {
  id: string
  slug: string
  titre: string
  accroche: string | null
  vignette_url: string | null
  peuple: string | null
  langue: string | null
  region: string | null
  pays: PaysConteAPI[]
  duree_minutes: number
  nombre_scenes: number
  mes_etoiles: number | null
}

export interface ListeContesAPI {
  par_pays: Record<string, number>
  langues: string[]
  contes: ConteListeAPI[]
}

export interface ProvenanceAPI {
  peuple: string | null
  langue: string | null
  region: string | null
  pays: PaysConteAPI[]
  type_source: 'collecte_orale' | 'archive' | 'reecriture' | null
  references_sources: string | null
  auteur_reecriture: string | null
  conteur: string | null
  collecteur: string | null
  date_collecte: string | null
  licence_texte: string | null
  contexte_recit: string | null
  formule_ouverture: string | null
  formule_ouverture_langue: string | null
  formule_cloture: string | null
  formule_cloture_langue: string | null
}

export interface ContePresentationAPI {
  id: string
  slug: string
  titre: string
  accroche: string | null
  couverture_url: string | null
  vignette_url: string | null
  duree_minutes: number
  nombre_scenes: number
  nombre_quiz: number
  provenance: ProvenanceAPI
  relecture: { relecteur: string, qualite: string, date: string } | null
  ma_lecture: { id: string, etat: string, scenes_franchies: number } | null
  terminee: boolean
}

export interface EtatLectureAPI {
  lecture_id: string
  conte_id: string
  slug: string
  etat: 'en_cours' | 'terminee'
  /** Rang de la première scène non franchie ; `total + 1` quand toutes le sont. */
  scene_courante: number
  total: number
  partie_id: string | null
  quiz: { total: number, termine: boolean }
}

export interface RevelationPariAPI {
  juste: boolean
  vraie: number
  suite: string
  deja_fait: boolean
  mon_choix: number
  fragments_apres: FragmentAPI[]
}

export interface DetailReveleAPI {
  id: string
  libelle: string
  explication: string
  position: { u: number, v: number }
}

export interface ResultatViseeConteAPI {
  trouve: boolean
  detail?: DetailReveleAPI
  essais_manques: number
  peut_passer: boolean
}

export interface VarianteAPI {
  peuple: string
  pays: PaysConteAPI[]
  resume: string
  source: string
}

export interface FinConteAPI {
  morale: string | null
  proverbe: { id: string, contenu: string, peuple: string | null } | null
  formule_cloture: string | null
  formule_cloture_langue: string | null
  pays: PaysConteAPI[]
  variantes: VarianteAPI[]
  credits: CreditAPI[]
}

export interface BilanConteAPI extends FinConteAPI {
  conte_id: string
  slug: string
  titre: string
  etoiles: number
  bonnes: number
  comptees: number
  paris_justes: number
  paris_faits: number
  gain: { prime_completion: number, prime_etoiles: number, total: number }
  premiere_completion: boolean
  meilleures_etoiles: number
}

export interface PageVeilleeAPI {
  rang: number
  total: number
  scene?: SceneAPI
  fin?: FinConteAPI
}

export interface EntreeCarnetAPI {
  conte_id: string
  slug: string
  titre: string
  vignette_url: string | null
  peuple: string | null
  morale: string | null
  premiere_completion: string
  meilleures_etoiles: number
  retire: boolean
  retire_source: boolean
}

export interface CarnetContesAPI {
  entrees: EntreeCarnetAPI[]
  contes_disponibles: number
}

export interface FiltresContes {
  pays?: string | null
  region?: string | null
  langue?: string | null
}

export const LIBELLES_SOURCE: Record<string, string> = {
  collecte_orale: 'Collecte orale',
  archive: 'Archive',
  reecriture: 'Réécriture pour AfricanS',
}

export const LIBELLES_LICENCE: Record<string, string> = {
  domaine_public: 'Domaine public',
  cc0: 'CC0',
  cc_by: 'CC BY',
  cc_by_sa: 'CC BY-SA',
  cession: 'Cession de droits',
}

export const LIBELLES_REGION: Record<string, string> = {
  ouest: 'Afrique de l\'Ouest',
  centre: 'Afrique centrale',
  est: 'Afrique de l\'Est',
  nord: 'Afrique du Nord',
  australe: 'Afrique australe',
}

/**
 * Adresse d'un média de conte. Les fichiers téléversés (`/uploads/…`) sont
 * servis par le backend ; les médias livrés avec le site (`/medias-contes/…`)
 * par le front lui-même, et ne doivent pas recevoir le préfixe de l'API.
 */
export const urlConte = (chemin: string | null | undefined): string | null => {
  if (!chemin) return null
  if (chemin.startsWith('/uploads/')) return urlMedia(chemin)
  return chemin
}

export const useContes = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  /** Appel au jeu, jeton joint s'il existe, rejoué une fois après rafraîchissement sur 401. */
  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown>, query?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, { ...options, headers: entetes() })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number, statusCode?: number })?.status
        ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const poster = <T>(chemin: string, body?: Record<string, unknown>) => appel<T>(chemin, { method: 'POST', body })

  return {
    lister: (filtres: FiltresContes = {}) =>
      appel<ListeContesAPI>('/contes', {
        query: Object.fromEntries(Object.entries(filtres).filter(([, v]) => v != null && v !== '')),
      }),
    presentation: (slug: string) => appel<ContePresentationAPI>(`/contes/${encodeURIComponent(slug)}`),
    veillee: (slug: string, rang: number) =>
      appel<PageVeilleeAPI>(`/contes/${encodeURIComponent(slug)}/veillee`, { query: { scene: rang } }),
    commencer: (conteId: string) => poster<EtatLectureAPI>(`/contes/${conteId}/lectures`),
    scene: (lid: string, rang: number) => appel<SceneAPI>(`/contes/lectures/${lid}/scenes/${rang}`),
    parier: (lid: string, scene: string, choix: number) =>
      poster<RevelationPariAPI>(`/contes/lectures/${lid}/scenes/${scene}/pari`, { choix }),
    viser: (lid: string, scene: string, u: number, v: number) =>
      poster<ResultatViseeConteAPI>(`/contes/lectures/${lid}/scenes/${scene}/viser`, { u, v }),
    passer: (lid: string, detail: string) =>
      poster<DetailReveleAPI>(`/contes/lectures/${lid}/details/${detail}/passer`),
    franchir: (lid: string, scene: string) =>
      poster<EtatLectureAPI>(`/contes/lectures/${lid}/scenes/${scene}/franchir`),
    terminer: (lid: string) => poster<BilanConteAPI>(`/contes/lectures/${lid}/terminer`),
    carnet: () => appel<CarnetContesAPI>('/contes/carnet'),
    signaler: (conteId: string, motif: string, texte: string) =>
      poster<{ signale: boolean }>(`/contes/${conteId}/signaler`, { motif, texte }),
  }
}
