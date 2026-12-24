<script setup lang="ts">
/** Une carte des rangées : la phrase, et le jeu qui la déconstruit. */
import type { Sujet } from '~/composables/useAfrofactcheck'

const props = defineProps<{ sujet: Sujet, jeu: Jeu }>()
const { image, aller } = useEcranFactcheck()
const img = computed(() => image(props.sujet))
const jouer = () => aller({ vue: 'jeu', jeu: props.jeu, sujet: props.sujet.id, pays: null, theme: null, portee: props.sujet.portee === 'afrodescendants' ? 'afrodescendants' : null })
</script>

<template>
  <button type="button" class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface text-start transition-colors duration-150 hover:border-af-chocolat focus-visible:outline-3 focus-visible:outline-af-encre" @click="jouer">
    <span class="relative block h-[140px] w-full">
      <img :src="img.src" alt="" class="size-full object-cover" loading="lazy">
      <span class="absolute start-2.5 top-2.5 rounded-lg bg-af-surface px-2.5 py-0.5 text-[14px] font-bold">{{ $t(cleTheme(sujet.theme)) }}</span>
    </span>
    <span class="flex-1 px-3.5 pt-3 font-(family-name:--font-af-titre) text-[19px]/[1.25]"><bdi>{{ sujet.phrase }}</bdi></span>
    <span class="flex items-center gap-2 px-3.5 pt-2 pb-1 text-[16px] font-bold text-af-chocolat">
      <img :src="iconeJeu(jeu)" alt="" class="size-7">{{ $t(`factcheck.jeux.${jeu}.nom`) }}
      <font-awesome-icon icon="fa-solid fa-arrow-right" class="ms-auto rtl:-scale-x-100" />
    </span>
    <span class="px-3.5 pb-2.5 text-[12px]/[1.3] text-af-atone">{{ img.credit }}</span>
  </button>
</template>
