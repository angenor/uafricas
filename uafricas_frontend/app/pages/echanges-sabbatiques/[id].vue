<script setup lang="ts">
// Ancienne fiche d'un échange sabbatique de Sabbafrica : remplacée par Afrodiapertise, qui réunit
// Diapertise, Sabbafrica et les offres d'emploi (maquette de l'équipe design, `pages/afrodiapertise/[...chemin].vue`).
// Redirection permanente, faite par le serveur : les liens partagés et les
// moteurs de recherche suivent.
definePageMeta({ layout: false })

const route = useRoute()
await navigateTo(`/afrodiapertise/besoin/${encodeURIComponent(String(route.params.id))}`, { redirectCode: 301, replace: true })
</script>

<template>
  <div />
</template>
