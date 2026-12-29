<script setup lang="ts">
/**
 * La carte : l'Afrique, ou les Caraïbes et les Amériques avec leurs îles
 * agrandies. Elle se touche, mais double toujours une liste : au clavier et
 * au lecteur d'écran, c'est la liste qui sert.
 */
type Point = readonly [number, number]
export interface VoyageLibrafrica { cle: string, de: string, pays: string, vers?: Point }

const props = withDefaults(defineProps<{
  zone?: 'af' | 'am'
  /** Partie visible de la carte d'Afrique : x, y, largeur, hauteur. */
  cadre?: string
  /** Titres par pays, code en majuscules. */
  nombres?: Record<string, number>
  choix?: string
  voyages?: VoyageLibrafrica[]
  /** Le voyage mis en avant ; les autres restent en trait fin. */
  actif?: string
  bulles?: boolean
  /** Haïti rapprochée du continent, comme sur l'accueil. */
  haiti?: boolean
  /** Posée sur un fond clair. */
  clair?: boolean
  /** Des pays reliés deux à deux, codes en majuscules. */
  liens?: (readonly [string, string])[]
}>(), { zone: 'af', cadre: '386 350 270 258', nombres: () => ({}), choix: '', voyages: () => [], actif: '', bulles: false, haiti: false, liens: () => [] })
const emit = defineEmits<{ pays: [code: string], survol: [code: string] }>()
const { t } = useI18n()
const { nomPays } = useLibrafrica()

const HAITI: Point = [364, 428]
const centres = computed(() => (props.zone === 'am' ? AMERIQUES_LIBRAFRICA : AFRIQUE_LIBRAFRICA))
const centre = (code: string): Point | undefined => centres.value[code] ?? (props.haiti && code === 'ht' ? HAITI : undefined)
const n = (code: string) => props.nombres[code.toUpperCase()] ?? 0
const choisi = computed(() => props.choix.toLowerCase())
const pays = computed(() => Object.keys(centres.value).filter(c => props.zone === 'am' || c !== 'ht').map(code => ({
  code, ilot: props.zone === 'am' && ILOTS_LIBRAFRICA.includes(code), n: n(code),
})))
const ouvrir = (code: string) => emit('pays', code.toUpperCase())

/** Un arc léger, qui part de la ville et finit sur le pays. */
const arc = (a: Point, b: Point) => {
  const dx = b[0] - a[0], dy = b[1] - a[1], l = Math.hypot(dx, dy) || 1, k = Math.min(46, l * 0.28), s = dx < 0 ? 1 : -1
  return `M${a[0]} ${a[1]}Q${(a[0] + dx / 2 + dy / l * k * s).toFixed(1)} ${(a[1] + dy / 2 - dx / l * k * s).toFixed(1)} ${b[0]} ${b[1]}`
}
const ponts = computed(() => props.liens.flatMap(([a, b]) => { const x = centre(a.toLowerCase()), y = centre(b.toLowerCase()); return x && y ? [{ cle: `${a}-${b}`, d: arc(x, y) }] : [] }))
const traits = computed(() => props.voyages.flatMap((v) => {
  const depart = props.zone === 'am' ? (v.de === 'Montréal' ? MONTREAL_LIBRAFRICA : [2306, 64] as const) : VILLES_LIBRAFRICA[v.de]
  const fin = (props.zone === 'af' ? v.vers : undefined) ?? centre(v.pays.toLowerCase())
  return depart && fin && VILLES_LIBRAFRICA[v.de] ? [{ ...v, depart, fin, d: arc(depart, fin) }] : []
}))
/** Chaque ville une fois, penchée en haut. Écrite en Afrique, elle couvrirait les pays : son arc suffit. */
const villes = computed(() => [...new Map(traits.value.filter(v => props.zone === 'am' || v.depart[1] < 400).map(v => [v.de, v.depart])).entries()].map(([nom, [x, y]]) => {
  if (props.zone === 'am') return { nom, x, y, pose: `translate(${x - 4} ${y - 6})`, ancre: x > 2250 ? 'end' as const : 'start' as const }
  return x < 400 ? { nom, x, y, pose: `translate(${x - 4} ${y - 6})`, ancre: 'start' as const } : { nom, x, y, pose: y < 345 ? `translate(${x + 1.5} ${y - 4}) rotate(-52)` : `translate(${x + 5} ${y + 3})`, ancre: 'start' as const }
}))

