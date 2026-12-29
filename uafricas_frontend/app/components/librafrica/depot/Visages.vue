<script setup lang="ts">
/** Les trois visages du merci. */
</script>

<template>
  <span class="flex gap-2 [&_svg]:size-14 md:[&_svg]:size-[66px]" aria-hidden="true">
    <svg v-for="v in 3" :key="v" viewBox="0 0 64 64" fill="none" stroke="var(--color-af-sable)" stroke-width="3.5" stroke-linecap="round">
      <circle cx="32" cy="34" r="27" fill="var(--color-af-chocolat-fonce)" stroke="none" />
      <template v-if="v === 1"><path d="M17 27q4-5 8 0M39 27q4-5 8 0M22 38q10 9 20 0" /><path d="M32 62V49M26 62v-8q0-6 6-5 6-1 6 5v8" stroke="var(--color-af-or)" /></template>
      <template v-else-if="v === 2"><path d="M21 27h.1M43 27h.1" stroke-width="7" /><path d="M19 37h26q-2 13-13 13T19 37z" fill="var(--color-af-sable)" stroke="none" /><path d="M53 5v12M47 11h12" stroke="var(--color-af-or)" /></template>
      <template v-else><path d="M21 32l-6-6q0-5 6-2 6-3 6 2zM43 32l-6-6q0-5 6-2 6-3 6 2z" fill="var(--color-af-orange)" stroke="none" /><path d="M22 40q10 9 20 0" /></template>
    </svg>
  </span>
</template>
