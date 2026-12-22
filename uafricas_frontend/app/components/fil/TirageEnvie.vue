<template>
  <!-- Vignette d'une envie : la photo imprimée à l'encre de son envie quand
       elle est choisie, en gris sinon (maquette v2, « tirages »). -->
  <span class="relative block overflow-hidden rounded-sm bg-af-bordure" aria-hidden="true">
    <svg v-if="tirage" width="0" height="0" class="absolute">
      <filter :id="idFiltre" color-interpolation-filters="sRGB">
        <feColorMatrix type="saturate" values="0" />
        <feComponentTransfer>
          <feFuncR type="linear" :slope="tirage.pente" :intercept="tirage.ordonnee" />
          <feFuncG type="linear" :slope="tirage.pente" :intercept="tirage.ordonnee" />
          <feFuncB type="linear" :slope="tirage.pente" :intercept="tirage.ordonnee" />
        </feComponentTransfer>
        <feComponentTransfer v-if="couleurs">
          <feFuncR type="table" :tableValues="`${tirage.sombre[0]} ${tirage.clair[0]}`" />
          <feFuncG type="table" :tableValues="`${tirage.sombre[1]} ${tirage.clair[1]}`" />
          <feFuncB type="table" :tableValues="`${tirage.sombre[2]} ${tirage.clair[2]}`" />
        </feComponentTransfer>
      </filter>
    </svg>

    <img
      v-if="tirage"
      :src="tirage.photo"
      alt=""
      loading="lazy"
      decoding="async"
      class="size-full object-cover"
      :style="{ objectPosition: tirage.position, transform: `scale(${tirage.echelle})`, transformOrigin: tirage.position, filter: `url(#${idFiltre})` }"
    >

    <!-- « Tout » : les quatre couleurs du continent, en mosaïque. -->
    <span v-else-if="envie === 'tout'" class="grid size-full grid-cols-2 grid-rows-2" :class="!couleurs && 'grayscale'">
      <img v-for="src in MOSAIQUE_TOUT" :key="src" :src="src" alt="" loading="lazy" decoding="async" class="size-full object-cover">
    </span>

    <!-- « Jouer » : un plateau d'awalé dessiné. -->
    <svg v-else viewBox="0 0 44 44" class="size-full" :class="!couleurs && 'grayscale'">
      <rect width="44" height="44" fill="#FF8746" />
      <rect x="5" y="12" width="34" height="20" rx="4" fill="#2A251E" />
      <g fill="#FF8746" opacity=".35">
        <circle v-for="(x, i) in [11, 18, 26, 33]" :key="`h${i}`" :cx="x" cy="18" r="3" />
        <circle v-for="(x, i) in [11, 18, 26, 33]" :key="`b${i}`" :cx="x" cy="26" r="3" />
      </g>
      <g fill="#F1EADC">
        <circle cx="10.5" cy="17.5" r="1.1" /><circle cx="12" cy="18.8" r="1.1" />
        <circle cx="26" cy="26" r="1.1" /><circle cx="33.6" cy="17.4" r="1.1" /><circle cx="18" cy="26.4" r="1.1" />
      </g>
    </svg>
  </span>
</template>

<script setup lang="ts">
import { MOSAIQUE_TOUT, TIRAGES, type EnvieFil } from '~/utils/filEnvies'

const props = defineProps<{
  envie: EnvieFil
  /** Vrai : l'encre de l'envie ; faux : gris. */
  couleurs?: boolean
}>()

const tirage = computed(() => TIRAGES[props.envie])
// Un filtre par envie et par état : deux vignettes de la même envie (colonne
// et pastilles) partagent le même filtre sans se gêner.
const idFiltre = computed(() => `fil-tirage-${props.envie}-${props.couleurs ? 'c' : 'g'}`)
</script>
