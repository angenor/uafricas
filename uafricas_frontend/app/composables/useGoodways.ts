/**
 * Goodways : toutes les routes `/api/goodways`, et l'écran tenu par l'adresse
 * (`?vue=…`, `?pratique=…`). Le serveur fixe l'auteur, l'état, le niveau de
 * preuve et les dates.
 */
import type { InjectionKey, Ref } from 'vue'
import type { RouteLocationRaw } from 'vue-router'
import type { Fiche, Geste, ObjetTroc, Pratique, Reprise, Zone } from '~/utils/goodways'

export interface MaRepriseSuivie extends Omit<Reprise, 'depuis'> { ref: string, titre: string, nouvelle: string | null }
export interface MonRecit { id: string, titre: string, etat: string, motif_refus: string | null, preuve_demandee: boolean }
export interface MoiGoodways {
  reprises: MaRepriseSuivie[]
  recits: MonRecit[]
  gestes: number
  geste_du_jour: Geste | null
  bravos: number
  trocs: number
}
export type ReponseNouvelle = 'oui' | 'dur' | 'stop'
export interface Nouvelle {
  id: string
  echeance: 30 | 90 | 365
  reponse: ReponseNouvelle | null
  ville: string
  pays: string
  publique: boolean
  sans_courriel: boolean
  raison_donnee: boolean
  pratique: Pratique
}
export interface MembreTroc { id: string, prenom: string | null }
export interface Troc { id: string, don: ObjetTroc, voeu: ObjetTroc, etat?: 'ouvert' | 'accepte', membre: MembreTroc | null }

