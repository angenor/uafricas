<script setup lang="ts">
import type { Theme, Zone } from '~/utils/goodways'
/** « Les solutions » : un thème à gauche, la carte au milieu, une solution à droite. */
const { t } = useI18n()
const { lien, zone, q, pratiques, lienFiche, lieuDe, nomTheme, nomPays, router } = useEcranGoodways()

const dans = (th: Theme, z: Zone) => pratiques.value.filter(p => p.themes.includes(th) && dansZone(p, z)).sort((a, b) => (z === 'afro' ? Number(b.afro) - Number(a.afro) : 0))
const theme = computed<Theme>(() => {
  const v = q('theme').value as Theme | null
  if (v && THEMES_GOODWAYS.includes(v) && dans(v, zone.value).length) return v
  return zone.value === 'afro' ? 'afro' : 'corruption'
})
const solutions = computed(() => dans(theme.value, zone.value))
const rang = ref(0)
watch([theme, zone], () => { rang.value = 0 })
const actuelle = computed(() => solutions.value[rang.value] ?? solutions.value[0] ?? null)
const familles = computed(() => FAMILLES.map(f => ({ ...f, themes: f.themes.map(th => ({ th, n: dans(th, th === 'afro' ? 'afro' : zone.value).length })).filter(x => x.n) })).filter(f => f.themes.length))
const versTheme = (th: Theme) => lien('carte', { theme: th, ...(zone.value === 'afro' || th === 'afro' ? { zone: 'afro' } : {}) })

