<script setup lang="ts">
/** Les organisations d'un pays, en liste : leur fiche s'ouvre sur place. */
import type { ActeurAPI } from '~/composables/useZlecaf'
import { ICONE_ACTEUR } from '~/marche/metiers'

withDefaults(defineProps<{ acteurs: ActeurAPI[], compact?: boolean }>(), { compact: false })
const { x } = useMarche()
const vu = ref<ActeurAPI | null>(null)
</script>

<template>
  <ul class="lg"><li v-for="a in acteurs" :key="a.id"><button type="button" class="tout" @click="vu = a"><MarcheAzmIcone :nom="ICONE_ACTEUR[a.type_acteur] ?? 'building'" /><span><b>{{ a.nom }}</b><small>{{ a.type_acteur === 'autre_metier' && a.metier_libre ? a.metier_libre : x(`metiers.${a.type_acteur}`) }}</small></span></button></li></ul>
  <MarcheAzmFenetre v-if="vu" :model-value="true" :titre="vu.nom" @update:model-value="vu = null"><MarcheAzmFiche :acteur="vu" /></MarcheAzmFenetre>
</template>
