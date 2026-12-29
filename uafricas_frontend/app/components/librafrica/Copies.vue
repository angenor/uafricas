<script setup lang="ts">
/** Mes copies gardées : la seule page de Librafrica qui s'ouvre sans connexion. */
import moteur from 'pdfjs-dist/legacy/build/pdf.min.mjs?url'
import ouvrier from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const userStore = useUserStore()
const { ouvrir, citer } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const copies = shallowRef<CopieGardee[] | null>(null)
const lue = shallowRef<{ copie: CopieGardee, clair: ArrayBuffer } | null>(null)
const erreur = ref('')
const filigrane = computed(() => [userStore.displayName ? t('librafrica.lecture.consulte', { nom: userStore.displayName }) : t('librafrica.copie.personnelle'), formaterDate(new Date().toISOString()), 'Librafrica'].join(' · '))

async function charger() {
  const toutes = await copiesGardees().catch(() => [])
  copies.value = toutes.filter(c => !userStore.user || c.membre === userStore.user.id)
}
onMounted(async () => {
  await charger()
  if (copies.value?.length && navigator.onLine) void preparerHorsConnexion([moteur, ouvrier])
})
async function lire(c: CopieGardee) {
  erreur.value = ''
  try { lue.value = await ouvrir(c.octets); window.scrollTo(0, 0) }
  catch (e) { erreur.value = `« ${c.titre} ». ${e instanceof ErreurCopie ? t(`librafrica.copie.refus.${e.motif}`) : messageErreur(e)}`; await charger() }
}
async function effacer(c: CopieGardee) { await effacerCopie(c.copie); await charger() }
useHead({ title: () => `${t('librafrica.copie.mes_copies')} | Librafrica`, meta: [{ name: 'robots', content: 'noindex' }] })
</script>

<template>
  <div class="mx-auto w-full max-w-[980px] px-4 pt-8 pb-16 md:px-6">
    <template v-if="lue">
      <div class="mb-[18px] flex flex-wrap items-center justify-between gap-3">
        <button type="button" :class="BOUTON_LIBRAFRICA" @click="lue = null">{{ t('librafrica.copie.mes_copies') }}</button>
        <h1 class="min-w-0 !font-af text-[17px] leading-snug font-semibold">{{ lue.copie.titre }}<small class="block font-normal text-af-atone">{{ lue.copie.auteurs }}</small></h1>
      </div>
      <LibrafricaPages :key="lue.copie.copie" :octets="lue.clair" :forme="lue.copie.forme" :mime="lue.copie.mime" :titre="lue.copie.titre" :filigrane="filigrane" :citation="citer(lue.copie)" />
    </template>
    <template v-else>
      <h1 class="font-(family-name:--font-af-titre) text-[clamp(32px,5vw,48px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.copie.mes_copies') }}</h1>
      <p class="mt-2 max-w-[36em] text-[19px]">{{ t('librafrica.copie.mes_copies_texte') }}</p>
      <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
      <p v-if="copies && !copies.length" class="mt-6 rounded-lg border border-af-bordure bg-af-surface px-6 py-8 text-[19px]">{{ t('librafrica.copie.aucune') }}</p>
      <ul v-else-if="copies" class="mt-6 grid gap-3.5">
        <li v-for="c in copies" :key="c.copie" class="flex flex-wrap items-center gap-x-5 gap-y-3 rounded-lg border border-af-bordure bg-af-surface px-5 py-5">
          <div class="min-w-0 flex-1 basis-[260px]"><h2 class="font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce">{{ c.titre }}</h2><p class="text-af-atone">{{ [c.auteurs, c.annee].filter(Boolean).join(', ') }}</p><p class="text-af-atone">{{ t('librafrica.copie.sans_reseau', { date: formaterDate(c.jusqu_au) }) }}</p></div>
          <button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="lire(c)">{{ t('librafrica.copie.lire') }}</button>
          <button type="button" class="min-h-11 font-semibold text-af-chocolat underline underline-offset-4" @click="effacer(c)">{{ t('librafrica.copie.effacer') }}</button>
        </li>
      </ul>
    </template>
  </div>
</template>
