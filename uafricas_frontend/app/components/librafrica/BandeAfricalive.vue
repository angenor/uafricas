<script setup lang="ts">
/** « Rencontrez les auteurs en direct » : l'invitation et le chemin vers Africalive. */
const { t } = useI18n()
</script>

<template>
  <section class="mt-11 grid grid-cols-[minmax(0,1fr)] overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:grid-cols-2">
    <img src="/librafrica/scenes/activite-seconde.svg" alt="" width="440" height="240" loading="lazy" class="block h-[180px] w-full object-cover md:h-full md:min-h-[300px]">
    <div class="px-[18px] pt-[22px] pb-[26px] md:px-[34px] md:pt-[30px] md:pb-[34px]">
      <p class="text-[17px] font-semibold text-af-vert">{{ t('librafrica.seconde.avec') }}</p>
      <h2 class="mt-1 mb-2.5 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce md:text-[32px]">{{ t('librafrica.seconde.rencontrez') }}</h2>
      <p class="mb-5">{{ t('librafrica.seconde.rencontrez_texte') }}</p>
      <LibrafricaTemps />
      <div class="mt-[22px] flex flex-wrap gap-3"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'seconde' } }" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.activites.geste.seconde') }}</NuxtLink><NuxtLink to="/evenements/liste" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.seconde.voir_africalive') }}</NuxtLink></div>
    </div>
  </section>
</template>
