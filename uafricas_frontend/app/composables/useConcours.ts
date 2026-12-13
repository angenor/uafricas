/**
 * Concours côté membre et public (feature 014, famille B) : découvrir un
 * concours, y déposer sa photo, voter à l'aveugle, lire les résultats.
 *
 * Pendant l'appel et le vote, l'API ne dit jamais qui a déposé quelle photo :
 * `ParticipationAnonymeAPI` n'a pas de champ auteur.
 */

export type PhaseConcoursPublique = 'appel' | 'vote' | 'tableau' | 'deliberation' | 'resultats' | 'annule'
export type EtatMaParticipation = 'en_attente' | 'publiee' | 'rejetee' | 'retiree' | 'suspendue'
export type TypeMediaParticipation = 'image' | 'video'

/**
 * Ce que toute participation porte, photo ou vidéo (spec 015) et récit de la
 * collection « Mémoire des familles » (feature 019). Jamais d'auteur ici.
 */
export interface MediaParticipationAPI {
  media_type: TypeMediaParticipation
  media_url: string
  legende: string | null
  /** Récit de la photo (40 à 2 000 signes), s'il y en a un. */
  recit: string | null
  /** Année approximative de la photo (1850 à l'année en cours). */
  annee: number | null
  /** Image d'aperçu JPEG d'une vidéo ; null pour une photo. */
  vignette_url: string | null
  /** Durée d'une vidéo, mesurée par le serveur. */
  duree_ms: number | null
}

/** Ce qu'envoie le formulaire de dépôt : une photo OU une vidéo. */
export interface DonneesDepot {
  photo?: File | null
  video?: File | null
  legende: string
  recit?: string
  annee?: number | null
  /** Moment de la vidéo choisi comme image d'aperçu, en secondes. */
  apercu_s?: number
}

export interface MaParticipationAPI extends MediaParticipationAPI {
  id: string
  etat: EtatMaParticipation
  motif_rejet: string | null
  created_at: string
}

export interface ConcoursPublicAPI {
  id: string
  format: 'photo' | 'video'
  /** Collection à laquelle appartient le concours (feature 019). */
  collection: 'memoire_familles' | null
  /** Le dépôt exige-t-il un récit ? */
  recit_requis: boolean
  titre: string
  theme: string
  reglement: string
  rattachement: string | null
  image_url: string | null
  phase: PhaseConcoursPublique
  appel_debut: string
  vote_debut: string
  vote_fin: string
  participations_max: number
  jury: boolean
  motif_annulation: string | null
  participations_publiees: number
  /** `aveugle` ou `tournoi` (feature 017). */
  mode: 'aveugle' | 'tournoi'
  taille_tableau: number | null
  duree_tour_heures: number | null
  /** En mode tournoi : une qualification par vote à l'aveugle a-t-elle lieu ? */
  qualification: boolean | null
  /** Présent seulement pour un membre connecté. */
  moi?: {
    participations: MaParticipationAPI[]
    peut_participer: boolean
    peut_voter: boolean
    votes_exprimes: number
    votes_max: number | null
  }
}

export interface ParticipationAnonymeAPI extends MediaParticipationAPI {
  id: string
}

export interface ParticipationClasseeAPI extends ParticipationAnonymeAPI {
  auteur: { id: string, nom: string, prenom: string, photo_url: string | null }
  rang: number | null
  /** En pourcentage, une décimale. */
  taux: number | null
  duels: number | null
  sous_seuil: boolean | null
  place_jury: number | null
}

export interface ParticipationHistoriqueAPI {
  id: string
  concours_id: string
  concours_titre: string
  etat: EtatMaParticipation
  media_type: TypeMediaParticipation
  media_url: string
  vignette_url: string | null
  legende: string | null
  recit?: string | null
  annee?: number | null
  motif_rejet: string | null
  created_at: string
  rang: number | null
  taux: number | null
  gain: number
  phase: PhaseConcoursPublique | 'a_venir' | null
}

/** Un côté d'une paire : le média et son récit, jamais son auteur. */
export interface CoteConfrontationAPI extends MediaParticipationAPI {
  id: string
}

