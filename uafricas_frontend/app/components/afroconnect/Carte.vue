<script setup lang="ts">
import type { ResumeReactions } from '~/utils/reactionsFil'

/** Un avis dans une grille : le visage d'abord, puis le nom, le lieu et les mots. `grande` : le visage du jour. */
const props = defineProps<{ avis: AvisCarte, resume?: ResumeReactions, grande?: boolean }>()
const { x, nomLien, ouQuand, parQui, lienAvis } = useAfroconnect()
const reunis = computed(() => props.avis.etat === 'cloture')
</script>

<template>
  <article class="avc" :class="{ grande, reunis }">
    <div class="haut">
      <AfroconnectVisage :avis="avis" muet />
      <span class="jeton"><AfroconnectIcone :nom="avis.lien" :taille="24" />{{ reunis ? x('avis.retrouves') : nomLien(avis.lien) }}</span>
    </div>
    <div class="co">
      <p v-if="grande" class="surtitre">{{ x('accueil.du_jour') }}</p>
      <h3><NuxtLink :to="lienAvis(avis)">{{ avis.nom }}</NuxtLink></h3>
      <p class="ou"><b v-if="avis.lieu">{{ avis.lieu }}</b><span>{{ ouQuand(avis) }}</span></p>
      <p v-if="avis.mots" class="mots">{{ x('commun.cite', { texte: avis.mots }) }}</p>
      <p class="pied"><span>{{ parQui(avis) }}</span>
        <span v-if="resume?.total" class="rea"><FilAnimal v-for="a in resume.tetes" :key="a" :nom="a" :taille="24" /><em>{{ resume.total }}</em><span class="sr-only">{{ x('avis.reactions', { n: resume.total }, resume.total) }}</span></span>
        <span class="fle"><MarcheAzmIcone nom="arrow-right" class="sens" /></span>
      </p>
    </div>
  </article>
</template>
