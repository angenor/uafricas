<script setup lang="ts">
import type { Pratique } from '~/utils/goodways'
/** Une pratique en une ligne (page d'un pays, encadrés). */
defineProps<{ p: Pratique, lieu?: boolean }>()
const { lienFiche, lieuDe } = useEcranGoodways()
</script>

<template>
  <NuxtLink :to="lienFiche(p)" class="flex min-h-16 items-center gap-3 border-t border-af-bordure px-2.5 py-2 leading-tight hover:bg-af-sable">
    <span class="block h-12 w-16 shrink-0 overflow-hidden rounded-sm"><GoodwaysPhoto :p="p" /></span>
    <span class="min-w-0"><strong class="block text-base">{{ p.titre }}</strong><small class="text-sm text-af-atone">{{ lieu ? lieuDe(p) : [p.chiffre, p.legende].filter(Boolean).join(' ') }}</small></span>
  </NuxtLink>
</template>
