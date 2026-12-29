<script setup lang="ts">
/** « Commercer avec ce pays », au pied de sa fiche Afripulse. */
import { estPays } from '~/marche/calculs'

const props = defineProps<{ pays: string }>()
const { x, atlas, charger, nomFiliere, montant, le, nb } = useMarche()
onMounted(charger)
const connu = computed(() => estPays(props.pays))
const ventes = computed(() => (atlas.value?.ventes[props.pays] ?? []).slice(0, 4))
const achats = computed(() => (atlas.value?.achats[props.pays] ?? []).slice(0, 4))
</script>

<template>
  <section v-if="connu && atlas" class="mx-auto w-full max-w-[1160px] px-4 py-10 md:px-6">
    <h2 class="font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-encre">{{ x('partout.commercer', { pays: le(pays) }) }}</h2>
    <div class="mt-5 grid gap-8 md:grid-cols-2">
      <div v-if="ventes.length">
        <h3 class="font-semibold text-af-encre">{{ x('pays.ce_quil_vend', {}, nb(pays)) }}</h3>
        <ul class="mt-2 divide-y divide-af-bordure"><li v-for="f in ventes" :key="f"><NuxtLink :to="`/marche-africain/filieres/${f}`" class="flex min-h-11 items-center text-af-chocolat hover:underline">{{ nomFiliere(f) }}</NuxtLink></li></ul>
      </div>
      <div v-if="achats.length">
        <h3 class="font-semibold text-af-encre">{{ x('pays.ce_quil_achete', {}, nb(pays)) }}</h3>
        <ul class="mt-2 divide-y divide-af-bordure"><li v-for="[f, v] in achats" :key="f" class="flex min-h-11 items-center justify-between gap-3"><NuxtLink :to="`/marche-africain/filieres/${f}`" class="text-af-chocolat hover:underline">{{ nomFiliere(f) }}</NuxtLink><b class="text-af-encre">{{ montant(v) }}</b></li></ul>
      </div>
    </div>
    <NuxtLink :to="`/marche-africain/zlecaf/${pays}`" class="mt-5 inline-flex min-h-[46px] items-center rounded border border-af-encre px-[18px] font-semibold text-af-encre hover:bg-af-sable">{{ x('partout.ouvrir') }}</NuxtLink>
  </section>
</template>
