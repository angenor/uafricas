<script setup lang="ts">
/** Un titre en une ligne : petite couverture, titre court, une précision. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

defineProps<{ titre: CarteLibrafrica, texte: string }>()
const { lien } = useLibrafrica()
</script>

<template>
  <NuxtLink :to="lien(titre)" class="group grid grid-cols-[52px_minmax(0,1fr)] items-center gap-[18px] rounded-lg bg-af-surface py-3 ps-3 pe-[18px] text-af-encre">
    <LibrafricaCouverture :titre="titre" />
    <span><b class="block text-[18px] leading-snug group-hover:text-af-chocolat">{{ titre.titre_court ?? titre.titre }}</b><small class="text-base text-af-atone">{{ texte }}</small></span>
  </NuxtLink>
</template>
