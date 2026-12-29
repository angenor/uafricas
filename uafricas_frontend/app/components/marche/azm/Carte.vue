<script setup lang="ts">
/**
 * La carte d'Afrique d'AfroZmarket : pays colorés par classe (`teintes`), routes
 * courbes du départ (vert) à l'arrivée (brun), petites îles cerclées, Sahara
 * occidental en pointillé comme sur la carte de l'ONU.
 * Elle ne porte jamais seule une information : une liste ou un choix de pays la double.
 */
import World from '@svg-maps/world'
import { CODES } from '~/marche/calculs'

interface Lieu { id: string, path: string }
const props = withDefaults(defineProps<{
  nom: string
  teintes?: Record<string, string>
  routes?: Array<[string, string]>
  fixe?: boolean
  /** viewBox imposée ; sinon le continent, ou la route si `cadrer`. */
  cadre?: string
  cadrer?: [string, string]
  /** Centre la carte sur un pays et écrit le nom de ses voisins. */
  sur?: string
  camion?: boolean
  /** Carte ouverte en grand (`CarteGrande`) : taille des noms, dans l'unité de la carte ; 0 sinon. */
  loupe?: number
}>(), { teintes: () => ({}), routes: () => [], fixe: false, cadre: '', cadrer: undefined, sur: '', camion: false, loupe: 0 })
const emit = defineEmits<{ choisir: [pays: string], ouvrir: [pays: string] }>()

const { nom: nomPays, x: texte } = useMarche()
const grande = ref(false)
const TRACES: Record<string, string> = Object.fromEntries((World as { locations: Lieu[] }).locations.map(l => [l.id, l.path]))
const pays = CODES.filter(c => TRACES[c])
const ILES: Record<string, number> = { cv: 5.6, km: 5, mu: 5, sc: 5, st: 4.6 }
/** Centre lisible des pays dont la boîte englobante trompe. */
const CENTRES: Record<string, [number, number]> = { sn: [424, 420], bj: [482, 436], tg: [476, 440], cm: [499, 452], gm: [422, 425], gw: [424, 430], cg: [506, 467], so: [602, 446], ml: [458, 418], cd: [531, 468] }

/** Contours d'un tracé, lus sans le navigateur (chemins relatifs « m … l … z »). */
const contours = (d: string): Array<Array<[number, number]>> => {
  const tous: Array<Array<[number, number]>> = []
  let x = 0; let y = 0; let x0 = 0; let y0 = 0
  // « e » est un exposant (-10e-4), jamais une commande.
  for (const [, cmd, suite] of d.matchAll(/([a-df-z])([^a-df-z]*)/gi)) {
    const n = (suite!.match(/-?\d*\.?\d+(?:e-?\d+)?/g) ?? []).map(Number)
    const rel = cmd === cmd!.toLowerCase()
    const c = cmd!.toLowerCase()
    if (c === 'z') { x = x0; y = y0; continue }
    const pas = c === 'h' || c === 'v' ? 1 : c === 'c' ? 6 : c === 's' || c === 'q' ? 4 : 2
    for (let i = 0; i + pas <= n.length; i += pas) {
      const px = c === 'v' ? (rel ? 0 : x) : n[i + pas - (c === 'h' ? 1 : 2)]!
      const py = c === 'h' ? (rel ? 0 : y) : n[i + pas - 1]!
      x = rel ? x + px : px
      y = rel ? y + py : py
      if (c === 'm' && i === 0) { x0 = x; y0 = y; tous.push([]) }
      tous.at(-1)!.push([x, y])
    }
  }
  return tous
}
const boite = (d: string): [number, number, number, number] => {
  const p = contours(d).flat()
  const [xs, ys] = [p.map(q => q[0]), p.map(q => q[1])]
  const [g, h] = [Math.min(...xs), Math.min(...ys)]
  return [g, h, Math.max(...xs) - g, Math.max(...ys) - h]
}
/** Centre de gravité du plus grand morceau d'un pays : là où son nom se lit le mieux. */
const milieu = (c: string): [number, number] => {
  let mieux = { a: 0, x: 0, y: 0 }
  for (const p of contours(TRACES[c]!)) {
    let [a, sx, sy] = [0, 0, 0]
    p.forEach(([u, v], i) => { const [w, z] = p[(i + 1) % p.length]!; const k = u * z - w * v; a += k; sx += (u + w) * k; sy += (v + z) * k })
    if (Math.abs(a) > Math.abs(mieux.a)) mieux = { a, x: sx / (3 * a), y: sy / (3 * a) }
  }
  return mieux.a ? [mieux.x, mieux.y] : centre(c)
}
const BOITES = Object.fromEntries(pays.map(c => [c, boite(TRACES[c]!)]))
const centre = (c: string): [number, number] => CENTRES[c] ?? [BOITES[c]![0] + BOITES[c]![2] / 2, BOITES[c]![1] + BOITES[c]![3] / 2]

