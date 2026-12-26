<script setup lang="ts">
/** « La graine » : dans quel pays cette idée a-t-elle germé ? */
const { t } = useI18n()
const { fiche: lire } = useGoodways()
const { lien, parRef, nomPays } = useEcranGoodways()
const { noter } = useActivitesGoodways()
const jeux = GRAINES.filter(g => parRef(g[0]))
const rang = ref(0)
const germe = ref(false)
const rates = ref<string[]>([])
const recit = ref('')
const jeu = computed(() => jeux[rang.value])
const p = computed(() => parRef(jeu.value?.[0]))
const vrai = computed(() => p.value?.arbre[0]?.pays ?? p.value?.pays ?? '')
async function poser(pays: string) {
  if (pays !== vrai.value) { if (!rates.value.includes(pays)) rates.value.push(pays); return }
  const cible = p.value!.ref
  germe.value = true
  noter('graine')
  recit.value = ''
  const f = await lire(cible).catch(() => null)
  if (p.value?.ref === cible) recit.value = f?.recit ?? ''
}
function suite() { rang.value = (rang.value + 1) % jeux.length; germe.value = false; rates.value = [] }
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <section v-if="p && jeu" class="grid overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]">
      <div class="relative min-h-[210px] md:min-h-[520px]"><span class="absolute inset-0"><GoodwaysPhoto :p="p" grande /></span></div>
      <div class="flex flex-col items-start justify-center gap-[9px] p-4 md:gap-3 md:px-[34px] md:py-[26px]">
        <p class="font-bold text-af-chocolat">{{ t('goodways.graine.compte', { n: rang + 1, total: jeux.length }) }}</p>
        <template v-if="!germe">
          <h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ p.titre }}</h1><p class="text-af-corps md:text-lg">{{ t('goodways.graine.question') }}</p>
          <div class="grid w-full grid-cols-3 gap-2.5"><button v-for="k in jeu.slice(1)" :key="k" type="button" class="flex flex-col items-center justify-center gap-2.5 rounded-lg border-2 border-af-bordure px-1.5 pt-[18px] pb-3.5 text-center leading-tight font-semibold hover:border-af-chocolat hover:bg-af-sable md:text-lg" :class="rates.includes(k) ? 'bg-af-fond text-af-atone' : 'bg-af-surface'" @click="poser(k)"><GoodwaysDrapeau :iso="k" class="!h-[54px] !w-[72px] md:!h-[69px] md:!w-[92px]" />{{ nomPays(k) }}</button></div>
          <p class="min-h-[26px] font-bold text-af-faux" aria-live="polite">{{ rates.length ? t('goodways.graine.rate') : '' }}</p>
        </template>
        <template v-else>
          <h1 class="text-[22px] leading-[1.14] md:text-4xl" aria-live="polite">{{ t('goodways.graine.oui', { pays: nomPays(vrai) }) }}</h1><p class="min-h-20 text-lg">{{ recit }}</p>
          <template v-if="p.arbre.length > 1"><p class="font-bold">{{ t('goodways.graine.voyage') }}</p><ol class="flex flex-wrap gap-x-[26px] gap-y-2 font-bold"><li v-for="(b, i) in p.arbre" :key="i" class="relative flex items-center gap-2"><span v-if="i" class="absolute -start-[19px] w-3 border-t-3 border-dotted border-af-chocolat" aria-hidden="true" /><GoodwaysDrapeau :iso="b.pays" class="!h-[25px] !w-[34px]" />{{ b.lieu }}</li></ol></template>
          <div class="mt-1.5 flex w-full flex-wrap gap-3"><GoodwaysBouton plein class="w-full md:w-auto" @click="suite">{{ t('goodways.graine.autre') }}</GoodwaysBouton><GoodwaysBouton :to="lien('reprendre', { pratique: p.ref })" class="w-full md:w-auto">{{ t('goodways.graine.planter') }}</GoodwaysBouton></div>
        </template>
      </div>
    </section>
  </div>
</template>
