<script setup lang="ts">
/** Icône au trait de Librafrica ; `disque` la pose sur sa pastille ocre. */
defineProps<{ nom: string, disque?: boolean }>()
</script>

<template>
  <span v-if="disque" class="grid size-10 shrink-0 place-items-center rounded-full bg-af-or text-af-chocolat-fonce">
    <LibrafricaIcone :nom="nom" />
  </span>
  <svg v-else viewBox="0 0 24 24" aria-hidden="true" class="size-6 shrink-0 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path :d="TRAITS_LIBRAFRICA[nom]" /></svg>
</template>
