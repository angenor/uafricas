<script setup lang="ts">
/** Un produit en tuile : sa photo créditée, sinon son pictogramme. */
import { photoFiliere } from '~/utils/photosFilieres'

const props = defineProps<{ filiere?: string, sous?: string, sur?: string, titre?: string, vers?: string | Record<string, unknown>, icone?: string, plus?: boolean, inerte?: boolean }>()
const { nomFiliere } = useMarche()
const photo = computed(() => (props.filiere ? photoFiliere(props.filiere) : null))
const lien = resolveComponent('NuxtLink')
</script>

<template>
  <component :is="vers ? lien : inerte ? 'span' : 'button'" :to="vers" :type="vers || inerte ? undefined : 'button'" class="tuile" :class="{ plus }">
    <span class="im"><img v-if="photo" :src="photo.url" alt="" loading="lazy"><MarcheAzmIcone v-else-if="icone" :nom="icone" /><MarcheAzmIcone v-else :filiere="filiere ?? null" /></span>
    <span class="tx"><small v-if="sur">{{ sur }}</small><b>{{ titre ?? nomFiliere(filiere) }}</b><small v-if="sous">{{ sous }}</small></span>
  </component>
</template>
