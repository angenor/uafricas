/**
 * Activités ludiques (feature 013) : modules, parties.
 *
 * Deux règles propres à ce composable :
 *
 * 1. Le jeton se lit dans le store (`useUserStore().accessToken`), jamais dans
 *    `localStorage` : seul le refresh token y est persisté.
 * 2. `appelAuth` rejoue UNE fois la requête après un rafraîchissement du jeton
 *    quand le serveur répond 401. L'access token vit 15 minutes en mémoire ; un
 *    membre qui laisse l'onglet ouvert puis lance une partie essuierait sinon
 *    un 401 muet, et aucun composable public ne rejoue de lui-même.
 */

export interface ModuleJeuAPI {
  code: string
  libelle: string
  route: string
  icone: string | null
  epreuves_jouables: number
  /** Faux tant que le module n'a pas de quoi composer une partie. */
  disponible: boolean
}

export interface PropositionServieAPI {
  /** Rang d'origine de la proposition : c'est lui qu'on renvoie au serveur. */
  cle: number
  texte: string
}

/** Les façons de répondre (feature 014). */
export type TypeReponse = 'choix' | 'carte' | 'ordre' | 'paires' | 'mot' | 'pays_multiples' | 'choix_multiples'

/**
 * L'épreuve AVANT la réponse : aucune clé de ce type ne dit la bonne réponse.
 * Pour l'ordre et les paires, les clés sont des rangs dans des tableaux stockés
 * au hasard : elles ne révèlent rien non plus.
 */
export interface EpreuveServieAPI {
  id: string
  type_reponse: TypeReponse
  enonce: string
  media_type: 'image' | 'audio' | null
  media_url: string | null
  difficulte: number
  /** choix : propositions ; ordre : éléments ; paires : colonne de gauche ; carte : vide. */
  propositions: PropositionServieAPI[]
  /** paires : colonne de droite, mélangée indépendamment. */
  appariements: PropositionServieAPI[] | null
  /** mot (feature 026) : les quatre photos, sans crédit. `propositions` est la réserve de lettres. */
  photos?: PhotoServieAPI[]
  /** mot : le nombre de cases à remplir. */
  nb_lettres?: number
  /** mot : les indices déjà achetés pour cette épreuve. */
  indices?: EtatIndicesAPI
  /** Plusieurs pays : pays requis ; plusieurs bonnes réponses : bonnes propositions (migration 60). */
  nb_attendus?: number
}

/** Une photo d'épreuve « Quatre regards », avant la réponse. */
export interface PhotoServieAPI {
  url: string
  alternative: string
}

/** Indices d'une épreuve « Quatre regards » (feature 026). */
export interface EtatIndicesAPI {
  /** Cases déjà remplies par indice (à partir de 1) et la clé de réserve qui les remplit. */
  lettres: { position: number, cle: number }[]
  /** Clés des lettres intruses, retirées de la réserve. */
  intrus: number[]
  /** Coût cumulé, en pourcentage du score de l'épreuve. */
  cout_pct: number
  /** Faux en duel. */
  disponibles: boolean
  /** Prix de chaque indice, en pourcentage du score de l'épreuve. */
  cout_lettre_pct: number
  cout_intrus_pct: number
  /** Renvoyé par l'achat : ce que l'épreuve rapporte encore. */
  score_possible?: number
}

/**
 * La réponse d'un membre : UNE seule forme renseignée. `{ cle: null }` : le
 * temps s'est écoulé.
 */
export interface ReponseJoueur {
  cle?: number | null
  /** ordre : les clés dans l'ordre proposé. */
  ordre?: number[]
  /** paires : clé de droite pour chaque clé de gauche, par clé de gauche croissante. */
  paires?: number[]
  /** carte : code ISO2 du pays désigné, en minuscules. */
  pays?: string
  /** mot : clés de la réserve, dans l'ordre des cases. */
  lettres?: number[]
  /** Plusieurs bonnes réponses : les clés cochées (migration 60). */
  cles?: number[]
  /** Plusieurs pays : codes ISO2 des pays cochés, en minuscules (migration 60). */
  pays_multiples?: string[]
}

