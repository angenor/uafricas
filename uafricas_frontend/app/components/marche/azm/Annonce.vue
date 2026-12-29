<script setup lang="ts">
import type { AnnonceMarche } from '~/composables/useMarche'

/** Une carte d'annonce. `apercu` : la même, inerte, pendant qu'on la rédige. */
const props = defineProps<{ annonce: AnnonceMarche, apercu?: boolean }>()
const { x, media, formaterDateCourte } = useMarche()
const a = computed(() => props.annonce)
</script>

<template>
  <article class="anc">
    <span class="im"><img v-if="a.photo" :src="media(a.photo)" alt="" loading="lazy"><MarcheAzmIcone v-else :filiere="a.filiere" /></span>
    <span class="sens">{{ x(`sens.${a.genre}`) }}</span>
    <MarcheFavoriBouton v-if="!apercu" class="coeur" :annonce-id="a.id" :favori-initial="a.favori" />
    <div class="co">
      <div><h3><template v-if="apercu">{{ a.titre }}</template><NuxtLink v-else :to="`/marche-africain/${a.id}`">{{ a.titre }}</NuxtLink></h3><small>{{ [a.quantite, apercu ? x('publier.maintenant') : formaterDateCourte(a.date)].filter(Boolean).join(' · ') }}</small></div>
      <MarcheAzmPetiteRoute :de="a.de ?? a.pays[0]" :vers="a.vers" />
      <MarcheAzmMembre :membre="a.auteur" :sous="a.ville" />
    </div>
    <div class="pied"><span v-if="apercu" class="b plein petit"><MarcheAzmIcone nom="message" />{{ x('commun.ecrire') }}</span><NuxtLink v-else class="b plein petit" :to="`/marche-africain/${a.id}?ecrire=1`"><MarcheAzmIcone nom="message" />{{ x('commun.ecrire') }}</NuxtLink></div>
  </article>
</template>
