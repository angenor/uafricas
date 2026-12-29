<script setup lang="ts">
/** Une invitation, pour ses deux personnes : la réponse de l'auteur, la rencontre, le compte rendu. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { RencontreLibrafrica } from '~/composables/useRencontreLibrafrica'

const props = defineProps<{ id: string }>()
const { t } = useI18n()
const { lien, ce } = useLibrafrica()
const { lireRencontre, repondre, annulerRencontre, rendreCompte, accorderCompte, quand } = useRencontreLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const titre = shallowRef<CarteLibrafrica | null>(null)
const r = shallowRef<RencontreLibrafrica | null>(null)
const pret = ref(false)
const texte = ref('')
const erreur = ref('')
const enCours = ref(false)
async function charger() {
  try { const x = await lireRencontre(props.id); titre.value = x.titre; r.value = x.rencontre; texte.value = x.rencontre.compte_rendu ?? '' }
  catch { r.value = null }
  pret.value = true
}
onMounted(async () => { await initAuth(); if (!userStore.isAuthenticated) { redirigerVersConnexion(); return } await charger() })

/** On attend ma réponse : l'auteur d'abord, puis celui qui invite si l'auteur propose une autre date. */
const aMoi = computed(() => !!r.value && (r.value.etat === 'attente' ? r.value.auteur : r.value.etat === 'date' && r.value.invite))
const vivante = computed(() => !!r.value && ['attente', 'date', 'acceptee'].includes(r.value.etat))
const autreDate = ref(false)
const jour = ref('')
const heure = ref('18:00')
async function faire(action: () => Promise<unknown>) {
  erreur.value = ''
  enCours.value = true
  try { await action(); autreDate.value = false; await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const proposer = () => { const d = dateRencontre(jour.value, heure.value); if (d) return faire(() => repondre(props.id, 'date', d)); erreur.value = t('librafrica.seconde.manque.date') }
/** Où l'on en est : 1 invitée, 2 acceptée, 3 passée, 4 racontée. */
const rang = computed(() => (!r.value || r.value.etat !== 'acceptee' ? 1 : r.value.rendu_accepte ? 4 : r.value.passee ? 3 : 2))
const etapes = computed(() => {
  const place = r.value?.mode === 'place' ? '_place' : ''
  return [
    [t('librafrica.seconde.suite.invitations'), [titre.value?.auteurs, ...(r.value?.invites ?? [])].filter(Boolean).join(', ')],
    [t('librafrica.seconde.suite.reponse'), t(`librafrica.seconde.etat.${r.value?.etat ?? 'attente'}`)],
    [t(`librafrica.seconde.suite.ouverture${place}`), t(`librafrica.seconde.suite.ouverture_texte${place}`)],
    [t(`librafrica.seconde.suite.retour${place}`), t('librafrica.seconde.suite.retour_texte')],
  ]
})
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div v-if="!pret" class="h-[420px] rounded-lg bg-af-bordure" aria-hidden="true" />
  <p v-else-if="!r || !titre" class="text-[19px]">{{ t('librafrica.seconde.absente') }}</p>
  <div v-else class="grid grid-cols-[minmax(0,1fr)] items-start gap-7 lg:grid-cols-[minmax(0,1fr)_400px]">
    <div>
      <LibrafricaBillet :titre="titre" :lieu="r.lieu" :mode="r.mode" :debut="r.etat === 'date' ? r.propose : r.debut" :invites="r.invites" :publics="r.publics" />
      <section v-if="r.etat === 'acceptee' && r.passee && (r.auteur || r.invite)" class="mt-5 rounded-lg border border-af-bordure bg-af-surface px-4 py-6 md:px-[30px]">
        <h2 class="mb-3 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.seconde.compte') }}</h2>
        <template v-if="r.rendu_accepte || (r.auteur && !r.invite && r.compte_rendu)">
          <p class="text-[18px] whitespace-pre-line wrap-anywhere">{{ r.compte_rendu }}</p>
          <div v-if="r.auteur" class="mt-4 flex flex-wrap gap-3"><button v-if="!r.rendu_accepte" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => accorderCompte(r!.id, true))">{{ t('librafrica.participations.accepter') }}</button><button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="faire(() => accorderCompte(r!.id, false))">{{ t(r.rendu_accepte ? 'librafrica.seconde.retirer_compte' : 'librafrica.contributions.non') }}</button></div>
        </template>
        <form v-else novalidate @submit.prevent="faire(() => rendreCompte(r!.id, texte))">
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.compte_quoi') }}<textarea v-model="texte" rows="5" maxlength="1500" :class="CHAMP_LIBRAFRICA" /></label>
          <p class="mt-2 text-af-atone">{{ t(r.auteur ? 'librafrica.vie.public' : r.compte_rendu ? 'librafrica.seconde.compte_attend' : 'librafrica.seconde.compte_accord') }}</p>
          <button class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
        </form>
      </section>
    </div>
    <aside class="rounded-lg border border-af-bordure bg-af-surface px-4 py-6 md:px-[30px] md:py-7">
      <section v-if="aMoi" class="mb-6 border-b border-af-bordure pb-6">
        <h2 class="mb-2 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t(r.auteur && r.etat === 'attente' ? 'librafrica.seconde.vous_invite' : 'librafrica.seconde.autre_date') }}</h2>
        <p class="mb-4">{{ t(r.etat === 'date' ? 'librafrica.seconde.autre_date_texte' : 'librafrica.seconde.vous_invite_texte') }}</p>
        <form v-if="autreDate || (r.etat === 'attente' && !r.debut)" novalidate @submit.prevent="proposer">
          <div class="grid grid-cols-2 gap-3"><label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.jour') }}<input v-model="jour" type="date" :class="CHAMP_LIBRAFRICA"></label><label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.heure') }}<input v-model="heure" type="time" :class="CHAMP_LIBRAFRICA"></label></div>
          <button class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.seconde.proposer') }}</button>
        </form>
        <div class="mt-3 flex flex-wrap items-center gap-3">
          <button v-if="!autreDate && (r.etat === 'date' || r.debut)" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => repondre(r!.id, 'oui'))">{{ t('librafrica.seconde.oui') }}</button>
          <button v-if="!autreDate && r.etat === 'attente' && r.debut" type="button" :class="BOUTON_LIBRAFRICA" @click="autreDate = true">{{ t('librafrica.seconde.autre_date') }}</button>
          <button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => repondre(r!.id, 'non'))">{{ t('librafrica.seconde.non') }}</button>
        </div>
      </section>
      <h2 class="font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce md:text-[30px]">{{ t('librafrica.seconde.maintenant') }}</h2>
      <ol v-if="vivante" class="mt-5">
        <li v-for="([nom, x], i) in etapes" :key="i" class="relative ps-10 pb-6 last:pb-0 not-last:after:absolute not-last:after:start-[11px] not-last:after:top-[26px] not-last:after:-bottom-1 not-last:after:border-s-2 not-last:after:border-dotted not-last:after:border-af-chocolat"><i class="absolute start-0 top-[3px] size-6 rounded-full border-2 border-af-chocolat" :class="i < rang ? 'bg-af-chocolat' : 'bg-af-fond'" /><b class="font-semibold">{{ nom }}</b><small class="block text-[16px] text-af-atone">{{ x }}</small></li>
      </ol>
      <p v-else class="mt-3 text-[18px]">{{ t(`librafrica.seconde.etat.${r.etat}`) }}</p>
      <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
      <div class="mt-5 flex flex-wrap gap-3">
        <NuxtLink v-if="r.evenement" :to="`/evenements/${r.evenement}`" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.seconde.voir') }}</NuxtLink>
        <NuxtLink :to="lien(titre)" :class="r.evenement ? BOUTON_LIBRAFRICA : BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.seconde.revoir', { ce: ce(titre) }) }}</NuxtLink>
        <button v-if="vivante && !aMoi" type="button" :class="LIEN" :disabled="enCours" @click="faire(() => annulerRencontre(r!.id))">{{ t(r.auteur && r.etat === 'acceptee' && !r.invite ? 'librafrica.seconde.reprendre' : 'librafrica.seconde.annuler') }}</button>
      </div>
      <p v-if="r.etat === 'acceptee' && r.evenement" class="mt-2 text-af-atone">{{ quand(r.debut) }}</p>
    </aside>
  </div>
</template>
