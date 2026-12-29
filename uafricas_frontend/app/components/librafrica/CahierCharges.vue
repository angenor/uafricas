<script setup lang="ts">
/** Le cahier des charges, à copier ou à imprimer : ce qui a été coché, rien d'autre. */
const { t } = useI18n()
const route = useRoute()
const { nomPays } = useLibrafrica()
const { lireProjets } = useProjetsLibrafrica()
const projet = computed(() => PROJETS_LIBRAFRICA.find(k => k === route.query.projet) ?? 'autre')
const pays = computed(() => (typeof route.query.chez === 'string' && /^[a-z]{2}$/i.test(route.query.chez) ? route.query.chez.toUpperCase() : ''))
const { data } = useAsyncData('librafrica-cahier', () => lireProjets(projet.value), { watch: [projet] })
const { cahier } = useCahierLibrafrica(projet)
const feuille = ref<HTMLElement>()
const dit = ref('')
async function copier() {
  try { await navigator.clipboard.writeText(feuille.value!.innerText); dit.value = t('librafrica.projets.copie') }
  catch { getSelection()?.selectAllChildren(feuille.value!); dit.value = t('librafrica.projets.selectionne') }
}
const imprimer = () => window.print()
useHead({ title: () => `${t('librafrica.projets.cahier_titre')} | Librafrica`, meta: [{ name: 'robots', content: 'noindex' }] })
const H2 = 'mt-6 mb-1.5 font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce'
</script>

<template>
  <div class="mx-auto w-full max-w-[860px] px-4 py-7 md:px-6 print:max-w-none print:p-0">
    <div class="mb-5 flex flex-wrap items-center justify-between gap-3 print:hidden">
      <p aria-live="polite">{{ dit || t('librafrica.projets.a_joindre') }}</p>
      <div class="flex flex-wrap gap-3"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'projets', projet, chez: pays || undefined } }" :class="BOUTON_LIBRAFRICA">{{ t('commun.actions.retour') }}</NuxtLink><button type="button" :class="BOUTON_LIBRAFRICA" @click="copier">{{ t('librafrica.projets.copier') }}</button><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="imprimer">{{ t('librafrica.projets.imprimer') }}</button></div>
    </div>
    <article ref="feuille" class="rounded-lg border border-af-bordure bg-af-surface px-5 py-8 text-[18px] leading-[1.5] wrap-anywhere md:px-14 md:py-12 print:border-0 print:p-0">
      <h1 class="font-(family-name:--font-af-titre) text-[clamp(30px,4vw,40px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.projets.cahier_titre') }}</h1>
      <p class="mt-1 text-[20px]">{{ [t(`librafrica.projets.nom.${projet}`), pays && nomPays(pays)].filter(Boolean).join(', ') }}</p>
      <h2 :class="H2">1. {{ t('librafrica.projets.section.depart') }}</h2>
      <template v-if="data?.etudes.length"><p>{{ t('librafrica.projets.section.depart_texte') }}</p><ul class="mt-2 list-disc space-y-1.5 ps-[22px]"><li v-for="e in data.etudes" :key="e.id">{{ [e.titre, e.annee].filter(Boolean).join(', ') }}. <template v-if="e.commandee_par">{{ e.commandee_par }}. </template><template v-if="e.cote">{{ t('librafrica.projets.section.cote', { cote: e.cote }) }}</template></li></ul></template>
      <p v-else>{{ t('librafrica.projets.aucune') }}.</p>
      <template v-for="(k, i) in (['reprendre', 'refaire'] as const)" :key="k">
        <h2 :class="H2">{{ i + 2 }}. {{ t(`librafrica.projets.section.${k}`) }}</h2>
        <ul class="list-disc space-y-1.5 ps-[22px]"><li v-for="x in cahier[k]" :key="x">{{ x }}</li><li v-if="!cahier[k].length">{{ t('librafrica.projets.section.a_choisir') }}</li></ul>
      </template>
      <template v-for="(k, i) in (['partage', 'droits'] as const)" :key="k">
        <h2 :class="H2">{{ i + 4 }}. {{ t(`librafrica.projets.section.${k}`) }}</h2>
        <p>{{ t(`librafrica.projets.section.${k}_texte`) }}</p>
      </template>
      <footer class="mt-7 border-t border-af-bordure pt-3.5 text-[15px] text-af-atone">{{ t('librafrica.projets.section.pied') }}</footer>
    </article>
  </div>
</template>
