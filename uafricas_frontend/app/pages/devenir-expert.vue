<script setup lang="ts">
// Ancien formulaire « Devenir expert » de Diapertise : remplacé par Afrodiapertise, qui réunit
// Diapertise, Sabbafrica et les offres d'emploi (maquette de l'équipe design, `pages/afrodiapertise/[...chemin].vue`).
// Redirection permanente, faite par le serveur : les liens partagés et les
// moteurs de recherche suivent.
definePageMeta({ layout: false })

await navigateTo('/afrodiapertise/offrir', { redirectCode: 301, replace: true })
</script>

<template>
  <div />
</template>
