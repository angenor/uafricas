<script setup lang="ts">
/** Chercher par lien : les onze liens, ronds et légendés. */
const lien = defineModel<LienAvis | ''>({ required: true })
const { x, nomLien } = useAfroconnect()
</script>

<template>
  <div class="ronds" role="group" :aria-label="x('avis.par_lien')">
    <button type="button" :aria-pressed="!lien" @click="lien = ''"><span><AfroconnectIcone nom="tous" :taille="44" /></span>{{ x('commun.tous') }}</button>
    <button v-for="l in LIENS_AVIS" :key="l" type="button" :aria-pressed="lien === l" @click="lien = l"><span><AfroconnectIcone :nom="l" :taille="44" /></span>{{ nomLien(l) }}</button>
  </div>
</template>
