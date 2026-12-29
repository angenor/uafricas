<script setup lang="ts">
/** « Chercher par pays » : la carte, puis les 89 territoires en liste. La liste suffit. */
const { t } = useI18n()
const { classement, nomPays, nomRegion, lienPays, chargerTitres } = useLibrafrica()
const { data, error, refresh } = useAsyncData('librafrica-tous', () => chargerTitres({}))
/** D'ouest en est puis vers les diasporas ; une région nouvelle se range à la fin. */
const ORDRE = ['afrique_de_l_ouest', 'afrique_centrale', 'afrique_de_l_est', 'afrique_australe', 'afrique_du_nord', 'caraibes', 'ameriques']
const place = (r: string) => { const i = ORDRE.indexOf(platLibrafrica(r).replace(/[^a-z]+/g, '_')); return i < 0 ? 99 : i }
const ouvertes = ref<string[]>([])
const basculer = (r: string) => { ouvertes.value = ouvertes.value.includes(r) ? ouvertes.value.filter(x => x !== r) : [...ouvertes.value, r] }
const regions = computed(() => [...new Set((classement.value?.territoires ?? []).map(x => x.region))].sort((a, b) => place(a) - place(b)).map(region => ({
  region,
  n: data.value?.comptes.regions[region] ?? 0,
  pays: classement.value!.territoires.filter(x => x.region === region)
    .map(x => ({ code: x.code, nom: nomPays(x.code), n: x.titres }))
    .sort((a, b) => b.n - a.n || a.nom.localeCompare(b.nom)),
})))
useHead({ title: () => `${t('librafrica.carte.titre')} | Librafrica` })
</script>

<template>
  <div>
    <div class="bg-af-chocolat pt-8 pb-[84px] text-af-surface md:pt-[46px] md:pb-[92px]">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,62px)] leading-[1.06]">{{ t('librafrica.carte.titre') }}</h1>
        <p class="mt-3 text-[19px] md:text-[21px]">{{ t('librafrica.carte.aide') }}</p>
      </div>
    </div>
    <div class="relative mx-auto -mt-12 max-w-[1160px] px-4 pb-14 md:px-6 [&_h2]:font-(family-name:--font-af-titre)">
      <p v-if="error" role="alert" class="rounded-lg bg-af-surface p-5 font-semibold text-af-faux">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
      <LibrafricaAtlas v-else-if="data" :comptes="data.comptes" @pays="navigateTo(lienPays($event))" />
      <div v-else class="h-[540px] rounded-lg bg-af-chocolat-fonce" aria-hidden="true" />

      <div class="mt-[30px] gap-x-3.5 lg:columns-2">
        <section v-for="r in regions" :key="r.region" class="mb-3.5 break-inside-avoid rounded-lg border border-af-bordure bg-af-surface px-4" :class="{ 'pb-[18px]': r.n || ouvertes.includes(r.region), 'md:pb-[18px]': true }">
          <h2 class="relative flex items-center justify-between gap-3 px-1 py-4 text-[22px] leading-tight text-af-chocolat-fonce">{{ nomRegion(r.region) }}<span class="font-sans text-base font-normal text-af-atone">{{ r.n ? t('librafrica.titres', { n: r.n }, r.n) : t('librafrica.frise.rien') }}</span>
            <button v-if="!r.n" type="button" class="grid size-8 shrink-0 place-items-center after:absolute after:inset-0 md:hidden" :aria-expanded="ouvertes.includes(r.region)" :aria-label="t('librafrica.carte.deplier', { region: nomRegion(r.region) })" @click="basculer(r.region)"><LibrafricaIcone nom="chevron" class="size-5" /></button></h2>
          <ul class="grid grid-cols-2 gap-2 md:grid-cols-3" :class="{ 'max-md:hidden': !r.n && !ouvertes.includes(r.region) }">
            <li v-for="p in r.pays" :key="p.code"><NuxtLink :to="lienPays(p.code)" class="flex h-full min-h-[46px] items-center justify-between gap-1.5 rounded px-3 py-2 leading-tight hover:bg-af-chocolat-fonce hover:text-af-surface" :class="p.n ? 'bg-af-chocolat font-semibold text-af-surface' : 'bg-af-fond text-af-corps'">{{ p.nom }}<b v-if="p.n">{{ p.n }}</b></NuxtLink></li>
          </ul>
        </section>
      </div>
    </div>
  </div>
</template>
