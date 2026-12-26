<script setup lang="ts">
import type { Theme, Zone } from '~/utils/goodways'
/** Accueil : raconter, choisir une carte, la jarre des problèmes, agir, copier. */
const { t } = useI18n()
const { lien, zone, pratiques, parRef, lienFiche, lieuDe, router, moi } = useEcranGoodways()
const { faites } = useActivitesGoodways()
const { brouillon } = useBrouillonGoodways()

const enAfro = computed(() => zone.value === 'afro')
const recit = computed({ get: () => brouillon.value.recit, set: (v) => { brouillon.value.recit = v } })
const { etat: voix, dicter } = useDicteeGoodways(recit, 500)
const raconter = (debut?: string) => {
  if (debut && recit.value.trim().length < 15) recit.value = `${t(`goodways.raconter.amorce.${debut}`)} `
  router.push(lien('raconter'))
}

const de = (codes: string[]) => codes.map(parRef).filter(p => !!p)
const vignettes = computed(() => de(enAfro.value ? ['jardin', 'hbcu'] : ['arbres', 'cheffe']))
const phare = computed(() => parRef(enAfro.value ? 'bresil' : 'ecoles') ?? pratiques.value[0] ?? null)
const copier = computed(() => de(enAfro.value ? ['barbiers', 'jardin', 'benin', 'titres'] : ['soignantes', 'wecyclers', 'cheffe', 'gando']))
const reparees = computed(() => de(enAfro.value ? ['jamaique', 'hbcu', 'colombie', 'ghana', 'sousou', 'soil'] : ['tracka', 'caboverde', 'jemna', 'fambul', 'caire', 'arbres']).filter(p => p.fuite))
const felicites = computed(() => de(enAfro.value ? ['dtown', 'bresil'] : ['banc', 'wecyclers']))
// La jarre de l’accueil a deux trous de plus que celle du jeu : un par thème montré.
const TROUS_ACCUEIL = [...TROUS, [61, 262, -1], [399, 262, 1]] as const
const THEMES_JARRE: Record<Zone, Theme[]> = {
  afrique: ['corruption', 'sante', 'ecole', 'dechets', 'environnement', 'valeurs', 'infra'],
  afro: ['afro', 'retour', 'ecole', 'agri', 'emploi', 'sante', 'savoirs'],
}
const trous = TROUS_ACCUEIL.map(() => ({ etat: 'coule' as const }))

// Étiquettes de la jarre : à gauche, à droite ou au-dessus de leur trou.
const etiquettes = computed(() => THEMES_JARRE[zone.value].map((th, i) => {
  const [x, y] = TROUS_ACCUEIL[i]!
  return { th, cote: i === 2 ? 'mi' : x < 230 ? 'ga' : 'dt', style: { left: `${(x + 34) / 5.28}%`, top: `${(y - 24) / 4.4}%` } }
}))
const icone = (l: Theme[]) => ICONES_THEME[l[0]!]
const AUSSI = [{ cle: 'graine', vue: 'graine' }, { cle: 'pagne', vue: 'pagne' }, { cle: 'troc', vue: 'troc' }] as const
const DEFINITION = [{ cle: 'marche', d: ICONES.coche }, { cle: 'prouve', d: ICONES.graphique }, { cle: 'copie', d: ICONES.copier }]
const TITRE = 'text-[22px] leading-[1.15] md:text-4xl'
const aRepondre = computed(() => moi.value?.reprises.find(r => r.nouvelle) ?? null)
const preuveDemandee = computed(() => moi.value?.recits.find(r => r.preuve_demandee) ?? null)
</script>

