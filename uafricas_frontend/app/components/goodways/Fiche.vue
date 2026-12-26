<script setup lang="ts">
/** Une pratique : le chiffre, le récit, l'arbre, les étapes, la preuve et sa limite. */
const { t } = useI18n()
const { media } = useGoodways()
const { lien, lieuDe, nomTheme, nomPays } = useEcranGoodways()
const { fiche: f, charge, pret } = useFicheGoodways()
await pret
// La première entrée de l'arbre est le lieu de naissance ; les suivantes sont des reprises attestées.
const reprises = computed(() => (f.value ? Math.max(0, f.value.arbre.length - 1) + f.value.branches : 0))
const etat = computed(() => (!f.value?.mienne || f.value.etat === 'publie' ? null : f.value.etat === 'suspendu' ? 'refusee' : 'relecture'))
const CARTE = 'rounded-lg border border-af-bordure bg-af-surface'
</script>

<template>
  <GoodwaysVide v-if="!f" :charge="charge === 'pending'" />
  <div v-else class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lien('liste')" />
    <div v-if="etat || f.preuve_attendue" class="mb-3.5 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-af-chocolat bg-af-surface px-5 py-3.5">
      <p class="flex-1"><strong>{{ t(f.preuve_attendue ? 'goodways.fiche.preuve_attendue' : `goodways.fiche.${etat}`) }}</strong> {{ f.motif_refus }}</p>
      <GoodwaysBouton v-if="f.preuve_attendue" :to="lien('preuve', { pratique: f.id })">{{ t('goodways.controle.ajouter') }}</GoodwaysBouton>
    </div>

    <article class="grid overflow-hidden md:grid-cols-[minmax(0,1.12fr)_minmax(0,1fr)]" :class="CARTE">
      <div class="relative min-h-[230px] overflow-hidden md:min-h-[430px]">
        <span class="absolute inset-0"><GoodwaysPhoto :p="f" grande :alt="f.alt || f.titre" /></span>
        <p v-if="f.credit" class="absolute inset-x-0 bottom-0 bg-af-surface px-3 py-1 text-sm text-af-corps">{{ f.credit }}</p>
      </div>
      <div class="flex flex-col justify-center gap-3.5 px-4 pt-[18px] pb-5 md:px-8 md:py-[26px]">
        <p class="flex items-center gap-2 font-bold text-af-atone"><GoodwaysDrapeau :iso="f.pays" />{{ lieuDe(f) }}</p>
        <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ f.titre }}</h1>
        <p v-if="f.chiffre || f.legende"><span v-if="f.chiffre" class="block font-(family-name:--font-af-titre) text-4xl leading-[1.05] text-af-vert"><bdi dir="ltr">{{ f.chiffre }}</bdi></span>{{ f.legende }}</p>
        <p class="text-lg whitespace-pre-line">{{ f.recit }}</p>
        <p v-if="f.effet"><strong>{{ t('goodways.controle.effet') }}</strong> {{ f.effet }}</p>
        <NuxtLink v-if="f.auteur" :to="`/profil/${f.auteur.id}`" class="self-start text-af-chocolat hover:underline">{{ t('goodways.fiche.par', { nom: f.auteur.nom }) }}</NuxtLink>
        <GoodwaysPerles :niveau="f.niveau" />
        <template v-if="f.etat === 'publie'">
          <div class="flex flex-wrap items-stretch gap-3">
            <NuxtLink v-if="!f.mienne" :to="lien('tambour', { pratique: f.ref })" class="flex min-h-[78px] flex-[1_1_100%] items-center gap-3.5 rounded-lg bg-af-chocolat py-1.5 ps-2.5 pe-5 font-(family-name:--font-af-titre) text-[22px] leading-[1.1] text-af-surface hover:bg-af-chocolat-fonce md:flex-none">
              <img src="/goodways/tambour.svg" alt="" width="62" height="66" class="h-[66px] w-[62px] object-contain"><span>{{ t('goodways.fiche.felicite') }}<small class="block font-af text-sm font-semibold">{{ f.bravos ? t('goodways.fiche.bravos', { n: f.bravos }, f.bravos) : t('goodways.fiche.au_tambour') }}</small></span>
            </NuxtLink>
            <GoodwaysBouton :to="lien(f.ma_reprise ? 'engage' : 'reprendre', { pratique: f.ref })" class="flex-[1_1_100%] !text-lg md:flex-none">{{ t(f.ma_reprise ? 'goodways.fiche.ma_branche' : 'goodways.reprendre.titre') }}</GoodwaysBouton>
          </div>
          <div v-if="f.themes.length || f.theme_libre" class="flex flex-wrap gap-2">
            <GoodwaysChoix v-for="th in f.themes" :key="th" :to="lien('theme', { theme: th })"><GoodwaysIcone :d="ICONES_THEME[th]" :taille="22" />{{ nomTheme(th) }}</GoodwaysChoix>
            <span v-if="f.theme_libre" class="content-center rounded-lg bg-af-sable px-[15px] py-1 font-bold">{{ f.theme_libre }}</span>
          </div>
          <GoodwaysPartager :p="f" />
        </template>
      </div>
    </article>

    <section v-if="f.etat === 'publie'" class="mt-[18px] grid items-center gap-3 px-3.5 pt-3 pb-5 md:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] md:gap-[30px] md:py-4 md:ps-4 md:pe-[30px]" :class="CARTE">
      <GoodwaysArbre :f="f" :ville="f.ma_reprise?.ville" />
      <div class="flex flex-col items-start gap-3.5 text-lg">
        <h2 class="text-[28px] leading-tight">{{ t('goodways.arbre.titre') }}</h2>
        <p class="flex items-center gap-3.5 text-af-corps"><b v-if="reprises" class="font-(family-name:--font-af-titre) text-4xl leading-none font-normal text-af-chocolat">{{ reprises }}</b><span>{{ reprises ? t('goodways.arbre.reprises', { n: reprises }, reprises) : t('goodways.arbre.aucune') }}</span></p>
        <p v-if="f.voyage">{{ f.voyage }}</p>
        <GoodwaysBouton v-if="!f.ma_reprise" :to="lien('reprendre', { pratique: f.ref })">{{ t('goodways.arbre.ajouter') }}</GoodwaysBouton>
      </div>
    </section>

    <div class="mt-[18px] grid gap-3 md:gap-[18px]" :class="f.etapes.length && 'md:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]'">
      <section v-if="f.etapes.length" class="px-4 py-[18px] md:px-6 md:py-[22px]" :class="CARTE">
        <h2 class="mb-3 text-[22px]">{{ t('goodways.fiche.comment') }}</h2>
        <ol class="grid gap-3 md:grid-cols-4 md:gap-4"><li v-for="(e, i) in f.etapes" :key="i" class="grid grid-cols-[38px_1fr] items-center gap-3 leading-[1.35] md:block"><b class="grid size-[38px] place-items-center rounded-full bg-af-sable-fonce font-(family-name:--font-af-titre) text-lg font-normal text-af-chocolat-fonce md:mb-2">{{ i + 1 }}</b><span>{{ e }}</span></li></ol>
      </section>
      <section class="px-4 py-[18px] md:px-6 md:py-[22px]" :class="CARTE">
        <h2 class="mb-3 text-[22px]">{{ t('goodways.preuve.titre') }}</h2>
        <GoodwaysPerles :niveau="f.niveau" />
        <p v-if="f.lien" class="mt-2.5"><a :href="f.lien" target="_blank" rel="noopener nofollow" class="font-bold wrap-anywhere text-af-chocolat underline hover:text-af-chocolat-fonce">{{ f.source || f.lien }}</a></p>
        <p v-if="f.document" class="mt-2.5"><a :href="media(f.document)" target="_blank" rel="noopener" class="inline-flex min-h-11 items-center gap-2 font-bold text-af-chocolat underline"><GoodwaysIcone :d="ICONES.document" />{{ t('goodways.preuve.document_lire') }}</a></p>
        <p v-if="f.limite" class="mt-3 border-t border-af-bordure pt-3"><strong>{{ t('goodways.preuve.limite') }}</strong> {{ f.limite }}</p>
      </section>
    </div>

    <section v-if="f.raisons.length" class="mt-[18px] px-4 py-[18px] md:px-6 md:py-[22px]" :class="CARTE">
      <h2 class="mb-1 text-[22px]">{{ t('goodways.fiche.arrets') }}</h2><p class="text-af-corps">{{ t('goodways.fiche.arrets_dit') }}</p>
      <ul class="mt-3 grid gap-3 md:grid-cols-2"><li v-for="(r, i) in f.raisons" :key="i" class="rounded-lg bg-af-fond px-4 py-3"><p>{{ r.raison }}</p><p class="mt-1 flex items-center gap-2 text-sm text-af-atone"><GoodwaysDrapeau :iso="r.pays" class="!h-[18px] !w-6" />{{ r.ville }}, {{ nomPays(r.pays) }} · {{ t('goodways.suivi.apres', { n: r.echeance }) }}</p></li></ul>
    </section>
  </div>
</template>
