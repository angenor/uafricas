<script setup lang="ts">
// AfroLang, maquette de l'équipe design (18/12/2026), installée par
// `scripts/afrolang-integrer.mjs` dans `app/afrolang/`. Les écrans suivent le
// « # » : /afrolang#/langues, /afrolang#/langue/wol… La page relie ici le compte,
// le jeton, la langue du site et le gabarit ; le reste vit dans le composant, qui
// ne parle au serveur que par `app/afrolang/services.js` (routes
// `/api/afrolang/espace`, `handlers/afrolang_espace.rs`).
//
// Étape 1 de la note : lire. Les salles publiques sont celles qui existaient,
// rattachées à leur langue (migration 78, seed 028) ; y entrer ouvre la
// visioconférence actuelle (`/afrolang/session/{id}`). Les envois (mots,
// ressources, voix, alliances, Académie) répondent « ouvre bientôt ».
import { useUserStore } from '~/stores/user'

definePageMeta({ layout: false })

const { t, locale } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const api = `${apiBase}/api`
const nuxtApp = useNuxtApp()

interface ModuleLangues {
  REGLAGES: { langue: string }
  TRADUITES: string[]
  traduire: (texte: string) => string
}
let langues: ModuleLangues | null = null

/** La maquette traduit en fr, en, es, pt ; les autres langues du site la voient en français. */
function suivreLangue() {
  if (langues) langues.REGLAGES.langue = langues.TRADUITES.includes(locale.value) ? locale.value : 'fr'
}
watch(locale, suivreLangue)

/**
 * Un ancien nom (« Hausa », « Haoussa ») ou une ancienne adresse
 * (`/afrolang?langue=…`, `#/langue/Hausa`) mène à la page de SA langue. Un nom de
 * groupe, de peuple ou de lieu mène à la liste des langues.
 */
async function redirigerAncienNom(codes: Set<string>) {
  const parametre = typeof route.query.langue === 'string' ? route.query.langue : ''
  const fragment = location.hash.match(/^#\/langue\/([^/]+)/)
  const nom = (parametre || (fragment ? decodeURIComponent(fragment[1]!) : '')).trim()
  if (!nom || (!parametre && codes.has(nom))) return
  let cible = '#/langues'
  if (codes.has(nom)) cible = `#/langue/${nom}`
  else {
    try {
      const r = await $fetch<{ data?: { codes?: string[] } }>(
        `${api}/afrolang/espace/noms/${encodeURIComponent(nom)}`,
      )
      const trouves = r.data?.codes || []
      if (trouves.length === 1) cible = `#/langue/${trouves[0]}`
    } catch {
      // Nom inconnu : la liste des langues, où l'on peut chercher.
    }
  }
  await navigateTo({ path: '/afrolang', hash: cible }, { replace: true })
}

// Les modules de la maquette touchent au navigateur dès leur chargement
// (`matchMedia`, `localStorage`) : ils ne sont importés que côté client, sous
// <ClientOnly>. `$al` (traduction des gabarits) est posé avant le premier rendu.
const Afrolang = defineAsyncComponent(async () => {
  const [composant, moduleLangues, inventaire] = await Promise.all([
    import('~/afrolang/Afrolang.vue'),
    import('~/afrolang/langues.js'),
    import('~/afrolang/inventaire.js'),
  ])
  langues = moduleLangues as unknown as ModuleLangues
  nuxtApp.vueApp.config.globalProperties.$al = langues.traduire
  suivreLangue()
  const codes = new Set<string>((inventaire.INVENTAIRE as unknown[][]).map((l) => String(l[0])))
  await redirigerAncienNom(codes)
  return composant.default
})

/** `null`, ou `{ prenom, nom, photo, admin }`. */
const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return { prenom: u.prenom, nom: u.nom, photo: photo || '', admin: userStore.isAdmin }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

/** Entrer dans une salle : la visioconférence actuelle, dans le site. */
const aller = (adresse: string) => navigateTo(adresse)
// L'écran courant (le « # ») est gardé : l'action reprend après la connexion.
const seConnecter = () => redirigerVersConnexion(route.fullPath)

useHead({
  title: () => t('afrolang.espace.titre_page'),
  meta: [
    { name: 'description', content: () => t('afrolang.espace.meta_description') },
    { property: 'og:title', content: () => t('afrolang.espace.titre_page') },
    { property: 'og:description', content: () => t('afrolang.espace.meta_description') },
  ],
})
</script>

<template>
  <NuxtLayout name="africans-large">
    <!-- La page lit l'écran et la mémoire du navigateur : elle s'affiche côté client. -->
    <ClientOnly>
      <Afrolang
        mode="api"
        :api="api"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        @naviguer="aller"
        @connexion="seConnecter"
      />
    </ClientOnly>
  </NuxtLayout>
</template>

<style>
/* La maquette déclare ses couleurs sous `.afrolang` (`app/afrolang/style.css`) :
   ce sont celles des jetons `af-*`, on les relie aux jetons pour qu'elles suivent
   le thème. `--vert` (#187A18) et `--gris` (#655A4A) restent ceux de la maquette :
   un peu plus foncés que `af-vert` et `af-atone`, ils portent du texte blanc et
   des métadonnées à un contraste suffisant (même choix que pour Afripulse). */
:root .afrolang {
  --fond: var(--color-af-fond);
  --ivoire: var(--color-af-surface);
  --terre: var(--color-af-encre);
  --bord: var(--color-af-bordure);
  --brun: var(--color-af-chocolat);
  --ocre: var(--color-af-or);
  --orange: var(--color-af-orange);
  --indigo: var(--color-af-indigo);
}
/* La maquette retourne toute caméra en miroir ; sur le site, les tuiles
   montrent aussi les caméras des autres : seule la sienne, quand le réglage
   « miroir » est choisi, reste retournée (`app/afrolang-pont/direct.js`). */
:root .afrolang .video figure video.ma-camera:not(.miroir) { transform: none; }
/* La salle en direct de l'accueil change toutes les 8 secondes : fondu court. */
.afrolang .direct-tour-enter-active, .afrolang .direct-tour-leave-active { transition: opacity 250ms ease-out; }
.afrolang .direct-tour-enter-from, .afrolang .direct-tour-leave-to { opacity: 0; }
@media (prefers-reduced-motion: reduce) {
  .afrolang .direct-tour-enter-active, .afrolang .direct-tour-leave-active { transition: none; }
}
</style>
