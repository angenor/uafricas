<script setup lang="ts">
/** Partager : la feuille du téléphone, les réseaux ou le lien à copier. */
defineOptions({ inheritAttrs: false })
defineProps<{ libelle: string, texte: string, url: string }>()
const ouvert = ref(false)
</script>

<template>
  <FactcheckBouton v-bind="$attrs" icone="fa-solid fa-share-nodes" @click="ouvert = true">{{ libelle }}</FactcheckBouton>
  <AfricansModalePartage :is-open="ouvert" :titre="libelle" :texte-partage="texte" :url="url" sans-mur @close="ouvert = false">{{ texte }}</AfricansModalePartage>
</template>
