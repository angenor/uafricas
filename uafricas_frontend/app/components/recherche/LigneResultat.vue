<script setup lang="ts">
import type { ResultatRecherche } from '~/composables/useRecherche'

/** Une ligne de résultat de la page /recherche : icône, titre surligné, contexte. */
defineProps<{
  resultat: ResultatRecherche
  terme: string
}>()
</script>

<template>
  <NuxtLink :to="resultat.lien" class="flex items-center gap-3 px-4 py-3 hover:bg-af-fond focus-visible:bg-af-fond focus-visible:outline-none">
    <span class="grid size-9 shrink-0 place-items-center rounded-full border border-af-bordure text-af-chocolat">
      <font-awesome-icon :icon="resultat.icone" class="text-sm" />
    </span>
    <span class="min-w-0 flex-1">
      <span class="block truncate text-af-encre">
        <template v-for="(m, i) in decouperSurlignage(resultat.titre, terme)" :key="i">
          <mark v-if="m.surligne" class="bg-transparent font-semibold text-af-chocolat">{{ m.texte }}</mark>
          <template v-else>{{ m.texte }}</template>
        </template>
      </span>
      <span v-if="resultat.sousTexte" class="block truncate text-[13px] text-af-atone">{{ resultat.sousTexte }}</span>
    </span>
    <font-awesome-icon icon="fa-solid fa-arrow-right" class="shrink-0 text-xs text-af-atone-2" />
  </NuxtLink>
</template>
