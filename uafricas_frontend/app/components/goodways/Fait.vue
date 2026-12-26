<script setup lang="ts">
/** Coche d'une activité déjà faite sur cet appareil. */
const { t } = useI18n()
</script>

<template>
  <span role="img" :aria-label="t('goodways.commun.fait')" class="grid size-[26px] shrink-0 place-items-center rounded-full bg-af-vert text-af-surface"><GoodwaysIcone :d="ICONES.coche" :taille="16" :trait="3.6" /></span>
</template>
