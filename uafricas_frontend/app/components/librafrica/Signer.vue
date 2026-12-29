<script setup lang="ts">
/** Le co-auteur répond par le lien reçu, sans compte. Oui ou non ; un oui se reprend. */
import type { InvitationCoauteur } from '~/composables/useDepotLibrafrica'

const props = defineProps<{ jeton: string }>()
const { t } = useI18n()
const { lireInvitation, repondre, messageErreur } = useDepotLibrafrica()
const invitation = ref<InvitationCoauteur | null>()
const nom = ref('')
const accepte = ref(false)
const erreur = ref('')
const enCours = ref(false)
// L'adresse porte le droit de signer : elle ne part vers aucun autre site.
useHead({ meta: [{ name: 'referrer', content: 'no-referrer' }, { name: 'robots', content: 'noindex' }] })
onMounted(async () => { invitation.value = await lireInvitation(props.jeton).catch(() => null) })

async function dire(oui: boolean) {
  erreur.value = ''
  if (oui && !accepte.value) { erreur.value = t('librafrica.depot.erreurs.accord'); return }
  if (oui && nom.value.trim().length < 3) { erreur.value = t('librafrica.depot.erreurs.nom'); return }
  enCours.value = true
  try {
    Object.assign(invitation.value!, await repondre(props.jeton, { oui, nom: nom.value, accord: accepte.value, version: invitation.value!.accord.texte.version }))
    window.scrollTo(0, 0)
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <div class="mx-auto w-full max-w-[860px] px-4 py-10 md:px-6">
    <h1 v-if="invitation === null" class="font-(family-name:--font-af-titre) text-[32px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.depot.lien_mort') }}</h1>
    <template v-else-if="invitation">
      <p class="font-(family-name:--font-af-titre) text-[clamp(30px,4.2vw,46px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.depot.cosigner') }}</p>
      <p class="mt-3 mb-6 text-[20px] leading-[1.45]">{{ t('librafrica.depot.cosigner_texte', { auteur: invitation.auteur }) }}</p>
      <section v-if="invitation.reponse" role="status" class="mb-5 rounded-lg border-2 p-5" :class="invitation.reponse === 'oui' ? 'border-af-vert bg-af-vert/10' : 'border-af-chocolat bg-af-sable'">
        <p class="text-[19px] font-semibold">{{ t(`librafrica.depot.dit.${invitation.reponse}`) }}</p>
        <button v-if="invitation.reponse === 'oui'" type="button" class="mt-2 min-h-11 font-semibold text-af-chocolat underline underline-offset-4" :disabled="enCours" @click="dire(false)">{{ t('librafrica.depot.reprendre') }}</button>
      </section>
      <article class="mb-5 rounded-lg border border-af-bordure bg-af-surface px-5 py-7 md:px-10"><LibrafricaDepotTexte :accord="invitation.accord" /></article>
      <section v-if="invitation.reponse !== 'oui'" :class="BLOC_LIBRAFRICA">
        <LibrafricaDepotClauses v-model="accepte" :clauses="[]" />
        <label class="mb-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.nom_complet') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.vaut_signature') }}</small><input v-model="nom" maxlength="160" autocomplete="name" :class="CHAMP_LIBRAFRICA"></label>
        <p v-if="erreur" role="alert" class="mb-3 font-semibold text-af-faux">{{ erreur }}</p>
        <div class="flex flex-wrap gap-3"><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="dire(true)">{{ t('librafrica.depot.je_dis_oui') }}</button><button v-if="!invitation.reponse" type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="dire(false)">{{ t('librafrica.depot.je_dis_non') }}</button></div>
      </section>
    </template>
  </div>
</template>
