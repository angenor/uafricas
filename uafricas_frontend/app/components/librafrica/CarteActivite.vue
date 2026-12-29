<script setup lang="ts">
/** Une activité : son dessin, combien de temps elle prend, ce qui s'y passe. Toute la carte mène à son écran. */
import type { RouteLocationRaw } from 'vue-router'
import type { ActiviteLibrafrica } from '~/utils/activitesLibrafrica'

defineProps<{ activite: ActiviteLibrafrica, to: RouteLocationRaw, grande?: boolean }>()
const { t } = useI18n()
</script>

<template>
  <NuxtLink :to="to" class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface hover:border-af-chocolat" :class="grande ? 'sm:col-span-2 sm:min-h-[330px] sm:flex-row' : ''">
    <picture v-if="grande" class="block shrink-0 max-sm:h-[210px] sm:w-[54%] lg:w-[56%]"><source :srcset="`/librafrica/scenes/activite-${activite.cle}-haute.svg`" media="(min-width: 640px)"><img :src="`/librafrica/scenes/activite-${activite.cle}.svg`" alt="" loading="lazy" class="block size-full object-cover"></picture>
    <img v-else :src="`/librafrica/scenes/activite-${activite.cle}.svg`" alt="" width="480" height="240" loading="lazy" class="block aspect-2/1 w-full object-cover">
    <span class="flex flex-1 flex-col items-start px-[22px] pt-[18px] pb-5" :class="grande ? 'sm:justify-center sm:px-7 sm:py-[26px]' : ''">
      <span class="font-semibold text-af-atone">{{ t(`librafrica.activites.duree.${activite.cle}`) }}</span>
      <b class="mt-1 mb-2 font-(family-name:--font-af-titre) leading-[1.15] font-normal text-af-chocolat-fonce" :class="grande ? 'text-[27px] sm:text-[32px]' : 'text-[25px]'">{{ t(`librafrica.activites.nom.${activite.cle}`) }}</b>
      <span class="text-[17px] leading-[1.45]" :class="grande ? 'sm:text-[19px]' : ''">{{ t(`librafrica.activites.texte.${activite.cle}`) }}</span>
      <span class="inline-flex items-center gap-2.5 text-[18px] font-semibold" :class="grande ? 'mt-[18px] rounded bg-af-chocolat px-5 py-3 text-af-surface group-hover:bg-af-chocolat-fonce' : 'mt-auto pt-4 text-af-chocolat'">{{ t(`librafrica.activites.geste.${activite.cle}`) }}<LibrafricaIcone nom="aller" class="size-[21px] transition-transform group-hover:translate-x-1 motion-reduce:transition-none rtl:-scale-x-100" /></span>
    </span>
  </NuxtLink>
</template>