/** Une paire à départager : deux photos ou deux vidéos, aucun auteur, aucun décompte. */
export type TirageAPI =
  | {
    id: string
    gauche: CoteConfrontationAPI
    droite: CoteConfrontationAPI
    votes_exprimes: number
    votes_max: number | null
  }
  | { termine: true, raison: 'toutes_vues' | 'plafond', votes_exprimes: number }

/** Une photo d'un match de tournoi : jamais son auteur avant les résultats. */
export interface PhotoMatchAPI {
  participation_id: string
  media_url: string
  legende: string | null
  seed: number | null
  /** Participation vidéo (feature 024) : image d'aperçu. Absente pour une photo. */
  vignette_url?: string
  /** Participation vidéo : durée mesurée par le serveur. Absente pour une photo. */
  duree_ms?: number
}

/** Un côté de match est une vidéo s'il porte une durée ou une image d'aperçu. */
export const estVideoMatch = (c: PhotoMatchAPI | null | undefined) =>
  !!c && (c.duree_ms != null || c.vignette_url != null)

/** Adapte un côté de match au composant `JeuMediaParticipation`. */
export const mediaDuCote = (c: PhotoMatchAPI): MediaParticipationAPI => ({
  media_type: estVideoMatch(c) ? 'video' : 'image',
  media_url: c.media_url,
  legende: c.legende,
  recit: null,
  annee: null,
  vignette_url: c.vignette_url ?? null,
  duree_ms: c.duree_ms ?? null,
})

export interface MatchTournoiAPI {
  id: string
  tour: number
  position: number
  a: PhotoMatchAPI | null
  b: PhotoMatchAPI | null
  ouvert: boolean
  echeance_at: string | null
  /** Seulement pour qui a voté, ou une fois le match tranché. */
  voix_a?: number
  voix_b?: number
  vainqueur_id: string | null
  mon_vote: string | null
  /** Le lecteur est l'auteur d'une des deux photos : il ne vote pas. */
  ma_photo: boolean
}

export interface TableauTournoiAPI {
  tours: { tour: number, libelle: string, matchs: MatchTournoiAPI[] }[]
  nombre_tours: number
}

/** Une édition de « Mémoire des familles » dans la galerie permanente (feature 019). */
export interface EditionMemoireAPI {
  id: string
  titre: string
  theme: string
  image_url: string | null
  phase: PhaseConcoursPublique
  vote_fin: string
  resultats_at: string | null
  jury: boolean
  /** Rempli seulement quand l'édition est aux résultats. */
  participations: ParticipationClasseeAPI[]
}

/** Clés i18n des phases (traduire à l'affichage avec `t()`). */
export const LIBELLES_PHASE_PUBLIQUE: Record<PhaseConcoursPublique, string> = {
  appel: 'jeu.concours.phase.appel',
  vote: 'jeu.concours.phase.vote',
  tableau: 'jeu.concours.phase.tableau',
  deliberation: 'jeu.concours.phase.deliberation',
  resultats: 'jeu.concours.phase.resultats',
  annule: 'jeu.concours.phase.annule',
}

/** Clés i18n des états de participation (traduire à l'affichage avec `t()`). */
export const LIBELLES_MA_PARTICIPATION: Record<EtatMaParticipation, string> = {
  en_attente: 'jeu.concours.participation.en_attente',
  publiee: 'jeu.concours.participation.publiee',
  rejetee: 'jeu.concours.participation.rejetee',
  retiree: 'jeu.concours.participation.retiree',
  suspendue: 'jeu.concours.participation.suspendue',
}

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

type Methode = 'GET' | 'POST' | 'PUT' | 'DELETE'

