<script setup lang="ts">
import { LANGUES_LABELS } from '~/mocks/vidafrica'

const props = defineProps<{
  langues: string[]
  langueActive: string
}>()

const emit = defineEmits<{
  'changer-langue': [langue: string]
}>()

const { t, te } = useI18n()
/** Libellé traduit d'une langue de sous-titre, repli sur la table du mock puis le code. */
const libelleLangue = (code: string): string =>
  te(`vidafrica.langues.${code}`) ? t(`vidafrica.langues.${code}`) : (LANGUES_LABELS[code] || code)
</script>

<template>
  <div class="flex flex-wrap gap-2">
    <button
      v-for="langue in langues" :key="langue"
      class="px-4 py-2 rounded-full text-sm font-medium transition-all"
      :class="langue === langueActive
        ? 'bg-custom-chocolat text-white shadow-md'
        : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
      @click="emit('changer-langue', langue)"
    >
      {{ libelleLangue(langue) }}
    </button>
  </div>
</template>
