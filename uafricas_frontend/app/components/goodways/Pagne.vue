<script setup lang="ts">
/** « Mon pagne » : trois valeurs tissées ; l'adresse (`valeurs=0-1-2`) suffit pour l'offrir. */
const { t } = useI18n()
const { lien, q, router } = useEcranGoodways()
const { noter } = useActivitesGoodways()
const { copie, copier } = useLienGoodways()
const code = q('valeurs')
const choisies = computed(() => (code.value === null ? [0, 1, 2] : [...new Set(code.value.split('-').filter(x => /^\d$/.test(x)).map(Number).filter(n => n < VALEURS.length))].slice(0, 3)))
const nom = (n: number) => t(`goodways.pagne.valeur.${VALEURS[n]!.cle}`)
const choisir = (n: number) => {
  copie.value = false
  const l = choisies.value.includes(n) ? choisies.value.filter(x => x !== n) : [...choisies.value, n].slice(-3)
  router.replace(lien('pagne', { valeurs: l.join('-') }))
}
const cases = computed(() => Array.from({ length: 56 }, (_, i) => {
  const c = i % 8, r = Math.floor(i / 8), l = choisies.value
  return { x: c * 60, y: r * 60, pair: (c + r) % 2 === 0, n: l.length ? l[(((c + r) >> 1) + r) % l.length]! : null }
}))
const offrir = async () => { await copier(lien('pagne', { valeurs: choisies.value.join('-') })); noter('pagne') }
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <section class="grid items-center gap-2 rounded-lg border border-af-bordure bg-af-surface px-3.5 pt-3 pb-[18px] md:grid-cols-2 md:gap-11 md:py-[22px] md:ps-[26px] md:pe-10">
      <svg viewBox="0 0 480 420" role="img" :aria-label="t('goodways.pagne.dit', { valeurs: choisies.map(nom).join(', ') })" class="mx-auto block w-full max-w-[310px] rounded-lg border-[7px] border-af-chocolat-fonce md:max-w-none md:border-[10px]"><GoodwaysMotif v-for="(k, i) in cases" :key="i" :n="k.n" :pair="k.pair" :transform="`translate(${k.x} ${k.y})`" /></svg>
      <div class="flex flex-col items-start gap-[9px] md:min-h-[430px] md:justify-center md:gap-3">
        <p class="font-bold text-af-chocolat">{{ t('goodways.agir.pagne') }}</p><h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ t('goodways.pagne.titre') }}</h1>
        <p>{{ t('goodways.pagne.origine') }} <a href="https://collections.vam.ac.uk/item/O89315/kuba-cloth-kuba-cloth-unknown" target="_blank" rel="noopener" class="text-af-chocolat underline">Victoria and Albert Museum</a></p>
        <div class="mt-1.5 grid w-full grid-cols-2 gap-2 md:gap-2.5"><button v-for="(v, i) in VALEURS" :key="v.cle" type="button" :aria-pressed="choisies.includes(i)" class="flex min-h-[60px] w-full flex-col items-start gap-1 rounded-lg border-2 border-af-bordure bg-af-surface px-3 py-2 text-start leading-tight font-semibold hover:border-af-chocolat hover:bg-af-sable aria-pressed:border-af-chocolat aria-pressed:bg-af-sable md:min-h-[76px] md:flex-row md:items-center md:gap-4 md:px-[18px] md:text-lg" @click="choisir(i)"><svg width="44" height="44" viewBox="0 0 60 60" aria-hidden="true" class="shrink-0 rounded-sm"><GoodwaysMotif :n="i" /></svg>{{ nom(i) }}</button></div>
        <p class="text-af-corps md:text-lg" aria-live="polite">{{ choisies.length === 3 ? t('goodways.pagne.pret') : t('goodways.pagne.encore', { n: 3 - choisies.length }, 3 - choisies.length) }}</p>
        <GoodwaysBouton plein :inactif="choisies.length < 3" class="w-full md:w-auto" aria-live="polite" @click="offrir">{{ t(copie ? 'goodways.commun.lien_copie' : 'goodways.pagne.offrir') }}</GoodwaysBouton>
      </div>
    </section>
  </div>
</template>
