/**
 * Internationalisation du front-office (feature 015-i18n) — plugin universel.
 *
 * Sources des messages, de la plus faible à la plus forte :
 *   1. le BUNDLE `app/i18n/locales/{code}/{module}.json` (14 langues), filet
 *      si l'API tombe — le nom de fichier est le 1er segment de la clé. Seul
 *      `fr` (langue de repli, toujours nécessaire) est embarqué d'emblée ; les
 *      autres langues sont des morceaux chargés à la demande, sans quoi chaque
 *      langue ajoutée au bundle alourdirait le JS de toutes les pages ;
 *   2. l'API `GET /api/i18n/messages/{code}`, dictionnaire PLAT, déplié puis
 *      fusionné par-dessus : une correction faite au back-office l'emporte, une
 *      langue ajoutée au back-office existe sans redéploiement.
 * Une clé absente dans une langue retombe sur `fr` (`fallbackLocale`).
 *
 * Résolution de la langue (côté serveur, sans préfixe d'URL) : cookie
 * `uafricas_langue` → `Accept-Language` borné aux langues actives → `fr`.
 * Toute route `/admin/**` est servie en `fr` SANS toucher au cookie : la
 * préférence du membre est retrouvée dès qu'il revient au front-office.
 *
 * Hydratation : le serveur pose dans `useState` la liste des langues, la
 * préférence et les dictionnaires reçus de l'API ; le client repart de CET
 * état (jamais d'un nouvel appel) pour rendre exactement les mêmes textes.
 */
import { createI18n } from 'vue-i18n'
import { COOKIE_LANGUE, LANGUE_DEFAUT, type LanguePublique } from '~/i18n/socle'

type Arbre = { [cle: string]: string | Arbre }
type Plat = Record<string, string>

interface ReponseApi<T> {
  success: boolean
  data?: T
  error?: string
}

/** Langues connues si l'API ne répond pas : celles du bundle, dans l'ordre de `shared.langue`. */
const LANGUES_REPLI: LanguePublique[] = [
  { code: 'en', libelle_natif: 'English', direction: 'ltr', est_defaut: false },
  { code: 'fr', libelle_natif: 'Français', direction: 'ltr', est_defaut: true },
  { code: 'es', libelle_natif: 'Español', direction: 'ltr', est_defaut: false },
  { code: 'pt', libelle_natif: 'Português', direction: 'ltr', est_defaut: false },
  { code: 'ar', libelle_natif: 'العربية', direction: 'rtl', est_defaut: false },
  { code: 'ha', libelle_natif: 'Hausa', direction: 'ltr', est_defaut: false },
  { code: 'am', libelle_natif: 'አማርኛ', direction: 'ltr', est_defaut: false },
  { code: 'zu', libelle_natif: 'isiZulu', direction: 'ltr', est_defaut: false },
  { code: 'yo', libelle_natif: 'Èdè Yorùbá', direction: 'ltr', est_defaut: false },
  { code: 'mg', libelle_natif: 'Malagasy', direction: 'ltr', est_defaut: false },
  { code: 'ig', libelle_natif: 'Asụsụ Igbo', direction: 'ltr', est_defaut: false },
  { code: 'wo', libelle_natif: 'Wolof', direction: 'ltr', est_defaut: false },
  { code: 'ln', libelle_natif: 'Lingála', direction: 'ltr', est_defaut: false },
  { code: 'ff', libelle_natif: 'Fulfulde', direction: 'ltr', est_defaut: false },
]

// ── Bundle ────────────────────────────────────────────────────────────────
// `{ fr: { commun: {...}, media: {...} }, en: {...} }`, rempli à la demande.
const BUNDLE: Record<string, Arbre> = {}
const decouper = (chemin: string) => chemin.match(/locales\/([^/]+)\/([^/]+)\.json$/) as [string, string, string] | null

// `fr` : embarqué, disponible de façon synchrone.
const fichiersFr = import.meta.glob<Arbre>('~/i18n/locales/fr/*.json', { eager: true, import: 'default' })
for (const [chemin, contenu] of Object.entries(fichiersFr)) {
  const m = decouper(chemin)
  if (m) (BUNDLE.fr ??= {})[m[2]] = contenu
}

// Autres langues : un import dynamique par module, groupés par langue.
const chargeurs = import.meta.glob<Arbre>(['~/i18n/locales/*/*.json', '!~/i18n/locales/fr/*.json'], { import: 'default' })
const CHARGEURS: Record<string, Array<[string, () => Promise<Arbre>]>> = {}
for (const [chemin, charger] of Object.entries(chargeurs)) {
  const m = decouper(chemin)
  if (m) (CHARGEURS[m[1]] ??= []).push([m[2], charger])
}
const bundlesEnCours = new Map<string, Promise<void>>()

