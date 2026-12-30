<script setup lang="ts">
import { AFRICA_VIEWBOX } from '~/utils/carteAfrique'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

/**
 * La carte des avis : l'Afrique du site, un visage par pays cherché, et la
 * diaspora en médaillons à côté. Les pays sont aussi en liste juste dessous :
 * la carte n'est jamais le seul chemin.
 */
const props = defineProps<{ pays: Array<{ code: string, nom: string, avis: number }>, visages?: AvisCarte[] }>()
const emit = defineEmits<{ choisir: [code: string] }>()
const { x, nomPays } = useAfroconnect()
const comptes = computed(() => Object.fromEntries(props.pays.map(p => [p.code, p.avis])))
const AF = new Set<string>(PAYS_AFRICAINS_ISO2)
const premier = (code: string) => props.visages?.find(a => a.pays?.code === code)
const diaspora = computed(() => props.pays.filter(p => !AF.has(p.code)).slice(0, 6))
/** Huit visages au plus : au-delà, ils se cachent les uns les autres. */
const surCarte = computed(() => props.pays.filter(p => AF.has(p.code) && premier(p.code)).slice(0, 8))
const [vx = 0, , vl = 100] = AFRICA_VIEWBOX.split(' ').map(Number)
const r = vl / 22
const couleur = (n: number) => (n > 5 ? '#A74916' : n > 1 ? '#DB8646' : n ? '#FFC24B' : '#F3E1D3')
</script>

<template>
  <div class="monde">
    <ClientOnly>
      <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="null" :couleur="couleur" @select="c => emit('choisir', c)">
        <template #calque="{ centres }">
          <g v-for="p in surCarte" :key="p.code" class="pin" @click="emit('choisir', p.code)">
            <template v-if="centres[p.code]">
              <circle :cx="centres[p.code]!.x" :cy="centres[p.code]!.y" :r="r" fill="#FFC24B" stroke="#8A3A0F" :stroke-width="r / 9" />
              <foreignObject :x="centres[p.code]!.x - r * 0.88" :y="centres[p.code]!.y - r * 0.88" :width="r * 1.76" :height="r * 1.76"><AfroconnectVisage :avis="premier(p.code)!" muet class="rondelle" /></foreignObject>
            </template>
          </g>
        </template>
      </CommonCarteAfriqueValeurs>
      <template #fallback><div class="attente" :data-x="vx" /></template>
    </ClientOnly>
    <div v-if="diaspora.length" class="dia">
      <button v-for="p in diaspora" :key="p.code" type="button" @click="emit('choisir', p.code)">
        <AfroconnectVisage v-if="premier(p.code)" :avis="premier(p.code)!" muet class="rondelle" /><MarcheAzmIcone v-else nom="map-pin" />
        <span>{{ nomPays(p.code, p.nom) }}<em v-if="p.avis > 1">{{ p.avis }}</em></span>
      </button>
    </div>
    <p v-if="!pays.length" class="nt">{{ x('carte.vide') }}</p>
  </div>
</template>
