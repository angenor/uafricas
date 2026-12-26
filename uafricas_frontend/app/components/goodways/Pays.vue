<script setup lang="ts">
import type { Zone } from '~/utils/goodways'
/** Un pays : ce qu'il donne, ce qu'il peut reprendre, sur la carte ou en liste. */
const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const { lien, q, pratiques, nomPays, compter, router } = useEcranGoodways()
const pays = computed(() => { const v = q('pays').value; return v && PAYS_GOODWAYS.includes(v) ? v : 'rw' })
const zone = ref<Zone>('afrique')
watch(pays, (p) => { zone.value = paysDeZone('afrique').includes(p) ? 'afrique' : 'afro' }, { immediate: true })
const enListe = ref(false)
const cherche = ref('')

const siens = computed(() => pratiques.value.filter(p => p.pays === pays.value))
const nombre = (id: string) => pratiques.value.filter(p => p.pays === id).length
// Trois idées d'ailleurs, toujours les mêmes pour un pays, de thèmes différents, jamais une idée qu'il a déjà.
const autres = computed(() => {
  const l = pratiques.value.filter(p => p.origine === 'africans' && p.pays !== pays.value && !p.arbre.some(b => b.pays === pays.value))
  const pas = PAYS_GOODWAYS.indexOf(pays.value)
  const choisies: typeof l = []
  for (let i = 0; choisies.length < 3 && i < l.length * 2; i++) {
    const p = l[(pas * 5 + i * 7) % l.length]!
    if (!choisies.includes(p) && !choisies.some(c => c.themes[0] === p.themes[0])) choisies.push(p)
  }
  return choisies
})
const dit = (id: string) => (nombre(id) ? `${nomPays(id)}, ${compter(nombre(id))}` : nomPays(id))
const inspire = computed(() => autres.value.map(p => p.pays!))
const PETITS = ['cv', 'st', 'km', 'sc', 'mu', 'jm', 'gp', 'mq', 'tt', 'gf']
const pions = computed(() => paysDeZone(zone.value)
  .filter(id => id === pays.value || inspire.value.includes(id) || PETITS.includes(id) || nombre(id))
  .map((id) => { const drapeau = id === pays.value || inspire.value.includes(id) || PETITS.includes(id); return { pays: id, dit: dit(id), actif: id === pays.value, petit: PETITS.includes(id) && !inspire.value.includes(id), nb: drapeau ? undefined : nombre(id) } }))
