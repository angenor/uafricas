<script setup lang="ts">
/** Les autres applications d'AfricanS, réglées sur la route ou le pays que l'on regarde. */
defineProps<{ pays?: string }>()
const { x, nom } = useMarche()
</script>

<template>
  <section class="s">
    <div class="tt"><h2>{{ x('reseau.accompagne') }}</h2></div>
    <div class="g g3">
      <NuxtLink v-for="[i, k, v] in [['briefcase', 'expert', '/afrodiapertise'], ['books', 'etudes', pays ? `/bibliotheque/numerique?territoire=${pays}` : '/bibliotheque/numerique'], ['map-pin', 'pays', pays ? `/afripulse/pays/${pays}` : '/afripulse'], ['language', 'langues', '/afrolang'], ['calendar', 'ateliers', '/evenements'], ['coin', 'projets', '/africantives']]" :key="k" class="voisin" :to="v"><span class="rond"><MarcheAzmIcone :nom="i!" /></span><span><b>{{ x(`reseau.${k}`) }}</b><small>{{ pays && k === 'pays' ? x('reseau.pays_dit', { pays: nom(pays) }) : x(`reseau.${k}_t`) }}</small></span></NuxtLink>
    </div>
  </section>
</template>
