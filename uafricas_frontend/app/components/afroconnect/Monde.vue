<script setup lang="ts">
import { AFRICA_VIEWBOX } from '~/utils/carteAfrique'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

/**
 * La carte des avis : l'Afrique du site, un visage par pays cherché, et la
 * diaspora en médaillons à côté. Les pays sont aussi en liste juste dessous :
 * la carte n'est jamais le seul chemin.
 */
const props = defineProps<{ pays: Array<{ code: string, nom: string, avis: number }>, visages?: AvisCarte[], zoom?: boolean }>()
const emit = defineEmits<{ choisir: [code: string] }>()
const { x, nomPays } = useAfroconnect()
const comptes = computed(() => Object.fromEntries(props.pays.map(p => [p.code, p.avis])))
const AF = new Set<string>(PAYS_AFRICAINS_ISO2)
const premier = (code: string) => props.visages?.find(a => a.pays?.code === code)
const diaspora = computed(() => props.pays.filter(p => !AF.has(p.code)).slice(0, 6))
/** Dix pays au plus : au-delà, les visages se cachent. Tant qu'il y a peu de pays, chacun en montre jusqu'à trois. */
const surCarte = computed(() => {
  const l = props.pays.filter(p => AF.has(p.code) && premier(p.code)).slice(0, 10)
  const n = l.length < 4 ? 3 : 1
  return l.map(p => ({ ...p, tetes: (props.visages ?? []).filter(a => a.pays?.code === p.code).slice(0, n) }))
})
const [vx = 0, , vl = 100] = AFRICA_VIEWBOX.split(' ').map(Number)
const r = vl / 16
/** Seul, le visage est sur son pays ; à plusieurs, ils s'en écartent, reliés par un trait. */
const PLACES = [[0, 0], [-2.5, 0.6], [-0.9, 2.5]] as const
const place = (c: { x: number, y: number }, i: number) => ({ x: c.x + PLACES[i]![0] * r, y: c.y + PLACES[i]![1] * r })
/** Carte agrandie : on approche par paliers, puis on fait glisser. Le centre reste au centre. */
const z = ref(1)
const cadre = ref<HTMLElement | null>(null)
const approcher = async (pas: number) => {
  const c = cadre.value
  const avant = c ? [(c.scrollLeft + c.clientWidth / 2) / c.scrollWidth, (c.scrollTop + c.clientHeight / 2) / c.scrollHeight] : [0.5, 0.5]
  z.value = Math.min(4, Math.max(1, z.value + pas))
  await nextTick()
  if (c) c.scrollTo(avant[0]! * c.scrollWidth - c.clientWidth / 2, avant[1]! * c.scrollHeight - c.clientHeight / 2)
}
const couleur = (n: number) => (n ? '#FFC24B' : '#F7E3CF')
</script>

<template>
  <div class="monde">
    <div ref="cadre" class="cadre" :class="{ pres: z > 1 }" :style="{ '--z': z }" :tabindex="z > 1 ? 0 : undefined" :role="z > 1 ? 'region' : undefined" :aria-label="z > 1 ? x('carte.titre') : undefined"><ClientOnly>
      <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="null" :couleur="couleur" @select="c => emit('choisir', c)">
        <template #calque="{ centres }">
          <g v-for="p in surCarte" :key="p.code" class="pin" @click="emit('choisir', p.code)">
            <template v-if="centres[p.code]">
              <line v-for="i in p.tetes.length - 1" :key="i" :x1="centres[p.code]!.x" :y1="centres[p.code]!.y" :x2="place(centres[p.code]!, i).x" :y2="place(centres[p.code]!, i).y" stroke="#FFC24B" :stroke-width="r / 9" :stroke-dasharray="`${r / 60} ${r / 4}`" stroke-linecap="round" />
              <template v-for="(v, i) in p.tetes" :key="v.id">
                <circle :cx="place(centres[p.code]!, i).x" :cy="place(centres[p.code]!, i).y" :r="r" fill="#FFC24B" />
                <foreignObject :x="place(centres[p.code]!, i).x - r * 0.88" :y="place(centres[p.code]!, i).y - r * 0.88" :width="r * 1.76" :height="r * 1.76"><AfroconnectVisage :avis="v" muet class="rondelle" /></foreignObject>
              </template>
              <template v-if="p.avis > p.tetes.length"><circle :cx="centres[p.code]!.x + r * .85" :cy="centres[p.code]!.y - r * .75" :r="r * .5" fill="#187A18" stroke="#FFFDF8" :stroke-width="r / 11" /><text :x="centres[p.code]!.x + r * .85" :y="centres[p.code]!.y - r * .75" :font-size="r * .6" text-anchor="middle" dominant-baseline="central">{{ p.avis }}</text></template>
            </template>
          </g>
        </template>
      </CommonCarteAfriqueValeurs>
      <template #fallback><div class="attente" :data-x="vx" /></template>
    </ClientOnly></div>
    <div v-if="zoom" class="loupe"><button type="button" :aria-label="x('carte.plus')" :title="x('carte.plus')" :disabled="z >= 4" @click="approcher(1)">+</button><button type="button" :aria-label="x('carte.moins')" :title="x('carte.moins')" :disabled="z <= 1" @click="approcher(-1)">−</button></div>
    <div v-if="diaspora.length" class="dia">
      <button v-for="p in diaspora" :key="p.code" type="button" @click="emit('choisir', p.code)">
        <AfroconnectVisage v-if="premier(p.code)" :avis="premier(p.code)!" muet class="rondelle" /><MarcheAzmIcone v-else nom="map-pin" />
        <span>{{ nomPays(p.code, p.nom) }}<em v-if="p.avis > 1">{{ p.avis }}</em></span>
      </button>
    </div>
    <p v-if="!pays.length" class="nt">{{ x('carte.vide') }}</p>
  </div>
</template>
