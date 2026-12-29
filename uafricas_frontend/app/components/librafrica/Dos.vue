<script setup lang="ts">
/** Cinq livres debout : l'image d'un rayon. */
const props = defineProps<{ rayon?: 'etude' | 'oeuvre' }>()
const COULEURS = {
  tout: ['chocolat', 'or', 'vert', 'indigo', 'orange'],
  etude: ['chocolat-fonce', 'chocolat', 'or', 'vert', 'orange'],
  oeuvre: ['indigo', 'eau', 'indigo', 'orange', 'eau'],
}
const HAUTEURS = [42, 50, 38, 46, 44]
const livres = computed(() => COULEURS[props.rayon ?? 'tout'].map((c, i) => ({ c: `var(--color-af-${c})`, h: HAUTEURS[i]!, e: [8, 14, 8, 11, 8][i]!, x: i === 4 ? 57 : i * 13.5 })))
</script>

<template>
  <svg viewBox="0 0 76 56" aria-hidden="true" class="h-11 w-[60px] shrink-0">
    <g v-for="(l, i) in livres" :key="i" :transform="i === 4 ? 'rotate(14 66 56)' : undefined">
      <rect :x="l.x" :y="54 - l.h" width="12" :height="l.h" rx="2.5" :fill="l.c" />
      <rect :x="l.x + 3" :y="62 - l.h" width="6" :height="l.e" rx="1" fill="var(--color-af-surface)" />
    </g>
  </svg>
</template>
