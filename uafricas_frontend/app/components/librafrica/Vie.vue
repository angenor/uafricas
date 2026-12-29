<script setup lang="ts">
/** « Faire vivre » un travail : ce qu'on peut faire de lui, et ceux qui s'en servent déjà. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { GesteLibrafrica, VieLibrafrica } from '~/composables/useVieLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica, auteur: boolean }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { ce, feminin } = useLibrafrica()
const { lireVie, servir, retirerGeste, signalerGeste } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const vie = shallowRef<VieLibrafrica | null>(null)
const charger = async () => { vie.value = await lireVie(props.fiche.id).catch(() => null) }
onMounted(async () => { await initAuth(); await charger() })

const { quand } = useRencontreLibrafrica()
const dialogue = ref(false)
const mien = ref(false)
const lieu = ref('')
const texte = ref('')
const erreur = ref('')
const message = ref('')
const enCours = ref(false)
async function faire(action: () => Promise<unknown>, dit: string) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); dialogue.value = false; lieu.value = texte.value = ''; message.value = t(dit); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const ouvrir = () => { if (userStore.isAuthenticated) { erreur.value = ''; dialogue.value = true } else redirigerVersConnexion() }
const agir = (genre: GesteLibrafrica, x: { id: string, mien: boolean }) =>
  (x.mien ? faire(() => retirerGeste(genre, x.id), 'librafrica.vie.retire') : faire(() => signalerGeste(genre, x.id), 'librafrica.questions.signalee'))

const vers = (vue: string) => ({ path: '/bibliotheque/numerique', query: { vue, [props.fiche.cote ? 'cote' : 'titre']: props.fiche.ref } })
const TUILE = 'group grid content-start justify-items-center gap-2 rounded-lg bg-af-fond px-2 pt-[18px] pb-[15px] text-center text-[16px] leading-tight font-semibold hover:bg-af-sable'
const ROND = 'box-content size-7 rounded-full bg-af-or p-3 text-af-encre group-hover:bg-af-chocolat group-hover:text-af-surface'
const LIEN = 'inline-flex min-h-11 items-center text-af-atone underline underline-offset-4 hover:text-af-chocolat'
</script>

<template>
  <section class="rounded-lg border border-af-bordure bg-af-surface px-4 py-[22px] md:px-[26px] md:py-7">
    <h2 class="mb-[18px] text-[28px]">{{ t('librafrica.vie.titre', { ce: ce(fiche) }) }}</h2>
    <div class="grid grid-cols-2 gap-2.5 md:grid-cols-4">
      <NuxtLink v-if="fiche.trouve" :to="vers('vrai')" :class="TUILE"><LibrafricaIcone nom="vrai" :class="ROND" />{{ t('librafrica.vrai.tuile') }}</NuxtLink>
      <NuxtLink v-if="fiche.trouve && !vie?.a_reconnaitre" :to="vers('langue')" :class="TUILE"><LibrafricaIcone nom="langue" :class="ROND" />{{ t('librafrica.activites.nom.langue') }}</NuxtLink>
      <NuxtLink :to="vers('partage')" :class="TUILE"><LibrafricaIcone nom="partage" :class="ROND" />{{ t('librafrica.vie.plusieurs') }}</NuxtLink>
      <NuxtLink v-if="!vie?.a_reconnaitre" :to="vers('seconde')" :class="TUILE"><LibrafricaIcone nom="seconde" :class="ROND" />{{ t('librafrica.seconde.tuile') }}</NuxtLink>
      <NuxtLink :to="vers('adopter')" :class="TUILE"><LibrafricaIcone nom="adopter" :class="ROND" />{{ t('librafrica.vie.adopter') }}{{ vie?.promesses.length ? ` · ${vie.promesses.length}` : '' }}</NuxtLink>
      <button v-if="!auteur" type="button" :class="TUILE" @click="ouvrir"><LibrafricaIcone nom="concours" :class="ROND" />{{ t(feminin(fiche) ? 'librafrica.vie.servi_f' : 'librafrica.vie.servi') }}{{ vie?.usages.length ? ` · ${vie.usages.length}` : '' }}</button>
      <button v-if="vie?.a_reconnaitre" type="button" :class="TUILE" @click="mien = true"><LibrafricaIcone nom="etu" :class="ROND" />{{ t('librafrica.vie.mien') }}</button>
    </div>
    <p v-if="message" role="status" class="mt-4 font-semibold text-af-vert">{{ message }}</p>
    <p v-if="erreur && !dialogue" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>

    <template v-if="vie && (vie.usages.length || vie.promesses.length)">
      <h3 class="mt-7 mb-1 font-(family-name:--font-af-titre) text-[22px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.vie.ils') }}</h3>
      <ul class="wrap-anywhere">
        <li v-for="x in vie.promesses" :key="x.id" class="border-af-bordure py-3 not-first:border-t">
          <p><b class="font-semibold">{{ t('librafrica.adopter.engage', { qui: x.nom, promesse: t(`librafrica.adopter.engagement.${x.promesse}`) }) }}</b></p>
          <p v-if="x.resultat" class="mt-1.5 border-s-4 border-af-or ps-3.5">{{ x.resultat }}</p>
          <p class="flex flex-wrap items-center gap-x-4 text-af-atone">{{ t('librafrica.vie.par', { nom: x.par, date: formaterDate(x.le) }) }}<button type="button" :class="LIEN" :disabled="enCours" @click="agir('promesse', x)">{{ t(x.mien ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button></p>
        </li>
        <li v-for="x in vie.usages" :key="x.id" class="border-af-bordure py-3 not-first:border-t">
          <p><b class="font-semibold">{{ x.lieu }}</b> : {{ x.texte }}</p>
          <p class="flex flex-wrap items-center gap-x-4 text-af-atone">{{ t('librafrica.vie.par', { nom: x.qui, date: formaterDate(x.le) }) }}<button type="button" :class="LIEN" :disabled="enCours" @click="agir('usage', x)">{{ t(x.mien ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button></p>
        </li>
      </ul>
    </template>

    <template v-if="vie?.rencontres.length">
      <h3 class="mt-7 mb-1 font-(family-name:--font-af-titre) text-[22px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.seconde.sur_la_fiche') }}</h3>
      <ul class="wrap-anywhere"><li v-for="x in vie.rencontres" :key="x.evenement" class="border-af-bordure py-3 not-first:border-t"><b class="font-semibold">{{ x.lieu }}</b><span class="block text-af-atone">{{ quand(x.debut) }}, {{ t(`librafrica.seconde.mode.${x.mode}`).toLocaleLowerCase() }}</span><p v-if="x.compte_rendu" class="mt-1.5 border-s-4 border-af-or ps-3.5 whitespace-pre-line">{{ x.compte_rendu }}</p><a v-if="x.passee && x.replay" :href="x.replay" target="_blank" rel="noopener" class="me-4 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.seconde.revoir_direct') }}</a><NuxtLink :to="`/evenements/${x.evenement}`" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t(x.passee ? 'librafrica.seconde.voir' : 'librafrica.seconde.inscrire') }}</NuxtLink></li></ul>
    </template>

    <template v-if="vie?.voix.length">
      <h3 class="mt-7 mb-1 font-(family-name:--font-af-titre) text-[22px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.langue.titre') }}</h3>
      <ul><li v-for="x in vie.voix" :key="x.id" class="border-af-bordure py-3 not-first:border-t"><LibrafricaVoix v-bind="x" /><p class="flex flex-wrap items-center gap-x-4 text-af-atone">{{ t('librafrica.langue.par', { nom: x.qui }) }}<button type="button" :class="LIEN" :disabled="enCours" @click="agir('voix', x)">{{ t(x.mien ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button></p></li></ul>
    </template>

    <template v-if="vie && (vie.avis.oui || vie.avis.non)">
      <h3 class="mt-7 mb-1 font-(family-name:--font-af-titre) text-[22px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.activites.nom.vrai') }}</h3>
      <p v-if="vie.avis.oui">{{ t('librafrica.vrai.compte_oui', vie.avis.oui) }}</p>
      <p v-if="vie.avis.non">{{ t('librafrica.vrai.compte_non', vie.avis.non) }}</p>
      <ul class="mt-1 wrap-anywhere">
        <li v-for="x in vie.avis.textes" :key="x.id" class="border-af-bordure py-3 not-first:border-t"><p>« {{ x.texte }} »</p><p class="flex flex-wrap items-center gap-x-4 text-af-atone">{{ t('librafrica.vie.par', { nom: x.qui, date: formaterDate(x.le) }) }}<button type="button" :class="LIEN" :disabled="enCours" @click="agir('avis', x)">{{ t(x.mien ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button></p></li>
      </ul>
    </template>

    <AfricansModale v-model="dialogue" :titre="t(feminin(fiche) ? 'librafrica.vie.servi_f' : 'librafrica.vie.servi')" ton="chocolat">
      <form novalidate @submit.prevent="faire(() => servir(fiche.id, { lieu, texte }), 'librafrica.vie.merci')">
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.vie.ou') }}<input v-model="lieu" maxlength="120" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.vie.ou_place')"></label>
        <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.vie.quoi') }}<textarea v-model="texte" rows="3" maxlength="260" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.vie.quoi_place')" /></label>
        <p class="mt-3 text-af-atone">{{ t('librafrica.vie.public') }}</p>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
        <button class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
      </form>
    </AfricansModale>
    <AfricansModale v-model="mien" :titre="t('librafrica.mien.titre')" ton="chocolat"><LibrafricaMonTravail v-if="mien" :livre="fiche.id" /></AfricansModale>
  </section>
</template>
