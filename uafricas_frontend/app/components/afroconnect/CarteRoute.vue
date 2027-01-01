<script setup lang="ts">
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { AFRICA_VIEWBOX } from '~/utils/carteAfrique'

/**
 * Ma route sur l'Afrique : un repère par pays, avec les numéros de ses étapes,
 * et les traces de ceux qui y étaient au même moment. Les pays d'ailleurs
 * (France, Canada…) se lisent sous la carte : le toucher montre qui y était.
 */
const props = defineProps<{ etapes: EtapeRoute[], ici: string[], traces?: Record<string, number>, zoom?: boolean }>()
const emit = defineEmits<{ choisir: [code: string] }>()
const { x, nomPays } = useAfroconnect()
const RAYON = Number(AFRICA_VIEWBOX.split(' ')[2]) / 26
const AFRIQUE = new Set<string>(PAYS_AFRICAINS_ISO2)
const comptes = computed(() => Object.fromEntries([...new Set(props.etapes.map(e => e.pays).filter(Boolean))].map(c => [c, props.etapes.filter(e => e.pays === c).length])))
const teinte = (n: number, iso: string) => (props.ici.includes(iso.toLowerCase()) ? '#FFC24B' : n ? '#DB8646' : '#F3E1D3')
const reperes = computed(() => Object.keys(comptes.value).map((c) => {
  const n = props.etapes.map((e, i) => (e.pays === c ? i + 1 : 0)).filter(Boolean)
  const texte = n.length > 4 ? `${n.slice(0, 3).join(' · ')} +${n.length - 3}` : n.join(' · ')
  return { c, texte, la: props.traces?.[c] ?? 0, demi: Math.max(RAYON, texte.length * RAYON * .27 + RAYON * .45) }
}))
const ailleurs = computed(() => reperes.value.filter(p => !AFRIQUE.has(p.c)))
type Centres = Record<string, { x: number, y: number }>
/** Deux pays voisins : leurs repères s'écartent jusqu'à ne plus se couvrir, reliés à leur pays par un trait. */
const places = (centres: Centres) => {
  const l = reperes.value.filter(p => centres[p.c]).map(p => ({ ...p, x0: centres[p.c]!.x, y0: centres[p.c]!.y, x: centres[p.c]!.x, y: centres[p.c]!.y }))
  for (let tour = 0; tour < 40; tour++) {
    let bouge = false
    for (const [i, a] of l.entries()) for (const b of l.slice(i + 1)) {
      const dx = b.x - a.x, dy = b.y - a.y
      const mx = a.demi + b.demi + 1 - Math.abs(dx), my = RAYON * 2 + 1 + (a.la || b.la ? RAYON : 0) - Math.abs(dy)
      if (mx <= 0 || my <= 0) continue
      bouge = true
      if (mx < my) { const s = (dx < 0 ? -1 : 1) * mx / 2; a.x -= s; b.x += s }
      else { const s = (dy < 0 ? -1 : 1) * my / 2; a.y -= s; b.y += s }
    }
    if (!bouge) break
  }
  return l
}
const libelle = (p: { c: string, la: number }) => [x('route.qui_a', { lieu: nomPays(p.c) }), p.la ? x('route.y_etaient', { n: p.la }, p.la) : ''].filter(Boolean).join('. ')
</script>

<template>
  <div class="monde"><AfroconnectLoupe :zoom="zoom"><ClientOnly>
    <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="ici[0] ?? null" :couleur="teinte" :est-cliquable="() => false"><template #calque="{ centres }">
      <g v-for="p in places(centres)" :key="p.c" class="repere-carte" role="button" tabindex="0" :aria-label="libelle(p)" @click="emit('choisir', p.c)" @keydown.enter.prevent="emit('choisir', p.c)" @keydown.space.prevent="emit('choisir', p.c)">
        <template v-if="Math.hypot(p.x - p.x0, p.y - p.y0) > RAYON * .6"><line :x1="p.x0" :y1="p.y0" :x2="p.x" :y2="p.y" /><circle class="point" :cx="p.x0" :cy="p.y0" :r="RAYON * .22" /></template>
        <rect :x="p.x - p.demi" :y="p.y - RAYON" :width="p.demi * 2" :height="RAYON * 2" :rx="RAYON" />
        <text :x="p.x" :y="p.y" :font-size="RAYON * .95" text-anchor="middle" dominant-baseline="central">{{ p.texte }}</text>
        <g v-if="p.la" class="la" :transform="`translate(${p.x + p.demi - RAYON * .3} ${p.y + RAYON * .95}) scale(${RAYON / 10})`"><rect x="-10" y="-6" :width="p.la > 9 ? 24 : 19" height="12" rx="6" /><path d="M-5.2-1.2a1.9 1.9 0 1 0 0-3.8 1.9 1.9 0 0 0 0 3.8zM-8.4 3.6c0-2 1.4-3.5 3.2-3.5S-2 1.600-2 3.600z" /><text x="-.2" y=".3" font-size="8.500" dominant-baseline="central">{{ p.la }}</text></g>
      </g>
    </template></CommonCarteAfriqueValeurs>
  </ClientOnly></AfroconnectLoupe>
    <div v-if="ailleurs.length" class="ailleurs" role="group" :aria-label="x('route.ailleurs')"><b>{{ x('route.ailleurs') }}</b><button v-for="p in ailleurs" :key="p.c" type="button" :class="{ ici: ici.includes(p.c) }" :aria-label="libelle(p)" @click="emit('choisir', p.c)"><em>{{ p.texte }}</em>{{ nomPays(p.c) }}<span v-if="p.la"><MarcheAzmIcone nom="user" />{{ p.la }}</span></button></div>
  </div>
</template>
