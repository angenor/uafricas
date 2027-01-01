<script setup lang="ts">
/** « Lire les moments des autres » : un vrai bouton, avec les premiers moments en médaillons. */
const props = defineProps<{ lien: LienMur }>()
const { x } = useAfroconnect()
const { data } = await useMurAfc(props.lien)
</script>

<template>
  <a href="#mur" class="lire-autres">
    <span v-if="data.length" class="tetes" aria-hidden="true"><AfroconnectVisage v-for="a in data.slice(0, 3)" :key="a.id" :avis="a" muet /></span>
    {{ x(lien === 'rencontres' ? 'rencontres.lire' : 'merci.lire') }}<MarcheAzmIcone nom="arrow-right" class="vers-bas" />
  </a>
</template>
