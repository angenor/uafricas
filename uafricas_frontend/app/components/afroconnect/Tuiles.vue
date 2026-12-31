<script setup lang="ts">
/** Les huit activités. `petites` : la rangée d'icônes de l'accueil. */
defineProps<{ petites?: boolean }>()
const { x } = useAfroconnect()
</script>

<template>
  <div :class="petites ? 'mini' : 'tuiles'">
    <NuxtLink v-for="a in ACTIVITES_AFC" :key="a.cle" :to="`/retrouve-amis/activites/${a.vers}`" :class="`ton-${a.ton}`">
      <span class="im"><AfroconnectIcone :nom="a.cle" :taille="petites ? 48 : 76" /></span>
      <span class="tx"><b>{{ x(`activites.${a.cle}`) }}</b><small>{{ x(`activites.${a.cle}_${petites ? 'g' : 'd'}`) }}</small><em v-if="!petites">{{ x(`activites.${a.cle}_b`) }}<span class="fle"><MarcheAzmIcone nom="arrow-right" class="sens" /></span></em></span>
    </NuxtLink>
  </div>
</template>
