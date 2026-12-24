<script setup lang="ts">
/** Les deux réponses, partout les mêmes : un mot, une icône, une couleur. */
import type { Choix } from '~/composables/useAfrofactcheck'

defineProps<{ bloque?: boolean, choisi?: Choix | null, colonne?: boolean }>()
defineEmits<{ choisir: [choix: Choix] }>()
</script>

<template>
  <div class="grid w-full gap-3" :class="colonne ? 'grid-cols-1' : 'grid-cols-2'">
    <button
      v-for="c in (['vrai', 'faux'] as const)" :key="c" type="button" :disabled="bloque" :aria-pressed="choisi === undefined ? undefined : choisi === c"
      class="flex min-h-14 items-center justify-center gap-2.5 rounded-lg px-3 py-2 font-(family-name:--font-af-titre) text-[23px]/none text-af-surface transition-[filter] duration-150 hover:brightness-110 focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-af-encre disabled:cursor-default md:min-h-16 md:text-[28px]/none"
      :class="[c === 'vrai' ? 'bg-af-vert' : 'bg-af-tampon', choisi && choisi !== c ? 'opacity-45' : '', choisi === c ? 'outline-3 outline-offset-3 outline-af-encre' : '']"
      @click="$emit('choisir', c)"
    >
      <font-awesome-icon :icon="`fa-solid ${c === 'vrai' ? 'fa-check' : 'fa-xmark'}`" class="text-[0.8em]" />
      {{ $t(`factcheck.verdict.${c}`) }}
    </button>
  </div>
</template>
