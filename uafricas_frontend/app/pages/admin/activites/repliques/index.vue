<script setup lang="ts">
/**
 * File de modération des répliques de la « Bataille des alliances »
 * (feature 017), toutes joutes confondues. Un rejet exige un motif, que
 * l'auteur reçoit ; une réplique gagnante peut être versée dans Codimoi.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Répliques des joutes"
      sous-titre="Chaque réplique est relue avant d'être publiée ; les gagnantes peuvent rejoindre Codimoi"
    />
    <AdminJeuRepliquesModeration etat="en_attente" />
  </div>
</template>
