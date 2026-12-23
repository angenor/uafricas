<script setup lang="ts">
// Ancienne liste des échanges sabbatiques de Sabbafrica : remplacée par Afrodiapertise, qui réunit
// Diapertise, Sabbafrica et les offres d'emploi (maquette de l'équipe design, `pages/afrodiapertise/[...chemin].vue`).
// Redirection permanente, faite par le serveur : les liens partagés et les
// moteurs de recherche suivent.
definePageMeta({ layout: false })

await navigateTo('/afrodiapertise/conges', { redirectCode: 301, replace: true })
</script>

<template>
  <div />
</template>
