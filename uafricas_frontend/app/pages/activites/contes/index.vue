<script setup lang="ts">
/**
 * Les Contes du terroir (feature 027, US2) : une carte d'Afrique colorée par
 * pays qui ont un conte, et la liste filtrable par région, pays et langue.
 * Page publique : un visiteur écoute tout en veillée, et ne se connecte que
 * pour jouer.
 */
import type { ListeContesAPI } from '~/composables/useContes'
import { LIBELLES_REGION, urlConte } from '~/composables/useContes'

definePageMeta({ layout: false })
useHead({ title: 'Contes du terroir | Activités | AfricanS' })
useSeoMeta({
  ogTitle: 'Contes du terroir, la veillée du griot',
  ogDescription: 'Des contes des peuples d\'Afrique, mis en scène et racontés à la veillée, avec leur source : qui les dit, dans quelle langue, et pourquoi.',
})

const { lister } = useContes()
const userStore = useUserStore()
const route = useRoute()
const router = useRouter()

const REGIONS = [
  { code: 'ouest', libelle: 'Ouest' },
  { code: 'centre', libelle: 'Centre' },
  { code: 'est', libelle: 'Est' },
  { code: 'australe', libelle: 'Australe' },
  { code: 'nord', libelle: 'Nord' },
]
const MODE_EMPLOI = [
  { titre: 'Écoutez la veillée', texte: 'Le griot raconte le conte, scène par scène. Sans compte, on écoute tout.' },
  { titre: 'Pariez sur la suite', texte: 'À votre avis, que va faire le lièvre ? Le conte, lui, ne change jamais.' },
  { titre: 'Cherchez dans la scène', texte: 'Des détails se cachent dans le décor : le griot vous les indique.' },
  { titre: 'Répondez au griot', texte: 'Quelques questions à la fin, et le conte entre dans votre carnet.' },
]

const filtre = (cle: string) => computed<string | null>({
  get: () => (typeof route.query[cle] === 'string' ? route.query[cle] as string : null),
  set: (v) => { router.replace({ query: { ...route.query, [cle]: v ?? undefined } }) },
})
const pays = filtre('pays')
const region = filtre('region')
const langue = filtre('langue')

const { data, status, refresh } = await useAsyncData('contes-liste', () => lister())
// Relue une fois la session restaurée : les étoiles du membre n'existent pas
// côté serveur (le jeton ne vit que dans le navigateur).
onMounted(() => {
  watch(() => userStore.accessToken, (jeton) => { if (jeton) refresh() }, { immediate: true })
})

const liste = computed<ListeContesAPI>(() => data.value ?? { par_pays: {}, langues: [], contes: [] })
const comptes = computed(() =>
  Object.fromEntries(Object.entries(liste.value.par_pays).map(([iso, n]) => [iso.toLowerCase(), n])),
)
const visibles = computed(() =>
  liste.value.contes
    .filter(c => !pays.value || c.pays.some(p => p.iso.toLowerCase() === pays.value))
    .filter(c => !region.value || c.region === region.value)
    .filter(c => !langue.value || c.langue === langue.value),
)
const nomPays = (iso: string) =>
  liste.value.contes.flatMap(c => c.pays).find(p => p.iso.toLowerCase() === iso)?.nom ?? iso.toUpperCase()

