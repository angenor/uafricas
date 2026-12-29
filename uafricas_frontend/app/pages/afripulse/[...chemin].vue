<script setup lang="ts">
// Afripulse, maquette de l'équipe design (17/12/2026), installée par
// `scripts/afripulse-integrer.mjs` dans `app/afripulse/`. Une seule page Nuxt
// répond à toutes ses adresses : /afripulse, /afripulse/partir,
// /afripulse/pays/ci/preparer… La page relie ici le compte, le jeton et le
// gabarit ; le reste vit dans le composant, qui ne parle au serveur que par
// `app/afripulse/services.js` (routes `/api/afripulse`, `handlers/afripulse.rs`).
import Afripulse from '~/afripulse/Afripulse.vue'
import { reglerBaseMedias } from '~/afripulse/composants.js'
import { PAYS } from '~/afripulse/pays.js'
import { chargerFichesAfripulse } from '~/utils/afripulseFiches'
import { useUserStore } from '~/stores/user'

// Une seule instance : les filtres et les brouillons restent quand on change de page.
definePageMeta({ key: 'afripulse', layout: false })

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const api = `${apiBase}/api`

// Les photos envoyées par les membres sont servies par l'API, sous /uploads/.
reglerBaseMedias(apiBase)

const chemin = computed(() => [route.params.chemin || []].flat().join('/'))
/** Code du pays quand sa fiche est ouverte : elle finit par « Commercer avec ce pays ». */
const paysOuvert = computed(() => chemin.value.match(/^pays\/([a-z]{2})(?:\/|$)/)?.[1] ?? '')

// Les fiches de la maquette sont un relevé du 16/12 : on y fond celles de la base
// (`utils/afripulseFiches.ts`) avant le premier rendu, la maquette les lisant sans réactivité.
const fichesPretes = ref(false)
onMounted(async () => {
  await chargerFichesAfripulse(api, PAYS)
  fichesPretes.value = true
})

/** `null`, ou `{ prenom, nom, photo, admin }` ; `admin` ouvre la relecture. */
const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return {
    prenom: u.prenom,
    nom: u.nom,
    photo: photo || '',
    // Même règle que le serveur (`handlers/afripulse.rs`, `peut_relire`).
    admin: userStore.isAdmin || userStore.peut('fiche_pays', 'moderer') || userStore.peut('fiche_pays', 'gerer'),
  }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

/** La page change d'adresse : /afripulse/… dans l'historique du navigateur. */
const aller = (adresse: string) => navigateTo(adresse)
const seConnecter = () => redirigerVersConnexion(route.fullPath)

useHead({
  title: () => t('opportunite.afripulse.titre_page'),
  meta: [
    { name: 'description', content: () => t('opportunite.afripulse.meta_description') },
    { property: 'og:title', content: () => t('opportunite.afripulse.titre_page') },
    { property: 'og:description', content: () => t('opportunite.afripulse.meta_description') },
  ],
})
</script>

<template>
  <NuxtLayout name="africans-large">
    <!-- La page lit l'écran et la mémoire du navigateur : elle s'affiche côté client. -->
    <ClientOnly>
      <Afripulse
        v-if="fichesPretes"
        mode="api"
        :api="api"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        base="/afripulse"
        :chemin="chemin"
        @naviguer="aller"
        @connexion="seConnecter"
      />
      <MarcheBlocCommercer v-if="fichesPretes && paysOuvert" :key="paysOuvert" :pays="paysOuvert" />
    </ClientOnly>
  </NuxtLayout>
</template>

<!-- L'accueil a sa propre feuille ; les autres écrans gardent celle de la maquette. -->
<style src="~/assets/css/afripulse-accueil.css"></style>

<style>
/* La maquette déclare ses couleurs sous `.afripulse` (`app/afripulse/style.css`) :
   ce sont celles des jetons `af-*`, on les relie aux jetons pour qu'elles
   suivent le thème. `--vert` (#187A18) et `--gris` (#655A4A) restent ceux de la
   maquette : un peu plus foncés que `af-vert` et `af-atone`, ils portent du
   texte blanc et des métadonnées à un contraste suffisant.
   `--haut-site` : hauteur de la barre du site, que la page retranche à l'écran. */
:root .afripulse {
  --fond: var(--color-af-fond);
  --ivoire: var(--color-af-surface);
  --terre: var(--color-af-encre);
  --bord: var(--color-af-bordure);
  --brun: var(--color-af-chocolat);
  --ocre: var(--color-af-or);
  --orange: var(--color-af-orange);
  --indigo: var(--color-af-indigo);
  --haut-site: var(--spacing-af-barre);
}
/* Sur ordinateur, la maquette cale la page sur la hauteur de l'écran : sur un
   écran très haut (moniteur vertical), cartes et photos s'étiraient en bandes.
   Au-delà de 1 200 px, la page garde cette hauteur et le papier continue dessous. */
@media (min-width: 1024px) and (min-height: 1300px) {
  :root .afripulse { height: 1200px; }
}
</style>
