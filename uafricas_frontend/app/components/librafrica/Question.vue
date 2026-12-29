<script setup lang="ts">
/** Une question d'ici, et dessous : le travail qui en parle déjà, ou une place à prendre. */
import type { QuestionLibrafrica } from '~/composables/useQuestionsLibrafrica'

const props = defineProps<{ question: QuestionLibrafrica, fonce?: boolean }>()
const emit = defineEmits<{ change: [] }>()
const { t, locale } = useI18n()
const { formaterDate } = useFormatLocale()
const { classement, nommer, nomType, nomPays, lien } = useLibrafrica()
const { aussi, signalerQuestion, retirerQuestion, reserver, rendre } = useQuestionsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
const sujet = ref(false)
const lieu = computed(() => props.question.lieu || nomPays(props.question.pays))
const partager = computed(() => ({ path: '/bibliotheque/numerique', query: { vue: 'partager', pays: props.question.pays, domaine: props.question.domaine } }))

/** « Cette thèse en parle déjà » : un diplôme se dit d'un mot, le reste en entier. */
const deja = computed(() => {
  const r = props.question.reponse
  if (!r) return ''
  const type = classement.value?.types.find(x => x.cle === r.type)
  if (!type || type.cle === 'autre') return t('librafrica.questions.deja_travail')
  const nom = nomType(r).replace(/^Autre /, '')
  const court = (locale.value === 'en' ? nom : r.famille === 'diplome' ? nom.split(' ')[0]! : nom).toLowerCase()
  return t(`librafrica.questions.deja_${type.feminin ? 'f' : /^[aeiouyéèêhœ]/.test(court) ? 'v' : 'm'}`, { type: court })
})

