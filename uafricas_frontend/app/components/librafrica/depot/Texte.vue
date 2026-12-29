<script setup lang="ts">
/** Un accord tel qu'il est gardé : rien n'est retraduit, rien n'est recomposé. */
import type { AccordGarde } from '~/composables/useDepotLibrafrica'

defineProps<{ accord: AccordGarde }>()
const { t } = useI18n()
</script>

<template>
  <div :lang="accord.texte.langue" dir="ltr" class="[&_h2]:mt-[22px] [&_h2]:font-(family-name:--font-af-titre) [&_h2]:text-[25px] [&_h2]:text-af-chocolat-fonce">
    <h1 class="font-(family-name:--font-af-titre) text-[34px] leading-tight text-af-chocolat-fonce md:text-[42px]">{{ accord.texte.titre }}</h1>
    <p class="mt-1.5 text-af-atone">{{ accord.texte.sous_titre }}</p>
    <dl class="mt-[18px]"><div v-for="[a, b] in accord.tableau" :key="a" class="grid gap-x-3.5 border-b border-af-bordure py-2 md:grid-cols-[190px_minmax(0,1fr)]"><dt class="text-af-atone">{{ a }}</dt><dd class="font-semibold [overflow-wrap:anywhere]">{{ b }}</dd></div></dl>
    <h2>{{ t('librafrica.depot.je_declare') }}</h2>
    <ol class="mt-2 grid list-decimal gap-1.5 ps-[22px]"><li v-for="c in accord.texte.clauses" :key="c">{{ c }}</li></ol>
    <h2>{{ t('librafrica.depot.me_protege') }}</h2>
    <ul class="mt-2 grid list-disc gap-1.5 ps-[22px]"><li v-for="p in accord.texte.protections" :key="p">{{ p }}</li></ul>
  </div>
</template>
