<template>
  <!-- Passer d'une application à l'autre de la même catégorie. -->
  <nav
    v-if="situation.categorie && situation.app"
    class="border-b border-af-bordure"
    :aria-label="t('menu.nav.autres_applications', { categorie: t(`${situation.categorie.cle}.label`) })"
  >
    <ul ref="listeRef" class="mx-auto flex max-w-af-conteneur overflow-x-auto scrollbar-none px-2.5 sm:px-6">
      <li v-for="app in situation.categorie.items" :key="app.id" class="shrink-0">
        <NuxtLink
          :to="app.to"
          class="flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-[13px]/[1.4] whitespace-nowrap sm:text-[14px]/[1.4]"
          :class="app.id === situation.app.id
            ? 'border-af-chocolat font-semibold text-af-chocolat'
            : 'border-transparent text-af-corps hover:text-af-chocolat'"
          :aria-current="app.id === situation.app.id ? 'page' : undefined"
        >
          <AfricansIconeMenu :nom="app.icone" class="size-4" />
          {{ t(`${app.cle}.label`) }}
        </NuxtLink>
      </li>
    </ul>
  </nav>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { situation } = useMenu()

// Sur téléphone, l'onglet courant peut être hors du cadre.
const listeRef = ref<HTMLElement | null>(null)
onMounted(() => {
  const liste = listeRef.value
  const courant = liste?.querySelector<HTMLElement>('[aria-current="page"]')
  if (liste && courant) liste.scrollLeft = courant.offsetLeft - (liste.clientWidth - courant.offsetWidth) / 2
})
</script>