async function faire(action: () => Promise<unknown>, dit = '') {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); sujet.value = false; message.value = dit && t(dit); emit('change') }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const prendre = () => { if (userStore.isAuthenticated) { erreur.value = ''; sujet.value = true } else redirigerVersConnexion() }
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <li class="flex min-w-0 flex-col">
    <div class="relative flex-1 overflow-hidden rounded-lg px-6 pt-[22px] pb-6 text-af-surface" :class="fonce ? 'bg-af-chocolat-fonce' : 'bg-af-chocolat'">
      <LibrafricaSilhouette :code="question.pays" class="absolute -end-1 -bottom-1 size-[170px] text-af-surface/15" />
      <div class="relative">
        <p class="flex items-center gap-3 font-semibold"><i class="grid size-11 shrink-0 place-items-center rounded-full bg-af-sable text-af-chocolat"><LibrafricaIcone :nom="question.metier" /></i>
          <span class="min-w-0 wrap-anywhere">{{ lieu }}<small class="block text-[15px] font-normal">{{ question.lieu ? `${nomPays(question.pays)} · ` : '' }}{{ nommer('metiers', question.metier) }}</small></span></p>
        <h3 class="mt-4 mb-[22px] max-w-[15em] font-(family-name:--font-af-titre) text-[27px] leading-[1.18] text-balance wrap-anywhere md:text-[30px]">{{ question.texte }}</h3>
        <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
          <span v-if="question.mienne" class="inline-flex min-h-[46px] items-center rounded border border-af-surface/60 px-[18px] font-semibold">{{ t('librafrica.questions.la_votre') }}{{ question.aussi ? ` · ${t('librafrica.questions.autres_aussi', { n: question.aussi }, question.aussi)}` : '' }}</span>
          <button v-else type="button" class="inline-flex min-h-[46px] items-center rounded bg-af-surface px-[18px] font-semibold text-af-encre enabled:hover:bg-af-sable" :disabled="question.moi_aussi || enCours" @click="faire(() => aussi(question.id))">{{ t(`librafrica.questions.${question.moi_aussi ? 'vous_aussi' : 'nous_aussi'}`) }}{{ question.aussi ? ` · ${question.aussi}` : '' }}</button>
          <button type="button" class="inline-flex min-h-11 items-center underline underline-offset-4" :disabled="enCours" @click="question.mienne ? faire(() => retirerQuestion(question.id)) : faire(() => signalerQuestion(question.id), 'librafrica.questions.signalee')">{{ t(question.mienne ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button>
        </div>
      </div>
    </div>

    <div class="relative mt-3.5 grid grid-cols-[84px_minmax(0,1fr)] items-center gap-5 rounded-lg px-5 py-4" :class="question.reponse ? 'bg-af-vert/10' : 'border-2 border-dashed border-af-or bg-af-sable'">
      <span class="absolute start-[46px] -top-3.5 border-x-[14px] border-b-[14px] border-x-transparent" :class="question.reponse ? 'border-b-af-vert/10' : 'border-b-af-or'" aria-hidden="true" />
      <template v-if="question.reponse">
        <NuxtLink :to="lien(question.reponse)" tabindex="-1" aria-hidden="true"><LibrafricaCouverture :titre="question.reponse" /></NuxtLink>
        <div class="min-w-0"><p class="font-semibold text-[color-mix(in_srgb,var(--color-af-vert)_72%,black)]">{{ deja }}</p>
          <p class="font-(family-name:--font-af-titre) text-[23px] leading-tight wrap-anywhere text-af-chocolat-fonce">{{ question.reponse.titre_court ?? question.reponse.titre }}</p>
          <div class="mt-2.5 flex flex-wrap items-center gap-x-4"><NuxtLink :to="lien(question.reponse)" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.accueil.lire') }}</NuxtLink><NuxtLink :to="partager" :class="LIEN">{{ t('librafrica.questions.un_autre') }}</NuxtLink></div></div>
      </template>
      <template v-else>
        <span class="grid aspect-[3/4] place-items-center rounded border-2 border-dashed border-af-or font-(family-name:--font-af-titre) text-[42px] text-af-chocolat" aria-hidden="true">?</span>
        <div class="min-w-0"><p class="text-af-corps">{{ t('librafrica.questions.aucun') }}</p>
          <p class="font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.questions.repondre') }}</p>
          <div class="mt-2.5 flex flex-wrap items-center gap-x-4"><NuxtLink :to="partager" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.questions.jai') }}</NuxtLink><button v-if="!question.reserve" type="button" :class="LIEN" @click="prendre">{{ t('librafrica.questions.mon_sujet') }}</button></div></div>
      </template>
      <p v-if="question.reserve" class="col-span-2 border-t border-af-atone-2 pt-2 text-af-corps">{{ question.reserve.moi ? t('librafrica.questions.reserve_moi', { date: formaterDate(question.reserve.jusqu_au) }) : question.reserve.par ? t('librafrica.questions.reserve_par', { nom: question.reserve.par, date: formaterDate(question.reserve.jusqu_au) }) : t('librafrica.questions.reserve', { date: formaterDate(question.reserve.jusqu_au) }) }}
        <button v-if="question.reserve.moi" type="button" :class="LIEN" :disabled="enCours" @click="faire(() => rendre(question.reserve!.id!))">{{ t('librafrica.sujet.rendre') }}</button></p>
    </div>
    <p v-if="message" role="status" class="mt-2 font-semibold text-af-vert">{{ message }}</p>
    <p v-if="erreur && !sujet" role="alert" class="mt-2 font-semibold text-af-faux">{{ erreur }}</p>

    <AfricansModale v-model="sujet" :titre="question.texte" ton="chocolat">
      <p class="text-[18px]">{{ [question.lieu, nomPays(question.pays)].filter(Boolean).join(', ') }}. {{ t('librafrica.sujet.besoin') }}</p>
      <p class="mt-3 text-[18px]">{{ t('librafrica.sujet.nom_affiche') }}</p>
      <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
      <button type="button" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => reserver({ question: question.id }), 'librafrica.sujet.reserve')">{{ t('librafrica.sujet.je_reserve') }}</button>
    </AfricansModale>
  </li>
</template>
