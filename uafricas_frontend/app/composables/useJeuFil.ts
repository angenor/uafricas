/**
 * Le jeu dans le fil d'actualité (feature 016) : cartes de jeu, vote dans une
 * bataille photo, « Vrai ou fake ? » et pages publiques des batailles.
 *
 * Lire est ouvert aux visiteurs ; voter et répondre exigent d'être connecté.
 * Le jeton se lit dans le store, jamais dans `localStorage`.
 */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export interface PhotoCarteAPI {
  photo_id: string
  libelle: string
  vignette_url: string
  /** Grand format : servi seulement par la page de la bataille. */
  image_url?: string
  serie: number
  lien_source: string | null
}

export interface ResultatPhotoAPI {
  pourcentage: number
  pays: string | null
}

export interface BatailleBrefAPI {
  id: string
  titre: string
  question: string
  projet_servi: number | null
}

export interface CarteBatailleAPI {
  bataille: BatailleBrefAPI
  manche: {
    id: string
    numero: number
    echeance_at: string
    voix_total: number
    tenant: PhotoCarteAPI
    challenger: PhotoCarteAPI
  }
  /** Photo choisie par le lecteur, ou `null`. */
  mon_vote: string | null
  /** `null` tant que le lecteur n'a pas voté. */
  resultat: { tenant: ResultatPhotoAPI, challenger: ResultatPhotoAPI } | null
}

export interface PhotoResultatAPI {
  libelle: string
  vignette_url: string
  serie: number
}

export interface CarteResultatMancheAPI {
  bataille: BatailleBrefAPI
  numero: number
  issue: 'tenant' | 'challenger' | 'egalite' | 'sans_voix'
  gagnant: PhotoResultatAPI | null
  perdant: PhotoResultatAPI | null
  pourcentage_gagnant: number | null
  voix_total: number
  close_at: string
}

export type CarteJeuAPI =
  | ({ type: 'bataille', id: string } & CarteBatailleAPI)
  | { type: 'vrai_ou_fake', id: string, epreuve_id: string, enonce: string, propositions: string[] }
  | ({ type: 'resultat_manche', id: string } & CarteResultatMancheAPI)
  | {
    type: 'fin_bataille'
    id: string
    bataille: BatailleBrefAPI
    champion: PhotoResultatAPI | null
    manches_gagnees: number
    terminee_at: string
  }
  | {
    type: 'podium_concours'
    id: string
    concours_id: string
    titre: string
    podium: { rang: number, auteur: string, vignette_url: string }[]
    resultats_at: string
  }
  | {
    type: 'duel'
    id: string
    duel_id: string
    joueurs: { id: string, nom: string, score: number }[]
    issue: 'victoire' | 'nul'
    vainqueur_id: string | null
    termine_at: string
  }
  | {
    type: 'match_tournoi'
    id: string
    concours: { id: string, titre: string }
    tour_libelle: string
    match: import('~/composables/useConcours').MatchTournoiAPI
  }
  | {
    type: 'joute'
    id: string
    joute: { id: string, titre: string, peuples: [string, string] }
    manche: { numero: number, defi: string, echeance_at: string }
    repliques: import('~/composables/useAlliances').RepliquePubliqueAPI[]
    mon_camp: 'a' | 'b' | null
    mon_vote: string | null
    score: { a: number, b: number }
  }
  | {
    type: 'resultat_joute'
    id: string
    joute: { id: string, titre: string, peuples: [string, string] }
    vainqueur: 'a' | 'b' | null
    score: { a: number, b: number }
    griot: import('~/composables/useAlliances').RepliquePubliqueAPI | null
  }
  | ({ type: 'direct', id: string } & import('~/composables/useDirect').MatchDetailAPI)
  | {
    type: 'grand_quiz'
    id: string
    quiz: { id: string, titre: string, debut_at: string, nombre_questions: number }
    phase: import('~/composables/useDirect').PhaseQuiz
    inscrits: number
    resultat?: import('~/composables/useDirect').ResultatQuizAPI
  }
  | {
    type: 'journee_pays'
    id: string
    journee: import('~/composables/useJeuEvenements').JourneeAPI
    phase: import('~/composables/useJeuEvenements').PhaseJournee
  }
  | {
    type: 'fresque'
    id: string
    fresque: import('~/composables/useJeuEvenements').FresqueAPI
    phase: import('~/composables/useJeuEvenements').PhaseFresque
    fin_at: string
    participants: number
  }

