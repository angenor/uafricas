<script setup lang="ts">
import { PROJETS_AFRICANS } from '~/utils/projetsAfricans'

/**
 * Les dix projets portés par Africans World (document de décembre 2026) : les
 * deux objectifs communs, puis chaque projet, sa page et ses applications.
 */
definePageMeta({ layout: false })

const { t, locale } = useI18n()
const { langueTextes, chargerTextes } = useProjetsAfricans()

const { data: textes } = await useAsyncData('projets-africans', async () => {
  const { globaux, projets } = await chargerTextes()
  return { globaux, titres: projets.map(p => p.titre) }
}, { watch: [locale] })

useHead({
  title: () => `${t('menu.apps.dix_projets.label')} : AfricanS`,
  meta: [{ name: 'description', content: () => t('menu.apps.dix_projets.description') }],
})
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africanphonie', vers: '/initiatives' }, { libelle: t('menu.apps.dix_projets.label') }]" />
    </template>

    <header>
      <h1 class="text-[26px]/[1.2] sm:text-[36px]/[1.2]">{{ t('menu.apps.dix_projets.label') }}</h1>
    </header>

    <section class="mt-5 max-w-3xl">
      <h2 class="text-[18px]/[1.3] sm:text-[22px]/[1.3]">{{ t('menu.projets.globaux') }}</h2>
      <ul class="mt-2 list-disc space-y-2 ps-5 text-[16px]/[1.6] text-af-corps marker:text-af-chocolat" :lang="langueTextes" dir="auto">
        <li v-for="objectif in textes?.globaux" :key="objectif">{{ objectif }}</li>
      </ul>
    </section>

    <ol class="mt-8 max-w-3xl border-t border-af-bordure">
      <li v-for="(projet, i) in PROJETS_AFRICANS" :key="projet.numero" class="flex gap-3 border-b border-af-bordure py-5 sm:gap-6">
        <span class="w-7 shrink-0 font-af-titre text-[24px]/[1.2] text-af-chocolat tabular-nums sm:w-12 sm:text-[32px]/[1.1]" aria-hidden="true">{{ projet.numero }}</span>
        <div class="min-w-0">
          <h2 class="text-[18px]/[1.3] sm:text-[22px]/[1.3]">
            <NuxtLink :to="`/africanphonie/${projet.slug}`" class="group inline-flex items-baseline gap-2 text-af-encre hover:text-af-chocolat">
              <span>{{ t(`menu.projets.p${projet.numero}`) }}</span>
              <font-awesome-icon icon="fa-solid fa-chevron-right" class="size-3.5 shrink-0 text-af-chocolat rtl:rotate-180" />
            </NuxtLink>
          </h2>
          <p class="mt-1 text-[15px]/[1.5] text-af-corps" :lang="langueTextes" dir="auto">{{ textes?.titres[i] }}</p>
          <p class="mt-3 text-[13px]/[1.4] text-af-atone">{{ t('menu.projets.servi_par') }}</p>
          <AfricansApplicationsProjet :ids="projet.applications" class="mt-1" />
        </div>
      </li>
    </ol>
  </NuxtLayout>
</template>
