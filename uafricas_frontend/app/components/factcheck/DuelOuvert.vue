<script setup lang="ts">
/** Un duel ouvert : prénom, pays et choix de sujets, rien d'autre de l'auteur. */
import type { DuelOuvert } from '~/composables/useAfrofactcheck'

defineProps<{ duel: DuelOuvert, long?: boolean }>()
defineEmits<{ accepter: [] }>()
</script>

<template>
  <button type="button" class="flex min-h-16 w-full items-center gap-3 rounded-lg border border-af-bordure bg-af-surface px-3 py-2 text-start transition-colors duration-150 hover:border-af-chocolat" @click="$emit('accepter')">
    <FactcheckPortrait :nom="duel.prenom" :pays="duel.pays" />
    <span class="min-w-0 flex-1">
      <span class="block font-(family-name:--font-af-titre) text-[19px]/[1.2] break-words">{{ duel.a_moi ? $t('factcheck.duel.votre_duel') : long ? $t('factcheck.duel.cherche', { nom: duel.prenom }) : duel.prenom }}</span>
      <span v-if="long" class="text-[15px] text-af-atone">{{ $t('factcheck.duel.n_sujets', { n: duel.total }, duel.total) }} {{ $t(`factcheck.duel.choix_long.${duel.choix}`) }}</span>
      <span v-else class="text-[16px] font-bold text-af-chocolat">{{ $t(duel.a_moi ? 'factcheck.duel.voir' : 'factcheck.duel.accepter') }}</span>
    </span>
    <span v-if="long" class="shrink-0 font-bold text-af-chocolat">{{ $t(duel.a_moi ? 'factcheck.duel.voir' : 'factcheck.duel.accepter') }}</span>
  </button>
</template>
