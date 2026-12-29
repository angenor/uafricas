<script setup lang="ts">
/** Les mercis reçus : l'auteur seul les voit. */
defineProps<{ mercis: CompteMerci[], /** Une seule personne : le compte ne dit rien. */ sansNombre?: boolean }>()
const { t } = useI18n()
</script>

<template>
  <ul class="flex flex-wrap gap-2.5">
    <li v-for="m in mercis" :key="m.visage" class="flex items-center gap-3 rounded-lg border border-af-bordure bg-af-surface py-3 ps-3.5 pe-5 leading-tight"><LibrafricaVisage :nom="m.visage" class="size-[46px]" /><span>{{ t(`librafrica.mercis.${m.visage}`) }}<b v-if="!sansNombre" class="block font-(family-name:--font-af-titre) text-[24px] leading-none font-normal text-af-chocolat">{{ m.n }}</b></span></li>
  </ul>
</template>
