<script setup lang="ts">
/** Les 20 thèmes, en cinq affiches. */
const { t } = useI18n()
const { lien, pratiques, parRef, nomTheme, compter } = useEcranGoodways()
const { brouillon } = useBrouillonGoodways()
const n = (th: string) => pratiques.value.filter(p => (p.themes as string[]).includes(th)).length
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <div class="mb-4 flex flex-wrap items-center justify-between gap-x-5 gap-y-1.5"><h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.themes.titre') }}</h1><p class="flex items-center gap-2 text-af-corps"><i class="size-[18px] rounded-full border border-af-bordure bg-af-sable" />{{ t('goodways.themes.legende') }}</p></div>
    <div class="grid gap-3 md:grid-cols-6 md:gap-3.5 xl:grid-cols-5">
      <section v-for="(f, i) in FAMILLES" :key="f.cle" class="flex flex-col rounded-lg border border-af-bordure bg-af-surface xl:!col-span-1" :class="i < 3 ? 'md:col-span-2' : 'md:col-span-3'">
        <div class="grid grid-cols-[128px_minmax(0,1fr)] items-center gap-4 rounded-t-lg bg-af-sable p-3 md:block md:px-3.5 md:pt-3.5 md:pb-2.5">
          <i class="block h-[88px] bg-af-surface p-1.5 shadow-sm md:h-[142px]" :class="i % 2 ? 'rotate-[1.2deg]' : '-rotate-[1.2deg]'"><GoodwaysPhoto v-if="parRef(f.affiche)" :p="parRef(f.affiche)!" /></i>
          <h2 class="flex items-center gap-[9px] text-[22px] leading-[1.1] md:mt-3.5"><GoodwaysIcone :d="f.d" :taille="26" class="text-af-chocolat" />{{ t(`goodways.famille.${f.cle}`) }}</h2>
        </div>
        <div class="flex flex-col px-1.5 py-1">
          <NuxtLink v-for="th in f.themes" :key="th" :to="lien('theme', { theme: th })" class="group flex min-h-[50px] items-center gap-2.5 border-b border-af-bordure px-2 py-1.5 leading-tight font-semibold last:border-b-0 hover:bg-af-sable hover:text-af-chocolat-fonce md:min-h-[58px]" :aria-label="`${nomTheme(th)}, ${compter(n(th))}`">
            <GoodwaysIcone :d="ICONES_THEME[th]" :taille="26" :trait="1.7" class="text-af-chocolat" /><span class="min-w-0 flex-1">{{ nomTheme(th) }}</span><b class="grid h-[30px] min-w-[30px] shrink-0 place-items-center rounded-full bg-af-sable font-(family-name:--font-af-titre) font-normal text-af-chocolat-fonce group-hover:bg-af-chocolat group-hover:text-af-surface">{{ n(th) }}</b>
          </NuxtLink>
        </div>
        <NuxtLink v-if="i === 4" :to="lien('raconter')" class="mx-3 mt-1.5 mb-3 flex min-h-[84px] flex-1 items-center gap-3.5 rounded-lg border border-dashed border-af-chocolat p-2.5 hover:bg-af-sable md:flex-col md:justify-center md:gap-2 md:text-center" @click="brouillon.theme = 'autre'">
          <svg viewBox="0 0 120 120" aria-hidden="true" class="size-14 -rotate-[9deg] stroke-af-tampon md:size-[68px]" fill="none"><circle cx="60" cy="60" r="55" stroke-width="4" /><circle cx="60" cy="60" r="46" stroke-width="1.5" /><path d="M60 40v40M40 60h40" stroke-width="6" stroke-linecap="round" /></svg>
          <span><b class="block font-(family-name:--font-af-titre) text-lg leading-tight font-normal">{{ t('goodways.themes.autre') }}</b><small class="text-sm text-af-atone">{{ t('goodways.themes.autre_dit') }}</small></span>
        </NuxtLink>
      </section>
    </div>
  </div>
</template>
