<script>
import { ILLUSTRATIONS } from '../donnees/dessins.js'

// Dessins de la maquette, écrits dans le code : aucune donnée de membre ne passe par `v-html`.
export default { props: { nom: String }, computed: { dessin: (c) => ILLUSTRATIONS[c.nom] || '' } }
</script>

<template>
  <svg class="illus" aria-hidden="true" viewBox="0 0 48 48" v-html="dessin"></svg>
</template>
