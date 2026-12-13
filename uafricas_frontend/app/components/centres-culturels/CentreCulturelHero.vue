<script setup lang="ts">
defineProps<{
  total: number
}>()

const { t } = useI18n()
</script>

<template>
  <div
    class="text-2xl font-bold p-5 bg-af-surface rounded-e-lg mt-3 border-s-4 border-custom-green"
    data-aos="fade-up"
    data-aos-duration="800"
  >
    <div class="flex flex-wrap items-center gap-3">
      <div class="text-custom-chocolat">
        {{ t('centres.hero.titre') }}
      </div>
      <div class="flex text-base font-normal">
        <div
          class="border rounded-md px-3 py-0.5 text-custom-green border-custom-chocolat"
        >
          {{ t('centres.hero.total', { n: total }) }}
        </div>
      </div>
    </div>
    <div class="text-base font-normal mt-3 text-af-corps">
      {{ t('centres.hero.intro') }}
      <ul class="list-disc ms-10 mt-2">
        <li>{{ t('centres.hero.activite_rayonnement') }}</li>
        <li>{{ t('centres.hero.activite_reseautage') }}</li>
        <li>{{ t('centres.hero.activite_alliances') }}</li>
        <li>{{ t('centres.hero.activite_artistes') }}</li>
        <li>
          {{ t('centres.hero.activite_langues') }}
        </li>
        <li>
          {{ t('centres.hero.activite_pratiques') }}
        </li>
      </ul>
    </div>
  </div>
</template>
