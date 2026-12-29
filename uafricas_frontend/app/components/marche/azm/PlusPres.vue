<script setup lang="ts">
/** « Et si on achetait plus près ? » : la part des achats faits en Afrique, face aux fournisseurs lointains. */
import HORS from '~/marche/donnees/hors-afrique.json'
import { CODES } from '~/marche/calculs'

const props = defineProps<{ depart?: string, seul?: boolean }>()
const { x, atlas, nom, nomFiliere, formaterNombre, nb, le } = useMarche()
const P = HORS.pays as unknown as Record<string, [number | null, Array<[string, number]>, string[]]>
const R = '/marche-africain'
const choisi = ref('')
const c = computed(() => (choisi.value || props.depart || 'ci'))
const palier = (p: string) => { const s = P[p]?.[0]; return s == null ? 't-0' : s < 8 ? 't-1' : s < 20 ? 't-2' : s < 40 ? 't-3' : 't-4' }
const teintes = computed(() => Object.fromEntries(CODES.map(p => [p, `${palier(p)}${p === c.value ? ' cerne' : ''}`])))
const peu = CODES.filter(p => P[p]?.[0] != null && P[p]![0]! < 20).length
const releves = CODES.filter(p => P[p]?.[0] != null).length
const pct = (n: number) => `${formaterNombre(n, { maximumFractionDigits: 1 })} %`
const lignes = computed(() => [['', P[c.value]?.[0] ?? null] as [string, number | null], ...(P[c.value]?.[1] ?? [])])
const max = computed(() => Math.max(1, ...lignes.value.map(l => l[1] ?? 0)))
const proches = computed(() => (P[c.value]?.[2] ?? []).map(f => ({ f, v: CODES.filter(p => p !== c.value).map(p => [p, atlas.value?.venteAfrique(p, z => z === f) ?? 0] as const).filter(z => z[1] >= 1).sort((a, b) => b[1] - a[1]).slice(0, 3) })).filter(z => z.v.length).slice(0, 4))
</script>

<template>
  <div class="c">
    <div class="g" :class="{ g73: !seul }">
      <div v-if="!seul"><MarcheAzmCarte :nom="x('plus_pres.carte')" :teintes="teintes" @choisir="choisi = $event" />
        <ul class="legende"><li v-for="[k, l] in [['t-1', 'moins_8'], ['t-2', 'de_8'], ['t-3', 'de_20'], ['t-4', 'plus_40'], ['t-0', 'rien']]" :key="k"><i :class="k" />{{ x(`plus_pres.${l}`) }}</li></ul></div>
      <div>
        <h2>{{ seul ? x('plus_pres.titre_pays', { pays: le(c) }, nb(c)) : x('plus_pres.titre') }}</h2>
        <p v-if="!seul" class="nt">{{ x('plus_pres.texte', { n: peu, total: releves }) }}</p>
        <div v-if="!seul" class="s2"><MarcheAzmChoixPays v-model="choisi" :libelle="x('commun.changer_pays')" :vide="nom(c)" /></div>
        <div class="barres s2"><p v-for="[p, v] in lignes" :key="p" :class="{ af: !p }"><span>{{ p ? nom(p) : x('commun.toute_afrique') }}</span><u><i :style="{ width: `${v == null ? 0 : Math.max(1.5, v / max * 100)}%` }" /></u><b>{{ v == null ? x('commun.pas_releve') : pct(v) }}</b></p></div>
        <template v-if="proches.length"><p class="nt s2">{{ x('plus_pres.aussi') }}</p><ul class="lg"><li v-for="z in proches" :key="z.f"><MarcheAzmIcone :filiere="z.f" /><b style="flex: 1">{{ nomFiliere(z.f) }}</b><NuxtLink v-for="[p] in z.v" :key="p" :to="`${R}/route/${p}-${c}?produit=${z.f}&sens=acheter`" :title="nom(p)" :aria-label="x('plus_pres.depuis', { produit: nomFiliere(z.f), pays: nom(p) })"><MarcheAzmDrapeau :pays="p" /></NuxtLink></li></ul></template>
        <NuxtLink v-if="!seul" class="l s2" :to="`${R}/zlecaf/${c}?onglet=achats`">{{ x('plus_pres.lui_vendre') }}</NuxtLink>
      </div>
    </div>
    <MarcheAzmSource>{{ x('plus_pres.source', { annee: HORS.annee }) }} <a class="l" :href="HORS.source" target="_blank" rel="noopener">BACI, OEC</a></MarcheAzmSource>
  </div>
</template>
