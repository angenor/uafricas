/**
 * Ligues entre amis, ligues privées et préférences d'e-mails du jeu (feature 024).
 *
 * Tous les appels membres passent par `appelAuth` de `useJeu` (préfixe
 * `/api/jeu`, rejeu après rafraîchissement du jeton). Son type ne déclare que
 * GET et POST ; la méthode est transmise telle quelle à `$fetch`, d'où le
 * transtypage local de `appel` pour PATCH, PUT et DELETE.
 */

export interface LigneClassementAmis {
  rang: number
  utilisateur_id: string
  nom: string
  pays: string | null
  score: number
  moi: boolean
}

export interface ClassementSemaine {
  /** Lundi de la semaine, `AAAA-MM-JJ`. */
  semaine: string
  /** Fin de la semaine, ISO 8601. */
  fin_semaine: string
  lignes: LigneClassementAmis[]
}

export interface ClassementAmisAPI {
  amis: number
  en_cours: ClassementSemaine
  precedente: ClassementSemaine
}

export interface LiguePriveeResume {
  id: string
  nom: string
  code: string
  createur: boolean
  membres: number
}

export interface VainqueurSemaine {
  semaine: string
  nom: string
  score: number
}

export interface LiguePriveeDetail {
  id: string
  nom: string
  code: string
  createur: boolean
  en_cours: ClassementSemaine
  precedente: ClassementSemaine
  vainqueurs: VainqueurSemaine[]
}

export interface PreferencesJeu {
  emails_jeu: boolean
}

/** Bornes de longueur du nom d'une ligue privée, identiques au serveur. */
export const NOM_LIGUE_MIN = 3
export const NOM_LIGUE_MAX = 40

/** Lien d'invitation d'une ligue privée (côté navigateur uniquement). */
export const lienInvitationLigue = (code: string): string =>
  `${import.meta.client ? window.location.origin : ''}/activites/ligue?code=${encodeURIComponent(code)}`

interface ReponseApi<T> {
  success: boolean
  data: T | null
  error: string | null
}

type Methode ='GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'

export const useLiguesAmis = () => {
  const { appelAuth } = useJeu()
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string

  const appel = <T>(chemin: string, options: { method?: Methode, body?: Record<string, unknown> } = {}) =>
    appelAuth<T>(chemin, options as Parameters<typeof appelAuth>[1])

  /** GET /api/jeu/ligue/amis */
  const classementAmis = () => appel<ClassementAmisAPI>('/ligue/amis')

  /** GET /api/jeu/ligues-privees */
  const mesLiguesPrivees = async (): Promise<LiguePriveeResume[]> =>
    (await appel<LiguePriveeResume[]>('/ligues-privees')) ?? []

  /** POST /api/jeu/ligues-privees */
  const creerLigue = (nom: string) =>
    appel<LiguePriveeDetail>('/ligues-privees', { method: 'POST', body: { nom } })

  /** POST /api/jeu/ligues-privees/rejoindre */
  const rejoindreLigue = (code: string) =>
    appel<LiguePriveeDetail>('/ligues-privees/rejoindre', { method: 'POST', body: { code } })

  /** GET /api/jeu/ligues-privees/{id} */
  const obtenirLigue = (id: string) => appel<LiguePriveeDetail>(`/ligues-privees/${id}`)

  /** PATCH /api/jeu/ligues-privees/{id} (créateur seulement) */
  const modifierLigue = (id: string, modif: { nom?: string, nouveau_code?: boolean }) =>
    appel<LiguePriveeDetail>(`/ligues-privees/${id}`, { method: 'PATCH', body: modif })

  /** DELETE /api/jeu/ligues-privees/{id} (créateur seulement) */
  const supprimerLigue = (id: string) =>
    appel<{ supprimee: boolean }>(`/ligues-privees/${id}`, { method: 'DELETE' })

  /** POST /api/jeu/ligues-privees/{id}/quitter */
  const quitterLigue = (id: string) =>
    appel<{ quittee: boolean }>(`/ligues-privees/${id}/quitter`, { method: 'POST' })

  /** GET /api/jeu/notifications/preferences */
  const obtenirPreferences = () => appel<PreferencesJeu>('/notifications/preferences')

  /** PUT /api/jeu/notifications/preferences */
  const enregistrerPreferences = (prefs: PreferencesJeu) =>
    appel<PreferencesJeu>('/notifications/preferences', { method: 'PUT', body: { ...prefs } })

  /** POST /api/jeu/notifications/desabonnement (PUBLIC, sans connexion) */
  const seDesabonner = async (jeton: string): Promise<boolean> => {
    const res = await $fetch<ReponseApi<{ desabonne: boolean }>>(
      `${apiBase}/api/jeu/notifications/desabonnement`,
      { method: 'POST', body: { jeton } },
    )
    return res.data?.desabonne ?? false
  }

  return {
    classementAmis,
    mesLiguesPrivees,
    creerLigue,
    rejoindreLigue,
    obtenirLigue,
    modifierLigue,
    supprimerLigue,
    quitterLigue,
    obtenirPreferences,
    enregistrerPreferences,
    seDesabonner,
  }
}
