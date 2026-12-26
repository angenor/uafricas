<script setup lang="ts">
/** Après l'engagement : la branche, le premier pas, le groupe, les nouvelles. */
const { t } = useI18n()
const userStore = useUserStore()
const { lien, moi, router } = useEcranGoodways()
const { fiche: f, charge, pret } = useFicheGoodways()
await pret
const { copie, copier } = useLienGoodways()
const nouvelle = computed(() => moi.value?.reprises.find(r => r.ref === f.value?.ref)?.nouvelle ?? null)
const RDV = [{ n: 30, cle: 'mois' }, { n: 90, cle: 'trimestre' }, { n: 365, cle: 'an' }]
// Rien à montrer sans reprise : le formulaire d'abord.
watch([f, charge, () => userStore.isAuthenticated], () => {
  if (import.meta.client && f.value && charge.value === 'success' && userStore.isAuthenticated && !f.value.ma_reprise) nextTick(() => { if (charge.value === 'success' && !f.value?.ma_reprise) router.replace(lien('reprendre', { pratique: f.value!.ref })) })
})
const BLOC = 'flex flex-[1_1_auto] flex-col items-start gap-2.5 rounded-lg border border-af-bordure bg-af-surface px-5 py-4'
</script>

<template>
  <GoodwaysVide v-if="!f?.ma_reprise" :charge="!!f || charge === 'pending'" />
  <div v-else class="mx-auto grid max-w-[1280px] gap-4 px-4 pt-[22px] pb-10 md:grid-cols-[minmax(0,1.12fr)_minmax(0,1fr)] md:px-8">
    <section class="relative flex flex-col justify-between gap-4 rounded-lg border border-af-bordure bg-af-surface px-3 pt-5 pb-3.5 md:px-6 md:pt-[26px] md:pb-5">
      <GoodwaysTampon :mot="t('goodways.commun.bravo')" class="absolute end-2.5 top-3.5 size-[84px] md:end-[18px] md:size-[104px]" />
      <h1 class="max-w-[calc(100%-92px)] text-[28px] leading-[1.12] md:max-w-[calc(100%-118px)] md:text-4xl">{{ t('goodways.engage.titre', { ville: f.ma_reprise.ville }) }}</h1>
      <GoodwaysArbre :f="f" :ville="f.ma_reprise.ville" />
      <p v-if="!f.ma_reprise.publique" class="text-sm text-af-atone">{{ t('goodways.engage.privee') }}</p>
    </section>
    <div class="flex flex-col gap-3.5">
      <section v-if="f.etapes.length" :class="BLOC"><h2 class="text-[22px] leading-[1.15]">{{ t('goodways.engage.premier') }}</h2><p class="text-lg">{{ f.etapes[0] }}</p><GoodwaysBouton plein :to="lien('mission', { pratique: f.ref })" class="w-full md:w-auto">{{ t('goodways.engage.semaines') }}</GoodwaysBouton></section>
      <section :class="BLOC">
        <h2 class="text-[22px] leading-[1.15]">{{ t('goodways.engage.pas_seul') }}</h2>
        <ul v-if="f.reprises.length" class="flex flex-wrap gap-x-[18px] gap-y-2 font-semibold"><li v-for="(r, i) in f.reprises.slice(0, 6)" :key="i" class="flex items-center gap-2"><GoodwaysDrapeau :iso="r.pays" rond class="!size-[30px]" />{{ r.ville }}</li></ul>
        <template v-if="f.whatsapp"><p class="text-sm text-af-atone">{{ t('goodways.engage.numero') }}</p><a :href="f.whatsapp" target="_blank" rel="noopener nofollow" class="inline-flex min-h-[50px] w-full items-center justify-center rounded-lg border-2 border-af-bordure px-[22px] py-2 font-bold text-af-chocolat hover:border-af-chocolat md:w-auto">{{ t('goodways.engage.groupe') }}</a></template>
        <GoodwaysBouton class="w-full md:w-auto" aria-live="polite" @click="copier(lien('reprendre', { pratique: f.ref }))">{{ t(copie ? 'goodways.commun.lien_copie' : 'goodways.engage.inviter') }}</GoodwaysBouton>
      </section>
      <section :class="BLOC">
        <h2 class="text-[22px] leading-[1.15]">{{ t('goodways.engage.nouvelles') }}</h2>
        <ol class="grid w-full grid-cols-3"><li v-for="(d, i) in RDV" :key="d.n" class="relative flex flex-col items-center gap-1 text-center"><span v-if="i" class="absolute end-[calc(50%+28px)] start-[calc(-50%+28px)] top-[21px] border-t-2 border-dashed border-af-bordure" /><b class="grid size-11 place-items-center rounded-full bg-af-sable font-(family-name:--font-af-titre) font-normal text-af-chocolat-fonce">{{ d.n }}</b><small class="text-sm text-af-corps">{{ t(`goodways.engage.${d.cle}`) }}</small></li></ol>
        <GoodwaysBouton v-if="nouvelle" :to="lien('suivi', { nouvelle })" class="w-full md:w-auto">{{ t('goodways.engage.question') }}</GoodwaysBouton>
        <p v-else class="text-sm text-af-atone">{{ t('goodways.engage.courriel') }}</p>
      </section>
    </div>
  </div>
</template>
