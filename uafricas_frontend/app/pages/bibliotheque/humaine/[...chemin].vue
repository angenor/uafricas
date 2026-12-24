<script setup lang="ts">
// Humantech, les bibliothèques vivantes : maquette de l'équipe design
// (`Bouillons/humantech-a-envoyer.zip`), installée par
// `scripts/humantech-integrer.mjs` dans `app/humantech/`. Une seule page Nuxt
// répond à toutes ses adresses : /bibliotheque/humaine, …/savoir/histoire,
// …/annuaire/carte, …/personne/{id}, …/enregistrer…
// La page relie ici le compte, le jeton et le gabarit ; le reste vit dans le
// composant, qui ne parle au serveur que par `app/humantech/services.js`
// (`/api/bibliotheques-humaines` et `/api/humantech`, migration 96).
// En français seulement.
import Humantech from '~/humantech/Humantech.vue'
import { useUserStore } from '~/stores/user'

// Une seule instance : filtres et enregistrement en cours restent quand on
// change de page dans Humantech.
definePageMeta({ key: 'humantech', layout: false })

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const chemin = computed(() => [route.params.chemin || []].flat().join('/'))

/** `null`, ou `{ prenom, nom, photoUrl }` : la fiche d'inscription reprend le nom et la photo du compte. */
const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return { prenom: u.prenom, nom: u.nom, photoUrl: photo || '' }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

const aller = (adresse: string) => navigateTo(adresse)
const seConnecter = () => redirigerVersConnexion(route.fullPath)

useHead({
  title: () => t('bibliotheque.humaine.titre_page'),
  meta: [
    { name: 'description', content: () => t('bibliotheque.humaine.meta_description') },
    { property: 'og:title', content: () => t('bibliotheque.humaine.titre_page') },
    { property: 'og:description', content: () => t('bibliotheque.humaine.meta_description') },
  ],
})
</script>

<template>
  <NuxtLayout name="africans-large">
    <!-- La page lit l'écran, le micro et la mémoire du navigateur : elle s'affiche côté client. -->
    <ClientOnly>
      <Humantech
        mode="api"
        :api="`${apiBase}/api`"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        base="/bibliotheque/humaine"
        :chemin="chemin"
        @naviguer="aller"
        @connexion="seConnecter"
      />
    </ClientOnly>
  </NuxtLayout>
</template>

<style>
/* La maquette déclare ses couleurs sous `.humantech` (`app/humantech/style.css`).
   Celles qui ont un jeton `af-*` y sont reliées, pour suivre le thème ; les
   couleurs propres aux neuf savoirs restent celles de la maquette.
   DESIGN.md (Carnet de route) : pas d'ombre sur une carte posée, une ombre
   courte pour ce qui flotte, ni dégradé décoratif. La feuille de la maquette
   n'est pas retouchée : on la corrige ici, à la plus petite portée. */
:root .humantech {
  --creme: var(--color-af-fond);
  --sable: var(--color-af-surface);
  --terre: var(--color-af-encre);
  --gris: var(--color-af-atone);
  --bord: var(--color-af-bordure);
  --ombre: none;
  --ombre-haute: 0 4px 6px -1px rgb(42 30 22 / 0.1), 0 2px 4px -2px rgb(42 30 22 / 0.1);
}
/* Le ciel de la veillée : un aplat à la place du dégradé. */
:root .humantech .veillee::before {
  background: url('~/humantech/images/veillee.svg') 82% bottom / auto 108% no-repeat, #F6D199;
}
/* Les voiles dégradés de la maquette effaçaient le motif sous le texte. On
   range plutôt le motif en frise, à l'écart du texte, sur l'aplat de la
   couleur du savoir (déjà posé en `background-color` par la maquette). */
/* L'appel à transmettre et les tuiles des savoirs : frise en haut, le nom
   en bas sur l'aplat. */
:root .humantech .appel {
  background: url('~/humantech/images/motif-sagesse.svg') left top / 80px 60px repeat-x, var(--terracotta);
}
:root .humantech .tuile {
  background-image: var(--motif);
  background-repeat: repeat-x;
  background-position: left top;
  background-size: 80px 60px;
}
/* Haut d'une fiche, d'un savoir, de « Transmettre » : frise sur le bord droit. */
:root .humantech :is(.tete-page, .tete-savoir-court)::before { background: none; }
:root .humantech :is(.tete-page, .tete-savoir-court) {
  background-repeat: repeat-y;
  background-position: right top;
}
:root .humantech .transmettre {
  background: url('~/humantech/images/motif-traditions.svg') right top / 110px auto repeat-y, var(--terracotta);
}
/* L'emblème des deux familles : un aplat, sans relief. */
:root .humantech .embleme { background: var(--ton); box-shadow: none; }
/* « C'est quoi Humantech ? » : le texte sur un aplat terracotta, la veillée
   à côté (dessous sur téléphone), sans fondu entre les deux. */
:root .humantech .affiche {
  isolation: isolate;
  padding-right: 48%;
  background: var(--terracotta);
}
:root .humantech .affiche::before {
  content: "";
  position: absolute;
  inset: 0 0 0 54%;
  z-index: -1;
  background: url('~/humantech/images/veillee.svg') right 88% / auto 100% no-repeat, #F6D199;
}
@media (max-width: 700px) {
  :root .humantech .affiche { padding-right: 20px; background: var(--terracotta); }
  :root .humantech .affiche::before {
    inset: auto 0 0;
    height: 120px;
    background: url('~/humantech/images/veillee.svg') 88% bottom / auto 100% no-repeat, #F6D199;
  }
}
/* Rien ne monte ni ne grossit au survol (DESIGN.md : le mouvement suit une
   action) ; les cartes à filet foncent leur filet. */
:root .humantech :is(.tuile, .appel, .gestes > *, .outil):hover { transform: none; box-shadow: none; }
:root .humantech :is(.fiche, .portes > a, .actions-aide button, .liste-pays button):hover {
  transform: none;
  box-shadow: none;
  border-color: var(--terre);
}
:root .humantech .nom-famille:hover .embleme,
:root .humantech .liste-pays button:hover .silhouette { transform: none; }
</style>
