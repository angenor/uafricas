<script setup lang="ts">
/** Un carré du pagne (60 × 60), à poser dans un `<svg>`. */
defineProps<{ n: number | null, pair?: boolean }>()
</script>

<template>
  <g>
    <path d="M0 0H60V60H0z" :class="n === null ? (pair ? TISSU.r : TISSU.s) : TISSU[VALEURS[n]!.fond]" />
    <path :d="TREILLIS" fill-rule="evenodd" :class="n === null ? 'fill-af-bordure' : TISSU.c" />
    <path v-if="n !== null" :d="VALEURS[n]!.motif" fill-rule="evenodd" :class="TISSU[VALEURS[n]!.encre]" />
  </g>
</template>
