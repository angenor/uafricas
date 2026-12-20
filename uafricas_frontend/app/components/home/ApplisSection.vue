<template>
  <section class="w-full bg-af-surface py-16 font-af md:py-24">
    <div class="mx-auto max-w-af-conteneur px-6">
      <header class="flex flex-col items-center gap-3 text-center">
        <p class="text-[16px]/[1.4] text-af-corps">{{ $t('accueil.applis.surtitre') }}</p>
        <h2 class="text-[28px]/[1.4] font-bold text-af-chocolat sm:text-[36px]/[1.4] lg:text-[40px]/[1.4]">
          {{ $t('accueil.applis.titre') }}
        </h2>
        <p class="max-w-3xl text-[16px]/[1.4] text-af-corps sm:text-[20px]/[1.4]">
          {{ $t('accueil.applis.intro') }}
        </p>
      </header>

      <div class="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <NuxtLink
          v-for="appli in APPLIS"
          :key="appli.id"
          :to="appli.to"
          class="group flex gap-4 rounded-lg border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat"
        >
          <AfricansIconeMenu :nom="appli.icone" class="mt-0.5 size-7 text-af-chocolat" />
          <div class="min-w-0">
            <h3 class="text-[18px]/[1.3] text-af-encre transition group-hover:text-af-chocolat">{{ $t(`${appli.cle}.label`) }}</h3>
            <p class="mt-1 text-[14px]/[1.45] text-af-atone">{{ $t(`${appli.cle}.description`) }}</p>
          </div>
        </NuxtLink>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/** Les applications du menu, dans son ordre : même source, mêmes noms. */
const APPLIS = MODULES_AFRICANS.flatMap(m => m.items)
</script>
