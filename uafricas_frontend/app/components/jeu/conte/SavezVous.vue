<script setup lang="ts">
/** « Le saviez-vous ? » d'une scène : symbolique, contexte, mot en langue (FR-011). */
defineProps<{ savoir: { texte: string, mot: string | null, traduction: string | null } }>()
</script>

<template>
  <aside class="flex gap-3 rounded-lg border border-af-bordure bg-af-fond p-4" aria-label="Le saviez-vous ?">
    <font-awesome-icon icon="fa-solid fa-lightbulb" class="mt-1 text-af-chocolat" />
    <div class="flex flex-col gap-1.5">
      <p class="text-[12px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">Le saviez-vous ?</p>
      <p v-if="savoir.mot" class="text-[15px] text-af-encre">
        <span class="font-semibold" lang="und">{{ savoir.mot }}</span>
        <template v-if="savoir.traduction"> — {{ savoir.traduction }}</template>
      </p>
      <p class="text-[15px]/[1.5] text-af-corps">{{ savoir.texte }}</p>
    </div>
  </aside>
</template>
