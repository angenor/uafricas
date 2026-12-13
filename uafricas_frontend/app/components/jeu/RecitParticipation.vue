<template>
  <div v-if="recit || annee" class="flex flex-col gap-1 text-[14px]/[1.55] text-af-corps">
    <p v-if="annee" class="flex items-center gap-1.5 text-[13px]/[1.4] font-bold text-af-chocolat">
      <font-awesome-icon icon="fa-solid fa-clock-rotate-left" />
      Vers {{ annee }}
    </p>
    <CommonTexteRepliable v-if="recit" :texte="recit" :lignes="lignes" />
  </div>
</template>

<script setup lang="ts">
/**
 * L'année approximative et le récit d'une participation (collection
 * « Mémoire des familles », feature 019). Jamais d'auteur ici : ce bloc sert
 * aussi pendant le vote à l'aveugle. Un récit long se replie.
 */
withDefaults(defineProps<{
  recit?: string | null
  annee?: number | null
  /** Lignes visibles avant « voir plus ». */
  lignes?: number
}>(), { recit: null, annee: null, lignes: 4 })
</script>