export const useConcours = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  /**
   * Appel à `/api/jeu/concours…`, jeton joint s'il existe, rejoué une fois
   * après rafraîchissement sur 401. Un `FormData` part tel quel : le navigateur
   * pose lui-même le type multipart et sa frontière.
   */
  const appel = async <T>(
    chemin: string,
    options: { method?: Methode, body?: Record<string, unknown> | FormData, query?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu/concours${chemin}`, {
      ...options,
      headers: entetes(),
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number, statusCode?: number })?.status
        ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  const lister = (filtres: { phase?: string, rattachement?: string, page?: number, taille?: number } = {}) =>
    appel<{ elements: ConcoursPublicAPI[], total: number }>('', { query: filtres })

  const obtenir = (id: string) => appel<ConcoursPublicAPI>(`/${id}`)

  /** Anonyme pendant l'appel et le vote ; classée avec les auteurs ensuite. */
  const galerie = (id: string) =>
    appel<Array<ParticipationAnonymeAPI | ParticipationClasseeAPI>>(`/${id}/participations`)

  /**
   * Le corps multipart du dépôt. Un champ facultatif vide n'est pas envoyé,
   * sauf le récit : l'envoyer vide sur un remplacement l'efface.
   */
  const formulaire = (d: DonneesDepot) => {
    const corps = new FormData()
    if (d.video) corps.append('video', d.video)
    else if (d.photo) corps.append('photo', d.photo)
    corps.append('legende', d.legende)
    if (d.recit !== undefined) corps.append('recit', d.recit)
    if (d.annee != null) corps.append('annee', String(d.annee))
    if (d.video && d.apercu_s != null) corps.append('apercu_s', d.apercu_s.toFixed(2))
    return corps
  }

  const deposer = (id: string, donnees: DonneesDepot) =>
    appel<MaParticipationAPI>(`/${id}/participations`, { method: 'POST', body: formulaire(donnees) })

  const remplacer = (id: string, pid: string, donnees: DonneesDepot) =>
    appel<MaParticipationAPI>(`/${id}/participations/${pid}`, { method: 'PUT', body: formulaire(donnees) })

  const retirer = (id: string, pid: string) =>
    appel<{ retiree: boolean }>(`/${id}/participations/${pid}`, { method: 'DELETE' })

  const mesParticipations = () => appel<ParticipationHistoriqueAPI[]>('/mes-participations')

  /** La paire ouverte du votant, ou une nouvelle (la même revient au rechargement). */
  const confrontation = (id: string) => appel<TirageAPI>(`/${id}/confrontations`, { method: 'POST' })

  /** Vote, et reçoit directement la paire suivante. */
  const voter = (id: string, confrontationId: string, choix: 'gauche' | 'droite') =>
    appel<TirageAPI>(`/${id}/confrontations/${confrontationId}/voter`, { method: 'POST', body: { choix } })

  /**
   * « Cette vidéo ne se lit pas » : la paire est écartée sans vote, la
   * suivante arrive aussitôt (spec 015).
   */
  const declarerIllisible = (id: string, confrontationId: string, participationId: string) =>
    appel<TirageAPI>(`/${id}/confrontations/${confrontationId}/illisible`, { method: 'POST', body: { participation_id: participationId } })

  /** La galerie permanente « Mémoire des familles » (feature 019), publique. */
  const memoireDesFamilles = () =>
    $fetch<ApiResponse<EditionMemoireAPI[]>>(`${apiBase}/api/jeu/memoire-des-familles`).then(r => r.data ?? [])

  /** Une fois par membre ; au-delà du seuil, la photo est suspendue. */
  const signaler = (id: string, pid: string, motif: string) =>
    appel<{ signale: boolean }>(`/${id}/participations/${pid}/signaler`, { method: 'POST', body: { motif } })

  /** Tableau d'un concours tournoi (feature 017). */
  const tableau = (id: string) => appel<TableauTournoiAPI>(`/${id}/tableau`)

  /** Vote dans un match ouvert du tableau ; renvoie le match à jour. */
  const voterMatch = (id: string, matchId: string, choixId: string) =>
    appel<MatchTournoiAPI>(`/${id}/matchs/${matchId}/voter`, { method: 'POST', body: { choix_id: choixId } })

  return {
    lister,
    obtenir,
    galerie,
    deposer,
    remplacer,
    retirer,
    mesParticipations,
    confrontation,
    voter,
    declarerIllisible,
    signaler,
    tableau,
    voterMatch,
    memoireDesFamilles,
  }
}
