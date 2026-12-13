<template>
  <div class="grid grid-cols-2 md:grid-cols-5 gap-4" data-aos="fade-up">
    <div class="bg-af-surface rounded-lg shadow-md p-4 text-center">
      <font-awesome-icon :icon="['fas', 'door-open']" class="w-6 h-6 text-af-indigo mb-2" />
      <div class="text-2xl font-bold text-af-encre">{{ formaterNombre(stats.total_salles) }}</div>
      <div class="text-xs text-af-atone">{{ $t('afrolang.stats.salles') }}</div>
    </div>
    <div class="bg-af-surface rounded-lg shadow-md p-4 text-center">
      <font-awesome-icon :icon="['fas', 'lock']" class="w-6 h-6 text-af-indigo mb-2" />
      <div class="text-2xl font-bold text-af-encre">{{ formaterNombre(stats.total_salles_privees) }}</div>
      <div class="text-xs text-af-atone">{{ $t('afrolang.stats.canal_prive') }}</div>
    </div>
    <div class="bg-af-surface rounded-lg shadow-md p-4 text-center">
      <font-awesome-icon :icon="['fas', 'video']" class="w-6 h-6 text-af-vert mb-2" />
      <div class="text-2xl font-bold text-af-encre">{{ formaterNombre(stats.sessions_en_cours) }}</div>
      <div class="text-xs text-af-atone">{{ $t('commun.etats.en_direct') }}</div>
    </div>
    <div class="bg-af-surface rounded-lg shadow-md p-4 text-center">
      <font-awesome-icon :icon="['fas', 'circle-check']" class="w-6 h-6 text-af-atone mb-2" />
      <div class="text-2xl font-bold text-af-encre">{{ formaterNombre(stats.sessions_terminees) }}</div>
      <div class="text-xs text-af-atone">{{ $t('afrolang.stats.terminees') }}</div>
    </div>
    <div class="bg-af-surface rounded-lg shadow-md p-4 text-center col-span-2 md:col-span-1">
      <font-awesome-icon :icon="['fas', 'users']" class="w-6 h-6 text-af-indigo mb-2" />
      <div class="text-2xl font-bold text-af-encre">{{ formaterNombre(stats.total_participants_uniques) }}</div>
      <div class="text-xs text-af-atone">{{ $t('afrolang.stats.participants') }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { AfrolangStats } from '~/composables/useAfrolang'

defineProps<{
  stats: AfrolangStats
}>()
const { formaterNombre } = useFormatLocale()
</script>
