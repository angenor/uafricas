<template>
  <!-- Pictogramme dessiné de la maquette du fil v2 : deux tons, encre et brun,
       sur sable (« Les icônes en deux tons »). Décoratif : le texte voisin dit
       toujours ce qu'il montre. -->
  <!-- eslint-disable-next-line vue/no-v-html -- dessin fixe, tiré de ICONES_FIL -->
  <svg class="fil-icone" viewBox="0 0 48 48" aria-hidden="true" focusable="false" v-html="ICONES_FIL[nom] ?? ''" />
</template>

<script setup lang="ts">
import { ICONES_FIL } from '~/utils/iconesFil'

defineProps<{ nom: string }>()
</script>

<style>
.fil-icone .t { fill: var(--color-af-chocolat); }
.fil-icone :is(.o, .c) { fill: #E8D9C2; }
.fil-icone :is(.v, .i, .n) { fill: var(--color-af-encre); }
.fil-icone [class^='l'] { fill: none; stroke: var(--color-af-encre); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.fil-icone :is(.lo, .lv) { stroke: var(--color-af-encre); }
.fil-icone .lc { stroke: var(--color-af-surface); }
.fil-icone .lt { stroke: var(--color-af-chocolat); }
</style>
