<script setup lang="ts">
/** Un visage pour remercier. Dessins repris de la maquette. */
defineProps<{ nom: VisageLibrafrica }>()
</script>

<template>
  <svg viewBox="0 0 64 64" class="shrink-0 overflow-visible" fill="none" stroke="var(--color-af-sable)" stroke-width="3.5" stroke-linecap="round" aria-hidden="true">
    <circle cx="32" cy="34" r="27" fill="var(--color-af-chocolat-fonce)" stroke="none" />
    <template v-if="nom === 'merci'"><path d="M17 27q4-5 8 0M39 27q4-5 8 0M22 38q10 9 20 0" /><path d="M32 63V48M32 48c-4-1-6 2-6 6v9M32 48c4-1 6 2 6 6v9" stroke="var(--color-af-or)" stroke-width="4" /></template>
    <g v-else-if="nom === 'bravo'" fill="var(--color-af-sable)" stroke="none"><circle cx="21" cy="27" r="3.5" /><circle cx="43" cy="27" r="3.5" /><path d="M19 36h26c0 9-6 14-13 14s-13-5-13-14z" /><path d="M52 4l2.5 6 6.5.5-5 4 1.5 6.5-5.500-3.500-5.500 3.500 1.500-6.500-5-4 6.500-.5z" fill="var(--color-af-or)" /></g>
    <template v-else-if="nom === 'coeur'"><path d="M21 33c-7-5-8-8-7-11 2-4 6-3 7 0 1-3 5-4 7 0 1 3 0 6-7 11zM43 33c-7-5-8-8-7-11 2-4 6-3 7 0 1-3 5-4 7 0 1 3 0 6-7 11z" fill="var(--color-af-orange)" stroke="none" /><path d="M22 40q10 9 20 0" /></template>
    <template v-else-if="nom === 'idee'"><g fill="var(--color-af-sable)" stroke="none"><circle cx="21" cy="31" r="3.5" /><circle cx="43" cy="31" r="3.5" /></g><path d="M15 23q6-5 11-1M38 22q5-4 11 1M26 43q6 5 12 0" /><path d="M32 0c-6 0-9 4-9 8 0 4 3 5 4 9h10c1-4 4-5 4-9 0-4-3-8-9-8z" fill="var(--color-af-or)" stroke="none" /></template>
    <template v-else><circle cx="21" cy="28" r="3.5" fill="var(--color-af-sable)" stroke="none" /><path d="M38 28h10M21 38q11 10 22 0" /><path d="M46 60V47l5-9c4 0 4 3 3 8h8v14z" fill="var(--color-af-or)" stroke="none" /></template>
  </svg>
</template>
