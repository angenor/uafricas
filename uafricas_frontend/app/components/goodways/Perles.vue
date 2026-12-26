<script setup lang="ts">
/** Niveau de preuve : trois perles et son nom. Seule l'équipe le change. */
defineProps<{ niveau: number }>()
const { t } = useI18n()
</script>

<template>
  <span class="inline-flex items-center gap-1" role="img" :aria-label="t('goodways.preuve.dite', { n: niveau, nom: t(`goodways.preuve.n${niveau}`) })">
    <i v-for="n in 3" :key="n" class="size-3 rounded-full border-2 border-af-vert" :class="n <= niveau && 'bg-af-vert'" />
    <span class="ms-1 text-sm font-bold text-af-corps">{{ t(`goodways.preuve.n${niveau}`) }}</span>
  </span>
</template>
