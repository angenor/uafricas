<script setup lang="ts">
import type { Fiche } from '~/utils/goodways'
/**
 * L'arbre de l'idée : la souche est l'endroit où elle est née, une branche par
 * endroit qui l'a reprise. Quatre au plus, plus « Chez vous ». Rien n'est
 * inventé : reprises attestées dans l'arbre de la fiche, puis celles des
 * membres qui ont répondu « Oui, ça tient ».
 */
const props = defineProps<{ f: Fiche, ville?: string | null }>()
const { t } = useI18n()
const { lien, nomPays, lieuDe } = useEcranGoodways()

const PLACES: Record<number, [number, number][]> = {
  1: [[240, 74]], 2: [[142, 92], [338, 92]], 3: [[92, 134], [240, 58], [388, 134]],
  4: [[66, 160], [172, 64], [308, 64], [414, 160]], 5: [[60, 172], [138, 76], [240, 42], [342, 76], [420, 172]],
}
const souche = computed(() => {
  const o = props.f.arbre[0]
  if (!o) return { pays: props.f.pays, nom: lieuDe(props.f) }
  return { pays: o.pays, nom: o.date && /^\d/.test(o.date) ? `${o.lieu}, ${o.date}` : o.lieu }
})
const branches = computed(() => [
  ...props.f.arbre.slice(1).map(b => ({ pays: b.pays, nom: b.lieu })),
  ...props.f.reprises.map(r => ({ pays: r.pays, nom: r.ville || nomPays(r.pays) })),
].slice(0, 4))
const places = computed(() => PLACES[branches.value.length + 1]!)
const mienne = computed(() => Math.floor((branches.value.length + 1) / 2))
const libres = computed(() => places.value.filter((_, i) => i !== mienne.value))
const pose = ([x, y]: [number, number]) => ({ left: `${x / 4.8}%`, top: `${y / 3.3}%` })
const FEUILLE = 'absolute flex w-[92px] -translate-x-1/2 -translate-y-[22px] flex-col items-center gap-[5px] text-center text-sm leading-[1.1] md:w-[124px] md:-translate-y-7 md:text-base'
</script>

<template>
  <div class="relative mx-auto aspect-[480/330] w-full max-w-[560px]" dir="ltr">
    <svg viewBox="0 0 480 330" aria-hidden="true" class="absolute inset-0 size-full">
      <g class="fill-af-vert opacity-15"><circle cx="240" cy="92" r="92" /><circle cx="130" cy="122" r="78" /><circle cx="350" cy="122" r="78" /><circle cx="72" cy="168" r="52" /><circle cx="408" cy="168" r="52" /></g>
      <path d="M212 326C224 290 222 262 218 214H262C258 262 256 290 268 326z" class="fill-af-chocolat" />
      <path v-for="([x, y], i) in places" :key="i" :d="`M240 226C240 170 ${(x + 240) / 2} 190 ${x} ${y + 24}`" fill="none" stroke-width="11" stroke-linecap="round" class="stroke-af-chocolat" />
    </svg>
    <div class="absolute bottom-[3%] left-[calc(50%-20px)] flex items-center gap-2 text-sm leading-[1.15] md:left-[calc(50%-25px)] md:gap-3 md:text-base">
      <GoodwaysDrapeau :iso="souche.pays" rond class="!size-10 border-[3px] border-af-surface !ring-2 !ring-af-chocolat md:!size-[50px]" />
      <span><strong>{{ souche.nom }}</strong><small class="block text-sm text-af-atone">{{ t('goodways.arbre.nee_ici') }}</small></span>
    </div>
    <div v-for="(b, i) in branches" :key="i" :class="FEUILLE" :style="pose(libres[i]!)">
      <GoodwaysDrapeau :iso="b.pays" rond class="!size-10 border-[3px] border-af-surface !ring-2 !ring-af-chocolat md:!size-[50px]" /><strong class="rounded-sm bg-af-surface px-[7px] py-0.5">{{ b.nom }}</strong>
    </div>
    <div v-if="ville" :class="FEUILLE" :style="pose(places[mienne]!)">
      <i class="grid size-[42px] place-items-center rounded-full bg-af-vert text-af-surface ring-[3px] ring-af-surface md:size-[52px]"><GoodwaysIcone :d="ICONES.coche" :taille="26" :trait="3" /></i><strong class="rounded-sm bg-af-surface px-[7px] py-0.5">{{ ville }}</strong>
    </div>
    <NuxtLink v-else :to="lien('reprendre', { pratique: f.ref })" class="group text-af-chocolat" :class="FEUILLE" :style="pose(places[mienne]!)">
      <i class="grid size-[42px] place-items-center rounded-full border-2 border-dashed border-af-chocolat bg-af-surface group-hover:bg-af-chocolat group-hover:text-af-surface md:size-[52px]"><GoodwaysIcone :d="ICONES.plus" :taille="24" :trait="2.2" /></i><strong class="rounded-sm bg-af-surface px-[7px] py-0.5">{{ t('goodways.arbre.chez_vous') }}</strong>
    </NuxtLink>
  </div>
</template>
