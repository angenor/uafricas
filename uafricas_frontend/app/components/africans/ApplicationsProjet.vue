<template>
  <ul class="flex flex-wrap gap-x-5 gap-y-1">
    <li v-for="app in applications" :key="app.id">
      <NuxtLink :to="app.to" class="inline-flex items-center gap-1.5 text-[14px]/[1.6] font-semibold text-af-chocolat hover:underline">
        <AfricansIconeMenu :nom="app.icone" class="size-4" />
        {{ app.nom }}
      </NuxtLink>
    </li>
  </ul>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/** Applications qui servent un des dix projets : une application, ou une catégorie citée par sa marque. */
const props = defineProps<{ ids: string[] }>()

const { t } = useI18n()

const applications = computed(() => props.ids.flatMap((id) => {
  const categorie = MODULES_AFRICANS.find(m => m.id === id)
  if (categorie) return [{ id, nom: categorie.module, to: categorie.to, icone: categorie.icone }]
  const app = MODULES_AFRICANS.flatMap(m => m.items).find(a => a.id === id)
  return app ? [{ id, nom: t(`${app.cle}.label`), to: app.to, icone: app.icone }] : []
}))
</script>
