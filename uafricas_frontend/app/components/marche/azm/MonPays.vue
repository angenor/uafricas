<script setup lang="ts">
/** « Je vis en… » : règle toutes les chances montrées, gardé sur l'appareil. */
const pays = useMonPays()
const { x } = useMarche()
</script>

<template><MarcheAzmChoixPays v-model="pays" :libelle="x('commun.je_vis')" /></template>
