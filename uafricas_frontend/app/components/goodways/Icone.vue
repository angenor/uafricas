<script setup lang="ts">
/** Un tracé de la maquette (24 × 24), décoratif : le mot est toujours écrit à côté ou en `aria-label`. */
withDefaults(defineProps<{ d: string, taille?: number, trait?: number }>(), { taille: 24, trait: 1.8 })
</script>

<template>
  <svg :width="taille" :height="taille" viewBox="0 0 24 24" fill="none" stroke="currentColor" :stroke-width="trait" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="shrink-0"><path :d="d" /></svg>
</template>