export const useGoodways = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const appel = async <T>(methode: 'GET' | 'POST' | 'PUT' | 'DELETE', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/goodways${chemin}`, {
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
  const cle = (c?: string | null) => (c ? { cle: c } : {})

  return {
    /** Fichier d'une preuve de membre (`/uploads/…`) ou photo livrée avec le site. */
    media: (url: string | null | undefined) => (url?.startsWith('/uploads/') ? `${apiBase}${url}` : url ?? ''),
    lister: async () => (await appel<{ pratiques: Pratique[] }>('GET', '')).pratiques,
    fiche: (ref: string) => appel<Fiche>('GET', `/pratiques/${encodeURIComponent(ref)}`),
    moi: () => appel<MoiGoodways>('GET', '/moi'),

    raconter: (envoi: FormData) => appel<{ id: string, titre: string }>('POST', '/recits', envoi),
    ajouterPreuve: (id: string, envoi: FormData) => appel<{ id: string }>('POST', `/recits/${id}/preuve`, envoi),

    reprendre: (ref: string, r: { ville: string, pays: string, qui: string, quand: string }) =>
      appel<Reprise>('POST', `/pratiques/${encodeURIComponent(ref)}/reprises`, r),
    noterSemaines: (id: string, semaines: number[]) => appel<{ semaines: number[] }>('PUT', `/reprises/${id}`, { semaines }),
    retirerReprise: (id: string) => appel<unknown>('DELETE', `/reprises/${id}`),

    nouvelle: (id: string, c?: string | null) => appel<Nouvelle>('GET', `/nouvelles/${id}${c ? `?cle=${encodeURIComponent(c)}` : ''}`),
    repondre: (id: string, reponse: ReponseNouvelle, c?: string | null) => appel<Nouvelle>('POST', `/nouvelles/${id}`, { reponse, ...cle(c) }),
    donnerRaison: (id: string, raison: string, accord: boolean, c?: string | null) =>
      appel<Nouvelle>('POST', `/nouvelles/${id}/raison`, { raison, accord, ...cle(c) }),
    neplusDemander: (id: string, c?: string | null) => appel<unknown>('POST', `/nouvelles/${id}/arret`, cle(c)),

    bravo: (ref: string) => appel<{ nouveau: boolean }>('POST', `/pratiques/${encodeURIComponent(ref)}/bravo`),
    noterGeste: (geste: Geste) => appel<{ gestes: number }>('POST', '/gestes', { geste }),
    trocs: () => appel<{ miens: Troc[], ouverts: Troc[] }>('GET', '/trocs'),
    proposerTroc: (don: ObjetTroc, voeu: ObjetTroc) => appel<{ id: string }>('POST', '/trocs', { don, voeu }),
    direOui: (id: string) => appel<{ conversation: string, membre: string }>('POST', `/trocs/${id}/oui`),
    retirerTroc: (id: string) => appel<unknown>('DELETE', `/trocs/${id}`),
  }
}

/** Message d'une erreur de l'API, sans son préfixe technique. */
export const messageGoodways = (e: unknown, repli: string) => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut ? brut.replace(/^[^:]{3,40} : (?=\p{Lu})/u, '').replace(/^(Erreur|Conflit|Ressource)[^:]*: /, '') : repli
}

export const VUES_GOODWAYS = [
  'carte', 'liste', 'themes', 'theme', 'pays', 'raconter', 'preuve', 'reprendre', 'engage', 'mission', 'suivi',
  'jarre', 'geste', 'tambour', 'graine', 'pagne', 'troc',
] as const
export type VueGoodways = typeof VUES_GOODWAYS[number] | 'accueil' | 'fiche'

export const CLE_GOODWAYS: InjectionKey<{
  pratiques: Ref<Pratique[]>
  moi: Ref<MoiGoodways | null>
  relireMoi: () => Promise<void>
}> = Symbol('goodways')

/**
 * Le serveur rend la page sans compte : ce qui est à soi attend que l'écran soit
 * monté, sinon le premier rendu du navigateur ne correspond plus au sien.
 */
const useMonte = () => {
  const monte = ref(false)
  onMounted(() => { monte.value = true })
  return monte
}

/** L'écran, ses liens et ce que toutes les parties de la page partagent. */
export const useEcranGoodways = () => {
  const route = useRoute()
  const router = useRouter()
  const { t } = useI18n()
  const { media } = useGoodways()
  const nomPays = useNomTerritoire()
  const { pratiques, moi: lu, relireMoi } = inject(CLE_GOODWAYS)!
  const monte = useMonte()
  const userStore = useUserStore()
  const moi = computed(() => (monte.value ? lu.value : null))
  const connecte = computed(() => monte.value && userStore.isAuthenticated)

  const q = (nom: string) => computed(() => { const v = route.query[nom]; return typeof v === 'string' ? v : null })
  const lien = (vue: VueGoodways, params: Record<string, string | undefined> = {}): RouteLocationRaw => ({
    path: route.path,
    query: { ...(vue === 'accueil' || vue === 'fiche' ? {} : { vue }), ...params },
  })
  const zone = computed<Zone>(() => (route.query.zone === 'afro' ? 'afro' : 'afrique'))

  return {
    route, router, q, lien, zone, pratiques, moi, connecte, relireMoi,
    parRef: (ref: string | null | undefined) => pratiques.value.find(p => p.ref === ref || p.id === ref) ?? null,
    lienFiche: (p: { ref: string }) => lien('fiche', { pratique: p.ref }),
    /** « Kigali, Rwanda » : le lieu d'une fiche de l'équipe nomme déjà son pays. */
    lieuDe: (p: Pratique) => (p.origine === 'africans' ? p.lieu : [p.lieu, nomPays(p.pays)].filter(Boolean).join(', ')),
    nomPays,
    vignette: (p: Pratique) => media(p.photo ? petitePhoto(p.photo) : null),
    grande: (p: Pratique) => media(p.photo),
    nomTheme: (th: string) => t(`goodways.theme.${th}`),
    compter: (n: number) => t('goodways.commun.pratiques', { n }, n),
  }
}

/** Conseils par thème, hors des messages d'interface (français ou anglais). */
export const chargerConseils = async (langue: string): Promise<Record<string, { probleme: string, gestes: string[] }>> =>
  langue === 'en' ? (await import('~/contenus/goodways/en.json')).default : (await import('~/contenus/goodways/fr.json')).default

/** Activités déjà faites sur cet appareil (la coche des tuiles de l'accueil). */
export const useActivitesGoodways = () => {
  const faites = useState<string[]>('goodways-activites', () => [])
  const CLE = 'goodways-activites'
  onMounted(() => {
    try { faites.value = JSON.parse(localStorage.getItem(CLE) ?? '[]') }
    catch { faites.value = [] }
  })
  return {
    faites,
    noter: (nom: string) => {
      if (faites.value.includes(nom)) return
      faites.value = [...faites.value, nom]
      try { localStorage.setItem(CLE, JSON.stringify(faites.value)) }
      catch { /* stockage fermé : la coche vit le temps de la visite */ }
    },
  }
}

/** Sons fabriqués sur place, après un geste : ni fichier, ni chargement. */
export const useSonsGoodways = () => {
  const son = useState('goodways-son', () => true)
  let ctx: AudioContext | null = null
  const note = (depart: number, de: number, vers: number, glisse: number, force: number, duree: number) => {
    const c = ctx!, t0 = c.currentTime + depart
    const o = c.createOscillator()
    const g = c.createGain()
    o.frequency.setValueAtTime(de, t0)
    o.frequency.exponentialRampToValueAtTime(vers, t0 + glisse)
    g.gain.setValueAtTime(force, t0)
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + duree)
    o.connect(g).connect(c.destination)
    o.start(t0)
    o.stop(t0 + duree + 0.02)
  }
  const jouer = (f: () => void) => {
    if (!son.value) return
    try { ctx ??= new AudioContext(); f() }
    catch { /* pas de son sur cet appareil */ }
  }
  onBeforeUnmount(() => { ctx?.close().catch(() => {}) })
  return {
    son,
    eau: () => jouer(() => { note(0, 260, 620, 0.09, 0.2, 0.13); note(0.11, 330, 820, 0.09, 0.2, 0.13); note(0.21, 420, 1100, 0.09, 0.2, 0.13) }),
    tambour: (coup: number) => jouer(() => note(0, 190 - coup * 18, 62, 0.16, 0.5, 0.38)),
  }
}

/**
 * Dictée du navigateur : la voix devient du texte, aucun son n'est gardé ni
 * envoyé à AfricanS. Sans elle, on renvoie au micro du clavier.
 */
interface Dictee {
  lang: string
  continuous: boolean
  interimResults: boolean
  onresult: (e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void
  onerror: () => void
  onend: () => void
  start: () => void
  stop: () => void
}
export const useDicteeGoodways = (texte: Ref<string>, max: number) => {
  const { localeIntl } = useFormatLocale()
  const etat = ref<'' | 'ecoute' | 'absente'>('')
  let rec: Dictee | null = null
  const finir = () => { rec?.stop(); if (etat.value === 'ecoute') etat.value = '' }
  onBeforeUnmount(finir)
  return {
    etat,
    dicter: () => {
      if (etat.value === 'ecoute') return finir()
      const w = window as unknown as Record<string, (new () => Dictee) | undefined>
      const Moteur = w.SpeechRecognition ?? w.webkitSpeechRecognition
      if (!Moteur) { etat.value = 'absente'; return }
      const debut = texte.value.trim()
      rec = new Moteur()
      rec.lang = localeIntl.value
      rec.continuous = true
      rec.interimResults = true
      rec.onresult = (e) => { texte.value = `${debut} ${Array.from(e.results, r => r[0]!.transcript).join(' ')}`.trim().slice(0, max) }
      rec.onerror = () => { etat.value = 'absente' }
      rec.onend = () => { if (etat.value === 'ecoute') etat.value = '' }
      try { rec.start(); etat.value = 'ecoute' }
      catch { etat.value = 'absente' }
    },
  }
}

/** Ce qu'on a commencé à raconter : gardé le temps de la visite, même si l'on se connecte entre-temps. */
export interface BrouillonGoodways {
  recit: string
  ville: string
  pays: string
  ou: 'afrique' | 'afro'
  effet: string
  portee: '' | 'modeste' | 'fort' | 'exemplaire'
  theme: string
  libre: string
  lien: string
}
const VIDE: BrouillonGoodways = { recit: '', ville: '', pays: '', ou: 'afrique', effet: '', portee: '', theme: '', libre: '', lien: '' }
export const useBrouillonGoodways = () => {
  const brouillon = useState<BrouillonGoodways>('goodways-brouillon', () => ({ ...VIDE }))
  const CLE = 'goodways-brouillon'
  onMounted(() => {
    try {
      const garde = sessionStorage.getItem(CLE)
      if (garde && !brouillon.value.recit) brouillon.value = { ...VIDE, ...JSON.parse(garde) }
    }
    catch { /* rien de gardé */ }
  })
  watch(brouillon, (b) => {
    try { sessionStorage.setItem(CLE, JSON.stringify(b)) }
    catch { /* stockage fermé */ }
  }, { deep: true })
  return { brouillon, vider: () => { brouillon.value = { ...VIDE } } }
}

/** La fiche de `?pratique=` : lue par le serveur, relue avec le compte pour ce qui est à soi. */
export const useFicheGoodways = () => {
  const { fiche: lire } = useGoodways()
  const { q } = useEcranGoodways()
  const userStore = useUserStore()
  const ref = q('pratique')
  const lecture = useAsyncData(() => `goodways-fiche-${ref.value}`, () => (ref.value ? lire(ref.value).catch(() => null) : Promise.resolve(null)))
  const monte = useMonte()
  onMounted(() => {
    watch(() => userStore.isAuthenticated, (oui) => { if (oui) lecture.refresh() }, { immediate: true })
  })
  const fiche = computed<Fiche | null>(() => {
    const f = lecture.data.value as Fiche | null
    return !f || monte.value ? f : { ...f, ma_reprise: null, mienne: false, mon_bravo: false, preuve_attendue: false, whatsapp: null }
  })
  return { ref, fiche, relire: () => lecture.refresh(), charge: lecture.status, pret: lecture }
}

/** Copie l'adresse d'un écran, à envoyer à qui l'on veut. */
export const useLienGoodways = () => {
  const router = useRouter()
  const copie = ref(false)
  return {
    copie,
    copier: async (to: RouteLocationRaw) => {
      const adresse = window.location.origin + router.resolve(to).href
      try { await navigator.clipboard.writeText(adresse); copie.value = true }
      catch { window.prompt('', adresse) }
    },
  }
}
