<script setup lang="ts">
/**
 * L'atelier des Découvertes (feature 028, US1 et US3) : les objets sur une
 * frise, du plus ancien au plus récent, filtrables par domaine. Public ; un
 * membre connecté voit en plus ce qu'il a compris.
 */
import {
  LIBELLES_DOMAINE,
  lireParcourues,
  type DecouverteResumeAPI,
  type DomaineDecouverte,
} from '~/composables/useAtelierDecouvertes'

definePageMeta({ layout: false })
useHead({ title: 'Les Découvertes | Activités | AfricanS' })
useSeoMeta({
  ogTitle: 'Les Découvertes : l\'atelier des inventeurs africains',
  ogDescription: 'Compter, fondre l\'acier, bâtir, soigner, dater le passé : dix découvertes africaines expliquées pas à pas, puis une épreuve.',
})

const { lister } = useAtelierDecouvertes()
const userStore = useUserStore()

const { data, status, refresh } = await useAsyncData('decouvertes-atelier', () => lister())
// Relue une fois la session restaurée : « comprise » dépend du membre.
onMounted(() => {
  parcourues.value = lireParcourues()
  if (userStore.isAuthenticated) refresh()
})
watch(() => userStore.isAuthenticated, (connecte) => { if (connecte) refresh() })

const parcourues = ref(new Set<string>())
const domaine = ref<DomaineDecouverte | null>(null)

const decouvertes = computed<DecouverteResumeAPI[]>(() => data.value ?? [])
const domainesPresents = computed(() =>
  [...new Set(decouvertes.value.map(d => d.domaine))] as DomaineDecouverte[])
const visibles = computed(() =>
  decouvertes.value.filter(d => domaine.value == null || d.domaine === domaine.value))
const comprises = computed(() => decouvertes.value.filter(d => d.comprise).length)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Les Découvertes' }]" />
    </template>

    <template #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-mode">
        <h2 id="titre-mode" class="text-[18px]/[1.3] text-af-encre">Comment ça marche</h2>
        <ol class="flex flex-col gap-2.5 text-[14px]/[1.45] text-af-corps" role="list">
          <li><strong class="font-semibold text-af-encre">Prenez un objet.</strong> Chaque découverte attend sur l'établi.</li>
          <li><strong class="font-semibold text-af-encre">Faites-le marcher.</strong> Avancez le schéma étape par étape.</li>
          <li><strong class="font-semibold text-af-encre">Rencontrez son auteur.</strong> Qui, où, quand : à la fin seulement.</li>
          <li><strong class="font-semibold text-af-encre">Passez l'épreuve.</strong> Trois questions, rejouables ; seule la première bonne réponse rapporte.</li>
        </ol>
      </section>
      <section class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4 text-[13px]/[1.45] text-af-atone">
        Chaque découverte cite ses sources. Quand les historiens ne sont pas d'accord, le texte le dit.
      </section>
    </template>

    <div class="flex flex-col gap-6">
      <header class="flex flex-col gap-2">
        <p class="text-[13px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">L'atelier des inventeurs</p>
        <h1 class="text-[30px]/[1.1] text-balance text-af-encre sm:text-[36px]/[1.1]">Les Découvertes</h1>
        <p class="max-w-[62ch] text-[16px]/[1.5] text-af-corps">
          Compter, fondre l'acier, bâtir, soigner, dater le passé : ce que l'Afrique a inventé, calculé et transmis, expliqué pas à pas.
        </p>
        <p v-if="userStore.isAuthenticated && decouvertes.length" class="text-[14px] text-af-atone tabular-nums">
          {{ comprises }} découverte{{ comprises > 1 ? 's' : '' }} comprise{{ comprises > 1 ? 's' : '' }} sur {{ decouvertes.length }}
        </p>
      </header>

      <!-- Filtre par domaine -->
      <div v-if="domainesPresents.length > 1" class="flex flex-wrap gap-2" role="group" aria-label="Filtrer par domaine">
        <button
          type="button"
          class="rounded border px-3 py-1.5 text-[14px] transition-colors duration-150 ease-out"
          :class="domaine == null ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure text-af-corps hover:border-af-encre'"
          :aria-pressed="domaine == null"
          @click="domaine = null"
        >
          Tout
        </button>
        <button
          v-for="d in domainesPresents"
          :key="d"
          type="button"
          class="rounded border px-3 py-1.5 text-[14px] transition-colors duration-150 ease-out"
          :class="domaine === d ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure text-af-corps hover:border-af-encre'"
          :aria-pressed="domaine === d"
          @click="domaine = d"
        >
          {{ LIBELLES_DOMAINE[d] }}
        </button>
      </div>

      <div v-if="status === 'pending' && !decouvertes.length" class="grid gap-4 sm:grid-cols-2">
        <div v-for="n in 4" :key="n" class="h-64 animate-pulse rounded-lg bg-af-bordure/50" />
      </div>

      <p v-else-if="!decouvertes.length" class="rounded-lg border border-dashed border-af-bordure p-6 text-center text-af-atone">
        L'atelier ouvre bientôt : les premières découvertes sont en préparation.
      </p>

      <!-- La frise : une ligne d'encre, une époque par objet. -->
      <ol v-else class="relative flex flex-col gap-5 border-l-2 border-af-encre/20 pl-5 sm:pl-7" role="list">
        <li v-for="d in visibles" :key="d.slug" class="relative">
          <span class="absolute top-6 -left-[27px] size-3 rounded-full border-2 border-af-encre bg-af-fond sm:-left-[35px]" aria-hidden="true" />
          <p class="mb-1.5 text-[13px] font-semibold text-af-atone tabular-nums">{{ d.epoque }}</p>
          <NuxtLink
            :to="`/activites/decouvertes/${d.slug}`"
            class="group grid gap-4 rounded-lg border border-af-bordure bg-af-surface p-4 transition-colors duration-150 ease-out hover:border-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat sm:grid-cols-[minmax(0,220px)_1fr]"
          >
            <JeuDecouverteSchemaEtapes :src="d.schema_url" :description="d.schema_alt" apercu />
            <div class="flex min-w-0 flex-col gap-2">
              <span class="text-[12px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">{{ LIBELLES_DOMAINE[d.domaine] }}</span>
              <h2 class="text-[22px]/[1.2] text-af-encre">{{ d.titre }}</h2>
              <p class="text-[15px]/[1.45] text-af-corps">{{ d.objet }}</p>
              <p class="mt-auto flex flex-wrap items-center gap-3 text-[13px] text-af-atone">
                <span>{{ d.nb_etapes }} étapes</span>
                <span v-if="d.epreuves_jouables">· {{ d.epreuves_jouables }} questions</span>
                <span
                  v-if="d.comprise"
                  class="ml-auto inline-flex -rotate-6 items-center gap-1.5 rounded-sm border-2 border-af-tampon px-2 py-0.5 text-[12px] font-bold tracking-[0.08em] text-af-tampon uppercase"
                >
                  <font-awesome-icon icon="fa-solid fa-check" /> Comprise
                </span>
                <span v-else-if="parcourues.has(d.slug)" class="ml-auto text-af-corps">Parcourue</span>
              </p>
            </div>
          </NuxtLink>
        </li>
      </ol>
    </div>
  </NuxtLayout>
</template>
