<script setup lang="ts">
import type { Pratique } from '~/utils/goodways'
/** Rappel de la pratique en tête d'un formulaire. */
defineProps<{ p: Pratique, chiffre?: boolean }>()
const { lieuDe } = useEcranGoodways()
</script>

<template>
  <div class="flex items-center gap-3.5 rounded-lg border border-af-bordure bg-af-fond px-3.5 py-3">
    <span class="block h-[58px] w-[76px] shrink-0 overflow-hidden rounded-sm"><GoodwaysPhoto :p="p" /></span>
    <div class="min-w-0 leading-snug">
      <template v-if="chiffre && p.chiffre"><strong><bdi dir="ltr">{{ p.chiffre }}</bdi></strong> {{ p.legende }}</template>
      <strong v-else>{{ p.titre }}</strong><br><span class="text-af-atone">{{ lieuDe(p) }}</span>
    </div>
  </div>
</template>
