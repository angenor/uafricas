<script setup lang="ts">
/** Bouton de dictée, rond (accueil) ou large (formulaire). */
defineProps<{ etat: '' | 'ecoute' | 'absente', large?: boolean }>()
const { t } = useI18n()
</script>

<template>
  <button
    type="button" :aria-pressed="etat === 'ecoute'" :aria-label="large ? undefined : t(etat === 'ecoute' ? 'goodways.voix.arreter' : 'goodways.voix.dicter')"
    :class="large ? 'flex w-full items-center gap-4 rounded-lg border-2 border-af-chocolat bg-af-surface px-4 py-3 text-start text-af-corps hover:bg-af-sable' : 'shrink-0'"
  >
    <i class="grid shrink-0 place-items-center rounded-full" :class="[large ? 'size-[52px]' : 'size-11', etat === 'ecoute' ? 'bg-af-faux text-af-surface' : 'bg-af-or text-af-encre']"><GoodwaysIcone :d="ICONES.micro" :taille="large ? 26 : 24" /></i>
    <span v-if="large" aria-live="polite" class="leading-snug">
      <strong class="block font-(family-name:--font-af-titre) text-lg font-normal text-af-encre">{{ t(etat === 'ecoute' ? 'goodways.voix.ecoute' : 'goodways.voix.titre') }}</strong>
      {{ t(etat === 'ecoute' ? 'goodways.voix.finir' : etat === 'absente' ? 'goodways.voix.clavier' : 'goodways.voix.aide') }}
    </span>
  </button>
</template>
