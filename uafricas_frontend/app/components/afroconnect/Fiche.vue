<script setup lang="ts">
import type { ResumeReactions } from '~/utils/reactionsFil'

/** Une fiche du baobab dans une grille : un lieu, une personnalité ou une pratique. */
const props = defineProps<{ fiche: FicheBaobab, resume?: ResumeReactions }>()
const { x, nomPays, media } = useAfroconnect()
const { gardeDe } = useGarderFiche()
const partage = ref(false)
const chemin = computed(() => `/retrouve-amis/baobab/${props.fiche.slug}`)
const pays = computed(() => nomPays(props.fiche.pays_code, props.fiche.pays_nom))
</script>

<template>
  <article class="lic" :data-genre="fiche.genre">
    <img v-if="fiche.photo_vignette" class="sce photo" :src="media(fiche.photo_vignette)" alt="" loading="lazy" decoding="async"><AfroconnectScene v-else :nom="fiche.decor || DECOR_GENRE[fiche.genre]" />
    <span class="co">
      <small>{{ x(`baobab.t_${fiche.genre}_${fiche.theme}`) }}</small>
      <h3><NuxtLink :to="chemin">{{ fiche.nom }}</NuxtLink></h3><span v-if="fiche.sous_titre || pays">{{ [fiche.sous_titre, pays].filter(Boolean).join(', ') }}</span>
      <span v-if="fiche.genre === 'personnalite'" class="rs">{{ fiche.resume }}</span>
      <em v-if="gardeDe(fiche) && fiche.genre !== 'personnalite'"><MarcheAzmIcone nom="check" />{{ x(`baobab.garde_${fiche.genre}`) }}</em>
    </span>
    <div class="rx">
      <AfroconnectReagir v-if="fiche.id" :cible="{ type: 'baobab_fiche', id: fiche.id }" :resume="resume" />
      <button type="button" class="part" :aria-label="x('avis.partager')" :title="x('avis.partager')" @click="partage = true"><MarcheAzmIcone nom="share" /></button>
    </div>
    <AfricansModalePartage v-if="partage" :is-open="partage" :titre="x('avis.partager')" sans-mur :url="chemin" :texte-partage="[fiche.nom, fiche.resume].filter(Boolean).join('. ')" @close="partage = false">{{ fiche.resume || fiche.nom }}</AfricansModalePartage>
  </article>
</template>
