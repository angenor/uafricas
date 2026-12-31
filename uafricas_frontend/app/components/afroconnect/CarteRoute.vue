<script setup lang="ts">
import { AFRICA_VIEWBOX } from '~/utils/carteAfrique'

/** Ma route sur l'Afrique : un repère par pays, avec les numéros de ses étapes. Le toucher montre qui y était. */
const props = defineProps<{ etapes: EtapeRoute[], ici: string[], zoom?: boolean }>()
const emit = defineEmits<{ choisir: [code: string] }>()
const { x, nomPays } = useAfroconnect()
const RAYON = Number(AFRICA_VIEWBOX.split(' ')[2]) / 22
const comptes = computed(() => Object.fromEntries([...new Set(props.etapes.map(e => e.pays).filter(Boolean))].map(c => [c, props.etapes.filter(e => e.pays === c).length])))
const teinte = (n: number, iso: string) => (props.ici.includes(iso.toLowerCase()) ? '#FFC24B' : n ? '#DB8646' : '#F3E1D3')
const reperes = computed(() => Object.keys(comptes.value).map(c => ({ c: c as string, n: props.etapes.map((e, i) => (e.pays === c ? i + 1 : 0)).filter(Boolean) })))
</script>

<template>
  <div class="monde"><AfroconnectLoupe :zoom="zoom"><ClientOnly>
    <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="ici[0] ?? null" :couleur="teinte" :est-cliquable="() => false"><template #calque="{ centres }">
      <g v-for="p in reperes" :key="p.c" class="repere-carte" role="button" tabindex="0" :aria-label="x('route.qui_a', { lieu: nomPays(p.c) })" @click="emit('choisir', p.c)" @keydown.enter.prevent="emit('choisir', p.c)" @keydown.space.prevent="emit('choisir', p.c)"><template v-if="centres[p.c]"><circle :cx="centres[p.c]!.x" :cy="centres[p.c]!.y" :r="RAYON" /><text :x="centres[p.c]!.x" :y="centres[p.c]!.y" :font-size="RAYON * (p.n.length > 2 ? .7 : 1)" text-anchor="middle" dominant-baseline="central">{{ p.n.length > 3 ? `${p.n[0]}…` : p.n.join(', ') }}</text></template></g>
    </template></CommonCarteAfriqueValeurs>
  </ClientOnly></AfroconnectLoupe></div>
</template>
