<script setup lang="ts">
/** Ce qu'Africalive tient pour une rencontre : inscription, direct, questions, rediffusion. */
const { t } = useI18n()
const TEMPS = ['inscription', 'direct', 'questions', 'rediffusion'] as const
</script>

<template>
  <ol class="grid grid-cols-4 gap-1.5">
    <li v-for="x in TEMPS" :key="x" class="grid content-start justify-items-center gap-1.5 text-center text-[15px] leading-tight font-semibold"><LibrafricaIcone :nom="x" class="box-content size-[22px] rounded-full bg-af-sable p-[9px] text-af-chocolat" />{{ t(`librafrica.seconde.temps.${x}`) }}</li>
  </ol>
</template>
