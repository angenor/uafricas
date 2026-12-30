<script setup lang="ts">
/** Un petit dessin d'Afroconnect, tiré de `public/afroconnect/icones.svg`. Toujours à côté d'un mot. */
withDefaults(defineProps<{ nom: string, taille?: number }>(), { taille: 28 })
</script>

<template>
  <svg class="afd" :width="taille" :height="taille" aria-hidden="true" focusable="false"><use :href="`/afroconnect/icones.svg#${nom}`" /></svg>
</template>
