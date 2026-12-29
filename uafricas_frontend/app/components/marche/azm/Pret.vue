<script setup lang="ts">
/** Attend les chiffres du marché : dit qu'ils arrivent, ou propose de réessayer. */
const { x, atlas, rat, panne, charger } = useMarche()
onMounted(charger)
</script>

<template>
  <slot v-if="atlas && rat" :at="atlas" :rat="rat" />
  <div v-else class="w s"><p v-if="!panne" class="nt" role="status">{{ x('commun.chargement') }}</p><div v-else class="vide" role="alert">{{ x('commun.panne') }}<br><button type="button" class="b" @click="charger">{{ x('commun.reessayer') }}</button></div></div>
</template>
