<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/** Porte d'entrée vers toutes les applications (cahier des charges du menu, §7). */
definePageMeta({ layout: false })

const { t } = useI18n()
const { ouvrirEngager } = useEngager()

useHead({
  title: () => `${t('menu.agir.titre')} : AfricanS`,
  meta: [{ name: 'description', content: () => t('menu.agir.meta_description') }],
})
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <header>
      <h1 class="text-[28px]/[1.2] sm:text-[36px]/[1.2]">{{ t('menu.agir.titre') }}</h1>
      <p class="mt-2 text-[15px]/[1.5] text-af-corps sm:text-[17px]/[1.5]">{{ t('menu.agir.slogan') }}</p>
    </header>

    <div class="mt-6 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
      <section
        v-for="categorie in MODULES_AFRICANS"
        :key="categorie.id"
        class="flex flex-col rounded-lg border border-af-bordure bg-af-surface p-3 sm:p-5"
        :aria-labelledby="`agir-${categorie.id}`"
      >
        <header class="flex items-center gap-3 px-2">
          <AfricansIconeMenu :nom="categorie.icone" class="size-6 text-af-chocolat" />
          <div class="min-w-0">
            <p class="text-[12px]/[1.4] text-af-atone">{{ categorie.module }}</p>
            <h2 :id="`agir-${categorie.id}`" class="text-[18px]/[1.25] sm:text-[20px]/[1.25]">{{ t(`${categorie.cle}.label`) }}</h2>
          </div>
        </header>

        <ul class="mt-3 flex flex-col gap-0.5">
          <li v-for="app in categorie.items" :key="app.id">
            <NuxtLink :to="app.to" class="flex gap-3 rounded p-2 hover:bg-af-chocolat/[0.07]">
              <AfricansIconeMenu :nom="app.icone" class="mt-0.5 size-5 text-af-atone" />
              <span class="min-w-0">
                <span class="block text-[14px]/[1.4] font-semibold">{{ t(`${app.cle}.label`) }}</span>
                <span class="block text-[13px]/[1.4] text-af-atone">{{ t(`${app.cle}.description`) }}</span>
              </span>
            </NuxtLink>
          </li>
        </ul>

        <NuxtLink
          :to="categorie.to"
          class="mt-auto inline-flex items-center gap-1.5 px-2 pt-3 text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
          :aria-label="t('menu.panneau.voir_tout', { categorie: t(`${categorie.cle}.label`) })"
        >
          {{ t('menu.agir.voir_tout') }}
          <AfricansIconeMenu nom="arrow-right" class="size-4 rtl:-scale-x-100" />
        </NuxtLink>
      </section>
    </div>

    <!-- Note, partie 4 : « Agir » mène aussi à « S'engager ». -->
    <footer class="mt-6 flex flex-wrap items-center justify-between gap-4 rounded-lg border border-af-bordure bg-af-surface p-5">
      <div class="min-w-0">
        <h2 class="text-[20px]/[1.25]">{{ t('menu.agir.commencer_titre') }}</h2>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('menu.agir.commencer_texte') }}</p>
      </div>
      <button type="button" class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface hover:bg-af-encre" aria-haspopup="dialog" @click="ouvrirEngager">
        {{ t('menu.nav.engager') }}
      </button>
    </footer>
  </NuxtLayout>
</template>
