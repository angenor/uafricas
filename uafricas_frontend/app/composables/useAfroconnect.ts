/**
 * Afroconnect (`Bouillons/afroconnect-v1`, migrations 121 et 122) : toutes les
 * routes `/api/retrouve-amis`, les mots du module et ses petits gestes. Ici,
 * aucun jugement : le serveur décide qui voit quoi, et la réponse à une question
 * secrète part d'ici sans jamais y revenir.
 */
import type { Portrait } from '~/afroconnect/portrait'
import type { ResumeReactions } from '~/utils/reactionsFil'

export type LienAvis = typeof LIENS_AVIS[number]
export type NatureAvis = 'recherche' | 'merci' | 'rencontre'
export interface PaysAvis { id: string, nom: string, code: string | null }
export interface AvisCarte {
  id: string
  slug: string
  nature: NatureAvis
  nom: string
  surnom: string | null
  lien: LienAvis
  portrait: Portrait | null
  decor: string | null
  photo_floue_url: string | null
  photo_moi_url: string | null
  mots: string | null
  etat: string
  lieu: string | null
  ville: string | null
  pays: PaysAvis | null
  annee_debut: number | null
  annee_fin: number | null
  auteur: string | null
  compteur_partages: number
  created_at: string
}
export type SorteReponse = 'je_suis_cette_personne' | 'je_la_connais' | 'jai_des_informations'
export interface AvisFiche extends AvisCarte {
  comment: string | null
  detail: string | null
  question: string | null
  a_question: boolean
  est_a_moi: boolean
  tags: number
  suivis: number
  mes: { suivi: boolean, reponse: SorteReponse | null, tags: number }
}
export interface AvisFerme { slug: string, etat: string, message: string, carte: AvisCarte | null }
export interface MonAvis extends AvisCarte {
  nom_prive: string
  prenom_prive: string | null
  comment: string | null
  detail: string | null
  question: string | null
  anonyme: boolean
  en_pause: boolean
  en_veille: boolean
  pistes: number
  pistes_non_lues: number
  rapprochements: number
}
export interface PisteAvis { id: string, type_reponse: SorteReponse, precision: string | null, message: string | null, correspondance_id: string | null, nouvelle: boolean, prenom: string, membre_id: string | null, photo_url: string | null, created_at: string }
export interface Rapprochement { id: string, etat: string, j_attends: boolean, score: number, criteres: string[], avis: AvisCarte, question: string | null, mot: string | null, autre: { id: string, prenom: string, photo_url: string | null } | null, created_at: string }
export type TypeEtape = typeof TYPES_ETAPE[number]
export interface EtapeRoute { id: string, type: TypeEtape, nom: string, ville: string | null, pays: string | null, pays_nom: string | null, annee_debut: number | null, annee_fin: number | null, cache: boolean }
export type NomAccord = 'croisement' | 'amis' | 'origine' | 'suggestions' | 'messages'
export interface RouteMembre { etapes: EtapeRoute[], accords: Record<NomAccord, boolean>, en_pause: boolean }
export interface RepereCommun { etape: TypeEtape, genre: string, nom: string | null, ville: string | null, pays: string | null, debut: number | null, fin: number | null }
export interface PersonneCroisee { cle: string, prenom: string, photo_url: string | null, niveau: 1 | 2 | 3, reperes: RepereCommun[], amis_communs: number, relation: 'ami' | 'envoyee' | 'recue' | null, ami_id: string | null }
export interface GroupeAfc { id: string | null, cle_lieu: string | null, nom: string, type_lieu: TypeEtape, ville: string, pays_code: string, annee_debut: number | null, annee_fin: number | null, entree: 'route' | 'accord', createur: string | null, est_createur: boolean, membres: number, mon_etat: 'membre' | 'demande' | 'invite' | null, non_lus: number }
export interface GroupeEnAttente { genre: 'invitation' | 'demande', groupe_id: string, groupe: string, type_lieu: TypeEtape, membre_id: string | null, prenom: string | null, photo_url: string | null, created_at: string }
export interface SignalAfc { id: string, genre: 'lieu' | 'avis', lieu: string, slug: string | null, nom: string, nouveau: boolean, created_at: string }
export interface AlerteAfc { id: string, genre: 'lieu' | 'avis', mots: string, pays_code: string, lien: string }
export interface LiensAfc { alertes: AlerteAfc[], rythme: 'aussitot' | 'semaine', signaux: SignalAfc[], groupes: GroupeEnAttente[] }
export type GenreFiche = 'lieu' | 'personnalite' | 'pratique'
export type GardeFiche = 'cle' | 'transmet' | 'apprend' | 'reconnu'
export interface FicheBaobab {
  id?: string
  slug: string
  genre: GenreFiche
  nom: string
  sous_titre: string | null
  pays_code: string | null
  pays_nom: string | null
  theme: string
  theme_2: string | null
  allie: boolean
  resume: string
  decor: string | null
  contenu: { dates?: string, accomplissements?: Array<{ quand?: string, fait: string }>, heritage?: string, nuance?: string, etapes?: string[], quoi?: string, bien?: string, apprendre?: string, nom_source?: string }
  source: string | null
  garde: GardeFiche | null
  /** Photo proposée par un membre et validée par l'équipe, avec son auteur. */
  photo_url?: string | null
  photo_vignette?: string | null
  photo_credit?: string | null
}

