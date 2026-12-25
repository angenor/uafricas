<script setup lang="ts">
/** Le verdict tamponné, seulement une fois la réponse donnée. */
defineProps<{ verdict: 'vrai' | 'faux' | 'nuance' | null }>()
</script>

<template>
  <span
    v-if="verdict"
    class="tampon inline-block rounded border-4 border-current bg-af-surface px-3.5 pt-1.5 pb-1 font-(family-name:--font-af-titre) text-[20px]/none tracking-wider whitespace-nowrap uppercase"
    :class="{ vrai: 'text-af-vert', faux: 'text-af-tampon', nuance: 'text-af-indigo' }[verdict]"
  >{{ $t(`factcheck.verdict.${verdict}`) }}</span>
</template>

<style scoped>
.tampon { transform: rotate(-6deg); }
@media (prefers-reduced-motion: no-preference) {
  .tampon { animation: frappe .25s ease-out; }
}
@keyframes frappe { from { transform: rotate(-6deg) scale(1.5); opacity: 0; } }
</style>
