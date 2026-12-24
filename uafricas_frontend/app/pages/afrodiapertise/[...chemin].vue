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
/* Filtre des pays (raccord 6 de `scripts/afrodiapertise-integrer.mjs`) : même
   bouton que celui des domaines ; panneau sur toute la largeur de la barre de
   filtres, pays rangés par région, drapeau, nombre de résultats. */
.diapertise .choix-pays { position: static; }
.diapertise .choix-pays summary { justify-content: flex-start; gap: 10px; padding: 4px 14px; border: 1px solid var(--color-af-bordure); border-radius: 8px; background: var(--color-af-surface); cursor: pointer; font-weight: 400; }
.diapertise .choix-pays summary span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.diapertise .choix-pays summary::after { content: ""; flex: none; width: 8px; height: 8px; margin: -4px 4px 0 auto; border: solid var(--brun); border-width: 0 2px 2px 0; transform: rotate(45deg); transition: transform 150ms ease-out; }
.diapertise .choix-pays[open] summary::after { margin-top: 4px; transform: rotate(-135deg); }
.diapertise .choix-pays .drapeau { flex: none; width: 26px; height: 18px; border-radius: 2px; object-fit: cover; box-shadow: 0 0 0 1px rgb(0 0 0 / .12); }
.diapertise .panneau-pays { position: absolute; z-index: 7; top: calc(100% + 8px); left: 0; right: 0; display: flex; flex-direction: column; max-height: min(62vh, 540px); border-radius: 8px; background: var(--color-af-surface); box-shadow: 0 12px 32px -12px rgb(60 30 10 / .35), 0 0 0 1px var(--bord); overflow: hidden; }
.diapertise .tete-pays { display: flex; gap: 8px; align-items: center; padding: 12px 14px; border-bottom: 1px solid var(--bord); }
.diapertise .cherche-pays { display: flex; flex: 1; align-items: center; gap: 8px; min-height: 42px; padding: 0 12px; border: 1px solid var(--bord); border-radius: 8px; background: var(--fond); color: var(--brun); }
.diapertise .cherche-pays input { flex: 1; min-width: 0; min-height: 40px; padding: 0; border: 0; box-shadow: none; background: none; color: var(--terre); font-size: 15px; outline: none; }
.diapertise .tous-pays { display: flex; align-items: center; gap: 8px; min-height: 42px; padding: 0 14px; border: 1px solid var(--terre); border-radius: 8px; background: none; color: var(--terre); font-weight: 600; white-space: nowrap; }
.diapertise .tous-pays[aria-pressed=true] { border-color: var(--brun); background: var(--brun); color: var(--color-af-surface); }
.diapertise .regions-pays { overflow-y: auto; padding: 6px 14px 14px; overscroll-behavior: contain; }
.diapertise .regions-pays h3 { position: sticky; top: -6px; z-index: 1; margin: 0; padding: 10px 0 6px; background: var(--color-af-surface); color: var(--brun); font-size: 15px; }
.diapertise .liste-pays { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 2px 8px; }
.diapertise .liste-pays button { display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 4px 10px 4px 6px; border: 0; border-radius: 4px; background: none; color: var(--terre); font-size: 15px; font-weight: 600; text-align: start; transition: background-color 150ms ease-out; }
.diapertise .liste-pays button:hover { background: var(--fond); }
.diapertise .liste-pays button[aria-pressed=true] { background: var(--brun); color: var(--color-af-surface); }
.diapertise .liste-pays button span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.diapertise .liste-pays small { margin-inline-start: auto; padding: 0 7px; border-radius: 999px; background: var(--fond); color: var(--brun); font-size: 13px; font-weight: 700; font-variant-numeric: tabular-nums; }
.diapertise .liste-pays button[aria-pressed=true] small { background: var(--color-af-surface); }
.diapertise .liste-pays .rien { color: var(--gris); font-weight: 400; }
.diapertise .liste-pays .rien .drapeau { opacity: .6; }
.diapertise .aucun-pays { margin: 0; padding: 18px 4px; color: var(--gris); }
@media (max-width: 600px) {
  .diapertise .tete-pays { flex-wrap: wrap; padding: 10px; }
  .diapertise .cherche-pays { flex-basis: 100%; }
  .diapertise .tous-pays { flex: 1; justify-content: center; }
  .diapertise .regions-pays { padding-inline: 10px; }
  .diapertise .liste-pays { grid-template-columns: 1fr 1fr; gap: 0 4px; }
  .diapertise .liste-pays button { gap: 7px; padding-inline: 4px; font-size: 14px; }
}

/* Sur ordinateur, la maquette cale la page sur la hauteur de l'écran : au-delà
   de 1 200 px (moniteur vertical), la page garde cette hauteur. */
@media (min-width: 1024px) and (min-height: 1300px) {
  :root .diapertise { height: 1200px; }
}
</style>
