<script setup lang="ts">
/**
 * Ancienne adresse de la carte des filières, devenue l'entrée d'AfroZmarket
 * (`/marche-africain`). Gardée pour les liens déjà partagés : la filière
 * choisie (`?filiere=`) suit.
 */
definePageMeta({
  redirect: to => ({ path: '/marche-africain', query: to.query }),
})
</script>

<template>
  <div />
</template>
