<script setup lang="ts">
/** D'où vient un chiffre : replié, jamais absent. Sans contenu : la base des échanges africains. */
const { x, atlas } = useMarche()
</script>

<template>
  <details class="src"><summary><MarcheAzmIcone nom="info-circle" />{{ x('commun.source') }}</summary><p><slot>{{ x('commun.source_baci', { periode: atlas?.periode ?? '' }) }} <a class="l" href="https://oec.world" target="_blank" rel="noopener">oec.world</a></slot></p></details>
</template>
