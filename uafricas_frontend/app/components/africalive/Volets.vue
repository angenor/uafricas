<script setup lang="ts">
/** Les trois volets d'Africalive. Posé dans le slot `centre` du fil d'Ariane. */
const { t } = useI18n()
const route = useRoute()
const VOLETS = [
  { vers: '/evenements/liste', cle: 'africalive.volets.evenements', icone: 'fa-solid fa-calendar-days' },
  { vers: '/evenements/videos', cle: 'africalive.volets.videos', icone: 'fa-solid fa-video' },
  { vers: '/evenements/themes', cle: 'africalive.volets.themes', icone: 'fa-solid fa-lightbulb' },
]
const actif = (vers: string) => route.path === vers || route.path.startsWith(`${vers}/`)
</script>

<template>
  <nav :aria-label="t('africalive.volets.aria')" class="flex max-w-full overflow-x-auto rounded border border-af-bordure bg-af-surface p-1">
    <NuxtLink
      v-for="v in VOLETS"
      :key="v.vers"
      :to="v.vers"
      class="flex items-center gap-2 rounded-sm px-2.5 py-1.5 text-[14px]/[1.4] font-semibold whitespace-nowrap transition sm:px-3"
      :class="actif(v.vers) ? 'bg-af-chocolat text-af-surface' : 'text-af-corps hover:text-af-encre'"
      :aria-current="actif(v.vers) ? 'page' : undefined"
    >
      <font-awesome-icon :icon="v.icone" class="size-3.5 max-sm:hidden" />
      {{ t(v.cle) }}
    </NuxtLink>
  </nav>
</template>
