<script setup lang="ts">
import { COIFFES, LIEUX_PORTRAIT, portraitAuHasard, type Portrait } from '~/afroconnect/portrait'

/** Composer un visage : un onglet, quelques vignettes, et le portrait change. */
const p = defineModel<Portrait>({ required: true })
const { x } = useAfroconnect()
const ONGLETS = ['teint', 'coiffe', 'details', 'tenue', 'decor'] as const
const onglet = ref<typeof ONGLETS[number]>('teint')
type Cle = keyof Portrait
const DETAILS: Array<[Cle, string]> = [['m', 'sourire'], ['l', 'lunettes'], ['b', 'barbe'], ['e', 'boucles'], ['n', 'collier'], ['w', 'blancs']]
const poser = (k: Cle, v: number) => { p.value = { ...p.value, [k]: v } }
const GROUPES: Record<string, Array<{ k: Cle, n: number, nom: string, cadre: string }>> = {
  teint: [{ k: 's', n: 5, nom: 'teint', cadre: '70 60 160 190' }],
  coiffe: [{ k: 'h', n: 12, nom: 'coiffe', cadre: '30 2 240 240' }],
  tenue: [{ k: 'c', n: 4, nom: 'tenue', cadre: '10 190 280 150' }, { k: 't', n: 6, nom: 'tissu', cadre: '10 190 280 150' }],
  decor: [{ k: 'f', n: 6, nom: 'couleur', cadre: '0 0 300 340' }, { k: 'd', n: 14, nom: 'lieu', cadre: '0 0 300 340' }],
}
const etiquette = (g: string, i: number) => (g === 'coiffe' ? x(`dessin.h_${COIFFES[i]}`) : g === 'lieu' ? (i ? x(`decors.${LIEUX_PORTRAIT[i]}`) : x('dessin.sans_lieu')) : `${x(`dessin.${g}`)} ${i + 1}`)
</script>

<template>
  <div class="compo">
    <div class="puces" role="group" :aria-label="x('dessin.que')">
      <button v-for="o in ONGLETS" :key="o" type="button" :aria-pressed="onglet === o" @click="onglet = o">{{ x(`dessin.${o}`) }}</button>
      <button type="button" class="hasard" @click="p = portraitAuHasard()"><MarcheAzmIcone nom="refresh" />{{ x('dessin.hasard') }}</button>
    </div>
    <div v-if="onglet === 'details'" class="opts">
      <button v-for="[k, nom] in DETAILS" :key="k" type="button" :aria-pressed="!!p[k]" @click="poser(k, p[k] ? 0 : 1)"><AfroconnectPortrait :dessin="{ ...p, [k]: 1 }" :cadre="k === 'n' ? '60 160 180 180' : '60 70 180 180'" /><span>{{ x(`dessin.${nom}`) }}</span></button>
    </div>
    <template v-for="g in GROUPES[onglet] ?? []" v-else :key="g.k">
      <h3 v-if="(GROUPES[onglet] ?? []).length > 1">{{ x(`dessin.${g.nom}`) }}</h3>
      <div class="opts" role="group" :aria-label="x(`dessin.${g.nom}`)">
        <button v-for="i in g.n" :key="i" type="button" :aria-pressed="(p[g.k] ?? 0) === i - 1" :aria-label="etiquette(g.nom, i - 1)" :title="etiquette(g.nom, i - 1)" @click="poser(g.k, i - 1)"><AfroconnectPortrait :dessin="{ ...p, [g.k]: i - 1 }" :cadre="g.cadre" /></button>
      </div>
    </template>
  </div>
</template>
