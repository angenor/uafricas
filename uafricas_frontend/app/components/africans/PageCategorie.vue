<template>
  <NuxtLayout name="africans" pleine-largeur>
    <template #bandeau>
      <AfricansBandeauModule
        :titre="t(`${categorie.cle}.titre`)"
        :sous-titre="t(`${categorie.cle}.description`)"
        :image="categorie.image"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('menu.nav.agir'), vers: '/agir' }, { libelle: categorie.module }]" />
    </template>

    <div class="grid gap-4 md:grid-cols-2">
      <NuxtLink
        v-for="app in categorie.items"
        :key="app.id"
        :to="app.to"
        class="group flex gap-4 rounded-lg border border-af-bordure bg-af-surface p-4 hover:border-af-chocolat sm:p-5"
      >
        <AfricansIconeMenu :nom="app.icone" class="mt-1 size-6 text-af-chocolat" />
        <span class="min-w-0">
          <h2 class="text-[18px]/[1.3] text-af-encre group-hover:text-af-chocolat sm:text-[20px]/[1.3]">{{ t(`${app.cle}.label`) }}</h2>
          <span class="mt-1 block text-[14px]/[1.5] text-af-corps">{{ t(`${app.cle}.description`) }}</span>
        </span>
      </NuxtLink>
    </div>

    <slot />
  </NuxtLayout>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/** Page d'une catégorie du menu : ses applications, tirées de la source unique. */
const props = defineProps<{ id: string }>()

const { t } = useI18n()
const categorie = MODULES_AFRICANS.find(m => m.id === props.id)!

useHead({
  title: () => `${t(`${categorie.cle}.titre`)} (${categorie.module}) : AfricanS`,
  meta: [{ name: 'description', content: () => t(`${categorie.cle}.description`) }],
})
</script>