let mots: ReturnType<typeof setTimeout> | undefined

export const useAfroconnect = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t } = useI18n({ useScope: 'global' })
  const nomTerritoire = useNomTerritoire()
  const route = useRoute()
  const messagerie = useMessagerie()
  const x = (cle: string, p: Record<string, unknown> = {}, n = 1) => t(`afroconnect.${cle}`, p, n)

  /* ---- le message court en bas de l'écran ---- */
  const mot = useState<{ texte: string, erreur: boolean } | null>('afc_mot', () => null)
  const dire = (texte: string, erreur = false) => {
    mot.value = { texte, erreur }
    clearTimeout(mots)
    mots = setTimeout(() => { mot.value = null }, 5000)
  }

  type Methode = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'
  const appel = async <T>(methode: Methode, chemin: string, corps?: object, racine = '/retrouve-amis'): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api${racine}${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      // Nginx de production refuse un envoi sans corps : toujours un objet.
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try { return (await lancer()).data }
    catch (e) {
      const s = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (s === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }
  const messageErreur = (e: unknown) => {
    const m = (e as { data?: { error?: string } })?.data?.error
    return m ? m.replace(/^[^:]{3,40} : (?=[A-ZÀ-Ý])/, '') : x('commun.erreur')
  }
  const rater = (e: unknown) => dire(messageErreur(e), true)

  /** Vrai si le visiteur a un compte ; sinon, la page de connexion, avec retour ici. */
  const compteRequis = () => {
    if (userStore.isAuthenticated) return true
    navigateTo({ path: '/login', query: { redirect: route.fullPath } })
    return false
  }

  const media = (u: string | null | undefined) => (u?.startsWith('/uploads/') ? `${apiBase}${u}` : u ?? '')
  const nomPays = (code?: string | null, nom?: string | null) => (code || nom ? nomTerritoire(nom ?? '', code) : '')
  const paysDe = (a: { pays: PaysAvis | null }) => (a.pays ? nomPays(a.pays.code, a.pays.nom) : '')
  const nomLien = (l: LienAvis) => x(`liens.${l}`)
  const annees = (a?: number | null, b?: number | null) => (!a ? '' : b && b !== a ? x('commun.de_a', { a, b }) : String(a))
  /** « Dakar, Sénégal, 1994 à 1999 » */
  const ouQuand = (a: AvisCarte) => [a.ville !== a.lieu ? a.ville : '', paysDe(a), annees(a.annee_debut, a.annee_fin)].filter(Boolean).join(', ')
  const parQui = (a: AvisCarte) => (a.auteur ? x('commun.par', { nom: a.auteur }) : x('commun.par_membre'))
  /** Le décor d'un avis : celui choisi, sinon celui du lien. */
  const decorDe = (a: { decor?: string | null, lien: LienAvis }) => a.decor || DECOR_LIEN[a.lien]
  const lienAvis = (a: { slug: string }) => `/retrouve-amis/public/${a.slug}`

  return {
    x, mot, dire, rater, appel, messageErreur, compteRequis, media, nomPays, paysDe, nomLien, annees, ouQuand, parQui, decorDe, lienAvis,
    /** Ouvre la conversation dans la messagerie du site : il n'y en a pas d'autre. */
    ecrireA: (m: { id: string, prenom?: string | null, nom?: string, photo_url?: string | null }) =>
      messagerie.demanderOuverture({ id: m.id, nom: m.nom ?? '', prenom: m.prenom ?? '', slug: null, photoUrl: m.photo_url ?? null, fonction: null, pays: null }),
  }
}

/**
 * Les personnes croisées (mêmes lieux, amis en commun) : lues une fois, partagées
 * par « Ma route » et la messagerie. Le serveur ne sert que ce que deux membres partagent.
 */
export const useCroisees = () => {
  const { appel, annees } = useAfroconnect()
  const route = useState<RouteMembre | null>('afc_route', () => null)
  const croisees = useState<PersonneCroisee[]>('afc_croisees', () => [])
  const lire = async () => {
    const [r, c] = await Promise.all([appel<RouteMembre>('GET', '/route'), appel<PersonneCroisee[]>('GET', '/route/croisees').catch(() => [])])
    route.value = r; croisees.value = c
  }
  const accorder = async (type: NomAccord) => { await appel('PUT', '/accords', { type, oui: true }); await lire() }
  /** « Lycée classique, Bouaké, 1990 à 1996 » : le premier repère partagé, ou rien. */
  const trace = (p: PersonneCroisee) => {
    const r = p.reperes[0]
    return r ? [r.nom, r.ville !== r.nom ? r.ville : '', annees(r.debut, r.fin)].filter(Boolean).join(', ') : ''
  }
  return { route, croisees, lire, accorder, trace }
}

/** Les pays du site, pour les listes : lus une fois. */
export const usePaysAfc = () => {
  const { appel, nomPays } = useAfroconnect()
  const { data } = useAsyncData<PaysAvis[]>('afc-pays', () => appel<PaysAvis[]>('GET', '/pays').catch(() => []), { default: () => [], server: false })
  return computed(() => data.value.filter(p => p.code).map(p => ({ code: p.code!, nom: nomPays(p.code, p.nom) })).sort((a, b) => a.nom.localeCompare(b.nom)))
}

/** Les réactions de plusieurs avis, lues d'un coup : la page les donne à ses cartes. */
export const useReactionsAvis = (avis: () => Array<{ id: string }>, type: 'avis_recherche' | 'baobab_fiche' = 'avis_recherche') => {
  const { appel } = useAfroconnect()
  const resumes = ref<Record<string, ResumeReactions>>({})
  const lire = async () => {
    const ids = avis().map(a => a.id).filter(id => id && !resumes.value[id]).slice(0, 50)
    if (!ids.length) return
    const l = await appel<Array<{ id: string, reactions: ResumeReactions }>>('GET', `/reactions?cibles=${ids.map(i => `${type}:${i}`).join(',')}`, undefined, '').catch(() => [])
    resumes.value = { ...resumes.value, ...Object.fromEntries(l.map(r => [r.id, r.reactions])) }
  }
  onMounted(() => { watch(() => avis().map(a => a.id).filter(Boolean).join(), lire, { immediate: true }) })
  return resumes
}

export type LienMur = 'rencontres' | 'bienfaiteurs'
/** Les moments d'un mur : lus une fois, partagés par le bouton du haut et par le mur. */
export const useMurAfc = (lien: LienMur) => {
  const { appel } = useAfroconnect()
  return useAsyncData<AvisCarte[]>(`afc-mur-${lien}`, () => appel<{ avis: AvisCarte[] }>('GET', `/public/rechercher?par_page=24&lien=${lien}`).then(r => r.avis), { default: () => [] })
}
