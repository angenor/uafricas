<template>
  <!-- « Bienvenue chez vous » (inventaire § 10.5) : une seule fois, en 5ᵉ
       position. Les six familles viennent du menu. -->
  <article class="rounded-lg border border-af-bordure bg-af-surface p-5" :aria-label="t('accueil.cartes.bienvenue.titre')">
    <p class="text-[13px]/[1.3] text-af-atone">{{ t('accueil.cartes.bienvenue.sur') }}</p>
    <h3 class="mt-2 text-[22px]/[1.25] text-af-encre">{{ t('accueil.cartes.bienvenue.titre') }}</h3>
    <p class="mt-1 text-[15px]/[1.5] text-af-corps">{{ t('accueil.cartes.bienvenue.texte') }}</p>
    <ul class="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-3">
      <li v-for="m in MODULES_AFRICANS" :key="m.id">
        <NuxtLink
          :to="m.to"
          class="flex h-full items-center gap-2 rounded border border-af-bordure px-3 py-2 text-[14px]/[1.3] font-semibold text-af-encre transition-colors duration-200 ease-out hover:border-af-chocolat hover:text-af-chocolat"
        >
          <font-awesome-icon :icon="m.icon" class="size-4 shrink-0 text-af-chocolat" aria-hidden="true" />
          <span class="min-w-0">{{ t(`${m.cle}.label`) }}</span>
        </NuxtLink>
      </li>
    </ul>
    <NuxtLink
      to="/agir"
      class="mt-4 inline-flex items-center gap-2 rounded bg-af-chocolat px-4 py-2 text-[15px] font-semibold text-af-surface transition-colors duration-200 ease-out hover:bg-af-encre"
    >
      {{ t('accueil.cartes.bienvenue.action') }}
      <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3 rtl:-scale-x-100" aria-hidden="true" />
    </NuxtLink>
  </article>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

const { t } = useI18n()
</script>
