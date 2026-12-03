<template>
  <!--
    Le bouton des écrans de jeu : arrondi, gras, posé sur une ombre pleine
    qui s'écrase au clic, comme une touche. `AfricansBouton` reste celui du
    reste du site.
  -->
  <NuxtLink v-if="vers" :to="vers" :class="classes">
    <font-awesome-icon v-if="icone" :icon="icone" />
    <slot />
  </NuxtLink>
  <button v-else type="button" :disabled="desactive" :class="classes">
    <font-awesome-icon v-if="icone" :icon="icone" />
    <slot />
  </button>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  variante?: 'orange' | 'blanc' | 'vert' | 'contour'
  vers?: string
  icone?: string
  desactive?: boolean
}>(), { variante: 'orange', vers: undefined, icone: undefined })

const VARIANTES = {
  orange: 'bg-af-orange text-af-encre shadow-[0_4px_0_#b4561f] active:shadow-[0_1px_0_#b4561f]',
  blanc: 'bg-white text-af-encre shadow-[0_4px_0_rgb(0_0_0/0.25)] active:shadow-[0_1px_0_rgb(0_0_0/0.25)]',
  vert: 'bg-[#2fbf4a] text-[#062b0f] shadow-[0_4px_0_#157a28] active:shadow-[0_1px_0_#157a28]',
  contour: 'border-2 border-af-bordure bg-af-surface text-af-encre shadow-[0_4px_0_var(--color-af-bordure)] active:shadow-[0_1px_0_var(--color-af-bordure)]',
}

const classes = computed(() => [
  'inline-flex items-center justify-center gap-2 rounded-full px-5 py-2.5 text-[14px] font-extrabold transition hover:brightness-105 active:translate-y-[3px] disabled:pointer-events-none disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat motion-reduce:transition-none',
  VARIANTES[props.variante],
])
</script>
