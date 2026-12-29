<script setup lang="ts">
/** Les cinq étapes d'un échange, du premier message à l'arrivée. */
defineProps<{ etape: number }>()
const { x } = useMarche()
</script>

<template>
  <ol class="etapes5"><li v-for="i in 5" :key="i" :class="{ fait: i <= etape, ici: i === etape + 1 }"><i><MarcheAzmIcone v-if="i <= etape" nom="check" /><template v-else>{{ i }}</template></i>{{ x(`echange.e${i}`) }}</li></ol>
</template>