/** Charge (une fois) le bundle d'une langue ; sans bundle (langue créée au back-office), ne fait rien. */
function chargerBundle(code: string): Promise<void> {
  if (BUNDLE[code] || !CHARGEURS[code]) return Promise.resolve()
  let p = bundlesEnCours.get(code)
  if (!p) {
    p = Promise.all(CHARGEURS[code]!.map(async ([module, charger]) => [module, await charger()] as const))
      .then((modules) => { BUNDLE[code] = Object.fromEntries(modules) })
      .catch(() => { bundlesEnCours.delete(code) }) // l'API (ou le repli fr) fera foi
    bundlesEnCours.set(code, p)
  }
  return p
}

/** Copie profonde d'un arbre de messages (le bundle ne doit jamais être muté). */
function cloner(a: Arbre): Arbre {
  const r: Arbre = {}
  for (const [k, v] of Object.entries(a)) r[k] = typeof v === 'string' ? v : cloner(v)
  return r
}

/**
 * Déplie `{ "media.tele.titre": "…" }` dans `cible`, en écrasant les feuilles.
 * Une clé qui serait à la fois feuille et préfixe (`a.b` et `a.b.c`) est un
 * conflit : la plus profonde est ignorée plutôt que d'effacer la feuille.
 */
function deplierDans(cible: Arbre, plat: Plat): Arbre {
  for (const [cle, valeur] of Object.entries(plat)) {
    if (typeof valeur !== 'string') continue
    const segments = cle.split('.')
    let noeud: Arbre = cible
    let conflit = false
    for (let i = 0; i < segments.length - 1; i++) {
      const s = segments[i]!
      const suivant = noeud[s]
      if (suivant === undefined) noeud = (noeud[s] = {})
      else if (typeof suivant === 'string') { conflit = true; break }
      else noeud = suivant
    }
    const derniere = segments[segments.length - 1]!
    if (!conflit && typeof noeud[derniere] !== 'object') noeud[derniere] = valeur
  }
  return cible
}

/** Messages d'une langue : bundle (s'il est chargé, cf. `chargerBundle`) surchargé par le dictionnaire de l'API. */
function composerMessages(code: string, plat: Plat | undefined): Arbre {
  const base = BUNDLE[code] ? cloner(BUNDLE[code]!) : {}
  return plat ? deplierDans(base, plat) : base
}

/** Choisit, dans `Accept-Language`, la première langue active (code exact puis sous-étiquette primaire). */
function depuisAcceptLanguage(entete: string | undefined, actives: string[]): string | null {
  if (!entete) return null
  const demandes = entete
    .split(',')
    .map((morceau) => {
      const [tag, ...params] = morceau.trim().split(';')
      const q = params.map(p => p.trim()).find(p => p.startsWith('q='))
      return { tag: (tag ?? '').trim(), q: q ? Number(q.slice(2)) || 0 : 1 }
    })
    .filter(d => d.tag && d.tag !== '*' && d.q > 0)
    .sort((a, b) => b.q - a.q)
  for (const { tag } of demandes) {
    const exact = actives.find(c => c.toLowerCase() === tag.toLowerCase())
    if (exact) return exact
    const primaire = tag.split('-')[0]!.toLowerCase()
    const proche = actives.find(c => c.split('-')[0]!.toLowerCase() === primaire)
    if (proche) return proche
  }
  return null
}

const estAdmin = (chemin: string) => chemin === '/admin' || chemin.startsWith('/admin/')

// ── Cache SERVEUR (partagé entre requêtes, 60 s comme le Cache-Control de l'API)
// Sans lui, chaque rendu SSR téléchargerait le dictionnaire complet.
const DUREE_CACHE_MS = 60_000
const cacheServeur = new Map<string, { expire: number, valeur: unknown }>()