<template>
  <div>
    <section class="border-b border-af-bordure">
      <div class="mx-auto grid max-w-[1280px] items-center gap-3.5 px-4 pt-3.5 pb-5 md:px-8 md:pt-5 lg:grid-cols-[minmax(0,1.08fr)_minmax(0,1fr)] lg:gap-9">
        <div class="flex min-w-0 flex-col gap-[11px] md:gap-3.5">
          <NuxtLink v-if="aRepondre" :to="lien('suivi', { nouvelle: aRepondre.nouvelle! })" class="flex items-center gap-3 rounded-lg border border-af-chocolat bg-af-surface px-4 py-3 font-bold hover:bg-af-sable">
            <GoodwaysIcone :d="ICONES.oui" class="text-af-chocolat" /><span class="flex-1">{{ t('goodways.suivi.question', { ville: aRepondre.ville }) }}</span><GoodwaysIcone :d="ICONES.fleche" class="text-af-chocolat rtl:-scale-x-100" />
          </NuxtLink>
          <NuxtLink v-if="preuveDemandee" :to="lien('preuve', { pratique: preuveDemandee.id })" class="flex items-center gap-3 rounded-lg border border-af-chocolat bg-af-surface px-4 py-3 font-bold hover:bg-af-sable">
            <GoodwaysIcone :d="ICONES.photo" class="text-af-chocolat" /><span class="flex-1">{{ t('goodways.preuve.demandee', { titre: preuveDemandee.titre }) }}</span><GoodwaysIcone :d="ICONES.fleche" class="text-af-chocolat rtl:-scale-x-100" />
          </NuxtLink>
          <h1 class="text-[clamp(28px,8.2vw,36px)] leading-[1.07]">{{ t('goodways.accueil.titre1') }}<br>
            <span class="relative inline-block text-af-chocolat"><svg viewBox="0 0 300 20" preserveAspectRatio="none" aria-hidden="true" class="absolute -bottom-[.26em] left-0 h-[.34em] w-full fill-af-sable-fonce"><path d="M3 13C60 5 120 4 170 7S260 12 297 6L294 14C240 19 200 14 150 14S50 15 5 18z" /></svg><span class="relative">{{ t('goodways.accueil.titre2') }}</span></span>
          </h1>
          <p class="mt-1 max-w-[540px] font-(family-name:--font-af-titre) text-lg leading-[1.34] text-af-corps md:text-[22px]">{{ t(enAfro ? 'goodways.accueil.phrase_afro' : 'goodways.accueil.phrase') }}</p>

          <div class="grid rounded-lg border border-af-bordure bg-af-surface md:grid-cols-[150px_minmax(0,1fr)] xl:grid-cols-[196px_minmax(0,1fr)]">
            <div class="relative min-h-32 rounded-t-lg border-b border-dashed border-af-bordure bg-af-sable md:min-h-[204px] md:rounded-s-lg md:rounded-tr-none md:border-e md:border-b-0" aria-hidden="true">
              <i v-if="vignettes[0]" class="absolute top-3.5 left-[44%] block h-[100px] w-[136px] rotate-[5deg] bg-af-surface p-1.5 shadow-sm md:left-[26px] md:h-[98px] md:w-28 xl:left-[46px] xl:w-[132px]"><GoodwaysPhoto :p="vignettes[0]" /></i>
              <i v-if="vignettes[1]" class="absolute top-3 left-[7%] block h-[104px] w-[142px] -rotate-[4deg] bg-af-surface p-1.5 shadow-sm md:top-[92px] md:left-[9px] md:h-[100px] md:w-[122px] xl:top-[76px] xl:left-3.5 xl:h-[108px] xl:w-[140px]"><GoodwaysPhoto :p="vignettes[1]" /></i>
              <GoodwaysTampon :mot="t('goodways.accueil.tampon')" class="absolute right-3 -bottom-2.5 size-[88px] rounded-full md:right-1 md:bottom-1.5 md:size-[82px]" />
            </div>
            <form class="flex min-w-0 flex-col justify-between gap-3.5 px-3.5 pt-[18px] pb-3.5 md:px-5 md:pb-[18px]" @submit.prevent="raconter()">
              <label for="gw-bp" class="font-(family-name:--font-af-titre) text-[22px] leading-[1.15]">{{ t('goodways.accueil.racontez') }}</label>
              <div class="flex items-center gap-2.5 border-b-2 border-af-chocolat text-af-chocolat focus-within:border-af-indigo">
                <GoodwaysIcone :d="ICONES.crayon" /><input id="gw-bp" v-model="recit" type="text" maxlength="500" autocomplete="off" :placeholder="t('goodways.accueil.racontez_ex')" class="min-h-[50px] w-full min-w-0 flex-1 bg-transparent text-base text-af-encre outline-none placeholder:text-af-atone md:text-lg">
                <GoodwaysMicro :etat="voix" @click="dicter" />
              </div>
              <p v-if="voix" class="text-sm text-af-atone" aria-live="polite">{{ t(voix === 'ecoute' ? 'goodways.voix.ecoute_micro' : 'goodways.voix.clavier') }}</p>
              <div class="flex flex-col justify-between gap-2.5 md:flex-row md:flex-wrap md:items-center">
                <div class="flex flex-wrap gap-2" role="group" :aria-label="t('goodways.raconter.commencer')">
                  <button v-for="a in ['ecole', 'village']" :key="a" type="button" class="min-h-11 rounded-lg border border-dashed border-af-chocolat px-2.5 py-1.5 font-semibold text-af-chocolat-fonce hover:bg-af-sable" @click="raconter(a)">{{ t(`goodways.raconter.amorce.${a}`).replace(/,$/, '') }}…</button>
                </div>
                <button type="submit" class="inline-flex min-h-[50px] items-center justify-center gap-2 rounded-lg bg-af-chocolat px-5 py-2 text-lg font-bold text-af-surface hover:bg-af-chocolat-fonce">{{ t('goodways.nav.raconter') }}<GoodwaysIcone :d="ICONES.fleche" :taille="22" :trait="2.4" class="rtl:-scale-x-100" /></button>
              </div>
            </form>
          </div>

          <div class="grid grid-cols-3 gap-[7px] md:grid-cols-[1fr_1.5fr_1fr] md:gap-2.5" role="group" :aria-label="t('goodways.accueil.ouvrir_carte')">
            <NuxtLink v-for="c in [{ cle: 'afrique', img: 'afrique', to: lien('carte') }, { cle: 'afro', img: 'afrodescendants', to: lien('carte', { zone: 'afro' }) }, { cle: 'un_pays', img: 'afrique-claire', to: lien('pays') }]" :key="c.cle" :to="c.to" class="flex min-h-[98px] flex-col items-center justify-center gap-1 rounded-lg border-2 px-1 py-2 text-center text-[13px] leading-[1.15] font-bold hover:border-af-chocolat md:min-h-[88px] md:text-base xl:flex-row xl:justify-start xl:gap-2.5 xl:px-3 xl:text-start" :class="c.cle === zone ? 'border-af-chocolat bg-af-sable' : 'border-af-bordure bg-af-surface'">
              <span class="relative shrink-0"><img :src="`/goodways/${c.img}.svg`" alt="" width="66" height="70" class="h-[55px] w-auto object-contain md:h-[70px]"><GoodwaysDrapeau v-if="c.cle === 'un_pays'" iso="rw" rond class="absolute top-1/2 start-1/3 !size-7 border-2 border-af-surface !ring-2 !ring-af-chocolat md:!size-8" /></span>{{ t(`goodways.zone.${c.cle}`) }}
            </NuxtLink>
          </div>
        </div>

        <div class="relative flex flex-col items-center">
          <div class="relative w-full max-w-[230px] md:max-w-[430px]">
            <GoodwaysJarre :dite="t('goodways.jarre.dite')" :trous="trous" :places="TROUS_ACCUEIL" :eau="205" />
            <div class="hidden md:block" dir="ltr">
              <NuxtLink v-for="e in etiquettes" :key="e.th" :to="lien('theme', { theme: e.th })" class="absolute min-h-11 content-center rounded-lg border border-af-bordure bg-af-surface px-2.5 py-1.5 text-base leading-[1.1] font-bold whitespace-nowrap hover:bg-af-chocolat hover:text-af-surface xl:px-[15px]" :class="{ ga: '-translate-x-[calc(100%+24px)] -translate-y-1/2', dt: 'translate-x-6 -translate-y-1/2', mi: '-translate-x-1/2 -translate-y-[68px]' }[e.cote]" :style="e.style">{{ t(`goodways.court.${e.th}`) }}</NuxtLink>
            </div>
          </div>
          <div class="mt-1.5 flex flex-wrap justify-center gap-[7px] md:hidden">
            <NuxtLink v-for="e in etiquettes" :key="e.th" :to="lien('theme', { theme: e.th })" class="min-h-11 content-center rounded-lg border border-af-bordure bg-af-surface px-3 py-1.5 leading-[1.1] font-bold">{{ t(`goodways.court.${e.th}`) }}</NuxtLink>
          </div>
          <div class="mt-2.5 flex w-full flex-wrap justify-center gap-2.5 md:mt-1">
            <GoodwaysBouton :to="lien('jarre')" class="w-full !border-af-chocolat md:w-auto">{{ t('goodways.accueil.boucher') }}</GoodwaysBouton>
            <GoodwaysBouton :to="lien('themes')" class="w-full !border-af-chocolat md:w-auto">{{ t('goodways.themes.voir') }}</GoodwaysBouton>
          </div>
        </div>
      </div>
    </section>

    <section class="mx-auto max-w-[1280px] px-4 md:px-8">
      <div class="mt-5 flex flex-wrap items-baseline justify-between gap-x-4"><h2 :class="TITRE">{{ t('goodways.agir.titre') }}</h2><ClientOnly><span v-if="faites.length" class="font-bold" aria-live="polite">{{ t(faites.length === 6 ? 'goodways.agir.six' : 'goodways.agir.compte', { n: faites.length }, faites.length) }}</span></ClientOnly></div>
      <div class="-mx-4 mt-3 flex snap-x snap-mandatory scroll-px-4 gap-3 overflow-x-auto px-4 pb-1 [scrollbar-width:none] md:mx-0 md:grid md:grid-cols-3 md:gap-4 md:px-0">
        <NuxtLink v-for="a in ['jarre', 'geste', 'tambour'] as const" :key="a" :to="lien(a)" class="group relative flex shrink-0 basis-[min(78%,300px)] snap-start flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface hover:border-af-chocolat">
          <ClientOnly><GoodwaysFait v-if="faites.includes(a)" class="absolute start-3 top-3 z-10" /></ClientOnly>
          <span class="relative block h-[164px] overflow-hidden border-b border-af-bordure lg:h-[196px]" :class="a === 'geste' ? 'bg-af-sable-fonce' : 'bg-af-sable'" aria-hidden="true">
            <GoodwaysJarre v-if="a === 'jarre'" dite="" :trous="[{ etat: 'plein' }, { etat: 'plein' }, { etat: 'coule' }, { etat: 'coule' }, { etat: 'coule' }]" :places="TROUS" :eau="180" mini class="absolute top-3 left-1/2 !w-[180px] -translate-x-1/2 lg:!w-[208px]" />
            <span v-else-if="a === 'geste'" class="absolute inset-0 flex flex-col items-center justify-center gap-[9px]">
              <span v-for="(g, i) in ['lieu', 'aine', 'merci']" :key="g" class="flex w-[206px] items-center gap-2.5 rounded-sm bg-af-surface py-2 ps-2 pe-2.5 font-(family-name:--font-af-titre) text-base leading-tight shadow-sm lg:w-[250px] lg:text-lg" :class="['-translate-x-4 -rotate-[1.4deg]', 'translate-x-4 rotate-1', '-translate-x-2 -rotate-[.6deg]'][i]">
                <i class="grid size-7 shrink-0 place-items-center rounded-full" :class="i < 2 ? 'bg-af-vert text-af-surface' : 'border-2 border-dashed border-af-chocolat'"><GoodwaysIcone v-if="i < 2" :d="ICONES.coche" :taille="17" :trait="3.4" /></i>{{ t('goodways.geste.jai', { geste: t(`goodways.geste.fait.${g}`) }) }}
              </span>
            </span>
            <span v-else class="absolute inset-0">
              <i v-for="(p, i) in felicites" :key="p.ref" class="absolute block h-[92px] w-[104px] bg-af-surface p-1.5 shadow-sm lg:h-28 lg:w-[132px]" :class="i ? 'top-11 right-[calc(50%-142px)] rotate-[4deg] lg:right-[calc(50%-184px)]' : 'top-[26px] left-[calc(50%-142px)] -rotate-[5deg] lg:left-[calc(50%-184px)]'"><GoodwaysPhoto :p="p" /></i>
              <img src="/goodways/tambour.svg" alt="" loading="lazy" class="absolute top-4 left-1/2 h-[140px] w-[108px] -translate-x-1/2 object-contain lg:h-[170px] lg:w-[134px]">
            </span>
          </span>
          <span class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 px-[15px] py-3 md:ps-5 md:pe-[18px] md:pt-[15px] md:pb-4">
            <span class="font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t(`goodways.agir.${a}`) }}</span><small class="col-start-1 text-base leading-[1.3] text-af-atone">{{ t(`goodways.agir.${a}_dit`) }}</small>
            <i class="col-start-2 row-span-2 row-start-1 grid size-[46px] place-items-center rounded-full border border-af-chocolat text-af-chocolat transition-colors duration-200 group-hover:bg-af-chocolat group-hover:text-af-surface"><GoodwaysIcone :d="ICONES.fleche" :taille="22" :trait="2.3" class="rtl:-scale-x-100" /></i>
          </span>
        </NuxtLink>
      </div>
      <div class="mt-3.5 grid grid-cols-3 gap-2 md:flex md:items-center md:gap-3">
        <p class="col-span-3 text-af-corps md:ms-0.5 md:me-1.5">{{ t('goodways.agir.aussi') }}</p>
        <NuxtLink v-for="a in AUSSI" :key="a.cle" :to="lien(a.vue)" class="relative flex min-h-[60px] flex-1 flex-col items-center justify-center gap-[5px] rounded-lg border border-af-bordure bg-af-surface px-1 py-2.5 text-center font-(family-name:--font-af-titre) text-base leading-[1.15] hover:border-af-chocolat hover:bg-af-sable md:flex-row md:justify-start md:gap-[11px] md:py-1.5 md:ps-2 md:pe-3.5 md:text-start lg:text-lg">
          <svg viewBox="0 0 48 48" aria-hidden="true" class="size-11 shrink-0">
            <template v-if="a.cle === 'graine'"><path d="M24 34V20" stroke-width="3" stroke-linecap="round" class="stroke-af-vert" /><path d="M24 22C24 13 17 9 8 10c0 8 6 13 16 12zM24 18c0-8 6-13 15-12 1 8-5 13-15 12z" class="fill-af-vert" /><path d="M8 38c4-6 28-6 32 0-2 5-30 5-32 0z" class="fill-af-chocolat" /><ellipse cx="24" cy="36" rx="5" ry="3.500" class="fill-af-or" /></template>
            <template v-else-if="a.cle === 'pagne'"><GoodwaysMotif v-for="(n, i) in [0, 2, 2, 1]" :key="i" :n="n" :transform="`translate(${4 + (i % 2) * 20} ${4 + (i >> 1) * 20}) scale(.333)`" /></template>
            <template v-else><circle cx="15" cy="29" r="11" class="fill-af-chocolat" /><circle cx="33" cy="29" r="11" class="fill-af-vert" /><path d="M9 14c6-8 22-9 29-1M38 5v8h-8" fill="none" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" class="stroke-af-indigo" /><path d="M10 29h10M15 24v10M28.500 29l3.500 3.500 6-7" fill="none" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" class="stroke-af-surface" /></template>
          </svg>
          <span>{{ t(`goodways.agir.${a.cle}`) }}<small class="hidden font-af text-sm leading-tight text-af-atone md:block">{{ t(`goodways.agir.${a.cle}_dit`) }}</small></span>
          <ClientOnly><GoodwaysFait v-if="faites.includes(a.cle)" class="absolute end-1.5 top-1.5 md:static md:ms-auto" /></ClientOnly>
        </NuxtLink>
      </div>
    </section>

    <section v-if="phare" class="mx-auto max-w-[1280px] px-4 pt-6 pb-2 md:px-8 md:pt-[30px]">
      <h2 class="mb-3.5" :class="TITRE">{{ t('goodways.accueil.a_copier') }}</h2>
      <div class="grid gap-3.5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.12fr)]">
        <NuxtLink :to="lienFiche(phare)" class="relative block min-h-[400px] overflow-hidden rounded-lg md:min-h-[430px] lg:min-h-[560px]">
          <span class="absolute inset-0"><GoodwaysPhoto :p="phare" grande /></span>
          <span class="absolute inset-x-4 bottom-4 flex flex-col gap-1 rounded-lg bg-af-surface px-5 pt-4 pb-[18px] leading-[1.3]">
            <span class="flex items-center gap-1.5 text-sm font-bold text-af-atone"><GoodwaysDrapeau :iso="phare.pays" class="!h-[18px] !w-6" />{{ lieuDe(phare) }}</span>
            <span class="font-(family-name:--font-af-titre) text-[22px] leading-[1.15] md:text-[28px]">{{ phare.titre }}</span>
            <span v-if="phare.chiffre" class="font-(family-name:--font-af-titre) text-4xl leading-[1.15] text-af-vert"><bdi dir="ltr">{{ phare.chiffre }}</bdi></span><span>{{ phare.legende }}</span>
          </span>
        </NuxtLink>
        <div class="grid grid-cols-2 gap-[9px] md:gap-3.5"><GoodwaysTuile v-for="p in copier" :key="p.ref" :p="p" :etiquette="p.themes[0] && t(`goodways.theme.${p.themes[0]}`)" sans-preuve basse /></div>
      </div>
    </section>

    <section v-if="reparees.length" class="mt-7 border-y border-af-bordure bg-af-sable py-[30px]">
      <div class="mx-auto max-w-[1280px] px-4 md:px-8">
        <h2 class="mb-3.5" :class="TITRE">{{ t('goodways.accueil.probleme_solution') }}</h2>
        <div class="grid gap-2">
          <NuxtLink v-for="p in reparees" :key="p.ref" :to="lienFiche(p)" class="grid min-h-[78px] items-center gap-[9px] rounded-lg border border-af-bordure bg-af-surface p-3 leading-tight hover:border-af-chocolat md:grid-cols-[minmax(0,1.25fr)_26px_minmax(0,1.2fr)_minmax(0,1fr)] md:gap-5 md:py-2.5 md:pe-5">
            <span class="flex items-center gap-3.5 text-base font-semibold md:text-lg"><i class="grid size-[50px] shrink-0 place-items-center rounded-lg bg-af-chocolat text-af-surface"><GoodwaysIcone :d="icone(p.themes)" :taille="26" /></i>{{ p.fuite }}</span>
            <GoodwaysIcone :d="ICONES.fleche" :taille="26" :trait="2.4" class="hidden text-af-chocolat md:block rtl:-scale-x-100" />
            <span class="flex items-center gap-[13px]"><GoodwaysDrapeau :iso="p.pays" class="!h-[30px] !w-10" /><span><b class="block text-lg">{{ p.titre }}</b><small class="text-base text-af-atone">{{ lieuDe(p) }}</small></span></span>
            <span><b class="block font-(family-name:--font-af-titre) text-[28px] leading-[1.1] font-normal text-af-vert"><bdi dir="ltr">{{ p.chiffre }}</bdi></b><small class="text-base text-af-atone">{{ p.legende }}</small></span>
          </NuxtLink>
        </div>
        <div class="mt-5 flex justify-center"><GoodwaysBouton :to="lien('carte', enAfro ? { zone: 'afro' } : {})">{{ t('goodways.accueil.voir_carte', { n: pratiques.length }, pratiques.length) }}</GoodwaysBouton></div>
      </div>
    </section>

    <section class="mx-auto max-w-[1280px] px-4 pt-6 pb-11 md:px-8 md:pt-[30px]">
      <h2 class="mb-3.5" :class="TITRE">{{ t('goodways.definition.titre') }}</h2>
      <div class="grid gap-[9px] md:grid-cols-3 md:gap-3.5">
        <div v-for="d in DEFINITION" :key="d.cle" class="grid grid-cols-[62px_1fr] items-center gap-x-4 rounded-lg border border-af-bordure bg-af-surface px-[18px] py-4 leading-[1.3]">
          <i class="row-span-2 grid size-[62px] place-items-center rounded-lg bg-af-sable text-af-vert"><GoodwaysIcone :d="d.d" :taille="34" /></i><b class="self-end font-(family-name:--font-af-titre) text-[22px] font-normal">{{ t(`goodways.definition.${d.cle}`) }}</b><span class="self-start text-af-corps">{{ t(`goodways.definition.${d.cle}_dit`) }}</span>
        </div>
      </div>
    </section>

    <section class="mx-auto max-w-[1280px] px-4 pb-[34px] md:px-8">
      <NuxtLink to="/universite/gouvernance/ideaforces" class="flex flex-col items-start justify-between gap-x-6 gap-y-3 rounded-lg bg-af-chocolat px-6 py-[18px] text-af-surface hover:bg-af-chocolat-fonce md:flex-row md:items-center">
        <span><b class="block font-(family-name:--font-af-titre) text-[22px] leading-tight font-normal">{{ t('goodways.ideaforces.titre') }}</b>{{ t('goodways.ideaforces.dit') }}</span>
        <strong class="flex shrink-0 items-center gap-2 text-af-or">{{ t('goodways.ideaforces.aller') }}<GoodwaysIcone :d="ICONES.fleche" :taille="22" :trait="2.4" class="rtl:-scale-x-100" /></strong>
      </NuxtLink>
    </section>
  </div>
</template>
