<script setup lang="ts">
/** Une perle par question : juste, raté, nuance ou à venir. */
defineProps<{ notes: (boolean | null | undefined)[], petits?: boolean }>()
</script>

<template>
  <ol class="flex flex-wrap items-center justify-center" :class="petits ? 'gap-1' : 'gap-2'">
    <li
      v-for="(n, i) in notes" :key="i" role="img"
      :aria-label="$t(`factcheck.grain.${n === undefined ? 'avenir' : n === null ? 'nuance' : n ? 'juste' : 'rate'}`, { n: i + 1 })"
      class="grid place-items-center rounded-full border-2"
      :class="[petits ? 'size-5 text-[9px]' : 'size-7 text-[13px] md:size-8', n === true ? 'border-af-vert bg-af-vert text-af-surface' : n === false ? 'border-af-chocolat/40 bg-af-bordure text-af-encre' : n === null ? 'border-af-indigo bg-af-indigo text-af-surface' : 'border-af-chocolat/40']"
    >
      <font-awesome-icon v-if="n !== undefined" :icon="`fa-solid ${n === null ? 'fa-equals' : n ? 'fa-check' : 'fa-xmark'}`" />
    </li>
  </ol>
</template>
