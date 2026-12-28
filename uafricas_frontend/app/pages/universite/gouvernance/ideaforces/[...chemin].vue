<script setup lang="ts">
// Ideaforces et l'Observatoire de l'intégration africaine : maquette de
// l'équipe design (`Bouillons/ideaforces-v3`), installée par
// `scripts/ideaforces-integrer.mjs` dans `app/ideaforces/`. Une seule page Nuxt
// répond à toutes ses adresses : …/ideaforces, …/themes/sante, …/idee/{id},
// …/observatoire/indices…
// La page relie ici le compte, le jeton et le gabarit ; le reste vit dans le
// composant, qui ne parle au serveur que par `app/ideaforces/services.js`
// (`/api/ideaforces`, migration 100). En français seulement.
import Ideaforces from '~/ideaforces/Ideaforces.vue'
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> { success: boolean, data: T | null }

const BASE = '/universite/gouvernance/ideaforces'

// Une seule instance : filtres et brouillon restent quand on change de page
// dans Ideaforces.
definePageMeta({ key: 'ideaforces', layout: false })

const route = useRoute()
const userStore = useUserStore()
const { refreshAccessToken, redirigerVersConnexion } = useAuth()
const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

// Les anciens partages portent `?pub={id}` : ils mènent à la page de l'idée.
const ancien = route.query.pub
if (typeof ancien === 'string' && /^[0-9a-f-]{36}$/i.test(ancien)) {
  await navigateTo(`${BASE}/idee/${ancien}`, { redirectCode: 301, replace: true })
}

const chemin = computed(() => [route.params.chemin || []].flat().join('/'))

/** `null`, ou `{ prenom, nom, photoUrl, admin }`. */
const utilisateur = computed(() => {
  const u = userStore.user
  if (!userStore.isAuthenticated || !u) return null
  const photo = u.photo_url?.startsWith('/uploads/') ? apiBase + u.photo_url : u.photo_url
  return { prenom: u.prenom, nom: u.nom, photoUrl: photo || '', admin: userStore.peut('gouvernance', 'modifier') }
})
const jeton = computed(() => userStore.accessToken || '')

/** Renouvelle le jeton d'accès (15 minutes) ; rend le nouveau, ou une chaîne vide. */
async function rafraichir(): Promise<string> {
  return (await refreshAccessToken()) ? userStore.accessToken || '' : ''
}

const aller = (adresse: string) => navigateTo(adresse)
const seConnecter = () => redirigerVersConnexion(route.fullPath)

// ── Titre et aperçu sur les réseaux ─────────────────────────────────────────
const DESCRIPTION = 'Qu’est-ce qui freine l’Afrique ? Proposez votre solution.'
const idIdee = computed(() => /^idee\/([0-9a-f-]{36})$/i.exec(chemin.value)?.[1] ?? null)
// Sans `await` : le serveur attend quand même la donnée avant d'écrire la page
// (useAsyncData s'inscrit au préchargement), et la page ne suspend pas son setup.
// Un setup suspendu, avec Vue 3.5.26, laissait un contexte global accroché et
// remplissait la mémoire du serveur (panne du 27 décembre 2026).
const { data: apercu } = useAsyncData('ideaforces-apercu', async () => {
  if (!import.meta.server || !idIdee.value) return null
  // Au rendu, le serveur Nuxt joint l’API par son adresse interne.
  const interne = ((config as Record<string, unknown>).ssrApiBaseUrl as string) || apiBase
  try {
    const r = await $fetch<ApiResponse<{ titre: string, description: string, image: string | null }>>(`${interne}/api/ideaforces/idees/${idIdee.value}/apercu`)
    return r.data ?? null
  }
  catch { return null }
})
const titre = ref('')
useApercuSocial(() => apercu.value
  ? { titre: apercu.value.titre, description: apercu.value.description, image: apercu.value.image && apiBase + apercu.value.image, type: 'article' }
  : { titre: 'Ideaforces', description: DESCRIPTION })
useHead({ title: () => titre.value || (apercu.value ? `${apercu.value.titre} | Ideaforces | AfricanS` : 'Ideaforces | AfricanS') })

