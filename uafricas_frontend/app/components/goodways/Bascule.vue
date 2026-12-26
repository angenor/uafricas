<script setup lang="ts">
import type { RouteLocationRaw } from 'vue-router'
/** Deux affichages côte à côte (Afrique / Afrodescendants, Carte / Liste). */
defineProps<{ nom: string, choix: { nom: string, d?: string, actif: boolean, to: RouteLocationRaw }[] }>()
</script>

<template>
  <div class="flex w-full shrink-0 overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:w-auto" role="group" :aria-label="nom">
    <NuxtLink v-for="c in choix" :key="c.nom" :to="c.to" replace :aria-current="c.actif ? 'true' : undefined" class="inline-flex min-h-[50px] flex-auto items-center justify-center gap-2 px-[9px] py-1.5 font-bold not-first:border-s not-first:border-af-bordure hover:bg-af-sable aria-[current=true]:bg-af-sable-fonce aria-[current=true]:text-af-chocolat-fonce md:px-[18px]"><GoodwaysIcone v-if="c.d" :d="c.d" :taille="22" :trait="2" />{{ c.nom }}</NuxtLink>
  </div>
</template>
