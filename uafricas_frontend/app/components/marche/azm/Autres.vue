<script setup lang="ts">
/** Les autres activités, au pied de chacune : ce qu'on y fait, son temps, ce qu'on y gagne. */
const props = defineProps<{ sauf?: string }>()
const { x } = useMarche()
const R = '/marche-africain'
const JEUX = [['camions', 'truck', `${R}/activites/camions`], ['mois', 'trophy', `${R}/activites/route-du-mois`], ['prix', 'tag', `${R}/activites/prix`], ['bloque', 'alert-triangle', `${R}/activites/ca-bloque`], ['prudence', 'shield-check', `${R}/prudence`], ['chances', 'map-2', `${R}/chances`], ['bourses', 'chart-candle', `${R}/bourses`]]
const liste = computed(() => JEUX.filter(j => (props.sauf ? j[0] !== props.sauf : j[0] !== 'bourses')))
</script>

<template>
  <section class="s"><div class="tt"><h2>{{ x(sauf ? 'jeux.autres' : 'jeux.toutes') }}</h2><p>{{ x('jeux.courtes') }}</p></div>
    <div class="g g3"><NuxtLink v-for="[k, i, v] in liste" :key="k" class="outil" :to="v"><MarcheAzmIcone :nom="i!" /><b>{{ x(`jeux.${k}`) }}</b><span>{{ x(`jeux.${k}_t`) }}</span><small class="rang serre" style="margin-top: auto; padding-top: .5rem"><MarcheAzmIcone nom="clock" />{{ x(`jeux.${k}_d`) }}</small><small class="rang serre"><MarcheAzmIcone nom="star" />{{ x(`jeux.${k}_g`) }}</small></NuxtLink></div></section>
</template>