// ── Récompense gagnée, à confirmer ──────────────────────────────────────────
// La maquette ne dit pas où le gagnant confirme : un bandeau au-dessus de la page.
const recompenses = ref<{ id: string, lot: string, sponsor: string }[]>([])
const envoi = ref(false)
const erreur = ref('')
const appeler = <T>(adresse: string, options: Record<string, unknown> = {}) =>
  $fetch<ApiResponse<T>>(`${apiBase}/api/ideaforces${adresse}`, { ...options, headers: { Authorization: `Bearer ${userStore.accessToken}` } })
async function chargerRecompenses() {
  if (!userStore.accessToken) { recompenses.value = []; return }
  try { recompenses.value = (await appeler<typeof recompenses.value>('/recompenses/moi')).data ?? [] }
  catch { /* Le bandeau attendra la prochaine visite. */ }
}
onMounted(() => watch(() => userStore.isAuthenticated, chargerRecompenses, { immediate: true }))
async function confirmer(id: string) {
  envoi.value = true
  erreur.value = ''
  try {
    await appeler(`/sponsors/${id}/recu`, { method: 'POST', body: {} })
    recompenses.value = recompenses.value.filter(r => r.id !== id)
  }
  catch { erreur.value = 'La confirmation n’est pas partie. Réessayez.' }
  finally { envoi.value = false }
}
</script>

<template>
  <NuxtLayout name="africans-large">
    <section v-for="r in recompenses" :key="r.id" aria-label="Votre récompense" class="mx-4 my-4 max-w-[1320px] flex flex-wrap items-center gap-x-6 gap-y-3 rounded-lg border border-af-bordure bg-af-surface p-4 xl:mx-auto">
      <p class="min-w-0 flex-1 basis-64 text-af-corps">
        Vous avez gagné <strong class="text-af-encre">{{ r.lot }}</strong>, offert par {{ r.sponsor }}. L’avez-vous reçu ?
        <span v-if="erreur" role="alert" class="block text-af-faux">{{ erreur }}</span>
      </p>
      <button type="button" class="min-h-11 rounded bg-af-chocolat px-5 font-semibold text-af-surface disabled:opacity-50" :disabled="envoi" @click="confirmer(r.id)">
        Oui, je l’ai reçu
      </button>
    </section>
    <!-- La page lit l'écran, le micro et la mémoire du navigateur : elle s'affiche côté client. -->
    <ClientOnly>
      <Ideaforces
        mode="api"
        :api="`${apiBase}/api`"
        :utilisateur="utilisateur"
        :jeton="jeton"
        :rafraichir="rafraichir"
        :ouvrir-formulaire="route.query.proposer === '1'"
        :base="BASE"
        :chemin="chemin"
        @naviguer="aller"
        @connexion="seConnecter"
        @titre="(t: string) => { titre = t }"
      />
    </ClientOnly>
  </NuxtLayout>
</template>

<style>
/* La maquette déclare ses couleurs sous `.ideaforces` (`app/ideaforces/style.css`).
   Celles qui ont un jeton `af-*` y sont reliées ; les couleurs propres aux
   trente thèmes restent celles de la maquette. DESIGN.md (Carnet de route) :
   aucune ombre ne naît au survol, le filet fonce. */
:root .ideaforces {
  --creme: var(--color-af-fond);
  --brun: var(--color-af-chocolat);
  --terre: var(--color-af-encre);
  --gris: var(--color-af-atone);
  --bord: var(--color-af-bordure);
  --vert: var(--color-af-vert);
}
/* Le site ôte le soulignement des liens ; la maquette compte dessus. */
.ideaforces :where(a) { text-decoration-line: underline; }
:root .ideaforces :is(.idee, .grille-outils a, .cadeau, .resultats article, .onglets button, .jeux article, .notes article, .grille-etudes article):hover {
  box-shadow: none;
  border-color: var(--terre);
}
:root .ideaforces :is(.une button, .contribuer > *):hover { box-shadow: none; }
:root .ideaforces .onglets [aria-pressed=true]:hover { box-shadow: inset 0 -5px 0 var(--ocre); border-color: #2B2D6E; }
/* « Proposez votre solution. » sort du cadre sur un petit téléphone. */
@media (max-width: 400px) {
  :root .ideaforces .question h1 { font-size: 23px; }
}
/* Un long mot (« subventionnés ») se coupe au lieu de sortir de sa carte. */
:root .ideaforces .cartes-etincelle strong { hyphens: auto; overflow-wrap: anywhere; }
</style>
