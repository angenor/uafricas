<script setup lang="ts">
/** La dernière carte d'une grille d'avis : « Et vous ? » */
const { x } = useAfroconnect()
</script>

<template>
  <NuxtLink to="/retrouve-amis/nouveau" class="avc etvous">
    <span class="haut"><AfroconnectIcone nom="silhouette" :taille="110" /></span>
    <span class="co"><b class="t">{{ x('avis.et_vous') }}</b><strong>{{ x('avis.qui') }}</strong><span>{{ x('avis.annoncer_une') }}</span></span>
  </NuxtLink>
</template>
