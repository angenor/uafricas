<script setup lang="ts">
/** Combien de personnes sont dans la salle ; rien quand elle est vide. */
defineProps<{ n: number }>()
const { t } = useI18n()
</script>

<template>
  <span v-if="n" class="ac-presents">
    <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="12" cy="7.5" r="4.5" /><path d="M3 21c0-5 4-7.500 9-7.500s9 2.500 9 7.500z" /></svg>
    <span aria-hidden="true">{{ n }}</span>
    <span class="sr-only">{{ t('afrolang.carte.presents', { n }, n) }}</span>
  </span>
</template>
