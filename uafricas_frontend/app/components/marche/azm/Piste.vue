<script setup lang="ts">
/** Une piste d'investissement : le besoin lu dans les échanges, trois tailles. Aucun gain promis. */
import { FILIERE_PISTE } from '~/marche/pistes'

defineProps<{ piste: { cle: string, icone: string, valeur: number | null, source?: string }, pays?: string }>()
const { x, nom, nb, montant } = useMarche()
</script>

<template>
  <article class="c form" style="align-content: start; grid-template-rows: auto auto 1fr auto">
    <h3 class="rang serre"><span class="rond"><MarcheAzmIcone :nom="piste.icone" /></span>{{ x(`investir.pistes.${piste.cle}.titre`) }}</h3>
    <p>{{ piste.valeur !== null && pays ? x(`investir.pistes.${piste.cle}.ici`, { pays: nom(pays), v: piste.cle === 'transit' ? piste.valeur : montant(piste.valeur) }, piste.cle === 'transit' ? piste.valeur : nb(pays)) : x(`investir.pistes.${piste.cle}.texte`) }}</p>
    <ul class="lg" style="font-size: .95rem"><li v-for="t in ['petit', 'moyen', 'grand']" :key="t" style="align-items: start"><b style="flex: 0 0 4rem; color: var(--azm-terre)">{{ x(`investir.${t}`) }}</b><span>{{ x(`investir.pistes.${piste.cle}.${t}`) }}</span></li></ul>
    <div class="rang"><NuxtLink class="b" :to="{ path: '/marche-africain/publier', query: { genre: 'investit', produit: FILIERE_PISTE[piste.cle], de: pays || undefined, piste: piste.cle } }">{{ x('investir.jy_vais') }}</NuxtLink><a v-if="piste.source" class="l" :href="piste.source" target="_blank" rel="noopener">{{ x('commun.source') }}</a></div>
  </article>
</template>
