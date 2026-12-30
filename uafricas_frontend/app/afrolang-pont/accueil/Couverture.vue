<script setup lang="ts">
import type { DonneesCarte, LangueCarte } from './donnees'
import { useTextesCarte } from './textes'
import VignetteLangue from './VignetteLangue.vue'
import Presence from './Presence.vue'

/** Une salle en couverture : sa photo, sa langue, son pays, et qui s'y trouve. */
defineProps<{ donnees: DonneesCarte, langue: LangueCarte, presents: number, choisie: boolean, vite?: boolean }>()
const { nomPays } = useTextesCarte()
/** « Malgache (merina, betsileo) » : la précision attend la fiche. */
const court = (nom: string) => nom.replace(/ \(.*\)$/, '')
</script>

<template>
  <button type="button" class="ac-tuile" :aria-pressed="choisie">
    <VignetteLangue :donnees="donnees" :langue="langue" :vite="vite" voisins />
    <b>{{ court(langue.nom) }}</b>
    <small><span>{{ nomPays(langue.principal) }}</span><Presence :n="presents" /></small>
  </button>
</template>