/** Une réponse est-elle juste, au vu de la solution ? Sert l'affichage du duel direct. */
export const reponseJuste = (solution: SolutionAPI, reponse: ReponseJoueur | null | undefined): boolean => {
  if (!reponse) return false
  switch (solution.type_reponse) {
    case 'choix': return reponse.cle != null && reponse.cle === solution.bonne_cle
    case 'carte': return reponse.pays != null && reponse.pays === solution.bon_pays?.iso
    case 'ordre': return JSON.stringify(reponse.ordre ?? null) === JSON.stringify(solution.solution)
    case 'paires': return JSON.stringify(reponse.paires ?? null) === JSON.stringify(solution.solution)
    // Approché : deux lettres identiques échangées sont jugées justes par le
    // serveur, mais pas ici. Sert seulement l'affichage du duel direct.
    case 'mot': return JSON.stringify(reponse.lettres ?? null) === JSON.stringify(solution.solution)
    case 'choix_multiples': {
      const cles = [...(reponse.cles ?? [])].sort()
      return cles.length > 0 && JSON.stringify(cles) === JSON.stringify([...(solution.solution ?? [])].sort())
    }
    case 'pays_multiples': {
      const coches = reponse.pays_multiples ?? []
      const requis = (solution.bons_pays ?? []).map(p => p.iso)
      const permis = new Set([...requis, ...(solution.pays_toleres ?? []).map(p => p.iso)])
      return coches.length > 0 && requis.every(p => coches.includes(p)) && coches.every(p => permis.has(p))
    }
  }
}

export interface PaysCorrectionAPI {
  iso: string
  nom: string
}

/** La solution complète, selon le type ; commune aux parties et au duel direct. */
export interface SolutionAPI {
  type_reponse: TypeReponse
  /** choix : la bonne clé. */
  bonne_cle: number | null
  /** ordre : clés dans l'ordre attendu ; paires : clé de droite attendue par clé de gauche croissante. */
  solution: number[] | null
  /** ordre : justification par clé (« 46,0 millions d'habitants »). */
  valeurs: Record<string, string> | null
  /** carte : le bon pays. */
  bon_pays: PaysCorrectionAPI | null
  /** Plusieurs pays (migration 60) : les pays requis, puis ceux qu'on pouvait cocher sans faute. */
  bons_pays?: PaysCorrectionAPI[]
  pays_toleres?: PaysCorrectionAPI[]
  /** mot : le mot attendu, sa langue et sa traduction (feature 026). */
  mot?: string
  mot_langue?: string
  mot_traduction?: string
}

export type IssueReponse = 'bonne' | 'mauvaise' | 'sans_reponse' | 'injouable'

export interface CorrectionAPI extends SolutionAPI {
  rang: number
  epreuve_id: string
  issue: IssueReponse
  cle_choisie: number | null
  /** Ce qui a été joué, quel que soit le type. */
  jouee: ReponseJoueur
  explication: string | null
  /** Lien vers le contenu dont l'épreuve est tirée, s'il existe. */
  lien: string | null
  score_gagne: number
  signalable: boolean
  /** Auteur et licence du média (« Photo : … · CC BY-SA 4.0 »), montrés après la réponse seulement. */
  credit_media?: string
  /** Page d'origine du média, pour l'attribution. */
  source_media?: string
  /** mot : le crédit de chacune des quatre photos. */
  credits_photos?: { credit: string, source: string | null }[]
}

export type CadrePartie = 'libre' | 'entrainement' | 'defi' | 'duel' | 'pose' | 'etape' | 'decouverte' | 'cuisine'

export interface PartieAPI {
  id: string
  cadre: CadrePartie
  module: string | null
  defi_id: string | null
  duel_id: string | null
  nombre_epreuves: number
  rang_courant: number
  etat: 'en_cours' | 'terminee' | 'close'
  temps_epreuve_s: number
  bonnes: number
  score_gagne: number
  /** Temps de réponse cumulé mesuré par le serveur, pauses exclues : celui du record. */
  temps_total_ms: number
  /** Présents seulement sur une partie terminée ou close : le bilan. */
  score_total?: number
  /** Rang dans la saison en cours, s'il y en a une et que le membre y a du score. */
  rang_saison?: number
  reponses?: Array<{ rang: number, epreuve_id: string, issue: IssueReponse }>
  /** « Pose le pays » terminée (feature 020). */
  pose?: BilanPoseAPI
  /** Étape du Tour d'Afrique terminée (feature 020). */
  etape?: BilanEtapeAPI
  /** Pays d'une étape du Tour, dès la première épreuve (feature 020). */
  pays_etape?: { iso: string, nom: string }
}