export default defineNuxtPlugin({
  name: 'i18n',
  // Avant les autres plugins : un plugin qui afficherait un texte doit trouver
  // l'instance installée.
  enforce: 'pre',
  async setup(nuxtApp) {
    const config = useRuntimeConfig()
    const apiBase = import.meta.server
      ? ((config.ssrApiBaseUrl as string) || (config.public.apiBaseUrl as string))
      : (config.public.apiBaseUrl as string)

    const langues = useState<LanguePublique[]>('i18n-langues', () => [])
    const messagesApi = useState<Record<string, Plat>>('i18n-messages', () => ({}))
    const preference = useState<string>('i18n-langue', () => LANGUE_DEFAUT)
    const cookie = useCookie<string | null>(COOKIE_LANGUE, {
      maxAge: 60 * 60 * 24 * 365,
      sameSite: 'lax',
      path: '/',
    })

    /** GET JSON de l'API, mis en cache côté serveur ; `null` sur toute erreur. */
    async function lire<T>(chemin: string): Promise<T | null> {
      if (import.meta.server) {
        const c = cacheServeur.get(chemin)
        if (c && c.expire > Date.now()) return c.valeur as T
      }
      try {
        const r = await $fetch<ReponseApi<T>>(`${apiBase}${chemin}`, { timeout: 3000 })
        if (!r?.success || r.data === undefined) return null
        if (import.meta.server) cacheServeur.set(chemin, { expire: Date.now() + DUREE_CACHE_MS, valeur: r.data })
        return r.data
      } catch {
        return null
      }
    }

    const codesActifs = () => langues.value.map(l => l.code)

    // ── Rendu serveur : langues, préférence, dictionnaires ────────────────
    if (import.meta.server) {
      const actives = await lire<LanguePublique[]>('/api/i18n/langues')
      langues.value = actives?.length ? actives : LANGUES_REPLI

      const deCookie = cookie.value && codesActifs().includes(cookie.value) ? cookie.value : null
      const entete = useRequestHeaders(['accept-language'])['accept-language']
      preference.value = deCookie ?? depuisAcceptLanguage(entete, codesActifs()) ?? LANGUE_DEFAUT

      const initiale = estAdmin(useRequestURL().pathname) ? LANGUE_DEFAUT : preference.value
      // `fr` toujours : c'est la langue de repli, et le back-office peut en
      // avoir corrigé des valeurs.
      const aCharger = [...new Set([LANGUE_DEFAUT, initiale])]
      const recus = await Promise.all(
        aCharger.map(code => lire<{ messages: Plat }>(`/api/i18n/messages/${code}`)),
      )
      const etat: Record<string, Plat> = {}
      aCharger.forEach((code, i) => { if (recus[i]?.messages) etat[code] = recus[i]!.messages })
      messagesApi.value = etat
    }
    else if (!langues.value.length) {
      // Filet : rendu serveur absent ou état perdu. La préférence se relit
      // alors dans le cookie, faute de mieux.
      langues.value = LANGUES_REPLI
      if (cookie.value && codesActifs().includes(cookie.value)) preference.value = cookie.value
    }

    const chemin = import.meta.server ? useRequestURL().pathname : window.location.pathname
    const localeInitiale = estAdmin(chemin) ? LANGUE_DEFAUT : preference.value

    // Serveur ET client composent les mêmes langues à partir des mêmes
    // sources (bundle + état transmis) : condition d'une hydratation exacte.
    const codesInitiaux = [...new Set([LANGUE_DEFAUT, localeInitiale, ...Object.keys(messagesApi.value)])]
    await Promise.all(codesInitiaux.map(chargerBundle))
    const messages: Record<string, Arbre> = {}
    for (const code of codesInitiaux) messages[code] = composerMessages(code, messagesApi.value[code])

    const i18n = createI18n({
      legacy: false,
      globalInjection: true,
      locale: localeInitiale,
      fallbackLocale: LANGUE_DEFAUT,
      missingWarn: false,
      fallbackWarn: false,
      messages,
    })
    nuxtApp.vueApp.use(i18n)
    const global = i18n.global
    const router = nuxtApp.$router

    /** Charge (si besoin) les messages d'une langue depuis l'API et les installe. */
    async function charger(code: string): Promise<void> {
      await chargerBundle(code)
      if (messagesApi.value[code]) {
        if (!global.availableLocales.includes(code)) global.setLocaleMessage(code, composerMessages(code, messagesApi.value[code]))
        return
      }
      const r = await lire<{ messages: Plat }>(`/api/i18n/messages/${code}`)
      if (r?.messages) messagesApi.value = { ...messagesApi.value, [code]: r.messages }
      // Sans réponse, le bundle seul (ou le repli fr) fait foi.
      global.setLocaleMessage(code, composerMessages(code, r?.messages))
    }

    /** Applique la langue qui convient à un chemin (admin ⇒ fr, sinon la préférence). */
    async function appliquerPour(cheminCible: string): Promise<void> {
      const cible = estAdmin(cheminCible) ? LANGUE_DEFAUT : preference.value
      if (global.locale.value === cible) return
      if (!global.availableLocales.includes(cible)) await charger(cible)
      global.locale.value = cible
    }

    /** Change la préférence de l'utilisateur (cookie 1 an) et l'applique hors admin. */
    async function changer(code: string): Promise<void> {
      if (!codesActifs().includes(code)) return
      await charger(code)
      preference.value = code
      cookie.value = code
      await appliquerPour(router.currentRoute.value.path)
    }

    // Bascule admin ↔ front-office lors d'une navigation côté client.
    router.afterEach((to) => { void appliquerPour(to.path) })

    // `<html lang dir>` suit la langue EFFECTIVE (donc `fr` sur l'admin).
    useHead({
      htmlAttrs: {
        lang: computed(() => global.locale.value),
        dir: computed(() => langues.value.find(l => l.code === global.locale.value)?.direction ?? 'ltr'),
      },
    })

    return {
      provide: {
        i18nSocle: { charger, changer, appliquerPour },
      },
    }
  },
})
