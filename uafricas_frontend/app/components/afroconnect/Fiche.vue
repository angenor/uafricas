<script setup lang="ts">
/** Une fiche du baobab dans une grille : un lieu, une personnalité ou une pratique. */
const props = defineProps<{ fiche: FicheBaobab }>()
const { x, nomPays } = useAfroconnect()
const pays = computed(() => nomPays(props.fiche.pays_code, props.fiche.pays_nom))
</script>

<template>
  <NuxtLink :to="`/retrouve-amis/baobab/${fiche.slug}`" class="lic" :data-genre="fiche.genre">
    <AfroconnectScene :nom="fiche.decor || DECOR_GENRE[fiche.genre]" />
    <span class="co">
      <small>{{ x(`baobab.t_${fiche.genre}_${fiche.theme}`) }}</small>
      <b>{{ fiche.nom }}</b><span v-if="fiche.sous_titre || pays">{{ [fiche.sous_titre, pays].filter(Boolean).join(', ') }}</span>
      <span v-if="fiche.genre === 'personnalite'" class="rs">{{ fiche.resume }}</span>
      <em v-if="fiche.garde"><MarcheAzmIcone nom="check" />{{ x(`baobab.garde_${fiche.genre}`) }}</em>
    </span>
  </NuxtLink>
</template>
