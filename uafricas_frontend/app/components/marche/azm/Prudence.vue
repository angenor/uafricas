<script setup lang="ts">
const { x } = useMarche()
</script>

<template><NuxtLink class="av" to="/marche-africain/prudence"><MarcheAzmIcone nom="shield-check" /><span><b>{{ x('prudence.bande') }}</b> {{ x('prudence.bande_t') }}</span></NuxtLink></template>
