<script setup lang="ts">
import { cadrerVignette, URL_PHOTOS, type DonneesCarte, type LangueCarte } from './donnees'

/** Une photo prise près de chez la langue ; à défaut, son territoire et son point. */
const props = defineProps<{ donnees: DonneesCarte, langue: LangueCarte, vite?: boolean }>()

const photo = computed(() => props.donnees.photoDe(props.langue.code))
const cadre = computed(() => (photo.value ? null : cadrerVignette(props.donnees, props.langue)))
</script>

<template>
  <span class="ac-couv">
    <img
      v-if="photo"
      :src="URL_PHOTOS + photo.fichier"
      alt=""
      width="720"
      height="480"
      decoding="async"
      :loading="vite ? undefined : 'lazy'"
    >
    <svg v-else-if="cadre" :viewBox="cadre.vue" aria-hidden="true">
      <use v-for="k in cadre.autour" :key="k" :href="`#ac-t${k}`" class="ac-autour" />
      <use v-if="cadre.terre >= 0" :href="`#ac-t${cadre.terre}`" class="ac-chez" />
      <circle :cx="langue.x" :cy="langue.y" :r="cadre.rayon" :stroke-width="cadre.trait" />
    </svg>
    <slot />
  </span>
</template>
