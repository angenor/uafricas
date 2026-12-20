<script setup lang="ts">
import { PROJETS_AFRICANS } from '~/utils/projetsAfricans'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/**
 * Les dix projets portés par Africans World, chacun avec les applications qui le
 * servent. Les textes de présentation officiels ne sont pas dans le dépôt : la
 * page s'en tient aux intitulés plutôt que d'en inventer.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => `${t('menu.apps.dix_projets.label')} : AfricanS`,
  meta: [{ name: 'description', content: () => t('menu.apps.dix_projets.description') }],
})

const APPS = new Map(MODULES_AFRICANS.flatMap(m => m.items).map(a => [a.id, a]))
const projets = PROJETS_AFRICANS.map(p => ({
  ...p,
  applications: p.applications.flatMap(id => APPS.get(id) ?? []),
}))
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africanphonie', vers: '/initiatives' }, { libelle: t('menu.apps.dix_projets.label') }]" />
    </template>

    <header>
      <h1 class="text-[26px]/[1.2] sm:text-[36px]/[1.2]">{{ t('menu.apps.dix_projets.label') }}</h1>
      <p class="mt-2 text-[15px]/[1.5] text-af-corps sm:text-[17px]/[1.5]">{{ t('menu.apps.dix_projets.description') }}</p>
    </header>

    <ol class="mt-6 max-w-3xl border-t border-af-bordure">
      <li v-for="projet in projets" :key="projet.numero" class="flex gap-3 border-b border-af-bordure py-5 sm:gap-6">
        <span class="w-7 shrink-0 font-af-titre text-[24px]/[1.2] text-af-chocolat tabular-nums sm:w-12 sm:text-[32px]/[1.1]" aria-hidden="true">{{ projet.numero }}</span>
        <div class="min-w-0">
          <h2 class="text-[18px]/[1.3] sm:text-[22px]/[1.3]">{{ t(`menu.projets.p${projet.numero}`) }}</h2>
          <template v-if="projet.applications.length || projet.jeux">
            <p class="mt-1.5 text-[13px]/[1.4] text-af-atone">{{ t('menu.projets.servi_par') }}</p>
            <ul class="mt-1 flex flex-wrap gap-x-5 gap-y-1">
              <li v-for="app in projet.applications" :key="app.id">
                <NuxtLink :to="app.to" class="inline-flex items-center gap-1.5 text-[14px]/[1.6] font-semibold text-af-chocolat hover:underline">
                  <AfricansIconeMenu :nom="app.icone" class="size-4" />
                  {{ t(`${app.cle}.label`) }}
                </NuxtLink>
              </li>
              <li v-if="projet.jeux">
                <NuxtLink to="/activites" class="inline-flex items-center gap-1.5 text-[14px]/[1.6] font-semibold text-af-chocolat hover:underline">
                  <AfricansIconeMenu nom="device-gamepad-2" class="size-4" />
                  {{ t('menu.nav.jouer') }}
                </NuxtLink>
              </li>
            </ul>
          </template>
          <p v-else class="mt-1.5 text-[13px]/[1.4] text-af-atone">{{ t('menu.projets.a_definir') }}</p>
        </div>
      </li>
    </ol>
  </NuxtLayout>
</template>
