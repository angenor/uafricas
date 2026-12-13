<script setup lang="ts">
/**
 * En cuisine (feature 029, US3) : les plats jouables, chacun issu d'une
 * recette des fiches pays. Public ; un membre voit ce qu'il maîtrise.
 */
import { lireMarches, type PlatResumeAPI } from '~/composables/useCuisine'

definePageMeta({ layout: false })
useHead({ title: 'En cuisine | Activités | AfricanS' })
useSeoMeta({
  ogTitle: 'En cuisine : comprendre un plat africain en le préparant',
  ogDescription: 'Faites le marché, découvrez d\'où viennent les ingrédients, remettez la recette dans l\'ordre.',
})

const { lister, listerIngredients } = useCuisine()
const userStore = useUserStore()

const { data, status, refresh } = await useAsyncData('cuisine-plats', () => lister())
const { data: ingredients } = await useAsyncData('cuisine-ingredients', () => listerIngredients())
const marches = ref(new Set<string>())
onMounted(() => {
  marches.value = lireMarches()
  if (userStore.isAuthenticated) refresh()
})
watch(() => userStore.isAuthenticated, (connecte) => { if (connecte) refresh() })

const plats = computed<PlatResumeAPI[]>(() => data.value ?? [])
const maitrises = computed(() => plats.value.filter(p => p.maitrise).length)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'En cuisine' }]" />
    </template>

    <template #rail>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-mode">
        <h2 id="titre-mode" class="text-[18px]/[1.3] text-af-encre">Comment ça marche</h2>
        <ol class="flex flex-col gap-2.5 text-[14px]/[1.45] text-af-corps" role="list">
          <li><strong class="font-semibold text-af-encre">Au marché.</strong> Remplissez le panier, puis vérifiez : chaque ingrédient dit d'où il vient.</li>
          <li><strong class="font-semibold text-af-encre">Aux fourneaux.</strong> Suivez la recette étape par étape.</li>
          <li><strong class="font-semibold text-af-encre">À table.</strong> L'histoire du plat, sa photo, sa fiche.</li>
          <li><strong class="font-semibold text-af-encre">L'épreuve.</strong> Trois questions, rejouables ; seule la première bonne réponse rapporte.</li>
        </ol>
      </section>

      <section v-if="ingredients?.length" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-ingredients">
        <h2 id="titre-ingredients" class="text-[18px]/[1.3] text-af-encre">Les ingrédients</h2>
        <p class="text-[14px]/[1.45] text-af-corps">D'où ils viennent, où ils poussent, ce qu'ils apportent.</p>
        <ul class="grid grid-cols-3 gap-2" role="list">
          <li v-for="i in ingredients" :key="i.slug">
            <NuxtLink
              :to="`/activites/cuisine/ingredients/${i.slug}`"
              class="flex flex-col gap-1 text-[12px]/[1.25] text-af-corps hover:text-af-chocolat"
            >
              <img v-if="i.photo_url" :src="i.photo_url" alt="" class="aspect-square w-full rounded-sm object-cover" loading="lazy">
              {{ i.nom }}
            </NuxtLink>
          </li>
        </ul>
      </section>
    </template>

    <div class="flex flex-col gap-6">
      <header class="flex flex-col gap-2">
        <p class="text-[13px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">Gastronomie</p>
        <h1 class="text-[30px]/[1.1] text-balance text-af-encre sm:text-[36px]/[1.1]">En cuisine</h1>
        <p class="max-w-[62ch] text-[16px]/[1.5] text-af-corps">
          Le manioc et l'arachide du mafé sont venus des Amériques, le teff de l'injera est africain : chaque plat raconte des voyages.
        </p>
        <p v-if="userStore.isAuthenticated && plats.length" class="text-[14px] text-af-atone tabular-nums">
          {{ maitrises }} plat{{ maitrises > 1 ? 's' : '' }} maîtrisé{{ maitrises > 1 ? 's' : '' }} sur {{ plats.length }}
        </p>
      </header>

      <div v-if="status === 'pending' && !plats.length" class="grid gap-4 sm:grid-cols-2">
        <div v-for="n in 4" :key="n" class="h-64 animate-pulse rounded-lg bg-af-bordure/50" />
      </div>

      <p v-else-if="!plats.length" class="rounded-lg border border-dashed border-af-bordure p-6 text-center text-af-atone">
        La cuisine ouvre bientôt : les premiers plats sont en préparation.
      </p>

      <ul v-else class="grid gap-4 sm:grid-cols-2" role="list">
        <li v-for="p in plats" :key="p.slug">
          <NuxtLink
            :to="`/activites/cuisine/${p.slug}`"
            class="flex h-full flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface transition-colors duration-150 ease-out hover:border-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          >
            <img v-if="p.photo" :src="urlMedia(p.photo) ?? ''" alt="" class="aspect-[16/10] w-full object-cover" loading="lazy">
            <div class="flex flex-1 flex-col gap-2 p-4">
              <p class="flex items-center gap-2 text-[13px] font-semibold text-af-atone">
                <img :src="`/medias-jeu/drapeaux/${p.pays.iso}.svg`" alt="" class="h-3.5 w-5 rounded-sm border border-af-bordure object-cover">
                {{ p.pays.nom }}
              </p>
              <h2 class="text-[22px]/[1.2] text-af-encre">{{ p.titre }}</h2>
              <p class="text-[15px]/[1.45] text-af-corps">{{ p.accroche }}</p>
              <p class="mt-auto flex items-center gap-3 pt-1 text-[13px] text-af-atone">
                <span v-if="p.epreuves_jouables">{{ p.epreuves_jouables }} questions</span>
                <span
                  v-if="p.maitrise"
                  class="ml-auto inline-flex -rotate-6 items-center gap-1.5 rounded-sm border-2 border-af-tampon px-2 py-0.5 text-[12px] font-bold tracking-[0.08em] text-af-tampon uppercase"
                >
                  <font-awesome-icon icon="fa-solid fa-check" /> Maîtrisé
                </span>
                <span v-else-if="marches.has(p.slug)" class="ml-auto text-af-corps">Marché fait</span>
              </p>
            </div>
          </NuxtLink>
        </li>
      </ul>
    </div>
  </NuxtLayout>
</template>
