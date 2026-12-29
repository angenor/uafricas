<script setup lang="ts">
/** Lire en ligne : nom et date en filigrane, et la copie protégée quand l'auteur la permet. */
import type { AccesLecteur } from '~/composables/useDepotLibrafrica'
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ reference: string }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { chargerFiche, lien, fichier } = useLibrafrica()
const { lireAcces, messageErreur } = useDepotLibrafrica()
const { demander, citer } = useAccesLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

const fiche = shallowRef<FicheLibrafrica | null>(null)
const acces = shallowRef<AccesLecteur | null>(null)
const etat = ref<'charge' | 'pret' | 'ferme' | 'absent'>('charge')
const erreur = ref('')
const pages = useTemplateRef<{ imprimer: () => Promise<void> }>('pages')

const chargerAcces = async () => { acces.value = await lireAcces(fiche.value!.id) }
onMounted(async () => {
  await initAuth()
  try {
    fiche.value = await chargerFiche(props.reference)
    if (!fiche.value.signe) { await navigateTo(lien(fiche.value), { replace: true }); return }
    await chargerAcces()
    etat.value = acces.value?.texte ? 'pret' : 'ferme'
  }
  catch { etat.value = 'absent' }
})
const personnel = computed(() => acces.value?.personnel)
const mien = computed(() => !!acces.value?.depot)
const jour = formaterDate(new Date().toISOString())
const filigrane = computed(() => [personnel.value ? t('librafrica.lecture.consulte', { nom: personnel.value.nom }) : t('librafrica.lecture.consulte_ici'), jour, 'Librafrica'].join(' · '))
const nom = computed(() => fiche.value?.titre_court ?? fiche.value?.titre ?? '')
const peutImprimer = computed(() => fiche.value?.forme === 'pdf' && (mien.value || fiche.value.usages.includes('impr') || personnel.value?.demandes.impr === 'oui'))
/** Un visiteur voit ce que l'auteur propose ; le compte n'est demandé qu'au clic. */
const copieProposee = computed(() => personnel.value?.copie || (!userStore.isAuthenticated && fiche.value?.telechargement === 'protegee'))
const copieDemandable = computed(() => personnel.value?.copie_demandable || (!userStore.isAuthenticated && fiche.value?.telechargement === 'demande'))
const suite = computed(() => personnel.value?.demandes.copie)

async function demanderCopie() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  try { await demander(fiche.value!.id, 'copie'); await chargerAcces() }
  catch (e) { erreur.value = messageErreur(e) }
}
async function imprimer() {
  erreur.value = ''
  try { await pages.value?.imprimer() }
  catch { erreur.value = t('librafrica.lecture.ferme') }
}
useHead({ title: () => `${nom.value || t('librafrica.titre')} | Librafrica`, meta: [{ name: 'robots', content: 'noindex' }] })
</script>

<template>
  <div class="mx-auto w-full max-w-[980px] px-4 pt-6 pb-16 md:px-6">
    <div v-if="etat === 'charge'" class="h-[420px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <template v-else>
      <div class="mb-[18px] flex flex-wrap items-center justify-between gap-x-[18px] gap-y-3 print:hidden">
        <NuxtLink :to="fiche ? lien(fiche) : { path: '/bibliotheque/numerique' }" :class="BOUTON_LIBRAFRICA">{{ t(fiche ? 'librafrica.lecture.retour' : 'librafrica.fiche.voir_bibliotheque') }}</NuxtLink>
        <button v-if="etat === 'pret' && peutImprimer" type="button" class="md:ms-auto" :class="BOUTON_LIBRAFRICA" @click="imprimer">{{ t('librafrica.lecture.imprimer') }}</button>
        <h1 v-if="fiche" class="min-w-0 !font-af text-[17px] leading-snug font-semibold max-md:w-full">{{ nom }}<small class="block font-normal text-af-atone">{{ fiche.auteurs }}</small></h1>
      </div>
      <p v-if="etat !== 'pret'" role="alert" class="rounded-lg border border-af-bordure bg-af-surface px-6 py-10 text-center text-[19px] font-semibold">{{ t(etat === 'ferme' ? 'librafrica.lecture.ferme' : 'librafrica.fiche.absente') }}</p>
      <template v-else-if="fiche && acces?.texte">
        <LibrafricaPages ref="pages" :url="fichier(acces.texte)" :forme="fiche.forme" :titre="nom" :filigrane="filigrane" :citation="citer(fiche)" />
        <p v-if="fiche.auteurs" class="mt-4 text-af-atone">{{ t('librafrica.lecture.pied', { auteur: [fiche.auteurs, fiche.annee].filter(Boolean).join(', ') }) }}</p>

        <LibrafricaCopie v-if="copieProposee" :fiche="fiche" class="mt-6" />
        <section v-else-if="copieDemandable" class="mt-6 flex flex-wrap items-center gap-x-5 gap-y-4 rounded-lg border border-af-bordure bg-af-surface px-5 py-5 md:px-[26px]">
          <i class="grid size-[60px] shrink-0 place-items-center rounded-full bg-af-or text-af-chocolat-fonce" aria-hidden="true"><LibrafricaIcone nom="telecharger" class="size-8" /></i>
          <div class="min-w-0 flex-1 basis-[260px]"><h2 class="font-(family-name:--font-af-titre) text-[26px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.lecture.garder') }}</h2><p aria-live="polite">{{ t(suite === 'attente' ? 'librafrica.lecture.partie' : suite === 'non' ? 'librafrica.lecture.refus' : 'librafrica.lecture.un_clic') }}</p></div>
          <button type="button" class="max-md:w-full" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="suite === 'attente' || suite === 'non'" @click="demanderCopie">{{ t(suite === 'attente' ? 'librafrica.acces.envoyee' : 'librafrica.lecture.demander') }}</button>
        </section>
        <p v-else-if="!mien && fiche.telechargement === 'non'" class="mt-5 text-af-atone">{{ t('librafrica.lecture.pas_de_copie') }}</p>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
      </template>
    </template>
  </div>
</template>
