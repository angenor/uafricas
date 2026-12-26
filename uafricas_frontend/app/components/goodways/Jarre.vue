<script setup lang="ts">
/**
 * La jarre trouée (Bénin, roi Ghézo) : cinq trous, l'eau monte à chaque main posée.
 * `trous[i]` : `coule`, `vif` (celui de la question), ou bouché par un drapeau ou une coche.
 */
export interface Trou { etat: 'coule' | 'vif' | 'plein', drapeau?: string | null, dit?: string }
const props = defineProps<{ dite: string, trous: Trou[], eau: number, places: readonly (readonly number[])[], jouable?: boolean, fige?: boolean, mini?: boolean }>()
defineEmits<{ choisir: [i: number] }>()
const id = useId()
const PANSE = 'M178 78C178 110 60 140 60 255C60 360 130 440 180 440H280C330 440 400 360 400 255C400 140 282 110 282 78Z'
const VAGUE = 'M-60 80q36 -13 72 0t72 0 72 0 72 0 72 0 72 0 72 0 72 0'
const place = (i: number) => props.places[i] ?? [230, 322, 0]
const jet = (i: number) => {
  const [x, y, c] = place(i) as [number, number, number]
  return c ? `M${x} ${y}q${c * 34} -4 ${c * (46 + (i % 3) * 9)} 62V452` : `M${x} ${y}V452`
}
const pose = (i: number) => ({ left: `${(place(i)[0]! + 34) / 5.28}%`, top: `${(place(i)[1]! - 24) / 4.4}%` })
</script>

<template>
  <div class="relative w-full">
    <svg viewBox="-34 24 528 440" role="img" :aria-label="dite" class="block h-auto w-full overflow-visible">
      <defs><clipPath :id="id"><path :d="PANSE" /></clipPath></defs>
      <ellipse cx="230" cy="452" rx="246" ry="10" class="fill-af-sable-fonce" />
      <template v-for="(trou, i) in trous" :key="i"><path v-if="trou.etat !== 'plein'" :d="jet(i)" fill="none" stroke-width="8" stroke-linecap="round" stroke-dasharray="26 12" class="stroke-af-eau" :class="jouable && 'jet'" /></template>
      <path :d="PANSE" :class="mini ? 'fill-af-surface' : 'fill-af-sable'" />
      <g :clip-path="`url(#${id})`">
        <g class="transition-transform duration-300 ease-out motion-reduce:transition-none" :style="{ transform: `translateY(${eau}px)` }">
          <path :d="`${VAGUE}V460H-60z`" class="fill-af-eau" /><path :d="VAGUE" fill="none" stroke-width="4" class="stroke-af-indigo" />
        </g>
      </g>
      <path :d="PANSE" fill="none" stroke-width="17" stroke-linejoin="round" class="stroke-af-chocolat" />
      <path d="M160 66H300" stroke-width="24" stroke-linecap="round" class="stroke-af-chocolat-fonce" />
      <path d="M172 104l13 -12 13 12 13 -12 13 12 13 -12 13 12 13 -12 13 12 13 -12" fill="none" stroke-width="5" stroke-linejoin="round" class="stroke-af-chocolat" />
    </svg>
    <component
      :is="jouable ? 'button' : 'span'" v-for="(trou, i) in trous" :key="i" v-bind="jouable ? { type: 'button', disabled: fige || trou.etat === 'plein', 'aria-pressed': trou.etat === 'vif', 'aria-label': trou.dit } : { 'aria-hidden': true }"
      class="absolute grid size-12 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full md:size-14" :style="pose(i)" @click="jouable && $emit('choisir', i)"
    >
      <GoodwaysDrapeau v-if="trou.etat === 'plein' && trou.drapeau" :iso="trou.drapeau" rond class="!size-9 border-4 border-af-surface !ring-2 !ring-af-vert md:!size-[46px]" />
      <span v-else-if="trou.etat === 'plein'" class="grid size-9 place-items-center rounded-full bg-af-vert text-af-surface ring-2 ring-af-surface" :class="mini ? '!size-[26px]' : 'md:size-11'"><GoodwaysIcone :d="ICONES.coche" :taille="mini ? 15 : 20" :trait="3.4" /></span>
      <span v-else class="rounded-full bg-af-indigo ring-2" :class="trou.etat === 'vif' ? 'size-[26px] ring-af-chocolat md:size-[38px]' : mini ? 'size-[18px] ring-af-surface' : 'size-5 ring-af-sable md:size-7'" />
    </component>
  </div>
</template>

<style scoped>
.jet { animation: couler .7s linear infinite; }
@keyframes couler { to { stroke-dashoffset: -38; } }
@media (prefers-reduced-motion: reduce) { .jet { animation: none; } }
</style>
