<script setup lang="ts">
/** La fenêtre du site, avec le style d'AfroZmarket à l'intérieur (elle s'ouvre hors de la page). */
defineProps<{ titre: string, large?: boolean }>()
const ouverte = defineModel<boolean>({ required: true })
</script>

<template>
  <AfricansModale v-model="ouverte" :titre="titre" ton="chocolat" :taille="large ? 'large' : 'normale'"><div class="azm dans"><slot /></div></AfricansModale>
</template>
