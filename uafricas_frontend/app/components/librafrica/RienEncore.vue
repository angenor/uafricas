<script setup lang="ts">
/** Une activité sans travail pour l'instant : on le dit, et on mène ailleurs. */
const { t } = useI18n()
const PAGE = '/bibliotheque/numerique'
</script>

<template>
  <div class="rounded-lg border border-af-bordure bg-af-surface px-5 py-7 md:px-8">
    <p class="max-w-[34em] text-[19px]">{{ t('librafrica.activites.attend') }}</p>
    <div class="mt-5 flex flex-wrap gap-3"><NuxtLink :to="{ path: PAGE, query: { vue: 'partager' } }" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.barre.partager') }}</NuxtLink><NuxtLink :to="{ path: PAGE, query: { vue: 'activites' } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.activites.autres') }}</NuxtLink></div>
  </div>
</template>
