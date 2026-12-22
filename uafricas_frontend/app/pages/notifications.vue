<script setup lang="ts">
/**
 * Toutes les notifications : la même liste que la cloche (filtres, jours,
 * actions sur place, réglages), en pleine page.
 */
definePageMeta({ middleware: 'auth', layout: false })
const { t } = useI18n()
useHead({ title: () => t('social.notifications.titre_page') })
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('social.notifications.titre') }]" />
    </template>

    <div class="rounded-lg border border-af-bordure bg-af-surface">
      <LayoutListeCloche />
    </div>
  </NuxtLayout>
</template>
