<script setup lang="ts">
/** Drapeau d'un pays, livré avec le site. Le nom du pays est toujours écrit à côté. */
defineProps<{ pays: string, grand?: boolean }>()
</script>

<template>
  <img :class="grand ? 'dg' : 'dr'" :src="`/afripulse/images/drapeaux/${pays}.webp`" alt="" loading="lazy">
</template>