export type TypeCarteJeu = CarteJeuAPI['type']

export interface CorrectionVraiOuFakeAPI {
  issue: 'bonne' | 'mauvaise'
  bonne_reponse: number
  explication: string | null
  part_communaute: number
  score_gagne: number
  lien_source: string | null
}

interface LigneClassementAPI {
  photo_id: string
  libelle: string
  vignette_url: string
  elo: number
  manches_jouees: number
  manches_gagnees: number
  serie: number
}

interface LigneHistoriqueAPI {
  numero: number
  tenant: string
  challenger: string
  issue: 'tenant' | 'challenger' | 'egalite' | 'sans_voix' | 'annulee' | null
  voix_tenant: number
  voix_challenger: number
  close_at: string | null
}

export interface BataillePubliqueAPI {
  bataille: BatailleBrefAPI
  etat: 'publiee' | 'terminee'
  champion: PhotoResultatAPI | null
  carte: CarteBatailleAPI | null
  classement: LigneClassementAPI[]
  historique: LigneHistoriqueAPI[]
}

export interface BatailleListeeAPI {
  id: string
  titre: string
  question: string
  etat: 'publiee' | 'terminee'
  projet_servi: number | null
  manche_numero: number | null
  photos: number
  vignettes: string[]
}

/** Erreur d'un appel : statut HTTP et corps (`data` porte le résultat d'une manche close). */
export interface ErreurJeuFil {
  statut: number
  message: string
  data: unknown
}

export const lireErreurJeuFil = (e: unknown): ErreurJeuFil => {
  const err = e as { status?: number, statusCode?: number, data?: { error?: string, data?: unknown } }
  return {
    statut: err?.status ?? err?.statusCode ?? 0,
    message: err?.data?.error ?? 'Une erreur est survenue, réessayez.',
    data: err?.data?.data ?? null,
  }
}

export const useJeuFil = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const authHeaders = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  /** Appel rejoué une fois après rafraîchissement du jeton sur 401. */
  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST', body?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api/jeu${chemin}`, {
      ...options,
      headers: authHeaders(),
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      if (lireErreurJeuFil(e).statut === 401 && userStore.accessToken && await refreshAccessToken()) {
        return (await lancer()).data
      }
      throw e
    }
  }

  /** GET /api/jeu/fil : cartes du lecteur (visiteur compris). */
  const chargerCartes = async (): Promise<CarteJeuAPI[]> =>
    (await appel<{ cartes: CarteJeuAPI[] }>('/fil'))?.cartes ?? []

  /** POST /api/jeu/batailles/{id}/voter. Une manche close lève une erreur 409. */
  const voter = (batailleId: string, mancheId: string, photoId: string) =>
    appel<CarteBatailleAPI>(`/batailles/${batailleId}/voter`, {
      method: 'POST',
      body: { manche_id: mancheId, photo_id: photoId },
    })

  /** POST /api/jeu/fil/vrai-ou-fake/{id}/repondre (`proposition` à partir de 1). */
  const repondreVraiOuFake = async (epreuveId: string, proposition: number) => {
    try {
      return await appel<CorrectionVraiOuFakeAPI>(`/fil/vrai-ou-fake/${epreuveId}/repondre`, {
        method: 'POST',
        body: { proposition },
      })
    }
    catch (e) {
      // Déjà répondu : le serveur renvoie la même correction en 409.
      const err = lireErreurJeuFil(e)
      if (err.statut === 409 && err.data) return err.data as CorrectionVraiOuFakeAPI
      throw e
    }
  }

  const obtenirBataille = (id: string) => appel<BataillePubliqueAPI>(`/batailles/${id}`)
  const listerBatailles = async () => (await appel<BatailleListeeAPI[]>('/batailles')) ?? []

  return { chargerCartes, voter, repondreVraiOuFake, obtenirBataille, listerBatailles }
}

/** Temps restant lisible avant `echeance`, ou « terminée ». */
export const tempsRestant = (echeance: string, maintenant = Date.now()): string => {
  const ms = new Date(echeance).getTime() - maintenant
  if (ms <= 0) return 'terminée'
  const h = Math.floor(ms / 3_600_000)
  const min = Math.floor((ms % 3_600_000) / 60_000)
  if (h >= 24) return `${Math.floor(h / 24)} j ${h % 24} h`
  return h > 0 ? `${h} h ${String(min).padStart(2, '0')}` : `${min} min`
}
