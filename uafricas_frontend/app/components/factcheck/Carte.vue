<script setup lang="ts">
/** « Un pays ou un thème » : la carte du site, les thèmes en couronne, la liste « Où ? ». */
import type { PorteeFactcheck } from '~/composables/useAfrofactcheck'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

const { t, locale } = useI18n()
const { localeIntl } = useFormatLocale()
const api = useAfrofactcheck()
const { pays, theme, portee, aller, nom, lieu } = useEcranFactcheck()
const { data } = await useAsyncData('factcheck-reperes', () => api.reperes(theme.value), { watch: [theme] })

const comptes = computed(() => data.value?.pays ?? {})
const nombre = (iso: string) => comptes.value[iso] ?? data.value?.diaspora[iso] ?? 0
const TEINTES = ['#EAD3BF', '#E0A97F', '#C9753F']
const couleur = (n: number) => (n === 0 ? TEINTES[0]! : n < 2 ? TEINTES[1]! : TEINTES[2]!)
const bulle = (n: number) => t('factcheck.commun.sujets', { n }, n)

/** Un nombre par pays, le plus fourni d'abord ; celui qui en couvrirait un autre reste dans la bulle et la liste. */
const RAYON = 6.4
const centres = shallowRef<Record<string, { x: number, y: number }>>({})
/** Les îles du Prince-Édouard tirent le centre de l'Afrique du Sud en mer ; Maurice touche le bord du cadre. */
const placer = (c: Record<string, { x: number, y: number }>) => {
  const [x0, , l] = AFRICA_VIEWBOX.split(' ').map(Number) as [number, number, number]
  centres.value = Object.fromEntries(Object.entries(c).map(([iso, p]) => [iso, { x: Math.min(x0 + l - RAYON - 1, p.x), y: iso === 'za' ? p.y - 26 : p.y }]))
}
const pastilles = computed(() => Object.entries(comptes.value)
  .filter(([iso, n]) => n > 0 && centres.value[iso])
  .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
  .reduce<{ iso: string, n: number, x: number, y: number }[]>((l, [iso, n]) => {
    const c = centres.value[iso]!
    return l.some(p => Math.hypot(p.x - c.x, p.y - c.y) < RAYON * 2.1) ? l : [...l, { iso, n, ...c }]
  }, []))

const choisir = (c: { pays?: string | null, portee?: PorteeFactcheck | null, theme?: string | null }) => aller(c, true)
const choisirPays = (iso: string) => { choisir({ pays: iso, portee: null }); ouvert.value = false }
const choisirZone = (p: PorteeFactcheck | null) => { choisir({ pays: null, portee: p }); ouvert.value = false }

// ── Où ? ──
const ouvert = ref(false)
const q = ref('')
const boite = ref<HTMLElement | null>(null)
const sansAccent = (x: string) => x.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()
const lignes = (isos: readonly string[]) => isos.map(iso => ({ iso, nom: nom(iso), n: nombre(iso) }))
  .filter(p => sansAccent(p.nom).includes(sansAccent(q.value.trim())))
  .sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value))
const groupes = computed(() => {
  const afrique = lignes(PAYS_AFRICAINS_ISO2)
  return [
    { cle: 'avec', pays: afrique.filter(p => p.n) },
    { cle: 'monde', pays: lignes(PAYS_DIASPORA) },
    { cle: 'sans', pays: afrique.filter(p => !p.n) },
  ].filter(g => g.pays.length)
})
const zones = computed(() => ([
  { portee: 'afrique', image: dessin('i-logo') },
  { portee: 'continent', image: photo('richat', locale.value).src },
  { portee: 'afrodescendants', image: photo('goree', locale.value).src },
] as const).map(z => ({ ...z, n: data.value?.portees[z.portee] ?? 0, actif: !pays.value && (portee.value ?? 'afrique') === z.portee })))
const dehors = (e: MouseEvent) => { if (!boite.value?.contains(e.target as Node)) ouvert.value = false }
onMounted(() => document.addEventListener('click', dehors))
onBeforeUnmount(() => document.removeEventListener('click', dehors))

