<script setup lang="ts">
/** Tampon de carnet : « Bravo », « Chez vous », ou la ville du récit. */
const props = defineProps<{ mot: string, dessous?: string, papier?: boolean }>()
// Le mot tient dans le cercle quelle que soit la langue.
const mots = computed(() => { const m = props.mot.toLocaleUpperCase().split(' '); return m.length === 2 && !props.dessous ? m : [m.join(' ')] })
const taille = computed(() => Math.min(mots.value.length === 2 ? 23 : 29, Math.round(200 / Math.max(6, ...mots.value.map(m => m.length)))))
</script>

<template>
  <svg viewBox="0 0 160 160" aria-hidden="true" class="-rotate-[9deg] text-af-tampon">
    <circle cx="80" cy="80" r="74" :class="papier ? 'fill-none' : 'fill-af-surface'" stroke="currentColor" stroke-width="5" />
    <circle cx="80" cy="80" r="63" fill="none" stroke="currentColor" stroke-width="2" />
    <path d="M80 26l3 6.500 7 .8-5.200 4.700 1.400 7L80 41.500 73.800 45l1.400-7L70 33.300l7-.8z" fill="currentColor" />
    <text v-for="(m, i) in mots" :key="i" x="80" :y="dessous ? 82 : mots.length === 2 ? 80 + i * 24 : 94" text-anchor="middle" fill="currentColor" font-weight="700" letter-spacing=".04em" :font-size="taille">{{ m }}</text>
    <text v-if="dessous" x="80" y="103" text-anchor="middle" fill="currentColor" font-weight="700" font-size="13">{{ dessous }}</text>
    <path :d="dessous || mots.length === 2 ? 'M46 114h68' : 'M46 112h68'" stroke="currentColor" stroke-width="2" />
  </svg>
</template>
