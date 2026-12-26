<script setup lang="ts">
/** Rien à montrer : pratique introuvable, ou encore en chargement. */
defineProps<{ charge?: boolean }>()
const { t } = useI18n()
const { lien } = useEcranGoodways()
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('liste')" />
    <div v-if="charge" class="h-[420px] animate-pulse rounded-lg bg-af-sable motion-reduce:animate-none" role="status" :aria-label="t('commun.etats.chargement')" />
    <div v-else class="flex flex-col items-start gap-3 rounded-lg border border-af-bordure bg-af-surface px-6 py-[22px]"><h1 class="text-[22px]">{{ t('goodways.fiche.absente') }}</h1><GoodwaysBouton plein :to="lien('liste')">{{ t('goodways.fiche.voir_toutes') }}</GoodwaysBouton></div>
  </div>
</template>
