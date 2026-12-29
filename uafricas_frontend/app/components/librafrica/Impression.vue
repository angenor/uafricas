<script setup lang="ts">
/** La feuille A4 à afficher et l'étiquette à coller. Ni l'une ni l'autre n'ouvre un droit de plus. */
const props = defineProps<{ reference: string, sorte: 'feuille' | 'etiquette' }>()
const { t } = useI18n()
const { nomType, nomLieu, lien, adresse, chargerFiche } = useLibrafrica()
const { data: fiche, status } = useAsyncData(`librafrica-fiche-${props.reference}`, () => chargerFiche(props.reference).catch(() => null))
const nom = computed(() => fiche.value?.titre_court ?? fiche.value?.titre ?? '')
/** Une feuille sans minute n'aurait rien à dire. */
const possible = computed(() => fiche.value && (props.sorte === 'etiquette' || (fiche.value.probleme && fiche.value.trouve)))
const oeuvre = computed(() => fiche.value?.rayon === 'oeuvre')
const imprimer = () => window.print()
useHead({ title: () => `${nom.value || t('librafrica.titre')} | Librafrica`, meta: [{ name: 'robots', content: 'noindex' }], htmlAttrs: { class: 'lib-impression' } })
</script>

<template>
  <div class="mx-auto w-full max-w-[1160px] px-4 pb-[50px] md:px-6 print:max-w-none print:p-0">
    <div class="flex flex-wrap items-end justify-between gap-5 py-[26px] print:hidden">
      <p class="max-w-[38em] text-af-atone">{{ t(`librafrica.impression.${sorte}`) }}</p>
      <div class="flex gap-3">
        <NuxtLink :to="fiche ? lien(fiche) : { path: '/bibliotheque/numerique' }" class="inline-flex min-h-[46px] items-center rounded border border-af-atone-2 bg-af-surface px-[18px] font-semibold hover:border-af-chocolat">{{ t('commun.actions.retour') }}</NuxtLink>
        <button v-if="possible" type="button" class="min-h-[46px] rounded bg-af-chocolat px-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce" @click="imprimer">{{ t('librafrica.impression.imprimer') }}</button>
      </div>
    </div>

    <p v-if="!possible && status !== 'pending' && status !== 'idle'" class="rounded-lg bg-af-surface p-6 text-[18px]">{{ t(fiche ? 'librafrica.fiche.sans_minute_texte' : 'librafrica.fiche.absente') }}</p>

    <article v-else-if="fiche && sorte === 'feuille'" class="lib-feuille mx-auto max-w-[720px] border border-af-bordure bg-white px-[22px] py-7 md:px-[52px] md:py-[46px] print:max-w-none print:border-0 print:p-0">
      <LibrafricaCodeQr :texte="adresse(fiche)" :marge="0" class="mb-4 !w-[106px] sm:float-end sm:ms-6" />
      <h1 class="font-(family-name:--font-af-titre) text-[34px] leading-[1.15] text-af-chocolat-fonce md:text-[46px]">{{ nom }}</h1>
      <p class="mt-1.5 mb-6 text-[20px] text-af-atone">{{ [nomType(fiche), nomLieu(fiche), fiche.auteurs && t('librafrica.impression.par', { nom: fiche.auteurs }), fiche.annee].filter(Boolean).join(', ') }}</p>
      <template v-for="b in [[oeuvre ? 'de_quoi' : 'probleme', fiche.probleme], [oeuvre ? 'decouvre' : 'trouve', fiche.trouve], ['ici', fiche.en_faire]].filter(x => x[1])" :key="b[0]!">
        <h2 class="mt-5 text-[18px] font-semibold text-af-chocolat">{{ t(`librafrica.fiche.${b[0]}`) }}</h2>
        <p class="text-[21px] leading-[1.4] md:text-[24px]">{{ b[1] }}</p>
      </template>
      <footer class="mt-[30px] border-t-2 border-af-chocolat pt-3.5 text-af-atone">
        <p>{{ t(oeuvre ? 'librafrica.impression.a_savoir' : 'librafrica.impression.limite', { texte: fiche.limite ?? t('librafrica.fiche.limite_absente') }) }}</p>
        <p>{{ t('librafrica.impression.texte_entier') }}</p>
      </footer>
    </article>

    <article v-else-if="fiche" class="lib-etiquette mx-auto grid max-w-[760px] items-center gap-6 rounded-lg border-2 border-af-chocolat bg-white p-[34px] sm:grid-cols-[270px_minmax(0,1fr)] sm:gap-9">
      <LibrafricaCodeQr :texte="adresse(fiche)" class="max-w-[210px] sm:max-w-none" />
      <div class="min-w-0">
        <p v-if="fiche.cote" class="font-mono text-[25px] font-semibold text-af-chocolat" dir="ltr">{{ fiche.cote }}</p>
        <h1 class="my-2 font-(family-name:--font-af-titre) text-[28px] leading-[1.1] text-af-chocolat-fonce sm:text-[38px]" :class="{ '!text-[24px]': nom.length > 60 }">{{ nom }}</h1>
        <p v-if="fiche.auteurs"><b>{{ fiche.auteurs }}</b><template v-if="fiche.annee">, {{ fiche.annee }}</template></p>
        <p>{{ nomType(fiche) }}</p>
        <p class="mt-4 border-t border-af-bordure pt-3.5 text-af-atone" translate="no">{{ t('librafrica.impression.signature') }}</p>
      </div>
    </article>
  </div>
</template>

<style>
/* À l'impression, il ne reste que la feuille : ni barre du site, ni messagerie. */
@media print {
  .lib-impression, .lib-impression body { background: #fff !important; }
  .lib-impression :has(:is(.lib-feuille, .lib-etiquette)) { min-height: 0 !important; background: none !important; }
  .lib-impression :is(header, [class*='fixed'], [class*='sticky']) { display: none !important; }
  .lib-impression :is(.lib-feuille, .lib-etiquette) { break-inside: avoid; print-color-adjust: exact; }
}
</style>