/** Les îles, dans leur cadre agrandi : noms écrits à côté d'elles. */
const LOUPE = '2143 124 88 61'
const NOMS: [string, number, number, 'middle' | 'end'][] = [['cu', 5, -5, 'middle'], ['bs', 3, -2, 'middle'], ['ht', -3, -3.6, 'middle'], ['do', 5, -5.6, 'middle'], ['pr', 7, -2.6, 'middle'], ['jm', -1, 6.2, 'middle'], ['gp', -2.5, 0.8, 'end'], ['mq', -2.5, 1.2, 'end'], ['bb', -1, 5, 'middle'], ['tt', -4, 1.5, 'end']]
const nomIle = (c: string) => (c === 'do' ? t('librafrica.carte.rep_dom') : c === 'tt' ? t('librafrica.carte.trinite') : nomPays(c))
const pres = computed(() => pays.value.filter(({ code }) => { const p = centre(code)!; return p[0] > 2125 && p[0] < 2240 && p[1] > 110 && p[1] < 200 }))
const fichier = computed(() => `/librafrica/carte-${props.zone}.svg`)

// Le point qui voyage : lancé à la main, l'animation d'un SVG déjà affiché ne repart pas seule.
const marche = ref<SVGAnimationElement[]>()
const trajet = computed(() => traits.value.find(v => v.cle === props.actif))
watch(trajet, async () => {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return
  await nextTick()
  marche.value?.[0]?.beginElement?.()
}, { flush: 'post' })
</script>

<template>
  <svg :viewBox="zone === 'am' ? '2000 0 312 342' : cadre" class="lib-carte block w-full" :class="{ claire: clair }" role="img" :aria-label="t(`librafrica.carte.${zone}`)" direction="ltr">
    <use v-if="zone === 'am'" :href="`${fichier}#fond`" class="fond" />
    <g v-for="p in pays" :key="p.code" class="pays" :class="{ plein: p.n, choix: choisi === p.code }" @click="ouvrir(p.code)" @pointerenter="emit('survol', p.code.toUpperCase())">
      <title>{{ nomPays(p.code) }}{{ p.n ? `, ${t('librafrica.titres', { n: p.n }, p.n)}` : '' }}</title>
      <circle v-if="p.ilot" :cx="centre(p.code)![0]" :cy="centre(p.code)![1]" r="1.5" />
      <use v-else :href="`${fichier}#${p.code}`" />
    </g>
    <g v-if="haiti" class="pays" :class="{ plein: n('ht') }" @click="ouvrir('ht')"><title>{{ nomPays('ht') }}</title><use href="/librafrica/pays/ht.svg#p" /><text x="352" y="449" class="nom">{{ nomPays('ht') }}</text></g>

    <path v-for="v in ponts" :key="v.cle" :d="v.d" class="pont" />
    <path v-for="v in traits" :key="v.cle" :d="v.d" class="arc" :class="{ actif: !actif || v.cle === actif, trace: v.cle === actif || !actif }" pathLength="1" />
    <template v-if="actif"><circle v-for="v in traits" :key="v.cle" :cx="v.fin[0]" :cy="v.fin[1]" r="2.6" class="point" /></template>
    <g v-for="v in villes" :key="v.nom" class="ville"><circle :cx="v.x" :cy="v.y" r="2.1" /><text :transform="v.pose" :text-anchor="v.ancre" class="nom">{{ v.nom }}</text></g>
    <circle v-for="v in trajet ? [trajet] : []" :key="v.cle" r="3.8" class="voyageur" cx="0" cy="0" :transform="`translate(${v.fin[0]} ${v.fin[1]})`"><animateMotion ref="marche" :path="arc([v.depart[0] - v.fin[0], v.depart[1] - v.fin[1]], [0, 0])" dur="1.5s" begin="indefinite" calcMode="spline" keyTimes="0;1" keySplines=".45 0 .55 1" /></circle>

    <template v-if="bulles">
      <g v-for="p in pays.filter(x => x.n)" :key="`b-${p.code}`" class="bulle" :class="{ choix: choisi === p.code, loin: choisi && choisi !== p.code }" @click="ouvrir(p.code)" @pointerenter="emit('survol', p.code.toUpperCase())">
        <circle :cx="centre(p.code)![0]" :cy="centre(p.code)![1]" :r="4.6 + Math.min(Math.sqrt(p.n), 6) * 1.15" /><text :x="centre(p.code)![0]" :y="centre(p.code)![1] + 2.3" text-anchor="middle">{{ p.n }}</text>
      </g>
    </template>

    <template v-if="zone === 'am'">
      <path d="M2143 124H2231V185H2143ZM2143 185L2004 226M2231 185L2150 226" class="renvoi" />
      <g class="iles">
        <rect x="2004" y="226" width="146" height="101" rx="4" />
        <svg x="2004" y="226" width="146" height="101" :viewBox="LOUPE">
          <g v-for="p in pres" :key="p.code" class="pays" :class="{ plein: p.n, choix: choisi === p.code }" @click="ouvrir(p.code)" @pointerenter="emit('survol', p.code.toUpperCase())">
            <title>{{ nomPays(p.code) }}</title>
            <circle v-if="p.ilot" :cx="centre(p.code)![0]" :cy="centre(p.code)![1]" r="1.15" />
            <use v-else :href="`${fichier}#${p.code}`" />
          </g>
          <text v-for="[c, x, y, ancre] in NOMS" :key="c" :x="centre(c)![0] + x" :y="centre(c)![1] + y" :text-anchor="ancre" class="nom">{{ nomIle(c) }}</text>
        </svg>
      </g>
    </template>
  </svg>