const touches = computed(() => [...new Set(solutions.value.flatMap(p => [p.pays, ...p.arbre.map(b => b.pays)]).filter((x): x is string => !!x && (zone.value === 'afro') !== paysDeZone('afrique').includes(x)))])
const pions = computed(() => solutions.value.filter(p => p.pays).map((p, i) => ({ pays: p.pays!, actif: i === rang.value, dit: `${nomPays(p.pays)} : ${p.titre}` })))
const phrase = computed(() => t('goodways.carte.phrase', { n: touches.value.length }, touches.value.length))
const tourner = (d: number) => { rang.value = (rang.value + d + solutions.value.length) % solutions.value.length }
// « 58 solutions, une carte » : la fin en chocolat, coupée à la virgule de la langue.
const titre = computed(() => t('goodways.carte.titre', { n: pratiques.value.length }, pratiques.value.length).split(/(?<=[,،፣])/))
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2.5 pb-3.5">
      <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ titre[0] }}<span v-if="titre[1]" class="text-af-chocolat">{{ titre[1] }}</span></h1>
      <div class="flex w-full flex-wrap gap-2.5 md:w-auto">
        <GoodwaysBascule :nom="t('goodways.zone.titre')" :choix="[{ nom: t('goodways.zone.afrique'), actif: zone === 'afrique', to: lien('carte') }, { nom: t('goodways.zone.afro'), actif: zone === 'afro', to: lien('carte', { zone: 'afro' }) }]" />
        <GoodwaysBascule :nom="t('goodways.liste.affichage')" :choix="[{ nom: t('goodways.liste.carte'), d: ICONES.carte, actif: true, to: lien('carte') }, { nom: t('goodways.liste.liste'), d: ICONES.liste, actif: false, to: lien('liste') }]" />
      </div>
    </div>

    <section class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:grid md:grid-cols-[240px_minmax(0,1fr)] xl:grid-cols-[276px_minmax(0,1fr)_384px]" :aria-label="t('goodways.carte.themes')">
      <div class="flex flex-col border-b border-af-bordure px-2.5 py-1 md:border-e md:border-b-0 md:p-2.5" role="group" :aria-label="t('goodways.carte.themes')">
        <div v-for="f in familles" :key="f.cle" class="border-b border-af-bordure last:border-b-0">
          <button type="button" class="flex min-h-11 w-full items-center gap-[11px] rounded-lg px-2.5 py-1 text-start font-(family-name:--font-af-titre) text-lg leading-[1.15] hover:bg-af-sable aria-expanded:text-af-chocolat" :aria-expanded="f.themes.some(x => x.th === theme)" @click="router.push(versTheme(f.themes[0]!.th))">
            <GoodwaysIcone :d="f.d" :taille="25" class="text-af-chocolat" /><span class="flex-1">{{ t(`goodways.famille.${f.cle}`) }}</span><GoodwaysIcone :d="ICONES.apres" :taille="18" :trait="2.4" class="text-af-chocolat transition-transform duration-200" :class="f.themes.some(x => x.th === theme) ? 'rotate-90' : 'rtl:-scale-x-100'" />
          </button>
          <div v-if="f.themes.some(x => x.th === theme)" class="ms-3 mb-1.5 flex flex-col gap-0.5 border-s-2 border-af-sable-fonce ps-[9px]">
            <NuxtLink v-for="x in f.themes" :key="x.th" :to="versTheme(x.th)" replace :aria-current="x.th === theme ? 'true' : undefined" class="group flex min-h-[42px] items-center gap-[11px] rounded-lg px-2.5 py-1 leading-[1.15] font-bold hover:bg-af-sable aria-[current=true]:bg-af-chocolat aria-[current=true]:text-af-surface">
              <GoodwaysIcone :d="ICONES_THEME[x.th]" :taille="23" class="text-af-chocolat group-aria-[current=true]:text-af-or" /><span class="flex-1">{{ nomTheme(x.th) }}</span><b class="font-(family-name:--font-af-titre) font-normal">{{ x.n }}</b>
            </NuxtLink>
          </div>
        </div>
      </div>

      <div class="order-3 flex flex-col justify-center px-2.5 pt-3.5 pb-2.5 md:order-none">
        <p class="px-2 font-(family-name:--font-af-titre) text-lg leading-tight">{{ phrase }}</p>
        <GoodwaysGeo class="max-w-[430px]" :zone="zone" :titre="phrase" :forts="actuelle?.pays ? [actuelle.pays] : []" :clairs="touches" :pions="pions" @pion="rang = $event" />
      </div>

      <article v-if="actuelle" class="order-2 flex flex-col border-b border-af-bordure md:order-none md:col-span-2 md:border-t md:border-b-0 xl:col-span-1 xl:border-s xl:border-t-0" aria-live="polite">
        <div class="relative min-h-[170px] flex-1 overflow-hidden xl:min-h-[200px]">
          <span class="absolute inset-0"><GoodwaysPhoto :p="actuelle" grande /></span>
          <span class="absolute start-3.5 top-3.5 rounded-lg bg-af-surface px-3 py-1 font-bold">{{ t('goodways.carte.rang', { i: rang + 1, n: solutions.length }) }}</span>
          <span v-if="solutions.length > 1" class="absolute end-2.5 bottom-2.5 flex gap-1.5">
            <button v-for="d in [-1, 1]" :key="d" type="button" class="grid size-11 place-items-center rounded-full bg-af-surface text-af-chocolat hover:bg-af-sable" :aria-label="t(d < 0 ? 'goodways.carte.avant' : 'goodways.carte.apres')" @click="tourner(d)"><GoodwaysIcone :d="d < 0 ? ICONES.avant : ICONES.apres" :taille="22" :trait="2.8" class="rtl:-scale-x-100" /></button>
          </span>
        </div>
        <div class="flex flex-col gap-[9px] px-[18px] pt-3.5 pb-4">
          <p class="flex items-center gap-2 font-bold text-af-atone"><GoodwaysDrapeau :iso="actuelle.pays" />{{ lieuDe(actuelle) }}</p>
          <h2 class="text-[22px] leading-[1.16]">{{ actuelle.titre }}</h2>
          <p v-if="actuelle.chiffre" class="font-(family-name:--font-af-titre) text-4xl leading-[1.05] text-af-vert"><bdi dir="ltr">{{ actuelle.chiffre }}</bdi></p>
          <p class="leading-[1.3]">{{ actuelle.legende }}</p>
          <GoodwaysPerles :niveau="actuelle.niveau" />
          <div class="mt-1 flex gap-2.5"><GoodwaysBouton plein :to="lienFiche(actuelle)" class="flex-1 !px-3">{{ t('goodways.commun.comment_fait') }}</GoodwaysBouton><GoodwaysBouton :to="lien('theme', { theme })" class="!px-3.5">{{ t('goodways.carte.defi') }}</GoodwaysBouton></div>
        </div>
      </article>
    </section>

    <section class="pt-6 md:pt-[30px]">
      <h2 class="mb-3.5 text-[22px] leading-[1.15] md:text-4xl">{{ t('goodways.preuve.devise') }}</h2>
      <div class="grid gap-3.5 md:grid-cols-3">
        <div v-for="n in 3" :key="n" class="rounded-lg border border-af-bordure bg-af-surface px-4 py-[18px] md:px-6 md:py-[22px]"><GoodwaysPerles :niveau="n" /><h3 class="mt-2 mb-1 text-[22px] leading-tight">{{ t(`goodways.preuve.t${n}`) }}</h3><p>{{ t(`goodways.preuve.x${n}`) }}</p></div>
      </div>
    </section>
  </div>
</template>
