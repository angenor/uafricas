/**
 * Afrofactcheck : toutes les routes `/api/factcheck`. Le serveur garde le
 * verdict, la source, les sujets tirés, le score et les dates ; la vérité
 * n'arrive qu'en réponse à un geste du joueur.
 */
import type { InjectionKey } from 'vue'
import type { Facon, ImageFactcheck, Jeu, JeuPartie, Niveau } from '~/utils/afrofactcheck'

export type Choix = 'vrai' | 'faux'
export type PorteeFactcheck = 'afrique' | 'continent' | 'afrodescendants'
export type ChoixDuel = 'deux' | 'afrique' | 'afro'

export interface Sujet {
  id: string
  origine: 'africans' | 'membre'
  phrase: string
  portee: 'continent' | 'pays' | 'afrodescendants' | null
  theme: string | null
  pays: string[]
  photo: string | null
  facon: Facon | null
  etat: 'publie' | 'verification' | 'corriger' | 'refuse' | 'suspendu'
  motif: string | null
  vote_ouvert: boolean
  vote_ferme_le: string | null
  auteur_id: string | null
  auteur: string | null
  a_moi: boolean
  arguments: number
  cree_le: string
}

export interface Verite {
  verdict: 'vrai' | 'faux' | 'nuance' | null
  reponse: string | null
  detail: string | null
  source_nom: string | null
  source_lien: string | null
  photo: string | null
  mot: { morceaux: string[], faux: number, juste: string } | null
}

export interface Filtre { portee?: PorteeFactcheck | null, pays?: string | null, theme?: string | null }

export interface DuelOuvert { id: string, choix: ChoixDuel, prenom: string, pays: string | null, a_moi: boolean, expire_le: string, total: number }
export interface Rangee { genre: 'continent' | 'diaspora' | 'pays' | 'theme', cle: string | null, sujets: Sujet[] }
export interface AccueilFactcheck { premier: Sujet | null, rangees: Rangee[], duels: DuelOuvert[] }
export interface Reperes {
  total: number
  portees: Record<PorteeFactcheck, number>
  themes: Record<string, number>
  pays: Record<string, number>
  diaspora: Record<string, number>
}
export interface PartieFactcheck { id: string, jeu: JeuPartie, questions: Sujet[], mots: Record<string, string[]>, a_moi: boolean }
export interface FinPartie { bonnes: number, comptees: number, victoire: boolean, niveau: Niveau, seuil: number, manque: number }
export interface Correction { juste: boolean | null, trouve: boolean, verite: Verite | null, fin: FinPartie | null }
export interface VoteFactcheck {
  sujet: Sujet
  etat: 'avant' | 'pendant' | 'fin'
  ferme_le: string | null
  choix: Choix | null
  vrai?: number
  faux?: number
  trompes?: number | null
  verite?: Verite
}
export interface AmiFactcheck { id: string, prenom: string, nom: string, photo: string | null, pays: string | null }
export interface ScoreDuel { total: number, afrique: number, afro: number, niveau: Niveau }
export interface DuelFactcheck {
  id: string
  facon: 'ami' | 'lien' | 'ouvert' | 'ici'
  choix: ChoixDuel
  etat: 'attente' | 'en_cours' | 'termine' | 'expire' | 'annule' | 'decline'
  expire_le: string
  mon_cote: 1 | 2
  a_moi: boolean
  autre: { prenom: string | null, photo: string | null, pays: string | null } | null
  total: number
  j_ai_fini: boolean
  autre_a_fini: boolean
  questions: Sujet[]
  reponses: { cote: 1 | 2, sujet: string, choix: Choix, juste: boolean }[]
  verites: Record<string, Verite>
  resultat: { moi: ScoreDuel, autre: ScoreDuel, sur_afrique: number, sur_afro: number } | null
}
export interface MonDuel { id: string, facon: string, etat: string, a_moi: boolean, autre: string | null, pays: string | null, repondu: number, total: number, expire_le: string }
export interface MoiFactcheck { parties: number, victoires: number, votes_a_voir: number, sujets_a_corriger: number, duels: MonDuel[] }
export interface InvitationFactcheck { prenom: string, pays: string | null, invite: string | null, choix: ChoixDuel, total: number, ouverte: boolean }
export interface ArgumentSujet { id: string, texte: string, auteur: string, auteur_id: string, cree_le: string }

