<script setup lang="ts">
/** Une place à prendre : ce pays achète déjà en Afrique, mais surtout ailleurs. */
import type { Place } from '~/marche/calculs'

const props = defineProps<{ place: Place }>()
const { x, nomFiliere, montant, le, nom } = useMarche()
const r = computed(() => props.place)
</script>

<template>
  <NuxtLink class="place" :to="`/marche-africain/route/${r.a}-${r.b}?produit=${r.f}`">
    <header><span class="rond"><MarcheAzmIcone :filiere="r.f" /></span><h3>{{ nomFiliere(r.f) }}</h3></header>
    <MarcheAzmPetiteRoute :de="r.a" :vers="r.b" />
    <span><span class="gros">{{ montant(r.v) }}</span><br><small>{{ x('commun.achetes_par', { pays: le(r.b) }) }}</small></span>
    <span class="pied">{{ x('commun.premier_fournisseur', { pays: nom(r.s[0]), p: Math.round(r.s[1]) }) }}</span>
  </NuxtLink>
</template>
