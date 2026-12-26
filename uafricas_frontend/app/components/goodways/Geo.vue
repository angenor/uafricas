<script setup lang="ts">
import type { Zone } from '~/utils/goodways'
/**
 * Carte d'Afrique ou des Amériques. Le Sahara occidental est distinct, neutre
 * et à limite en tirets, comme sur la carte des Nations unies. Contours chargés
 * à la première carte affichée (105 Ko), jamais avec la page.
 */
export interface Pion { pays: string, dit: string, actif?: boolean, nb?: number, petit?: boolean }
interface Forme { id: string, d: string, c: [number | null, number | null], af?: boolean }
interface Ile { id: string, z: 'af' | 'am', x: number, y: number, r: number, ny: number, g: string, fil: string, d: string }

const props = defineProps<{ zone: Zone, titre: string, forts: string[], clairs: string[], pions: Pion[], arcs?: string[], cadre?: [number, number, number, number], cliquable?: readonly string[] }>()
const emit = defineEmits<{ choisir: [pays: string], pion: [i: number] }>()
const { nomPays } = useEcranGoodways()

const { data: geo } = useAsyncData('goodways-carte', () => $fetch<{ af: Forme[], am: Forme[], iles: Ile[] }>('/goodways/carte.json'), { server: false, lazy: true })
const vue = computed(() => props.cadre ?? [0, 0, 600, 640] as const)
const formes = computed(() => (geo.value ? (props.zone === 'afro' ? geo.value.am.filter(f => !props.cadre || !f.af) : geo.value.af).filter(f => f.d) : []))
const iles = computed(() => geo.value?.iles.filter(i => i.z === (props.zone === 'afro' ? 'am' : 'af')) ?? [])
const centres = computed(() => {
  const m = new Map<string, [number, number]>()
  if (props.zone === 'afro') m.set('gf', [304, 335])
  for (const f of formes.value) if (f.c?.[0] && !(props.zone === 'afro' && f.af)) m.set(f.id, f.c as [number, number])
  for (const i of iles.value) m.set(i.id, [i.x, i.y])
  return m
})
const ouvert = (id: string) => !!props.cliquable?.includes(id)
const ton = (f: Forme) =>
  f.id === 'eh' ? 'fill-af-fond' : props.forts.includes(f.id) ? 'fill-af-chocolat' : props.clairs.includes(f.id) ? 'fill-af-orange' : (props.zone === 'afro' && f.af) || (props.cliquable && !ouvert(f.id)) ? 'fill-af-bordure' : 'fill-af-sable-fonce'
const places = computed(() => props.pions.flatMap((p, i) => {
  const c = centres.value.get(p.pays)
  if (!c) return []
  const [x0, y0, w, h] = vue.value
  const memes = props.pions.slice(0, i).filter(q => q.pays === p.pays).length
  return [{ ...p, i, style: { left: `${(c[0] - x0) / w * 100 + memes * 12}%`, top: `${Math.max(c[1] - y0, h * 0.05) / h * 100}%` } }]
}))
const traits = computed(() => {
  const [de, ...vers] = props.arcs ?? []
  const a = de && centres.value.get(de)
  if (!a) return []
  return vers.flatMap((id) => {
    const b = centres.value.get(id)
    return b ? [`M${b[0]} ${b[1]}Q${(a[0] + b[0]) / 2 + (a[1] - b[1]) * 0.18} ${(a[1] + b[1]) / 2 - Math.abs(a[0] - b[0]) * 0.22 - 14} ${a[0]} ${a[1]}`] : []
  })
})
const toucher = (id: string) => { if (ouvert(id)) emit('choisir', id) }
</script>

<template>
  <div class="relative mx-auto w-full" dir="ltr" :style="{ aspectRatio: `${vue[2]}/${vue[3]}` }">
    <svg :viewBox="vue.join(' ')" role="img" :aria-label="titre" class="size-full">
      <path v-for="(f, i) in formes" :key="`${f.id}${i}`" :d="f.d" stroke-width="1.5" class="stroke-af-surface transition-colors duration-200" :class="[ton(f), ouvert(f.id) && 'cursor-pointer hover:opacity-80']" @click="toucher(f.id)"><title v-if="f.id !== 'x'">{{ nomPays(f.id) }}</title></path>
      <path v-for="f in formes.filter(g => g.id === 'eh')" :key="f.id" :d="f.d" fill="none" stroke-width="1.5" stroke-dasharray="4 4" class="pointer-events-none stroke-af-atone" />
      <path v-for="d in traits" :key="d" :d="d" fill="none" stroke-width="3.5" stroke-dasharray="2 9" stroke-linecap="round" class="pointer-events-none stroke-af-indigo" />
      <g v-for="i in iles" :key="i.id" :class="ouvert(i.id) && 'cursor-pointer'" @click="toucher(i.id)">
        <path v-if="i.fil" :d="i.fil" fill="none" stroke-width="1.2" stroke-dasharray="2 4" class="stroke-af-chocolat" />
        <circle :cx="i.x" :cy="i.y" :r="i.r" stroke-width="2.5" class="stroke-af-chocolat" :class="forts.includes(i.id) ? 'fill-af-chocolat' : clairs.includes(i.id) ? 'fill-af-orange' : 'fill-af-surface'" />
        <g :style="{ transform: i.g }"><path :d="i.d" :class="forts.includes(i.id) || clairs.includes(i.id) ? 'fill-af-surface' : 'fill-af-chocolat'" /></g>
        <text :x="i.x" :y="i.ny" text-anchor="middle" font-size="16" font-weight="700" class="fill-af-encre">{{ nomPays(i.id) }}</text>
      </g>
    </svg>
    <button v-for="p in places" :key="`${p.pays}${p.i}`" type="button" class="absolute grid size-11 -translate-x-1/2 -translate-y-1/2 place-items-center" :class="p.actif && 'z-10'" :style="p.style" :aria-label="p.dit" :aria-pressed="!!p.actif" @click="emit('pion', p.i)">
      <b v-if="p.nb" class="grid size-[25px] place-items-center rounded-full border-2 border-af-surface bg-af-vert text-sm leading-none text-af-surface">{{ p.nb }}</b>
      <GoodwaysDrapeau v-else :iso="p.pays" rond class="border-af-surface !ring-2" :class="p.actif ? '!size-[42px] border-[3px] !ring-af-chocolat' : p.petit ? '!size-6 border-2 !ring-af-bordure' : 'border-[3px] !ring-af-chocolat'" />
    </button>
  </div>
</template>
