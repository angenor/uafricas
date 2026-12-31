<script setup lang="ts">
/** « À vous : qui est-ce ? » : le jeu des personnalités, en une carte, en tête de « J'admire ». */
const { x } = useAfroconnect()
const { servables, noms, rates, gagne, moi, vus, tirer, repondre } = useQuiSuisJe()
</script>

<template>
  <section v-if="servables.length >= 3" class="devine" :aria-label="x('baobab.a_vous')">
    <AfroconnectScene :nom="gagne ? moi?.decor : 'livres'" />
    <div>
      <h2>{{ gagne ? moi?.nom : x('baobab.a_vous') }}</h2>
      <template v-if="!gagne">
        <p v-for="(t, i) in vus" :key="i" aria-live="polite">{{ t }}</p>
        <p v-if="rates.length" class="verdict"><MarcheAzmIcone nom="x" />{{ x('quisuis.non') }}</p>
        <div class="choix"><button v-for="(f, i) in noms" :key="f.slug" type="button" :disabled="rates.includes(f.slug)" @click="repondre(f)"><i>{{ 'ABC'[i] }}</i>{{ f.nom }}</button></div>
      </template>
      <div v-else-if="moi" role="status"><p class="verdict bon"><MarcheAzmIcone nom="check" />{{ x(rates.length ? 'quisuis.oui' : 'quisuis.premier') }}</p><p>{{ moi.resume }}</p>
        <p class="rang s1"><button type="button" class="b p" @click="tirer">{{ x('commun.suivant') }}</button><NuxtLink class="b" :to="`/retrouve-amis/baobab/${moi.slug}`">{{ x('quisuis.lire') }}</NuxtLink></p></div>
    </div>
  </section>
</template>
