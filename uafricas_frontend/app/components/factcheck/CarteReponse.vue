<script setup lang="ts">
/** La réponse, posée au bas de la photo : tampon, vérité, lieu, preuve. */
import type { Verite } from '~/composables/useAfrofactcheck'
import type { Animal } from '~/utils/reactionsFil'

defineProps<{ verite: Verite, credit: string, annonce?: string, animal?: Animal }>()
defineEmits<{ preuve: [] }>()
</script>

<template>
  <div class="carte relative mx-auto mb-5 w-[min(100%-24px,900px)] self-end rounded-lg bg-af-surface px-5 pt-9 pb-5 md:mb-8 md:px-7" aria-live="polite">
    <FactcheckTampon :verdict="verite.verdict" class="absolute start-5 -top-6" />
    <div class="flex flex-wrap items-center gap-x-7 gap-y-4">
      <FilAnimal v-if="animal" :nom="animal" :taille="96" class="hidden md:block" />
      <div class="min-w-[230px] flex-1">
        <p class="font-(family-name:--font-af-titre) text-[21px]/[1.25] md:text-[25px]/[1.25]"><span v-if="annonce" class="text-af-chocolat">{{ annonce }}</span>{{ ' ' }}<bdi>{{ verite.reponse }}</bdi></p>
        <p class="mt-1.5 text-[14px]/[1.35] text-af-atone">{{ credit }}</p>
      </div>
      <div class="flex w-full flex-wrap gap-2.5 md:w-auto">
        <slot />
        <FactcheckBouton @click="$emit('preuve')">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
      </div>
    </div>
  </div>
</template>

<style scoped>
@media (prefers-reduced-motion: no-preference) { .carte { animation: monte .5s .35s ease-out backwards; } }
@keyframes monte { from { transform: translateY(140%); } }
</style>
