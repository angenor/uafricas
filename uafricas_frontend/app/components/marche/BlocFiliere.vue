<script setup lang="ts">
/** « Cette filière, aujourd'hui », sur une fiche de Librafrica dont le titre nomme un produit. */
import { comprendre } from '~/marche/comprendre'

const props = defineProps<{ titre: string }>()
const { x, atlas, charger, nomFiliere, nom, montant } = useMarche()
onMounted(charger)
const f = computed(() => (atlas.value ? comprendre(props.titre, atlas.value.filieres).f : ''))
const acheteurs = computed(() => (f.value && atlas.value ? atlas.value.acheteurs(f.value).slice(0, 3) : []))
</script>

<template>
  <section v-if="acheteurs.length" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-[22px] md:px-[26px]">
    <h2 class="text-[25px]">{{ x('partout.filiere') }}</h2>
    <p class="mt-1 text-af-atone">{{ x('partout.filiere_t', { produit: nomFiliere(f) }) }}</p>
    <ul class="mt-3 divide-y divide-af-bordure"><li v-for="{ c, x: [, v] } in acheteurs" :key="c" class="flex min-h-11 items-center justify-between gap-3"><span>{{ nom(c) }}</span><b>{{ montant(v) }}</b></li></ul>
    <NuxtLink :to="`/marche-africain/filieres/${f}`" class="mt-3 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ x('partout.voir_filiere') }}</NuxtLink>
  </section>
</template>
