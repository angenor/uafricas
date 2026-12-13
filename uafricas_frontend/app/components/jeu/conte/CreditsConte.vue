<script setup lang="ts">
/** Les crédits d'un conte ou d'une scène : décors, silhouettes, voix. */
import type { CreditAPI } from '~/composables/useContes'
import { LIBELLES_LICENCE } from '~/composables/useContes'

defineProps<{ credits: CreditAPI[] }>()
</script>

<template>
  <details v-if="credits.length" class="text-[13px]/[1.5] text-af-atone">
    <summary class="cursor-pointer hover:text-af-chocolat">Crédits des images et des voix</summary>
    <ul class="mt-2 flex flex-col gap-1">
      <li v-for="(c, i) in credits" :key="i">
        {{ c.libelle }} — {{ c.auteur }}<template v-if="c.licence"> · {{ LIBELLES_LICENCE[c.licence] ?? c.licence }}</template>
        <template v-if="c.source">
          · <a :href="c.source" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">source</a>
        </template>
      </li>
    </ul>
  </details>
</template>
