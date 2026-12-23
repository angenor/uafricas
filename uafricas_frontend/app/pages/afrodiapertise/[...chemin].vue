<script setup lang="ts">
// Afrodiapertise, maquette de l'équipe design (`Bouillons/diapertise-a-envoyer.zip`) :
// Diapertise (les experts), Sabbafrica (les congés sabbatiques) et les offres
// d'emploi réunis. Installée par `scripts/afrodiapertise-integrer.mjs` dans
// `app/afrodiapertise/`. Une seule page Nuxt répond à toutes ses adresses :
// /afrodiapertise, /afrodiapertise/experts, /afrodiapertise/besoin/{id}…
// La page relie ici le compte, le jeton et le gabarit ; le reste vit dans le
// composant, qui ne parle au serveur que par `app/afrodiapertise/services.js`
// (routes `/api/afrodiapertise`, `handlers/afrodiapertise.rs`). En français seulement.
import Afrodiapertise from '~/afrodiapertise/Afrodiapertise.vue'
import { useUserStore } from '~/stores/user'

// Une seule instance : filtres et brouillons restent quand on change de page.
definePageMeta({ key: 'afrodiapertise', layout: false })

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const api = `${apiBase}/api`

const chemin = computed(() => [route.params.chemin || []].flat().join('/'))

/** `null`, ou `{ prenom, nom, photo, admin }` ; `admin` ouvre l'onglet « À vérifier ». */
const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return {
    prenom: u.prenom,
    nom: u.nom,
    photo: photo || '',
    // Même règle que le serveur (`handlers/afrodiapertise.rs`, `peut_verifier`).
    admin: userStore.isAdmin || userStore.peut('expertise', 'valider') || userStore.peut('programme', 'modifier'),
  }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

/** La page change d'adresse : /afrodiapertise/… dans l'historique du navigateur. */
const aller = (adresse: string) => navigateTo(adresse)
const seConnecter = () => redirigerVersConnexion(route.fullPath)

useHead({
  title: () => t('experts.afrodiapertise.titre_page'),
  meta: [
    { name: 'description', content: () => t('experts.afrodiapertise.meta_description') },
    { property: 'og:title', content: () => t('experts.afrodiapertise.titre_page') },
    { property: 'og:description', content: () => t('experts.afrodiapertise.meta_description') },
  ],
})
</script>

<template>
  <NuxtLayout name="africans-large">
    <!-- La page lit l'écran et la mémoire du navigateur : elle s'affiche côté client. -->
    <ClientOnly>
      <Afrodiapertise
        mode="api"
        :api="api"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        base="/afrodiapertise"
        :chemin="chemin"
        @naviguer="aller"
        @connexion="seConnecter"
      />
    </ClientOnly>
  </NuxtLayout>
</template>

<style>
/* La maquette déclare ses couleurs sous `.diapertise` (`app/afrodiapertise/style.css`) :
   ce sont celles des jetons `af-*`, on les relie aux jetons pour qu'elles
   suivent le thème. `--vert` (#187A18) et `--gris` (#655A4A) restent ceux de la
   maquette : un peu plus foncés que `af-vert` et `af-atone`, ils portent du
   texte blanc et des métadonnées à un contraste suffisant.
   `--haut-site` : hauteur de la barre du site, que la page retranche à l'écran. */
:root .diapertise {
  --fond: var(--color-af-fond);
  --ivoire: var(--color-af-surface);
  --terre: var(--color-af-encre);
  --foret: var(--color-af-encre);
  --foret-clair: var(--color-af-corps);
  --bord: var(--color-af-bordure);
  --brun: var(--color-af-chocolat);
  --ocre: var(--color-af-or);
  --orange: var(--color-af-orange);
  --indigo: var(--color-af-indigo);
  --haut-site: var(--spacing-af-barre);
}
/* Sur ordinateur, la maquette cale la page sur la hauteur de l'écran : au-delà
   de 1 200 px (moniteur vertical), la page garde cette hauteur. */
@media (min-width: 1024px) and (min-height: 1300px) {
  :root .diapertise { height: 1200px; }
}
</style>
