<script setup lang="ts">
import type { Pratique } from '~/utils/goodways'
/** Carte d'une pratique dans une grille. */
defineProps<{ p: Pratique, etiquette?: string, sansPreuve?: boolean, basse?: boolean }>()
const { lienFiche, lieuDe } = useEcranGoodways()
</script>

<template>
  <NuxtLink :to="lienFiche(p)" class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface text-start transition-colors duration-150 hover:border-af-chocolat">
    <span class="relative block w-full overflow-hidden" :class="basse ? 'h-24 md:h-[132px]' : 'h-[104px] md:h-[148px]'">
      <GoodwaysPhoto :p="p" />
      <span v-if="etiquette" class="absolute start-1.5 top-1.5 rounded-lg bg-af-surface px-2 py-0.5 text-xs font-bold md:start-2.5 md:top-2.5 md:px-3 md:py-1 md:text-base">{{ etiquette }}</span>
    </span>
    <span class="flex w-full flex-1 flex-col gap-[7px] p-2.5 md:px-3.5 md:pt-3 md:pb-3.5">
      <span class="flex items-center gap-1.5 text-sm font-bold text-af-atone"><GoodwaysDrapeau :iso="p.pays" class="!h-[18px] !w-6" />{{ lieuDe(p) }}</span>
      <span class="font-(family-name:--font-af-titre) text-base leading-[1.18] md:text-lg">{{ p.titre }}</span>
      <span class="flex flex-1 flex-wrap content-start items-baseline gap-x-2 text-sm leading-[1.3] md:text-base">
        <span v-if="p.chiffre" class="font-(family-name:--font-af-titre) text-lg leading-[1.15] text-af-vert md:text-[22px]"><bdi dir="ltr">{{ p.chiffre }}</bdi></span>{{ p.legende }}
      </span>
      <GoodwaysPerles v-if="!sansPreuve" :niveau="p.niveau" />
    </span>
  </NuxtLink>
</template>
