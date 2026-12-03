<template>
  <!-- Série de jours joués (feature 017, US2) : jours, gels gagnés, record. -->
  <section class="flex flex-col gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-4">
    <h2 class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
      <font-awesome-icon icon="fa-solid fa-fire" :class="serie.jours > 0 ? 'text-af-orange' : 'text-af-atone-2'" />
      Ma série
    </h2>
    <div class="flex items-end gap-3">
      <p class="text-[32px]/[1] font-bold tabular-nums text-af-encre">{{ serie.jours }}</p>
      <p class="pb-1 text-[13px]/[1.4] text-af-atone">jour{{ serie.jours > 1 ? 's' : '' }} d'affilée · record {{ serie.meilleure }}</p>
    </div>
    <p class="flex items-center gap-1.5 text-[13px]/[1.4] text-af-corps">
      <font-awesome-icon v-for="i in 2" :key="i" icon="fa-solid fa-snowflake" :class="i <= serie.gels ? 'text-sky-500' : 'text-af-bordure'" />
      <span>{{ serie.gels }} gel{{ serie.gels > 1 ? 's' : '' }} en réserve</span>
    </p>
    <p class="text-[12px]/[1.5] text-af-atone">
      <template v-if="serie.joue_aujourdhui">Journée comptée. À demain !</template>
      <template v-else>Une partie, un vote ou une réponse suffit pour compter la journée.</template>
      Un gel est gagné tous les 7 jours et protège un jour manqué.
    </p>
  </section>
</template>

<script setup lang="ts">
import type { TableauJoueurAPI } from '~/composables/useLigue'

defineProps<{ serie: TableauJoueurAPI['serie'] }>()
</script>