export interface RecordPoseAPI {
  bonnes: number
  total: number
  temps_ms: number
  atteint_at: string
}

export interface BilanPoseAPI {
  zone: string
  indice: string
  /** Cette partie EST le record de la combinaison. */
  nouveau_record: boolean
  record: RecordPoseAPI | null
}

export interface BilanEtapeAPI {
  pays_id: string
  iso: string
  nom: string
  /** Étoiles de CETTE partie. */
  etoiles: number
  /** Étoiles gardées sur l'étape (la meilleure note). */
  meilleures_etoiles: number
  /** Score versé par cette partie pour des étoiles nouvelles. */
  prime: number
  /** Pays que cette réussite vient d'ouvrir. */
  pays_ouverts: string[]
  /** Date du tampon du pays (première réussite), `null` sans étoile (feature 025). */
  tampon_at?: string | null
  /** Cette partie a posé le tampon. */
  premier_tampon?: boolean
  /** Souvenirs déballés par cette partie : un par étoile nouvelle. */
  souvenirs_gagnes?: { rang: number, nom: string, image_url: string, alternative: string, credit: string, source_url: string | null }[]
  /** Langue du salut du décor, révélée seulement ici. */
  salut_langue?: string | null
}

export interface PresentationAPI {
  terminee: boolean
  rang: number
  sur: number
  /** Instant où le temps imparti s'achève, fixé par le serveur. */
  expire_a: string | null
  /** Heure du serveur : le compte à rebours s'y cale. */
  maintenant: string
  epreuve: EpreuveServieAPI | null
  /** Correction de l'épreuve laissée sans réponse (temps écoulé, rechargement). */
  precedente: CorrectionAPI | null
}

export interface DefiAPI {
  id: string
  periodicite: 'jour' | 'semaine'
  /** Jour UTC, ou lundi UTC de la semaine. */
  periode_debut: string
  /** Instant où la période s'achève. */
  fin_at: string
  nombre_epreuves: number
  titre: string | null
  module: string | null
  /** La participation du membre ; `null` s'il n'a pas joué, ou s'il est visiteur. */
  ma_partie: { id: string, etat: PartieAPI['etat'], bonnes: number, score_gagne: number } | null
}

export interface DefisCourantsAPI {
  /** `null` quand le vivier ne permet pas de composer le défi. */
  jour: DefiAPI | null
  semaine: DefiAPI | null
  /** Jours consécutifs de défi du jour terminé ; 0 dès qu'un jour a été manqué. */
  serie_jours: number
  maintenant: string
}

export interface LigneResultatDefiAPI {
  rang: number
  utilisateur_id: string
  nom: string
  prenom: string
  slug: string | null
  photo_url: string | null
  bonnes: number
  temps_total_ms: number
}

export interface ResultatsDefiAPI {
  defi: DefiAPI
  en_cours: boolean
  participants: number
  podium: LigneResultatDefiAPI[]
  moi: LigneResultatDefiAPI | null
}

/**
 * Temps restant, dit en DURÉE (« 5 h 12 »), jamais en heure d'horloge : la
 * période d'un défi est en temps universel, une heure affichée serait fausse
 * pour la plupart des membres.
 */
export const dureeRestante = (finAt: string, maintenant: string | number = Date.now()): string => {
  const ms = new Date(finAt).getTime() - new Date(maintenant).getTime()
  if (ms <= 0) return 'terminé'
  const minutes = Math.floor(ms / 60000)
  const jours = Math.floor(minutes / 1440)
  const heures = Math.floor((minutes % 1440) / 60)
  if (jours > 0) return `${jours} j ${heures} h`
  if (heures > 0) return `${heures} h ${String(minutes % 60).padStart(2, '0')}`
  return `${Math.max(1, minutes)} min`
}

/**
 * Version traduite de `dureeRestante`, à appeler dans `setup` : même calcul,
 * unités dans la langue courante. La fonction ci-dessus reste pour
 * compatibilité (français).
 */
