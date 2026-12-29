<script setup lang="ts">
/** Une réponse privée, lisible des deux personnes seulement. Tout autre lit « Cette réponse n'est pas là ». */
import moteur from 'pdfjs-dist/legacy/build/pdf.min.mjs?url'
import ouvrier from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'

const props = defineProps<{ id: string }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { lireReponse, chargerTexte, reprendreReponse } = useReponsesLibrafrica()
const { garderReponse, citer } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const reponse = shallowRef<ReponseLibrafrica | null>(null)
const octets = shallowRef<ArrayBuffer | null>(null)
const etat = ref<'charge' | 'pret' | 'absente'>('charge')
const erreur = ref('')
const enCours = ref(false)
const gardee = ref(false)
onMounted(async () => {
  await initAuth()
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  try {
    reponse.value = await lireReponse(props.id)
    octets.value = await (await chargerTexte(props.id)).arrayBuffer()
    etat.value = 'pret'
    gardee.value = !!(await copieGardee(props.id, userStore.user!.id).catch(() => null))
  }
  catch { etat.value = 'absente' }
})
const filigrane = computed(() => [t('librafrica.lecture.consulte', { nom: reponse.value?.nom ?? '' }), formaterDate(new Date().toISOString()), 'Librafrica'].join(' · '))
async function faire(geste: () => Promise<unknown>) {
  erreur.value = ''
  enCours.value = true
  try { await geste() }
  catch (e) { erreur.value = e instanceof ErreurCopie ? t(`librafrica.copie.refus.${e.motif}`) : messageErreur(e) }
  finally { enCours.value = false }
}
const garder = () => faire(async () => { await garderReponse(props.id); gardee.value = true; void preparerHorsConnexion([moteur, ouvrier]) })
const reprendre = () => faire(async () => { await reprendreReponse(props.id); reponse.value = octets.value = null; etat.value = 'absente' })
const CHERCHE = { path: '/bibliotheque/numerique', query: { vue: 'cherche' } }
useHead({ title: () => `${reponse.value?.titre ?? t('librafrica.reponse.titre')} | Librafrica`, meta: [{ name: 'robots', content: 'noindex' }] })
</script>

<template>
  <div class="mx-auto w-full max-w-[980px] px-4 pt-6 pb-16 md:px-6">
    <div v-if="etat === 'charge'" class="h-[420px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <template v-else>
      <div class="mb-[18px] flex flex-wrap items-center justify-between gap-x-[18px] gap-y-3">
        <NuxtLink :to="CHERCHE" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.reponse.retour') }}</NuxtLink>
        <h1 v-if="reponse" class="min-w-0 !font-af text-[17px] leading-snug font-semibold wrap-anywhere max-md:w-full">{{ reponse.titre }}<small class="block font-normal text-af-atone">{{ reponse.auteur }}</small></h1>
      </div>
      <p v-if="etat === 'absente'" role="alert" class="rounded-lg border border-af-bordure bg-af-surface px-6 py-10 text-center text-[19px] font-semibold">{{ t('librafrica.reponse.absente') }}</p>
      <template v-else-if="reponse && octets">
        <p class="mb-4 flex items-start gap-2.5 rounded-lg bg-af-vert/10 px-4 py-3"><LibrafricaIcone nom="cadenas" class="mt-0.5 size-6 shrink-0 text-af-vert" /><span><b class="font-semibold">{{ t(reponse.mienne ? 'librafrica.reponse.la_votre' : 'librafrica.reponse.pour_vous') }}</b> {{ reponse.jusqu_au ? t('librafrica.reponse.jusqu_au', { date: formaterDate(reponse.jusqu_au) }) : t('librafrica.reponse.sans_limite') }}</span></p>
        <LibrafricaPages :octets="octets" :forme="reponse.forme" :mime="reponse.mime" :titre="reponse.titre" :filigrane="filigrane" :citation="citer({ auteurs: reponse.auteur, titre: reponse.titre, annee: null })" />
        <LibrafricaMercis v-if="!reponse.mienne" class="mt-6" :reponse="reponse.id" :miens="reponse.mercis" :titre="t('librafrica.mercis.remercier', { auteur: reponse.auteur })" />
        <div class="mt-5 flex flex-wrap items-center gap-x-5 gap-y-2">
          <NuxtLink v-if="gardee" :to="{ path: '/bibliotheque/numerique', query: { vue: 'copies' } }" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.copie.mes_copies') }}</NuxtLink>
          <button v-else-if="reponse.copie" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="garder"><LibrafricaIcone nom="telecharger" class="size-[22px]" />{{ t('librafrica.copie.garder') }}</button>
          <button type="button" class="min-h-11 font-semibold text-af-chocolat underline underline-offset-4" :disabled="enCours" @click="reprendre">{{ t(reponse.mienne ? 'librafrica.reponse.reprendre' : 'librafrica.reponse.rendre') }}</button>
        </div>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
      </template>
    </template>
  </div>
</template>