const sansAccent = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const tous = computed(() => PAYS_GOODWAYS.map(id => ({ id, nom: nomPays(id), n: nombre(id) })).filter(p => sansAccent(p.nom).includes(sansAccent(cherche.value.trim()))).sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)))
const choisir = (id: string) => router.replace(lien('pays', { pays: id }))
const LEGENDE = [['bg-af-chocolat', 'choisi'], ['bg-af-orange', 'inspire'], ['bg-af-vert', 'pratiques']]
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <div class="mb-4 flex flex-wrap items-center gap-x-3.5 gap-y-3">
      <h1 class="flex flex-[1_1_100%] items-center gap-3.5 text-[28px] leading-[1.1] md:flex-[1_1_320px] md:gap-[18px] md:text-4xl"><GoodwaysDrapeau :iso="pays" class="!h-[42px] !w-14 md:!h-[54px] md:!w-[72px]" />{{ nomPays(pays) }}</h1>
      <div class="flex flex-auto shrink-0 overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:flex-none" role="group" :aria-label="t('goodways.liste.affichage')">
        <button v-for="l in [false, true]" :key="String(l)" type="button" :aria-pressed="enListe === l" class="inline-flex min-h-[50px] flex-auto items-center justify-center gap-1.5 px-2 font-bold not-first:border-s not-first:border-af-bordure hover:bg-af-sable aria-pressed:bg-af-sable-fonce aria-pressed:text-af-chocolat-fonce md:gap-2 md:px-[18px]" @click="enListe = l; cherche = ''"><GoodwaysIcone :d="l ? ICONES.liste : ICONES.carte" :taille="22" :trait="2" />{{ t(l ? 'goodways.liste.liste' : 'goodways.liste.carte') }}</button>
      </div>
      <GoodwaysBouton plein :to="lien('jarre', { pays })" class="flex-auto md:flex-none">{{ t('goodways.pays.remplir') }}</GoodwaysBouton>
    </div>
    <div class="grid gap-4 md:grid-cols-[minmax(0,1.12fr)_minmax(0,1fr)]">
      <div class="flex flex-col rounded-lg border border-af-bordure bg-af-surface px-2.5 py-3 md:px-[18px] md:py-4">
        <template v-if="!enListe">
          <div class="flex flex-wrap items-center justify-between gap-x-3.5 gap-y-2"><p class="font-(family-name:--font-af-titre) text-[22px]">{{ t('goodways.pays.toucher') }}</p><div class="flex gap-2" role="group" :aria-label="t('goodways.zone.titre')"><GoodwaysChoix :actif="zone === 'afrique'" @click="zone = 'afrique'">{{ t('goodways.zone.afrique') }}</GoodwaysChoix><GoodwaysChoix :actif="zone === 'afro'" @click="zone = 'afro'">{{ t('goodways.zone.ameriques') }}</GoodwaysChoix></div></div>
          <GoodwaysGeo
            class="mt-1 max-w-[490px]" :zone="zone" :titre="t('goodways.pays.carte')" :cadre="zone === 'afro' ? [40, 60, 400, 427] : [-10, 0, 620, 661]"
            :forts="[pays]" :clairs="inspire" :pions="pions" :arcs="[pays, ...inspire]" :cliquable="PAYS_GOODWAYS" @choisir="choisir" @pion="choisir(pions[$event]!.pays)"
          />
          <ul class="mt-2 flex flex-wrap justify-center gap-x-5 gap-y-1.5 text-af-corps"><li v-for="[c, cle] in LEGENDE" :key="cle" class="flex items-center gap-2"><i class="size-3.5 rounded-full" :class="c" />{{ t(`goodways.pays.legende_${cle}`) }}</li></ul>
        </template>
        <template v-else>
          <input v-model="cherche" type="search" :aria-label="t('goodways.pays.chercher')" :placeholder="t('goodways.pays.chercher')" autocomplete="off" class="min-h-[54px] w-full rounded-lg border-2 border-af-bordure bg-af-surface px-4 text-lg focus:border-af-chocolat">
          <div class="mt-3.5 grid max-h-[400px] grid-cols-2 gap-1 overflow-y-auto md:max-h-[500px] md:grid-cols-[repeat(auto-fill,minmax(176px,1fr))]">
            <button v-for="p in tous" :key="p.id" type="button" :aria-pressed="p.id === pays" class="flex min-h-[46px] items-center gap-2.5 rounded-lg px-2.5 py-1 text-start leading-tight hover:bg-af-sable aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" @click="choisir(p.id)"><GoodwaysDrapeau :iso="p.id" /><span class="flex-1">{{ p.nom }}</span><b v-if="p.n" class="min-w-[26px] rounded-lg bg-af-vert px-[7px] py-px text-center text-sm text-af-surface">{{ p.n }}</b></button>
          </div>
          <p v-if="!tous.length" class="px-1 py-3.5">{{ t('goodways.pays.aucun') }}</p>
        </template>
      </div>
      <div class="flex flex-col gap-3.5">
        <div class="flex-auto overflow-hidden rounded-lg border border-af-bordure bg-af-surface"><h2 class="px-4 pt-3.5 pb-3 text-[22px] leading-tight">{{ t('goodways.pays.donne') }}</h2>
          <GoodwaysRangee v-for="p in siens" :key="p.ref" :p="p" />
          <div v-if="!siens.length" class="flex flex-col items-start gap-2.5 px-4 pt-2.5 pb-[18px]"><p>{{ t('goodways.pays.vide') }}</p><GoodwaysBouton :to="lien('raconter')">{{ t('goodways.pays.premiere') }}</GoodwaysBouton></div>
        </div>
        <div class="flex-auto overflow-hidden rounded-lg border border-af-bordure bg-af-surface"><h2 class="px-4 pt-3.5 pb-3 text-[22px] leading-tight">{{ t('goodways.pays.reprend') }}</h2><GoodwaysRangee v-for="p in autres" :key="p.ref" :p="p" lieu /></div>
      </div>
    </div>
    <GoodwaysBouton :to="lien('themes')" class="mt-[30px]">{{ t('goodways.pays.par_theme') }}</GoodwaysBouton>
  </div>
</template>
