<script setup lang="ts">
// Codimoi, la mémoire de l'Afrique et de ses diasporas : maquette v110 de
// l'équipe design (`Bouillons/codimoi-a-envoyer.zip`), réécrite dans
// `app/codimoi/`. Une seule page Nuxt répond à toutes ses adresses : /codi-moi,
// /codi-moi/bibliotheque, /temps, /coffre, /jouer, /pagne. Seul
// `coffre/[id].vue`, le détail d'un coffre, garde sa page.
// La page relie ici le compte, le jeton et le gabarit ; le reste vit dans le
// composant, qui ne parle au serveur que par `app/codimoi/service.js`
// (`/api/codimoi`, migration 103).
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> { success: boolean, data: T | null }
interface Apercu { titre: string | null, texte: string | null, photos?: { url?: string }[] }

// La maquette lit le navigateur et garde un état de module : elle n'est chargée
// que côté client.
const Codimoi = defineAsyncComponent(() => import('~/codimoi/Codimoi.vue'))

const ECRANS: Record<string, string> = {
  bibliotheque: 'La bibliothèque des souvenirs',
  temps: 'Le voyage dans le temps',
  coffre: 'Le coffre de famille',
  jouer: 'Jouer',
  pagne: 'Ma page',
}
const ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i

// Une seule instance : le fil et les filtres restent quand on change d'écran.
definePageMeta({
  key: 'codimoi',
  layout: false,
  middleware: (to) => {
    const chemin = [to.params.chemin || []].flat().join('/')
    if (!chemin) return
    if (/^[0-9a-f-]{36}$/i.test(chemin)) return navigateTo(`/codi-moi?s=${chemin}`, { redirectCode: 301, replace: true })
    if (!['bibliotheque', 'temps', 'coffre', 'jouer', 'pagne'].includes(chemin)) return abortNavigation(createError({ statusCode: 404, statusMessage: 'Page introuvable' }))
  },
})

const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const { locale } = useI18n()
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const chemin = computed(() => [route.params.chemin || []].flat().join('/'))

const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return { id: u.id, prenom: u.prenom, nom: u.nom, photo: photo || '' }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

const aller = (adresse: string) => navigateTo(adresse)
const seConnecter = () => redirigerVersConnexion(route.fullPath)

// ── Titre et aperçu sur les réseaux ─────────────────────────────────────────
const DESCRIPTION = 'La mémoire de l’Afrique et de ses diasporas : photos anciennes, récits, proverbes et sons, racontés par ceux qui les ont vécus.'
const { data: apercu } = await useAsyncData('codimoi-apercu', async () => {
  const id = route.query.s
  if (!import.meta.server || typeof id !== 'string' || !ID.test(id)) return null
  // Au rendu, le serveur Nuxt joint l'API par son adresse interne ; sans compte,
  // il ne reçoit que les souvenirs publics.
  const interne = ((config as Record<string, unknown>).ssrApiBaseUrl as string) || apiBase
  try {
    const s = (await $fetch<ApiResponse<Apercu>>(`${interne}/api/codimoi/souvenirs/${id}`)).data
    if (!s) return null
    const texte = (s.texte || '').replace(/\s+/g, ' ').trim()
    return { titre: s.titre || texte.slice(0, 80) || 'Un souvenir', description: texte.slice(0, 200) || DESCRIPTION, image: s.photos?.[0]?.url || null }
  }
  catch { return null }
})
useApercuSocial(() => ({
  titre: apercu.value?.titre || 'Codimoi',
  description: apercu.value?.description || DESCRIPTION,
  image: apercu.value?.image ? (apercu.value.image.startsWith('/api') || apercu.value.image.startsWith('/uploads') ? apiBase + apercu.value.image : apercu.value.image) : null,
  type: 'article',
}))
useHead({
  title: () => {
    const ecran = ECRANS[chemin.value]
    return ecran ? `${ecran} | Codimoi | AfricanS` : apercu.value && route.query.s ? `${apercu.value.titre} | Codimoi | AfricanS` : 'Codimoi, la mémoire de l’Afrique | AfricanS'
  },
})
</script>

<template>
  <NuxtLayout name="africans-large">
    <ClientOnly>
      <Codimoi
        :api="apiBase"
        base="/codi-moi"
        :chemin="chemin"
        :requete="route.query"
        :langue="locale"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        @aller="aller"
        @connexion="seConnecter"
      />
      <template #fallback>
        <div class="mx-auto w-full max-w-[1360px] px-4 py-10">
          <h1 class="text-[32px]">Codimoi</h1>
          <p class="mt-2 max-w-[60ch] text-af-corps">{{ DESCRIPTION }}</p>
        </div>
      </template>
    </ClientOnly>
  </NuxtLayout>
</template>