</template>

<style scoped>
.lib-carte { --vide: color-mix(in srgb, var(--color-af-or) 24%, var(--color-af-chocolat)); --mer: var(--color-af-chocolat-fonce); color: var(--color-af-surface); }
.pays { fill: var(--vide); stroke: var(--mer); stroke-width: .7; cursor: pointer; }
.pays.plein { fill: var(--color-af-sable); }
.pays:hover, .pays.choix { fill: var(--color-af-or); }
.fond { fill: color-mix(in srgb, var(--color-af-or) 8%, var(--color-af-chocolat)); }
.claire { --vide: var(--color-af-sable); --mer: var(--color-af-fond); color: var(--color-af-encre); }
.claire .pays { fill: color-mix(in srgb, var(--color-af-or) 30%, var(--color-af-bordure)); }
.claire .pays.plein { fill: var(--color-af-chocolat); }
.claire .pays:hover { fill: var(--color-af-or); }
.nom { fill: currentColor; stroke: none; font: 600 8.4px 'Source Sans 3', sans-serif; pointer-events: none; }
.arc { fill: none; stroke: var(--color-af-or); stroke-width: 1; opacity: .45; pointer-events: none; }
.arc.actif { stroke-width: 2; opacity: 1; }
.arc.trace { stroke-dasharray: 1; animation: lib-trace 1.5s ease-in-out both; }
.pont { fill: none; stroke: var(--color-af-vert); stroke-width: 1.4; stroke-dasharray: 4 3; stroke-linecap: round; pointer-events: none; }
.point { fill: var(--mer); stroke: var(--color-af-sable); stroke-width: 1; pointer-events: none; }
.ville { fill: currentColor; pointer-events: none; }
.voyageur { fill: var(--color-af-or); stroke: var(--color-af-surface); pointer-events: none; }
.bulle { cursor: pointer; }
.bulle circle { fill: var(--color-af-chocolat); stroke: currentColor; stroke-width: 1.1; }
.bulle text { fill: currentColor; font: 600 6.6px 'Source Sans 3', sans-serif; }
.bulle.choix circle { fill: var(--color-af-chocolat-fonce); }
.bulle.loin { opacity: .6; }
.renvoi { fill: none; stroke: var(--color-af-or); stroke-width: .6; stroke-dasharray: 2 2; opacity: .7; pointer-events: none; }
.iles rect { fill: var(--color-af-chocolat-fonce); stroke: var(--color-af-or); }
.iles .pays { stroke-width: .25; }
.iles .nom { font-size: 4.1px; }
@keyframes lib-trace { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
@media (prefers-reduced-motion: reduce) { .arc.trace { animation: none; } }
</style>
