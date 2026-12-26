<script setup lang="ts">
import type { Theme } from '~/utils/goodways'
/** Toutes les solutions, par famille, thème et lieu. */
const { t } = useI18n()
const { lien, q, pratiques, nomTheme, nomPays } = useEcranGoodways()
const theme = computed(() => { const v = q('theme').value as Theme | null; return v && THEMES_GOODWAYS.includes(v) ? v : null })
const famille = computed(() => (theme.value ? familleDe(theme.value) : null))
const lieu = computed(() => q('lieu').value ?? 'tous')
const vers = (th: string | null, l = lieu.value) => lien('liste', { theme: th ?? undefined, lieu: l === 'tous' ? undefined : l })
const lieux = computed(() => [...new Set(pratiques.value.map(p => p.pays).filter(p => !!p))] as string[])
const vues = computed(() => pratiques.value.filter(p => (!theme.value || p.themes.includes(theme.value))
  && (lieu.value === 'tous' || (lieu.value === 'afro' || lieu.value === 'afrique' ? dansZone(p, lieu.value) : p.pays === lieu.value))))
const ONGLET = 'min-h-[46px] shrink-0 content-center border-b-4 border-transparent px-0.5 py-1 font-(family-name:--font-af-titre) text-lg leading-tight text-af-corps hover:text-af-chocolat aria-[current=true]:border-af-chocolat aria-[current=true]:text-af-chocolat'
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <div class="mb-3.5 flex flex-wrap items-center justify-between gap-x-4 gap-y-2.5">
      <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ theme ? nomTheme(theme) : t('goodways.liste.titre') }}</h1>
      <GoodwaysBascule :nom="t('goodways.liste.affichage')" :choix="[{ nom: t('goodways.liste.carte'), d: ICONES.carte, actif: false, to: lien('carte') }, { nom: t('goodways.liste.liste'), d: ICONES.liste, actif: true, to: lien('liste') }]" />
    </div>
    <div class="mb-3 flex gap-x-[18px] overflow-x-auto border-b border-af-bordure [scrollbar-width:none] md:flex-wrap md:gap-x-[22px]" role="group" :aria-label="t('goodways.themes.famille')">
      <NuxtLink :to="vers(null)" replace :aria-current="!famille ? 'true' : undefined" :class="ONGLET">{{ t('goodways.themes.tous') }}</NuxtLink>
      <NuxtLink v-for="f in FAMILLES" :key="f.cle" :to="vers(f.themes[0]!)" replace :aria-current="famille?.cle === f.cle ? 'true' : undefined" :class="ONGLET">{{ t(`goodways.famille.${f.cle}`) }}</NuxtLink>
    </div>
    <div v-if="famille" class="flex flex-wrap gap-2" role="group" :aria-label="t('goodways.themes.theme')"><GoodwaysChoix v-for="th in famille.themes" :key="th" :to="vers(th)" replace :actif="th === theme">{{ nomTheme(th) }}</GoodwaysChoix></div>
    <div class="-mx-4 mt-2.5 mb-5 flex gap-2 overflow-x-auto px-4 pb-2 [scrollbar-width:none] md:mx-0 md:flex-wrap md:px-0" role="group" :aria-label="t('goodways.zone.titre')">
      <GoodwaysChoix v-for="l in ['tous', 'afrique', 'afro']" :key="l" :to="vers(theme, l)" replace :actif="lieu === l">{{ t(`goodways.zone.${l}`) }}</GoodwaysChoix>
      <GoodwaysChoix v-for="l in lieux" :key="l" :to="vers(theme, l)" replace :actif="lieu === l"><GoodwaysDrapeau :iso="l" />{{ nomPays(l) }}</GoodwaysChoix>
    </div>
    <div v-if="vues.length" class="grid grid-cols-2 gap-2.5 md:grid-cols-3 md:gap-3.5 xl:grid-cols-4"><GoodwaysTuile v-for="p in vues" :key="p.ref" :p="p" /></div>
    <div v-else class="flex flex-col items-start gap-3 rounded-lg border border-af-bordure bg-af-surface px-6 py-[22px]"><p class="font-(family-name:--font-af-titre) text-[22px]">{{ t('goodways.liste.vide') }}</p><p>{{ t('goodways.liste.vide_dit') }}</p><GoodwaysBouton plein :to="lien('raconter')">{{ t('goodways.liste.la_raconter') }}</GoodwaysBouton></div>
  </div>
</template>
