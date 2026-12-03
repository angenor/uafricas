<script setup lang="ts">
/**
 * Les variantes d'un conte (FR-031) : le même récit chez d'autres peuples,
 * avec ce qui change et la source. La carte met en évidence les pays du conte
 * (chocolat) et ceux de ses variantes (vert).
 */
import type { PaysConteAPI, VarianteAPI } from '~/composables/useContes'

const props = defineProps<{ pays: PaysConteAPI[], variantes: VarianteAPI[] }>()

const comptes = computed<Record<string, number>>(() => {
  const c: Record<string, number> = {}
  for (const v of props.variantes) for (const p of v.pays) c[p.iso.toLowerCase()] = 1
  for (const p of props.pays) c[p.iso.toLowerCase()] = 2
  return c
})
// La carte éclaircit la couleur au survol : elle veut un hexadécimal, pas
// une variable CSS. Mêmes teintes que les jetons af-chocolat et af-vert.
const couleur = (valeur: number) => (valeur === 2 ? '#A74916' : valeur === 1 ? '#1C8C1C' : '#e5e7eb')
const libelleBulle = (valeur: number) => (valeur === 2 ? 'Le conte que vous avez lu' : 'Une variante')
</script>

<template>
  <section class="flex flex-col gap-4 rounded-lg border border-af-bordure bg-af-surface p-5" aria-labelledby="variantes-titre">
    <h2 id="variantes-titre" class="text-[20px] text-af-encre">Ce conte se raconte aussi ailleurs</h2>
    <div class="grid gap-5 md:grid-cols-[1fr_220px]">
      <ul class="flex flex-col gap-4">
        <li v-for="(v, i) in variantes" :key="i" class="flex flex-col gap-1">
          <p class="text-[15px] font-semibold text-af-encre">
            {{ v.peuple }}<template v-if="v.pays.length"> · <span class="font-normal text-af-atone">{{ v.pays.map(p => p.nom).join(', ') }}</span></template>
          </p>
          <p class="text-[15px]/[1.5] text-af-corps">{{ v.resume }}</p>
          <p class="text-[13px] text-af-atone">Source : {{ v.source }}</p>
        </li>
      </ul>
      <div class="flex flex-col gap-2">
        <ClientOnly>
          <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="null" :couleur="couleur" :libelle-bulle="libelleBulle" />
        </ClientOnly>
        <p class="flex flex-wrap gap-x-4 gap-y-1 text-[12px] text-af-atone">
          <span class="inline-flex items-center gap-1.5"><span class="size-3 rounded-sm bg-af-chocolat" />Ce conte</span>
          <span class="inline-flex items-center gap-1.5"><span class="size-3 rounded-sm bg-af-vert" />Variantes</span>
        </p>
      </div>
    </div>
  </section>
</template>