export const useDureeRestante = () => {
  const { t } = useI18n()
  return (finAt: string, maintenant: string | number = Date.now()): string => {
    const ms = new Date(finAt).getTime() - new Date(maintenant).getTime()
    if (ms <= 0) return t('jeu.duree.terminee')
    const minutes = Math.floor(ms / 60000)
    const jours = Math.floor(minutes / 1440)
    const heures = Math.floor((minutes % 1440) / 60)
    if (jours > 0) return t('jeu.duree.jours_heures', { j: jours, h: heures })
    if (heures > 0) return t('jeu.duree.heures_minutes', { h: heures, m: String(minutes % 60).padStart(2, '0') })
    return t('jeu.duree.minutes', { m: Math.max(1, minutes) })
  }
}

/**
 * Suffixe ordinal d'un rang (« 1re », « 2e » / « 1st », « 2nd »), à appeler
 * dans `setup`. Les catégories couvrent les deux langues livrées ; une langue
 * ajoutée au back-office traduit les cinq clés `jeu.rang.suffixe.*`.
 */
export const useSuffixeRang = () => {
  const { t } = useI18n()
  return (n: number | null | undefined): string => {
    if (n == null) return ''
    if (n === 1) return t('jeu.rang.suffixe.premier')
    const d = n % 10
    const c = n % 100
    if (c >= 11 && c <= 13) return t('jeu.rang.suffixe.autre')
    if (d === 1) return t('jeu.rang.suffixe.un')
    if (d === 2) return t('jeu.rang.suffixe.deux')
    if (d === 3) return t('jeu.rang.suffixe.trois')
    return t('jeu.rang.suffixe.autre')
  }
}

export interface MonJeuAPI {
  score_total: number
  saison: { id: string, nom: string, score: number, rang: number | null } | null
  /**
   * Pays sous lequel le PROCHAIN gain sera classé : origine, repli sur la
   * résidence. `null` : aucun pays au profil, donc aucun classement de pays.
   */
  pays_rattachement: { id: string, nom: string } | null
  serie_jours: number
  par_module: Array<{ code: string, libelle: string, score: number }>
  score_parties: number
  score_defis: number
  score_duels: number
}

export interface PartieHistoriqueAPI {
  id: string
  cadre: CadrePartie
  module_code: string | null
  etat: 'terminee' | 'close'
  bonnes: number
  nombre_epreuves: number
  score_gagne: number
  created_at: string
}

export interface HistoriquePartiesAPI {
  elements: PartieHistoriqueAPI[]
  total: number
  page: number
  taille: number
}

export interface CreerPartieOptions {
  paysId?: string | null
  theme?: string | null
  /** À demander explicitement : le serveur refuse sinon (409). */
  entrainement?: boolean
}

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/**
 * Le serveur refuse en 409 une partie libre quand le membre a déjà joué toutes
 * les épreuves, pour que l'entraînement soit ANNONCÉ avant de commencer. Ce
 * marqueur distingue ce refus des autres 409 (module fermé, vivier insuffisant).
 */
const MARQUEUR_ENTRAINEMENT = 'entraînement'

/** Message d'erreur du serveur, sans son préfixe technique (« Conflit: … »). */
export const messageErreurJeu = (e: unknown, defaut = 'Une erreur est survenue.'): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut ? brut.replace(/^[^:]{1,30}:\s*/, '') : defaut
}

export const estRefusEntrainement = (e: unknown): boolean => {
  const err = e as { status?: number, statusCode?: number, data?: { error?: string } }
  return (err?.status ?? err?.statusCode) === 409
    && (err?.data?.error ?? '').includes(MARQUEUR_ENTRAINEMENT)
}