const choisirPays = (iso: string) => {
  router.replace({ query: { ...route.query, pays: pays.value === iso ? undefined : iso, region: undefined } })
}
const choisirRegion = (code: string | null) => {
  router.replace({ query: { ...route.query, region: region.value === code ? undefined : code ?? undefined, pays: undefined } })
}
// La carte éclaircit la couleur au survol : elle veut un hexadécimal.
const couleurPays = (n: number) => (n > 0 ? '#A74916' : '#e5e7eb')
const lus = computed(() => liste.value.contes.filter(c => c.mes_etoiles != null).length)
const { redirigerVersConnexion } = useAuth()
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Contes du terroir' }]" />
    </template>

    <template #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-carnet-contes">
        <h2 id="titre-carnet-contes" class="flex items-center gap-2 text-[15px]/[1.4] text-af-encre">
          <font-awesome-icon icon="fa-solid fa-book-open" class="text-af-chocolat" />
          Mon carnet de contes
        </h2>
        <template v-if="userStore.isAuthenticated">
          <p class="text-[14px]/[1.5] text-af-corps tabular-nums">
            <template v-if="lus">{{ lus }} conte{{ lus > 1 ? 's' : '' }} sur {{ liste.contes.length }} écouté{{ lus > 1 ? 's' : '' }} jusqu'au bout.</template>
            <template v-else>Terminez un conte pour l'inscrire dans votre carnet.</template>
          </p>
        </template>
        <template v-else>
          <p class="text-[13px]/[1.5] text-af-corps">La veillée s'écoute sans compte. Connectez-vous pour jouer et tenir votre carnet.</p>
          <AfricansBouton variante="secondaire" @click="redirigerVersConnexion">Se connecter</AfricansBouton>
        </template>
      </section>

      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-mode-emploi-contes">
        <h2 id="titre-mode-emploi-contes" class="text-[15px]/[1.4] text-af-encre">Comment ça marche</h2>
        <ol class="flex flex-col gap-3">
          <li v-for="(etape, i) in MODE_EMPLOI" :key="etape.titre" class="flex gap-3">
            <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-[13px] font-semibold text-af-chocolat tabular-nums">{{ i + 1 }}</span>
            <span class="flex flex-col">
              <span class="text-[14px] font-semibold text-af-encre">{{ etape.titre }}</span>
              <span class="text-[13px]/[1.45] text-af-corps">{{ etape.texte }}</span>
            </span>
          </li>
        </ol>
      </section>
    </template>

    <div class="flex flex-col gap-8 pb-16">
      <section class="grid items-center gap-6 md:grid-cols-[minmax(0,1fr)_280px]">
        <header class="flex flex-col gap-3">
          <p class="text-[12px] font-semibold tracking-[0.12em] text-af-chocolat uppercase">Activités · La veillée du griot</p>
          <h1 class="text-[30px]/[1.1] text-balance text-af-encre sm:text-[36px]/[1.1]">Contes du terroir</h1>
          <p class="max-w-xl text-[16px]/[1.55] text-af-corps">
            Les contes des peuples d'Afrique, racontés comme à la veillée. Chacun porte sa source : le peuple qui le dit, sa langue, celui qui l'a raconté, et pourquoi on le raconte.
          </p>
          <p class="flex flex-wrap gap-x-5 gap-y-1 text-[14px] text-af-atone tabular-nums">
            <span><font-awesome-icon icon="fa-solid fa-book-open" class="mr-1.5 text-af-chocolat" />{{ liste.contes.length }} conte{{ liste.contes.length > 1 ? 's' : '' }}</span>
            <span><font-awesome-icon icon="fa-solid fa-earth-africa" class="mr-1.5 text-af-chocolat" />{{ Object.keys(comptes).length }} pays</span>
            <span v-if="liste.langues.length"><font-awesome-icon icon="fa-solid fa-language" class="mr-1.5 text-af-chocolat" />{{ liste.langues.length }} langue{{ liste.langues.length > 1 ? 's' : '' }}</span>
          </p>
        </header>
        <div class="rounded-lg border border-af-bordure bg-af-surface p-3">
          <ClientOnly>
            <CommonCarteAfriqueValeurs
              :comptes="comptes"
              :selected-iso="pays"
              :couleur="couleurPays"
              :libelle-bulle="(n: number) => `${n} conte${n > 1 ? 's' : ''} · toucher pour filtrer`"
              bulle-vide="Pas encore de conte"
              @select="choisirPays"
            />
          </ClientOnly>
          <p class="mt-1 text-center text-[12px] text-af-atone">Touchez un pays coloré pour filtrer.</p>
        </div>
      </section>

      <section class="flex flex-col gap-5">
        <div class="flex flex-wrap items-center gap-2">
          <div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filtrer par région">
            <button
              type="button"
              class="rounded-full border px-4 py-1.5 text-[13px] font-semibold transition-colors duration-150 ease-out"
              :class="!region && !pays ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
              :aria-pressed="!region && !pays"
              @click="choisirRegion(null)"
            >
              Toute l'Afrique
            </button>
            <button
              v-for="r in REGIONS"
              :key="r.code"
              type="button"
              class="rounded-full border px-4 py-1.5 text-[13px] font-semibold transition-colors duration-150 ease-out"
              :class="region === r.code ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
              :aria-pressed="region === r.code"
              :title="LIBELLES_REGION[r.code]"
              @click="choisirRegion(r.code)"
            >
              {{ r.libelle }}
            </button>
          </div>
          <label v-if="liste.langues.length > 1" class="ml-auto inline-flex items-center gap-2 text-[13px] text-af-corps">
            Langue
            <select
              class="rounded border border-af-bordure bg-af-surface px-2 py-1.5 text-[13px] text-af-encre"
              :value="langue ?? ''"
              @change="langue = ($event.target as HTMLSelectElement).value || null"
            >
              <option value="">Toutes</option>
              <option v-for="l in liste.langues" :key="l" :value="l">{{ l }}</option>
            </select>
          </label>
          <button
            v-if="pays"
            type="button"
            class="inline-flex items-center gap-2 rounded-full border border-af-chocolat bg-af-chocolat/10 px-4 py-1.5 text-[13px] font-semibold text-af-chocolat"
            @click="choisirPays(pays)"
          >
            {{ nomPays(pays) }}
            <font-awesome-icon icon="fa-solid fa-xmark" aria-label="Retirer le filtre" />
          </button>
        </div>

        <div v-if="status === 'pending' && !data" class="grid gap-5 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
        </div>

        <JeuEtatVide
          v-else-if="visibles.length === 0"
          :titre="liste.contes.length === 0 ? 'Les premiers contes sont en relecture.' : 'Aucun conte pour ce choix.'"
          :texte="liste.contes.length === 0 ? 'Chaque conte est relu par une personne de sa tradition avant d\'être raconté ici.' : 'Essayez une autre région ou une autre langue.'"
          humeur="accueil"
        />

        <ul v-else class="grid gap-5 sm:grid-cols-2">
          <li v-for="c in visibles" :key="c.id">
            <NuxtLink
              :to="`/activites/contes/${c.slug}`"
              class="group flex h-full flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface transition-colors duration-150 ease-out hover:border-af-chocolat"
            >
              <div class="relative aspect-[3/2] overflow-hidden bg-af-encre">
                <img v-if="c.vignette_url" :src="urlConte(c.vignette_url) ?? ''" alt="" class="size-full object-cover" loading="lazy">
                <span
                  v-if="c.mes_etoiles != null"
                  class="absolute top-3 right-3 inline-flex items-center gap-0.5 rounded-full bg-black/60 px-2.5 py-1 text-[12px] text-white"
                  :aria-label="`${c.mes_etoiles} étoile${c.mes_etoiles > 1 ? 's' : ''} obtenue${c.mes_etoiles > 1 ? 's' : ''}`"
                >
                  <font-awesome-icon v-for="k in 3" :key="k" icon="fa-solid fa-star" :class="k <= c.mes_etoiles ? '' : 'opacity-30'" />
                </span>
              </div>
              <div class="flex flex-1 flex-col gap-2 p-4">
                <span class="text-[12px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">
                  {{ [c.peuple, c.pays.map(p => p.nom).join(', ')].filter(Boolean).join(' · ') }}
                </span>
                <span class="text-[18px]/[1.25] text-balance text-af-encre">{{ c.titre }}</span>
                <span v-if="c.accroche" class="line-clamp-2 text-[14px]/[1.45] text-af-corps">{{ c.accroche }}</span>
                <span class="mt-auto flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-af-bordure pt-3 text-[13px] text-af-atone">
                  <span><font-awesome-icon icon="fa-solid fa-book-open" class="mr-1" />{{ c.nombre_scenes }} scènes</span>
                  <span><font-awesome-icon icon="fa-solid fa-hourglass-half" class="mr-1" />{{ c.duree_minutes }} min</span>
                  <span v-if="c.langue"><font-awesome-icon icon="fa-solid fa-language" class="mr-1" />{{ c.langue }}</span>
                  <span class="ml-auto font-semibold text-af-chocolat group-hover:underline">{{ c.mes_etoiles != null ? 'Relire' : 'Écouter' }}</span>
                </span>
              </div>
            </NuxtLink>
          </li>
        </ul>
      </section>
    </div>
  </NuxtLayout>
</template>
