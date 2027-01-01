<script setup lang="ts">
/** Le mur des rencontres ou des mercis : des mots, un lieu, et la barre réagir, taguer, partager. */
const props = defineProps<{ lien: LienMur }>()
const { x, parQui, decorDe, lienAvis } = useAfroconnect()
const merci = computed(() => props.lien === 'bienfaiteurs')
const { data } = await useMurAfc(props.lien)
const resumes = useReactionsAvis(() => data.value)
</script>

<template>
  <div class="mur">
    <article v-for="a in data" :key="a.id" class="moment" :class="{ merci }">
      <div class="vue"><AfroconnectVisage v-if="merci" :avis="a" muet /><AfroconnectScene v-else :nom="decorDe(a)" />
        <p class="tampon"><b v-if="a.annee_debut">{{ a.annee_debut }}</b><span>{{ a.ville || a.lieu }}</span></p></div>
      <div class="co">
        <small>{{ [a.lieu, a.pays?.nom].filter(Boolean).join(', ') }}</small>
        <h3><NuxtLink :to="lienAvis(a)">{{ a.nom }}</NuxtLink></h3>
        <p v-if="a.mots" class="dit">{{ x('commun.cite', { texte: a.mots }) }}</p>
        <p class="de">{{ parQui(a) }}</p>
        <span class="suite">{{ x(merci ? 'merci.je_sais' : 'rencontres.moi') }}<MarcheAzmIcone nom="arrow-right" class="sens" /></span>
      </div>
      <AfroconnectBarre :avis="a" :resume="resumes[a.id]" />
    </article>
    <a :href="merci ? '#geste' : '#moment'" class="a-vous">
      <span class="rond" aria-hidden="true"><MarcheAzmIcone nom="plus" /></span>
      <strong>{{ x(merci ? 'merci.a_vous' : 'rencontres.a_vous') }}</strong>
      <span>{{ x(data.length ? (merci ? 'merci.a_vous_t' : 'rencontres.a_vous_t') : (merci ? 'merci.vide' : 'rencontres.vide')) }}</span>
      <span class="b or">{{ x(merci ? 'merci.ecrire' : 'rencontres.raconter') }}</span>
    </a>
  </div>
</template>