export const useJeu = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const authHeaders = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  /** Appel authentifié, rejoué une fois après rafraîchissement du jeton sur 401. */
  const appelAuth = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown>, query?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, {
      ...options,
      headers: authHeaders(),
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number, statusCode?: number })?.status
        ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) {
        return (await lancer()).data
      }
      throw e
    }
  }

  /** GET /api/jeu/modules (public) */
  const listerModules = async (): Promise<ModuleJeuAPI[]> => {
    const res = await $fetch<ApiResponse<ModuleJeuAPI[]>>(`${apiBase}/api/jeu/modules`)
    return res.data ?? []
  }

  /** POST /api/jeu/parties */
  const creerPartie = (module: string, options: CreerPartieOptions = {}) =>
    appelAuth<PartieAPI>('/parties', {
      method: 'POST',
      body: {
        module,
        pays_id: options.paysId ?? null,
        theme: options.theme ?? null,
        entrainement: options.entrainement ?? false,
      },
    })

  /** GET /api/jeu/parties/{id} : état, et bilan si la partie est finie. */
  const obtenirPartie = (id: string) => appelAuth<PartieAPI>(`/parties/${id}`)

  /** POST /api/jeu/parties/{id}/suivante */
  const suivante = (id: string) =>
    appelAuth<PresentationAPI>(`/parties/${id}/suivante`, { method: 'POST' })

  /**
   * POST /api/jeu/parties/{id}/repondre
   *
   * `{ cle: null }` : le temps s'est écoulé. Le serveur enregistre l'absence
   * de réponse et renvoie la correction SANS présenter l'épreuve suivante, pour
   * que le membre la lise avant que l'horloge ne reparte.
   *
   * Un nombre (ou `null`) reste accepté pour le choix multiple.
   */
  const repondre = (id: string, rang: number, reponse: ReponseJoueur | number | null) => {
    const corps: ReponseJoueur = typeof reponse === 'object' && reponse !== null ? reponse : { cle: reponse }
    return appelAuth<CorrectionAPI>(`/parties/${id}/repondre`, { method: 'POST', body: { rang, ...corps } })
  }

  /**
   * POST /api/jeu/parties/{id}/indices (feature 026) : achète « lettre » ou
   * « intrus » pour l'épreuve affichée. Le coût se retire du score de
   * l'épreuve, jamais des points d'engagement.
   */
  const acheterIndice = (id: string, rang: number, nature: 'lettre' | 'intrus') =>
    appelAuth<EtatIndicesAPI>(`/parties/${id}/indices`, { method: 'POST', body: { rang, nature } })

  /** POST /api/jeu/parties/{id}/injouable : le média ne se charge pas. */
  const declarerInjouable = (id: string, rang: number) =>
    appelAuth<CorrectionAPI>(`/parties/${id}/injouable`, { method: 'POST', body: { rang } })

  /** GET /api/jeu/moi : score, saison, pays de rattachement, série. */
  const monJeu = () => appelAuth<MonJeuAPI>('/moi')

  /** GET /api/jeu/moi/parties : parties terminées ou closes, les plus récentes d'abord. */
  const mesParties = (page = 1, taille = 20) =>
    appelAuth<HistoriquePartiesAPI>('/moi/parties', { query: { page, taille } })

  // ── Défis ──────────────────────────────────────────────────────────────

  /**
   * GET /api/jeu/defis/courants. Public : le jeton n'est joint que s'il existe,
   * pour obtenir la participation du membre et sa série de jours.
   */
  const defisCourants = async (): Promise<DefisCourantsAPI | null> => {
    if (userStore.accessToken) return appelAuth<DefisCourantsAPI>('/defis/courants')
    return (await $fetch<ApiResponse<DefisCourantsAPI>>(`${apiBase}/api/jeu/defis/courants`)).data
  }

  /**
   * POST /api/jeu/defis/{id}/jouer : ouvre la participation, ou renvoie celle
   * qui existe déjà (une seule par défi).
   */
  const jouerDefi = (id: string) =>
    appelAuth<{ partie_id: string, etat: PartieAPI['etat'], deja_commencee: boolean }>(
      `/defis/${id}/jouer`, { method: 'POST' },
    )

  /** GET /api/jeu/defis/{id}/resultats */
  const resultatsDefi = async (id: string): Promise<ResultatsDefiAPI | null> => {
    if (userStore.accessToken) return appelAuth<ResultatsDefiAPI>(`/defis/${id}/resultats`)
    return (await $fetch<ApiResponse<ResultatsDefiAPI>>(`${apiBase}/api/jeu/defis/${id}/resultats`)).data
  }

  /** POST /api/jeu/epreuves/{id}/signaler : une fois par épreuve. */
  const signalerEpreuve = (id: string, motif: string, commentaire: string) =>
    appelAuth<{ deja_traitee: boolean }>(`/epreuves/${id}/signaler`, {
      method: 'POST',
      body: { motif, commentaire: commentaire || null },
    })

  return {
    appelAuth,
    monJeu,
    mesParties,
    defisCourants,
    jouerDefi,
    resultatsDefi,
    signalerEpreuve,
    listerModules,
    creerPartie,
    obtenirPartie,
    suivante,
    repondre,
    acheterIndice,
    declarerInjouable,
  }
}
