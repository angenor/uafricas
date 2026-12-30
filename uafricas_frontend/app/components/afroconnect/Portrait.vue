<script setup lang="ts">
import { dessinerPortrait, type Portrait } from '~/afroconnect/portrait'

/** Un visage dessiné. `cadre` : la partie montrée (viewBox), pour les vignettes du dessin. */
const props = withDefaults(defineProps<{ dessin: Portrait, cadre?: string, alt?: string }>(), { cadre: '0 0 300 340', alt: '' })
const id = useId()
const contenu = computed(() => dessinerPortrait(props.dessin, `p${id}`))
</script>

<template>
  <!-- eslint-disable-next-line vue/no-v-html : tracés constants, choisis par de petits nombres -->
  <svg class="po" :viewBox="cadre" preserveAspectRatio="xMidYMid slice" :role="alt ? 'img' : undefined" :aria-label="alt || undefined" :aria-hidden="alt ? undefined : true" v-html="contenu" />
</template>
