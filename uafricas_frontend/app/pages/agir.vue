<script setup lang="ts">
/** Porte d'entrée vers toutes les applications (cahier des charges du menu, §7). */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => `${t('menu.agir.titre')} : AfricanS`,
  meta: [{ name: 'description', content: () => t('menu.agir.meta_description') }],
})
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <AfricansAgirTimbres />
  </NuxtLayout>
</template>