const arc = (a: string, b: string) => {
  const [x, y] = centre(a)
  const [u, v] = centre(b)
  const d = Math.hypot(u - x, v - y) || 1
  const k = Math.min(48, d * 0.34 + 6)
  const s = u < x ? 1 : -1
  return `M${x} ${y}Q${((x + u) / 2 + (v - y) / d * k * s).toFixed(1)} ${((y + v) / 2 - (u - x) / d * k * s).toFixed(1)} ${u} ${v}`
}
const vue = computed(() => {
  if (props.cadre) return props.cadre
  if (props.sur && BOITES[props.sur]) {
    const [x, y, w, h] = BOITES[props.sur]!
    const m = Math.max(24, h * 1.5, w * 1.5 / 1.75)
    return `${x + w / 2 - m * 0.875} ${y + h / 2 - m / 2} ${m * 1.75} ${m}`
  }
  if (props.cadrer?.every(c => BOITES[c])) {
    const [x, y] = centre(props.cadrer[0])
    const [u, v] = centre(props.cadrer[1])
    const w = Math.max(120, Math.abs(u - x) * 1.7, Math.abs(v - y) * 2.3 + 50)
    const h = w * 0.72
    return `${Math.max(400, Math.min((x + u) / 2 - w / 2, 655 - w))} ${Math.max(335, Math.min((y + v) / 2 - h / 2 - 6, 585 - h))} ${w} ${h}`
  }
  return '397 340 253 240'
})
const largeur = computed(() => Number(vue.value.split(' ')[2]))
const cercle = (c: string) => !!ILES[c] && largeur.value > (props.loupe ? 90 : 200)
const grossir = (c: string) => {
  const [x, y] = centre(c)
  const k = Math.max(1, ILES[c]! * 1.2 / Math.max(BOITES[c]![2], BOITES[c]![3]))
  return `translate(${x} ${y}) scale(${k.toFixed(2)}) translate(${-x} ${-y})`
}
/** Noms des voisins, quand ils tiennent dans leur pays. */
const etiquettes = computed(() => {
  if (!props.sur && !props.loupe) return []
  const [X, Y, W, H] = vue.value.split(' ').map(Number) as [number, number, number, number]
  const taille = props.loupe || H * 0.043
  const marge = props.loupe ? 0.03 : 0.15
  return pays.filter(c => c !== props.sur).map((c) => {
    const [x, y] = props.loupe ? milieu(c) : centre(c)
    return { c, x, y, taille, texte: nomPays(c), l: nomPays(c).length * taille * 0.53 }
  }).filter(e => e.l < BOITES[e.c]![2] * 1.02 && e.x - e.l / 2 > X + taille / 2 && e.x + e.l / 2 < X + W - taille / 2 && e.y > Y + H * marge && e.y < Y + H * (1 - marge))
})
const cible = (e: Event) => (e.target as Element).closest('[data-pays]')?.getAttribute('data-pays')
const cliquer = (e: Event) => { const c = !props.fixe && cible(e); if (c) emit('choisir', c) }
const doubler = (e: Event) => { const c = !props.fixe && cible(e); if (c) emit('ouvrir', c) }
</script>

<template>
  <div class="carte">
  <svg
    class="map" :class="{ fixe, loupe: !!loupe }" :viewBox="vue" :role="fixe ? 'img' : 'group'" :aria-label="nom"
    :preserveAspectRatio="sur ? 'xMidYMid slice' : 'xMidYMid meet'" @click="cliquer" @dblclick="doubler"
  >
    <template v-for="c in pays" :key="c">
      <circle v-if="cercle(c)" class="ild" :cx="centre(c)[0]" :cy="centre(c)[1]" :r="ILES[c]" />
      <path class="py" :class="[teintes[c], { ile: cercle(c) && !teintes[c] }]" :d="TRACES[c]" :data-pays="c" :transform="cercle(c) ? grossir(c) : undefined"><title v-if="!fixe">{{ nomPays(c) }}</title></path>
      <circle v-if="cercle(c)" class="il" :cx="centre(c)[0]" :cy="centre(c)[1]" :r="ILES[c]" :data-pays="c"><title v-if="!fixe">{{ nomPays(c) }}</title></circle>
    </template>
    <path v-if="TRACES.eh" class="py eh" :d="TRACES.eh"><title>{{ nomPays('eh') }}</title></path>
    <CommonFrontiereSaharaOccidental classe-trait="py" :remplissage="() => 'var(--azm-pays)'" :classe="c => c === 'ma' ? teintes.ma : 'eh'" trait="var(--color-af-surface)" />
    <text v-for="e in etiquettes" :key="e.c" :x="e.x" :y="e.y" text-anchor="middle" :font-size="e.taille">{{ e.texte }}</text>
    <template v-for="([a, b], i) in routes" :key="i">
      <path class="rt vif" :d="arc(a, b)" />
      <circle class="ra" :cx="centre(a)[0]" :cy="centre(a)[1]" r="4" />
      <circle class="rb" :cx="centre(b)[0]" :cy="centre(b)[1]" r="4" />
      <g v-if="camion" class="mob"><circle r="7" /><path d="M-4-2h5v4h-5zM1-1h2l1.5 1.5v1.5h-3.5z" /><animateMotion dur="5s" repeatCount="indefinite" :path="arc(a, b)" /></g>
    </template>
  </svg>
  <button v-if="!fixe && !sur && !loupe" type="button" class="agrandir sans-papier" :aria-label="texte('grande.titre')" :title="texte('grande.titre')" @click="grande = true"><MarcheAzmIcone nom="maximize" /><span>{{ texte('grande.agrandir') }}</span></button>
  <LazyMarcheAzmCarteGrande v-if="grande" :nom="nom" :teintes="teintes" :routes="routes" @choisir="emit('choisir', $event)" @fermer="grande = false" />
  </div>
</template>
