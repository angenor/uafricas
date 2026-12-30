<script setup lang="ts">
/** Le cadre d'une activité : ce qu'on y fait, ce qu'elle apporte, et la suivante. */
const props = defineProps<{ cle: typeof ACTIVITES_AFC[number]['cle'], decor: string }>()
const { x } = useAfroconnect()
const i = ACTIVITES_AFC.findIndex(a => a.cle === props.cle)
const suivante = ACTIVITES_AFC[(i + 1) % ACTIVITES_AFC.length]!
useHead({ title: () => `${x(`activites.${props.cle}`)} | Afroconnect` })
useApercuSocial(() => ({ titre: x(`activites.${props.cle}`), description: x(`activites.${props.cle}_d`), type: 'website' }))
</script>

<template>
  <div class="w s2">
    <header class="enact" :class="`ton-${ACTIVITES_AFC[i]!.ton}`"><AfroconnectScene :nom="decor" />
      <div><small>{{ x(`activites.${cle}_g`) }}</small><h1>{{ x(`activites.${cle}`) }}</h1><p>{{ x(`activites.${cle}_d`) }}</p><p><b>{{ x(`activites.${cle}_b2`) }}</b></p></div>
      <NuxtLink :to="`/retrouve-amis/activites/${suivante.vers}`"><AfroconnectIcone :nom="suivante.cle" :taille="44" /><span><small>{{ x('activites.suivante') }}</small><b>{{ x(`activites.${suivante.cle}`) }}</b></span></NuxtLink></header>
    <div class="jeu s2"><slot /></div>
  </div>
</template>
