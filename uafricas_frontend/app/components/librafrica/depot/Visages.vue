<script setup lang="ts">
/** Les trois visages du merci. */
</script>

<template>
  <span class="flex gap-2" aria-hidden="true"><LibrafricaVisage v-for="v in (['merci', 'bravo', 'coeur'] as const)" :key="v" :nom="v" class="size-14 md:size-[66px]" /></span>
</template>
