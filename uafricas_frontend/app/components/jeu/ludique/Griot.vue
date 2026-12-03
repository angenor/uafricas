<script setup lang="ts">
/**
 * Le griot qui accompagne « Pose le pays » et le Tour (feature 020, FR-016).
 *
 * Chaque humeur est une image distincte (`/images/jeu/griot/{humeur}.svg`) :
 * l'illustration définitive les remplacera fichier par fichier, sans toucher à
 * ce composant. La phrase est annoncée aux lecteurs d'écran (`aria-live`).
 */
export type HumeurGriot = 'accueil' | 'bravo' | 'oups' | 'serie' | 'fin'

const props = withDefaults(defineProps<{
  humeur?: HumeurGriot
  phrase?: string | null
  /** Taille de l'image, en pixels. */
  taille?: number
}>(), {
  humeur: 'accueil',
  phrase: null,
  taille: 88,
})

const LIBELLES: Record<HumeurGriot, string> = {
  accueil: 'Le griot vous accueille',
  bravo: 'Le griot applaudit',
  oups: 'Le griot vous encourage',
  serie: 'Le griot célèbre votre série',
  fin: 'Le griot chante la fin',
}
</script>

<template>
  <div class="flex items-end gap-3">
    <img
      :key="props.humeur"
      :src="`/images/jeu/griot/${props.humeur}.svg`"
      :alt="LIBELLES[props.humeur]"
      :width="props.taille"
      :height="props.taille"
      class="shrink-0 select-none motion-safe:animate-[griot-entree_0.35s_ease-out]"
      draggable="false"
    >
    <p
      v-if="props.phrase"
      aria-live="polite"
      class="relative mb-3 max-w-md rounded-2xl rounded-bl-sm border border-af-bordure bg-af-surface px-4 py-2.5 text-[14px]/[1.45] text-af-encre shadow-sm"
    >
      {{ props.phrase }}
    </p>
  </div>
</template>

<style>
@keyframes griot-entree {
  0% { transform: translateY(6px) scale(0.96); opacity: 0.4; }
  100% { transform: none; opacity: 1; }
}
</style>
