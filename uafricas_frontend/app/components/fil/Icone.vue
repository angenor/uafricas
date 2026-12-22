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

