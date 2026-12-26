<script setup lang="ts">
import type { Theme } from '~/utils/goodways'
/** Un thème : le problème, un premier geste selon qui l'on est, ceux qui ont réussi. */
const { t, locale } = useI18n()
const { lien, q, pratiques, nomTheme, compter } = useEcranGoodways()
const theme = computed<Theme>(() => { const v = q('theme').value as Theme; return THEMES_GOODWAYS.includes(v) ? v : 'corruption' })
const { data: conseils } = await useAsyncData(() => `goodways-conseils-${locale.value}`, () => chargerConseils(locale.value))
const ROLES = ['citoyen', 'elu', 'ecole', 'diaspora']
const role = ref(0)
const liste = computed(() => pratiques.value.filter(p => p.themes.includes(theme.value)))
const voisins = computed(() => familleDe(theme.value).themes.filter(x => x !== theme.value))
const n = (th: Theme) => pratiques.value.filter(p => p.themes.includes(th)).length
const conseil = computed(() => conseils.value?.[theme.value])
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('themes')" />
    <div class="grid gap-[18px] md:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
      <div class="flex flex-col justify-center gap-2.5 rounded-lg bg-af-chocolat px-[18px] py-5 text-af-surface md:px-[30px] md:py-[26px]">
        <GoodwaysIcone :d="ICONES_THEME[theme]" :taille="54" class="text-af-or" /><h1 class="text-[28px] leading-[1.08] !text-af-surface md:text-4xl">{{ nomTheme(theme) }}</h1><p class="text-lg leading-[1.4]">{{ conseil?.probleme }}</p>
      </div>
      <div class="flex flex-col gap-3.5 rounded-lg border border-af-bordure bg-af-surface px-4 py-[18px] md:px-6 md:py-[22px]">
        <h2 class="text-[22px] leading-tight">{{ t('goodways.themes.commencer') }}</h2>
        <div class="flex flex-wrap gap-2" role="group" :aria-label="t('goodways.themes.je_suis')"><GoodwaysChoix v-for="(r, i) in ROLES" :key="r" :actif="role === i" @click="role = i">{{ t(`goodways.role.${r}`) }}</GoodwaysChoix></div>
        <p class="flex-1 rounded-lg bg-af-fond px-4 py-3.5 text-lg leading-[1.35]" aria-live="polite">{{ conseil?.gestes[role] }}</p>
        <GoodwaysBouton v-if="liste[0]" plein :to="lien('mission', { pratique: liste[0].ref })" class="min-h-14 !text-lg">{{ t('goodways.mission.titre') }}<GoodwaysIcone :d="ICONES.fleche" :taille="22" :trait="2.6" class="rtl:-scale-x-100" /></GoodwaysBouton>
      </div>
    </div>
    <section v-if="liste.length" class="pt-6 md:pt-[30px]"><h2 class="mb-3.5 text-[22px] leading-[1.15] md:text-4xl">{{ t('goodways.themes.reussi') }}</h2><div class="grid gap-3.5 md:grid-cols-3"><GoodwaysTuile v-for="p in liste" :key="p.ref" :p="p" /></div></section>
    <section class="pt-6 md:pt-[30px]"><h2 class="mb-3.5 text-[22px] leading-[1.15] md:text-4xl">{{ t('goodways.themes.voisins') }}</h2>
      <div class="grid grid-cols-2 gap-2 md:gap-2.5 xl:grid-cols-4">
        <NuxtLink v-for="th in voisins" :key="th" :to="lien('theme', { theme: th })" class="flex min-h-[62px] items-center gap-2 rounded-lg border border-af-bordure bg-af-surface px-1.5 py-1.5 leading-tight hover:border-af-chocolat hover:bg-af-sable md:min-h-[74px] md:gap-3 md:py-2 md:pe-3 md:ps-[9px]"><i class="grid size-8 shrink-0 place-items-center rounded-lg bg-af-sable text-af-chocolat md:size-12"><GoodwaysIcone :d="ICONES_THEME[th]" :taille="24" /></i><span class="min-w-0"><b class="block text-sm md:text-base">{{ nomTheme(th) }}</b><small class="text-sm text-af-atone">{{ compter(n(th)) }}</small></span></NuxtLink>
      </div>
      <GoodwaysBouton :to="lien('themes')" class="mt-4">{{ t('goodways.themes.voir') }}</GoodwaysBouton>
    </section>
  </div>
</template>
