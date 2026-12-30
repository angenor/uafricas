<script setup lang="ts">
/** Votre protection : ce qui est montré, ce qui ne l'est jamais, et ce qu'on refuse. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
const SECTIONS = [{ cle: 'c', icone: 'lock' }, { cle: 's', icone: 'shield-check' }, { cle: 'r', icone: 'heart-handshake' }]
useHead({ title: () => `${x('pied.protection')} | Afroconnect` })
</script>

<template>
  <div class="w s2">
    <div class="tt"><h1>{{ x('protection.titre') }}</h1><p class="chapo">{{ x('protection.chapo') }}</p></div>
    <div class="g g3"><section v-for="s in SECTIONS" :key="s.cle" class="c"><h2 class="rang"><MarcheAzmIcone :nom="s.icone" />{{ x(`protection.${s.cle}`) }}</h2><ul class="gar"><li v-for="i in 4" :key="i"><MarcheAzmIcone nom="check" />{{ x(`protection.${s.cle}${i}`) }}</li></ul></section></div>
    <section class="c pale s2"><h2>{{ x('protection.enfants') }}</h2><p>{{ x('protection.enfants_t') }}</p></section>
    <div class="rang s2"><NuxtLink class="b p" to="/retrouve-amis/donnees">{{ x('pied.donnees') }}</NuxtLink><NuxtLink class="l" to="/a-propos/contact">{{ x('protection.ecrire') }}</NuxtLink></div>
  </div>
</template>