export interface CorpsSujet {
  phrase: string
  portee: 'continent' | 'pays' | 'afrodescendants'
  pays: string | null
  theme: string
  facon: Facon
  reponse: Choix
  mot_faux: string | null
  mot_juste: string | null
  explication: string
  source: string | null
  cible: 'tous' | 'amis' | 'groupe'
  cercle: string | null
}
export interface ControleSujet { id: string, couleur: 'vert' | 'orange' | 'rouge', preuve: Verite | null, a_source: boolean }

export const useAfrofactcheck = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(methode: 'GET' | 'POST' | 'PUT', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/factcheck${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      // Nginx de production refuse un envoi sans corps : toujours un objet.
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try { return (await lancer()).data }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }
  const lire = <T>(chemin: string, requete: Record<string, string | number | null | undefined> = {}) => {
    const p = new URLSearchParams()
    for (const [k, v] of Object.entries(requete)) if (v !== null && v !== undefined && v !== '') p.set(k, String(v))
    return appel<T>('GET', p.size ? `${chemin}?${p}` : chemin)
  }

  return {
    resoudreMedia: (url: string | null | undefined) => (!url ? null : url.startsWith('http') ? url : `${apiBase}${url}`),
    accueil: () => lire<AccueilFactcheck>('/accueil'),
    reperes: (theme?: string | null) => lire<Reperes>('/reperes', { theme }),
    sujets: (f: Filtre & { origine: 'africans' | 'membres' | 'moi', q?: string, page?: number }) =>
      lire<{ sujets: Sujet[], total: number, page: number, par_page: number }>('/sujets', { ...f }),
    sujet: (id: string) => lire<Sujet>(`/sujets/${id}`),
    reponse: (id: string) => lire<Verite>(`/sujets/${id}/reponse`),
    arguments: (id: string) => lire<ArgumentSujet[]>(`/sujets/${id}/arguments`),
    ajouterArgument: (id: string, texte: string) => appel<{ id: string }>('POST', `/sujets/${id}/arguments`, { texte }),
    signaler: (id: string) => $fetch(`${apiBase}/api/gouvernance/factcheck/${id}/signalement`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${userStore.accessToken}` },
      body: { motif: 'erreur' },
    }),

    creerPartie: async (jeu: JeuPartie, f: Filtre, premier?: string | null) =>
      (await appel<{ partie: PartieFactcheck | null }>('POST', '/parties', { jeu, ...f, premier })).partie,
    repondre: (partie: string, sujet: string, r: { choix?: Choix, mot?: number }) =>
      appel<Correction>('POST', `/parties/${partie}/reponses`, { sujet, ...r }),
    garder: (partie: string) => appel<{ gardee: boolean }>('POST', `/parties/${partie}/garder`),
    moi: () => lire<MoiFactcheck>('/moi'),

    vote: (sujet?: string | null, sauf: string[] = []) => lire<VoteFactcheck | null>('/vote', { sujet, sauf: sauf.join(',') }),
    voter: (id: string, choix: Choix) => appel<VoteFactcheck>('PUT', `/sujets/${id}/vote`, { choix }),

    proche: (phrase: string) => lire<Sujet | null>('/proche', { phrase }),
    lancer: (c: CorpsSujet) => appel<ControleSujet>('POST', '/sujets', c),
    corriger: (id: string, c: CorpsSujet) => appel<ControleSujet>('PUT', `/sujets/${id}`, c),
    relecture: (id: string) => appel<unknown>('POST', `/sujets/${id}/relecture`),

    amis: (q?: string) => lire<AmiFactcheck[]>('/amis', { q }),
    duelsOuverts: () => lire<DuelOuvert[]>('/duels'),
    creerDuel: (d: { facon: DuelFactcheck['facon'], choix?: ChoixDuel, ami?: string, nom?: string, revanche_de?: string }) =>
      appel<{ id: string, jeton: string | null }>('POST', '/duels', d),
    duel: (id: string) => lire<DuelFactcheck>(`/duels/${id}`),
    geste: (id: string, g: 'accepter' | 'decliner' | 'annuler') => appel<DuelFactcheck>('POST', `/duels/${id}/${g}`),
    repondreDuel: (id: string, sujet: string, choix: Choix, choix_deux?: Choix) =>
      appel<DuelFactcheck>('POST', `/duels/${id}/reponses`, { sujet, choix, choix_deux }),
    invitation: (jeton: string) => lire<InvitationFactcheck>(`/invitations/${encodeURIComponent(jeton)}`),
    accepterInvitation: (jeton: string) => appel<DuelFactcheck>('POST', `/invitations/${encodeURIComponent(jeton)}/accepter`),
  }
}

/** Ce que tous les écrans partagent : le filtre, l'écran, la fiche ouverte. */
export function useEcranFactcheck() {
  const route = useRoute()
  const { locale, t } = useI18n()
  const { localeIntl } = useFormatLocale()
  const texte = (v: unknown) => (typeof v === 'string' && v ? v : null)

  const vue = computed(() => {
    const v = texte(route.query.vue)
    return v && ['pays', 'liste', 'jeu', 'duel'].includes(v) ? v as 'pays' | 'liste' | 'jeu' | 'duel' : 'accueil'
  })
  const jeu = computed<Jeu>(() => JEUX.find(j => j === route.query.jeu) ?? 'pagne')
  const pays = computed(() => { const p = texte(route.query.pays); return p && /^[a-z]{2}$/.test(p) ? p : null })
  const theme = computed(() => THEMES_FACTCHECK.find(x => x.cle === route.query.theme)?.cle ?? null)
  const portee = computed<PorteeFactcheck | null>(() => (['afrique', 'continent', 'afrodescendants'] as const).find(p => p === route.query.portee) ?? null)
  const filtre = computed<Filtre>(() => ({ portee: portee.value, pays: pays.value, theme: theme.value }))

  /** Garde le filtre en cours, change ce qui est donné, retire ce qui vaut `null`. */
  const aller = (q: Record<string, string | null | undefined>, remplacer = false) => {
    const suite: Record<string, string> = {}
    const base = { vue: route.query.vue, jeu: route.query.jeu, pays: route.query.pays, theme: route.query.theme, portee: route.query.portee, ...q }
    for (const [k, v] of Object.entries(base)) if (typeof v === 'string' && v) suite[k] = v
    return navigateTo({ path: URL_FACTCHECK, query: suite }, { replace: remplacer })
  }

  const nom = (iso: string) => nomPaysMonde(iso, localeIntl.value)
  const lieu = computed(() => pays.value ? nom(pays.value) : portee.value === 'afrodescendants' ? t('factcheck.lieu.afro') : portee.value === 'continent' ? t('factcheck.lieu.continent') : t('factcheck.lieu.afrique'))
  const image = (s: Sujet, v?: Verite | null) => imageDuSujet(s, locale.value, nom, v)
  const credit = (i: ImageFactcheck) => `${i.lieu}. ${t(i.drapeau ? 'factcheck.credit.drapeau' : 'factcheck.credit.photo', { credit: i.credit })}`

  return { route, vue, jeu, pays, theme, portee, filtre, aller, nom, lieu, image, credit, langue: locale }
}

/** Le message du serveur, ou une phrase simple si la connexion manque. */
export function messageErreur(e: unknown, repli: string): string {
  const statut = (e as { status?: number })?.status ?? 0
  const texte = (e as { data?: { error?: string } })?.data?.error
  // Le détail d'une panne ne se montre pas ; les autres messages perdent leur préfixe technique.
  return texte && statut >= 400 && statut < 500 ? texte.replace(/^[A-Z][A-Za-z ]{3,24}: /, '') : repli
}

/** Ce que la page offre à tous ses écrans : la preuve, le formulaire, la connexion. */
export interface ContexteFactcheck {
  ouvrirFiche: (sujet: Sujet, verite?: Verite | null) => void
  lancer: (depart?: DepartSujet) => void
  /** Vrai si le membre est connecté ; sinon l'envoie se connecter, puis revient. */
  exigerCompte: () => boolean
}
export interface DepartSujet { phrase?: string, theme?: string, pays?: string | null, afro?: boolean, facon?: Facon }
export const CLE_FACTCHECK: InjectionKey<ContexteFactcheck> = Symbol('afrofactcheck')
export const useContexteFactcheck = () => inject(CLE_FACTCHECK)!

/** La partie commencée sur l'accueil (« Je joue »), que la page de jeu reprend à la question 2. */
export interface PartieCommencee { partie: PartieFactcheck, note: boolean | null }
export const usePartieCommencee = () => useState<PartieCommencee | null>('factcheck-partie', () => null)
