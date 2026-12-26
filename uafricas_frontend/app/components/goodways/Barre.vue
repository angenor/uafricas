<script setup lang="ts">
/** Nom de l'application et ses quatre entrées ; sur téléphone, une barre qui reste en haut. */
const { t } = useI18n()
const { lien, route } = useEcranGoodways()
const ENTREES = [
  { cle: 'solutions', vue: 'carte', d: ICONES.carte, vues: ['carte', 'liste', 'mission', 'reprendre', 'engage', 'suivi'] },
  { cle: 'themes', vue: 'themes', d: ICONES.themes, vues: ['themes', 'theme'] },
  { cle: 'pays', vue: 'pays', d: ICONES.pays, vues: ['pays'] },
  { cle: 'raconter', vue: 'raconter', d: ICONES.crayon, vues: ['raconter', 'preuve'] },
] as const
const PINCEAU = 'M3 13C60 5 120 4 170 7S260 12 297 6L294 14C240 19 200 14 150 14S50 15 5 18z'
const ici = (vues: readonly string[]) => (vues.includes(String(route.query.vue ?? '')) || (vues.includes('liste') && !!(route.query.pratique ?? route.query.pub) && !route.query.vue) ? 'page' : undefined)
</script>

<template>
  <div class="contents">
    <header class="border-b border-af-bordure bg-af-surface">
      <div class="mx-auto flex max-w-[1280px] items-center justify-between gap-4 px-4 py-2 md:px-8 md:py-3">
        <NuxtLink :to="lien('accueil')" class="font-(family-name:--font-af-titre) text-[22px] leading-snug text-af-chocolat md:text-[28px]" translate="no"><span class="text-af-vert">Good</span>ways</NuxtLink>
        <nav class="hidden items-center gap-1 md:flex lg:gap-[22px]" :aria-label="t('goodways.nav.titre')">
          <NuxtLink v-for="e in ENTREES" :key="e.cle" :to="lien(e.vue)" :aria-current="ici(e.vues)" class="group relative flex min-h-[52px] items-center gap-2 px-2 py-1.5 font-(family-name:--font-af-titre) text-base whitespace-nowrap hover:text-af-chocolat-fonce aria-[current=page]:text-af-chocolat lg:text-lg">
            <GoodwaysIcone :d="e.d" :taille="23" class="hidden text-af-chocolat lg:block" />{{ t(`goodways.nav.${e.cle}`) }}
            <svg viewBox="0 0 300 20" preserveAspectRatio="none" aria-hidden="true" class="absolute inset-x-1.5 bottom-px h-2 w-[calc(100%-12px)] fill-af-sable-fonce opacity-0 transition-opacity duration-200 group-hover:opacity-100 group-aria-[current=page]:fill-af-chocolat group-aria-[current=page]:opacity-100"><path :d="PINCEAU" /></svg>
          </NuxtLink>
        </nav>
      </div>
    </header>
    <nav class="sticky top-(--spacing-af-barre) z-20 grid grid-cols-4 border-b border-af-bordure bg-af-surface md:hidden" :aria-label="t('goodways.nav.titre')">
      <NuxtLink v-for="e in ENTREES" :key="e.cle" :to="lien(e.vue)" :aria-current="ici(e.vues)" class="group relative flex min-h-[58px] flex-col items-center gap-[3px] px-0.5 pt-[7px] pb-2 text-center text-sm leading-[1.1] font-bold text-af-corps aria-[current=page]:text-af-chocolat">
        <GoodwaysIcone :d="e.d" class="text-af-chocolat" />{{ t(`goodways.nav.${e.cle}_court`) }}
        <svg viewBox="0 0 300 20" preserveAspectRatio="none" aria-hidden="true" class="absolute bottom-px left-3.5 h-1.5 w-[calc(100%-28px)] fill-af-chocolat opacity-0 group-aria-[current=page]:opacity-100"><path :d="PINCEAU" /></svg>
      </NuxtLink>
    </nav>
  </div>
</template>