// ── Thèmes en couronne : treize places, « Tout » en haut. ──
const themes = computed(() => [{ cle: null as string | null, photo: '' }, ...THEMES_FACTCHECK].map((x, i, l) => {
  const a = (i * 360 / l.length - 90) * Math.PI / 180
  return { cle: x.cle, src: x.photo ? photo(x.photo, locale.value).src : dessin('pagne-kita-1'), style: { left: `${(50 + 43.2 * Math.cos(a)).toFixed(2)}%`, top: `${(50 + 43.2 * Math.sin(a)).toFixed(2)}%` } }
}))
const total = computed(() => pays.value ? nombre(pays.value) : data.value?.portees[portee.value ?? 'afrique'] ?? 0)
</script>

<template>
  <div class="mx-auto w-full max-w-[1240px] px-4 pt-3 pb-14">
    <FactcheckRetour />
    <section class="mt-4 grid items-center gap-x-10 gap-y-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,660px)]">
      <div>
        <h1 class="text-[36px]/[1.1] text-balance md:text-[54px]/[1.08]" aria-live="polite">{{ $t('factcheck.accueil.titre') }} <span class="text-af-chocolat">{{ $t(`factcheck.themes_phrase.${THEMES_FACTCHECK.find(x => x.cle === theme)?.texte ?? 'tout'}`) }}</span></h1>
        <p class="mt-4 max-w-[46ch] text-[18px]/[1.5]">{{ $t('factcheck.carte.aide') }}</p>
        <div ref="boite" class="relative mt-5" @keydown.escape="ouvert = false">
          <button type="button" :aria-expanded="ouvert" class="flex min-h-17 w-full items-center gap-3 rounded-lg border-2 border-af-chocolat bg-af-surface px-4 text-start" @click="ouvert = !ouvert">
            <FactcheckDrapeau v-if="pays" :iso="pays" />
            <span class="flex-1"><span class="block text-[15px] font-bold text-af-chocolat">{{ $t('factcheck.carte.ou') }}</span><span class="font-(family-name:--font-af-titre) text-[23px]/[1.2]">{{ lieu }}</span></span>
            <font-awesome-icon icon="fa-solid fa-chevron-down" class="text-af-chocolat" />
          </button>
          <div v-if="ouvert" class="absolute inset-x-0 top-full z-20 mt-2 rounded-lg border border-af-bordure bg-af-surface p-3.5 shadow-md">
            <input v-model="q" type="search" class="min-h-12 w-full rounded-lg border-2 border-af-chocolat/40 bg-af-surface px-3.5 text-[17px] focus-visible:border-af-chocolat" :aria-label="$t('factcheck.carte.chercher')" :placeholder="$t('factcheck.carte.chercher')">
            <div class="mt-3 max-h-[380px] overflow-y-auto">
              <button v-for="z in zones" :key="z.portee" type="button" :aria-pressed="z.actif" class="flex min-h-13 w-full items-center gap-3 rounded-lg px-2 text-start hover:bg-af-fond" :class="z.actif ? 'bg-af-sable-fonce' : ''" @click="choisirZone(z.portee)">
                <img :src="z.image" alt="" class="size-10 rounded-full object-cover"><span class="flex-1 font-(family-name:--font-af-titre) text-[18px]">{{ $t(`factcheck.carte.zone.${z.portee}`) }}</span><b class="tabular-nums">{{ z.n }}</b>
              </button>
              <template v-for="g in groupes" :key="g.cle">
                <p class="mt-3 mb-1 px-2 text-[15px] font-bold text-af-chocolat">{{ $t(`factcheck.carte.groupe.${g.cle}`) }}</p>
                <button v-for="p in g.pays" :key="p.iso" type="button" :aria-pressed="pays === p.iso" class="flex min-h-11 w-full items-center gap-3 rounded-lg px-2 text-start text-[17px] hover:bg-af-fond" :class="pays === p.iso ? 'bg-af-sable-fonce' : ''" @click="choisirPays(p.iso)">
                  <FactcheckDrapeau :iso="p.iso" /><span class="flex-1">{{ p.nom }}</span><b v-if="p.n" class="tabular-nums">{{ p.n }}</b>
                </button>
              </template>
              <p v-if="!groupes.length" class="p-2 text-[16px]">{{ $t('factcheck.carte.aucun') }}</p>
            </div>
          </div>
        </div>
        <FactcheckBouton ton="plein" class="mt-4" @click="aller({ vue: 'liste' })">{{ $t('factcheck.accueil.voir_sujets', { n: total }, total) }}</FactcheckBouton>
      </div>

      <div class="relative mx-auto w-full max-w-[660px] lg:aspect-square" role="group" :aria-label="$t('factcheck.carte.theme')">
        <span class="absolute inset-[8.5%] hidden rounded-full bg-af-or lg:block" aria-hidden="true" />
        <div class="mx-auto w-[88%] max-lg:mb-5 lg:absolute lg:top-[19%] lg:left-[19%] lg:w-[62%]">
          <CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="pays" :couleur="couleur" :libelle-bulle="bulle" cliquable-a-zero @select="choisirPays" @centres="placer">
            <template #calque>
              <g aria-hidden="true" class="pointer-events-none">
                <g v-for="p in pastilles" :key="p.iso" :transform="`translate(${p.x} ${p.y})`">
                  <circle :r="RAYON" class="fill-af-chocolat stroke-af-surface" stroke-width="1.2" />
                  <text text-anchor="middle" dominant-baseline="central" class="fill-af-surface text-[7.5px] font-bold">{{ p.n }}</text>
                </g>
              </g>
            </template>
          </CommonCarteAfriqueValeurs>
        </div>
        <div class="flex justify-center gap-2 max-lg:mb-5 lg:absolute lg:top-[54%] lg:left-[15%] lg:w-[150px] lg:flex-col">
          <button v-for="z in zones.filter(x => x.portee !== 'continent')" :key="z.portee" type="button" :aria-pressed="z.actif" class="min-h-11 rounded-lg border-2 border-af-surface px-2.5 py-1 text-center text-[14px]/[1.25] text-af-surface focus-visible:outline-3 focus-visible:outline-af-encre" :class="[z.portee === 'afrique' ? 'bg-af-chocolat' : 'bg-af-vert', z.actif ? 'outline-2 outline-af-encre' : '']" @click="choisirZone(z.portee)">
            <b class="block">{{ $t(z.portee === 'afrique' ? 'factcheck.lieu.afrique' : 'factcheck.lieu.afro') }}</b>{{ bulle(z.n) }}
          </button>
        </div>
        <div class="max-lg:grid max-lg:grid-cols-4 max-lg:gap-2 sm:max-lg:grid-cols-5">
          <button v-for="x in themes" :key="x.cle ?? 'tout'" type="button" :aria-pressed="theme === x.cle" class="theme flex flex-col items-center gap-1 text-center text-[13px]/[1.15] font-bold lg:absolute lg:w-[92px] lg:-translate-1/2" :style="x.style" @click="choisir({ theme: x.cle })">
            <img :src="x.src" alt="" class="size-14 rounded-full border-4 object-cover transition-colors duration-150 lg:size-[66px]" :class="theme === x.cle ? 'border-af-chocolat' : 'border-af-surface hover:border-af-orange'">
            <span class="rounded px-1.5 py-0.5" :class="theme === x.cle ? 'bg-af-chocolat text-af-surface' : 'bg-af-surface'">{{ $t(cleTheme(x.cle)) }}</span>
          </button>
        </div>
      </div>
    </section>

    <section class="mt-10">
      <h2 class="text-[29px]/[1.2] md:text-[36px]/[1.2]">{{ $t('factcheck.carte.comment') }}</h2>
      <div class="mt-3 grid grid-cols-2 gap-3 lg:grid-cols-4 lg:gap-4">
        <button v-for="j in JEUX" :key="j" type="button" class="flex flex-col items-start gap-1.5 rounded-lg border border-af-bordure bg-af-surface p-4 text-start transition-colors duration-150 hover:border-af-chocolat" @click="aller({ vue: 'jeu', jeu: j })">
          <img :src="iconeJeu(j)" alt="" class="size-16 md:size-20"><span class="font-(family-name:--font-af-titre) text-[21px]/[1.2] md:text-[25px]/[1.2]">{{ $t(`factcheck.jeux.${j}.nom`) }}</span>
          <span class="flex-1 text-[16px]/[1.4]">{{ $t(`factcheck.jeux.${j}.texte`) }}</span><span class="font-bold text-af-chocolat">{{ $t('factcheck.nav.jouer') }} <font-awesome-icon icon="fa-solid fa-arrow-right" class="rtl:-scale-x-100" /></span>
        </button>
      </div>
    </section>
  </div>
</template>
