<template>
  <!--
    État vide des pages de jeu : le griot, une phrase, et toujours quelque
    chose à faire. Une page de jeu ne doit jamais s'arrêter sur une phrase
    grise du type « Revenez bientôt ».
  -->
  <div class="flex flex-col items-center gap-4 rounded-[18px] border-2 border-dashed border-af-bordure bg-af-surface p-5 text-center sm:flex-row sm:text-left">
    <img :src="`/images/jeu/griot/${humeur}.svg`" alt="" class="w-24 shrink-0" aria-hidden="true">
    <div class="flex flex-col gap-1.5">
      <p class="text-[18px]/[1.3] font-extrabold text-af-encre">{{ titre }}</p>
      <p v-if="texte" class="text-[14px]/[1.5] text-af-corps">{{ texte }}</p>
      <div v-if="$slots.default" class="mt-1.5 flex flex-wrap justify-center gap-2.5 sm:justify-start"><slot /></div>
    </div>
  </div>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  titre: string
  texte?: string
  /** Une des illustrations du griot (`public/images/jeu/griot/`). */
  humeur?: 'accueil' | 'bravo' | 'fin' | 'oups' | 'serie'
}>(), { texte: undefined, humeur: 'oups' })
</script>
