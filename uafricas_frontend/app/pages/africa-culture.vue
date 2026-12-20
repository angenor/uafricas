<script setup lang="ts">
definePageMeta({ layout: false })

const { t } = useI18n()
</script>

<template>
  <AfricansPageCategorie id="africarise">
    <!-- Page éditoriale sans application à elle : la catégorie est sa seule entrée. -->
    <section class="mt-8 border-t border-af-bordure pt-6">
      <h2 class="text-[20px]/[1.3] text-af-encre">{{ t('menu.categorie.voir_aussi') }}</h2>
      <NuxtLink to="/promotion-valeur" class="mt-2 inline-flex items-center gap-1.5 text-[15px]/[1.4] font-semibold text-af-chocolat hover:underline">
        {{ t('culture.cartes.promotion.titre') }}
        <AfricansIconeMenu nom="arrow-right" class="size-4 rtl:-scale-x-100" />
      </NuxtLink>
    </section>
  </AfricansPageCategorie>
</template>
