<template>
  <!-- Les applications déjà visitées, volontairement en retrait : ni fond ni
       cadre, un filet au-dessus. Rien tant qu'aucune n'a été ouverte. -->
  <section v-if="nombre" class="mt-4 border-t border-af-bordure pt-3" :aria-label="t('menu.explorer.titre')">
    <header class="flex items-baseline justify-between gap-2 px-4 text-[11px]/[1.4] text-af-atone">
      <h2 class="af-explorer-titre uppercase">{{ t('menu.explorer.titre') }}</h2>
      <button v-if="nombre > 1" type="button" class="flex items-center gap-1 hover:text-af-chocolat" @click="toutFermer">
        {{ t('menu.explorer.tout_fermer') }}
        <AfricansIconeMenu nom="x" class="size-3" />
      </button>
    </header>

    <ul class="mt-2 flex flex-col gap-1.5 px-4">
      <li v-for="categorie in categories" :key="categorie.id" class="flex items-start">
        <p class="w-[86px] shrink-0 pt-1.5 text-[11px]/[1.3] text-af-atone">{{ t(`${categorie.cle}.label`) }}</p>
        <ul class="flex min-w-0 flex-wrap gap-1">
          <li
            v-for="app in categorie.items"
            :key="app.id"
            class="group relative flex rounded-sm border border-af-bordure text-af-atone"
          >
            <NuxtLink
              :to="app.to"
              :aria-label="t(`${app.cle}.label`)"
              class="grid h-[26px] w-7 place-items-center rounded-s-sm hover:bg-af-chocolat/15 hover:text-af-chocolat focus-visible:text-af-chocolat pointer-coarse:h-9 pointer-coarse:w-9"
            >
              <AfricansIconeMenu :nom="app.icone" class="size-3.5" />
            </NuxtLink>
            <button
              type="button"
              :aria-label="t('menu.explorer.fermer', { application: t(`${app.cle}.label`) })"
              class="grid w-5 place-items-center rounded-e-sm hover:bg-af-chocolat/15 hover:text-af-chocolat focus-visible:text-af-chocolat pointer-coarse:w-8"
              @click="fermer(app.id)"
            >
              <AfricansIconeMenu nom="x" class="size-2.5 pointer-coarse:size-3" />
            </button>
            <!-- Bulle : souris et clavier seulement, l'`aria-label` la double. -->
            <span
              class="af-bulle pointer-events-none absolute bottom-full start-1/2 z-10 mb-1.5 hidden -translate-x-1/2 rounded-sm bg-af-encre px-2 py-1 text-[11px]/[1.3] whitespace-nowrap text-af-surface rtl:translate-x-1/2"
              aria-hidden="true"
            >{{ t(`${app.cle}.label`) }}</span>
          </li>
        </ul>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { categories, nombre, fermer, toutFermer } = useExplorer()
</script>

<style scoped>
/* Un `h2` pour la structure, pas pour l'apparence : le carnet le mettrait en Young Serif. */
.af-explorer-titre {
  font-family: var(--font-af);
  font-size: 11px;
  font-weight: 400;
  letter-spacing: 0.06em;
}
@media (hover: hover) {
  .group:hover > .af-bulle { display: block; }
}
.group:has(:focus-visible) > .af-bulle { display: block; }
</style>
