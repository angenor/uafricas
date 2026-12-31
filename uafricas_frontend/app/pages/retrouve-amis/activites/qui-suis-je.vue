<script setup lang="ts">
/** Qui suis-je ? Un accomplissement, trois noms ; un indice de plus à chaque erreur. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
const { status, tous, servables, noms, rates, gagne, moi, vus, tirer, repondre } = useQuiSuisJe()
const pantheon = computed(() => tous.value.filter(f => f.garde === 'reconnu'))
</script>

<template>
  <AfroconnectActivite cle="quisuis" decor="livres">
    <p v-if="['idle', 'pending'].includes(status) && !tous.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <div v-else-if="servables.length < 3" class="vide"><h2>{{ x('quisuis.aucun') }}</h2><p>{{ x('quisuis.aucun_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/baobab/proposer?genre=personnalite">{{ x('proposer.personnalite') }}</NuxtLink></div>
    <div v-else class="g g73"><div class="c"><h2>{{ x('quisuis.qui') }}</h2>
      <ol class="indices" aria-live="polite"><li v-for="(t, i) in vus" :key="i">{{ t }}</li></ol>
      <p v-if="rates.length && !gagne" class="verdict"><MarcheAzmIcone nom="x" />{{ x('quisuis.non') }}</p>
      <div v-if="!gagne" class="choix"><button v-for="f in noms" :key="f.slug" type="button" :disabled="rates.includes(f.slug)" @click="repondre(f)">{{ f.nom }}</button></div>
      <div v-else-if="moi" role="status"><p class="verdict bon"><MarcheAzmIcone nom="check" />{{ x(rates.length ? 'quisuis.oui' : 'quisuis.premier') }}</p><h3>{{ moi.nom }}</h3><p>{{ moi.resume }}</p><div class="rang s1"><button type="button" class="b p" @click="tirer">{{ x('commun.suivant') }}</button><NuxtLink class="b" :to="`/retrouve-amis/baobab/${moi.slug}`">{{ x('quisuis.lire') }}</NuxtLink></div></div></div>
      <aside class="c"><h2>{{ x('quisuis.pantheon') }}</h2><ul v-if="pantheon.length" class="lg"><li v-for="f in pantheon" :key="f.slug"><AfroconnectIcone :nom="iconeTheme('personnalite', f.theme)" :taille="34" /><NuxtLink class="l" :to="`/retrouve-amis/baobab/${f.slug}`">{{ f.nom }}</NuxtLink></li></ul><p v-else class="nt">{{ x('quisuis.vide') }}</p></aside></div>
  </AfroconnectActivite>
</template>
