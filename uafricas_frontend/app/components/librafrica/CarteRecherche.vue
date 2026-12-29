<script setup lang="ts">
/** Ce qu'une personne cherche : l'étagère, qui, pourquoi, et comment l'aider. Ses pistes ne se montrent qu'à elle. */
import type { RechercheLibrafrica } from '~/composables/useLectureLibrafrica'

const props = defineProps<{ demande: RechercheLibrafrica }>()
const emit = defineEmits<{ change: [] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { nomPays } = useLibrafrica()
const { aider, retrouver } = useLectureLibrafrica()
const { retirerGeste, signalerGeste } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const ouvert = ref(false)
const texte = ref('')
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
async function faire(action: () => Promise<unknown>, dit = '') {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); ouvert.value = false; message.value = dit && t(dit); emit('change') }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const savoir = () => { if (userStore.isAuthenticated) { erreur.value = ''; ouvert.value = true } else redirigerVersConnexion() }
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <li class="flex min-w-0 flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <LibrafricaEtagereManquante :id="demande.id" :genre="demande.genre" :pays="demande.pays" :retrouve="demande.retrouve" />
    <div class="relative flex flex-1 flex-col px-5 pb-5 md:px-6 md:pb-6">
      <i class="-ms-1 -mt-[33px] mb-2 grid size-[62px] place-items-center rounded-full bg-af-surface"><LibrafricaIcone :nom="QUI_RECHERCHE_LIBRAFRICA[demande.qui] ?? 'etu'" class="box-content size-[26px] rounded-full bg-af-sable p-[11px] text-af-chocolat-fonce" /></i>
      <p class="text-[16px] leading-snug text-af-atone"><b class="block text-[17px] font-semibold text-af-encre">{{ t(`librafrica.cherche.qui.${demande.qui}`) }}, {{ nomPays(demande.pays) }}</b>{{ t(demande.retrouve ? 'librafrica.cherche.retrouve' : demande.mien ? 'librafrica.cherche.la_votre' : `librafrica.cherche.cherche.${demande.genre}`) }}</p>
      <h3 class="mt-3 mb-2 font-(family-name:--font-af-titre) text-[27px] leading-[1.2] text-balance wrap-anywhere text-af-chocolat-fonce">{{ demande.texte }}</h3>
      <p class="mb-5 text-[18px] leading-[1.45] wrap-anywhere">« {{ demande.pourquoi }} »</p>
      <ul v-if="demande.pistes?.length" class="mb-4 rounded-lg bg-af-sable px-4 py-1 wrap-anywhere"><li v-for="(p, i) in demande.pistes" :key="i" class="border-af-bordure py-2.5 not-first:border-t"><SocialTexteMessage :texte="p.texte" /><small class="block text-[15px] text-af-atone">{{ t('librafrica.vie.par', { nom: p.qui, date: formaterDate(p.le) }) }}</small></li></ul>
      <div class="mt-auto flex flex-wrap items-center gap-x-5 gap-y-1">
        <template v-if="demande.mien"><button v-if="!demande.retrouve" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => retrouver(demande.id))">{{ t('librafrica.cherche.je_l_ai_trouve') }}</button><button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => retirerGeste('recherche', demande.id))">{{ t('librafrica.cherche.retirer') }}</button></template>
        <template v-else><template v-if="!demande.retrouve"><b v-if="demande.aidee" class="font-semibold text-af-vert">{{ t('librafrica.cherche.piste_envoyee') }}</b><button v-else type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="savoir">{{ t('librafrica.cherche.je_sais') }}</button></template><button type="button" class="inline-flex min-h-11 items-center text-af-atone underline underline-offset-4" :disabled="enCours" @click="faire(() => signalerGeste('recherche', demande.id), 'librafrica.questions.signalee')">{{ t('librafrica.questions.signaler') }}</button></template>
      </div>
      <p v-if="message" role="status" class="mt-2 font-semibold text-af-vert">{{ message }}</p>
      <p v-if="erreur && !ouvert" role="alert" class="mt-2 font-semibold text-af-faux">{{ erreur }}</p>
    </div>
    <AfricansModale v-model="ouvert" :titre="t('librafrica.cherche.je_sais')" ton="chocolat">
      <form @submit.prevent="faire(() => aider(demande.id, texte), 'librafrica.cherche.prevenue')">
        <p class="mb-4 text-[18px]">{{ demande.texte }}</p>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.cherche.ou') }}<textarea v-model="texte" rows="3" maxlength="400" required :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.cherche.ou_place')" /></label>
        <p class="mt-2 text-af-atone">{{ t('librafrica.cherche.piste_privee') }}</p>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
        <button class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
      </form>
    </AfricansModale>
  </li>
</template>
