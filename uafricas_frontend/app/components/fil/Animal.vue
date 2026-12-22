<template>
  <!-- Un des douze animaux, tiré de la planche `public/fil/animaux.svg`
       (dessins de la maquette repris tels quels). Décoratif : le bouton qui
       le porte dit le sentiment. -->
  <svg :width="taille" :height="taille" viewBox="0 0 128 128" aria-hidden="true" focusable="false" class="shrink-0">
    <use :href="`/fil/animaux.svg#a-${nom}`" />
  </svg>
</template>

<script setup lang="ts">
import type { Animal } from '~/utils/reactionsFil'

withDefaults(defineProps<{ nom: Animal, taille?: number }>(), { taille: 32 })
</script>
