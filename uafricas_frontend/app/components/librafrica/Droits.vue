<script setup lang="ts">
/** « Un problème de droits ? » : dire qui on est, signer, confirmer son courriel. Le texte se ferme alors aussitôt. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const emit = defineEmits<{ ferme: [] }>()
const ouvert = defineModel<boolean>({ default: false })
const { t } = useI18n()
const userStore = useUserStore()
const { signaler, confirmerSignalement } = useAccesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const vide = () => ({ qualite: '', motif: '', nom: '', courriel: userStore.user?.email ?? '', vrai: false })
const f = ref(vide())
const etape = ref<'dire' | 'code' | 'recu'>('dire')
const numero = ref('')
const code = ref('')
const erreur = ref('')
const enCours = ref(false)
watch(ouvert, (o) => { if (o) { f.value = vide(); etape.value = 'dire'; code.value = erreur.value = '' } })

async function faire(action: () => Promise<void>) {
  erreur.value = ''
  enCours.value = true
  try { await action() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const recu = () => { etape.value = 'recu'; emit('ferme') }
const envoyer = () => faire(async () => {
  const r = await signaler(props.fiche.id, f.value)
  numero.value = r.id
  if (r.confirme) recu()
  else etape.value = 'code'
})
const confirmer = () => faire(async () => { await confirmerSignalement(numero.value, code.value); recu() })
</script>

<template>
  <AfricansModale v-model="ouvert" :titre="t('librafrica.droits.titre')" ton="chocolat">
    <p class="-mt-3 mb-5">« {{ fiche.titre_court ?? fiche.titre }} »</p>
    <p v-if="etape === 'recu'" role="status" class="text-[19px] font-semibold text-af-vert">{{ t('librafrica.droits.recu') }}</p>
    <form v-else-if="etape === 'code'" @submit.prevent="confirmer">
      <p class="mb-4">{{ t('librafrica.droits.code_texte', { courriel: f.courriel }) }}</p>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.code') }}<input v-model="code" inputmode="numeric" maxlength="6" autocomplete="one-time-code" dir="ltr" required :class="CHAMP_LIBRAFRICA"></label>
      <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
      <div class="mt-4 flex flex-wrap gap-3"><button :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours || code.length !== 6">{{ t('librafrica.depot.confirmer') }}</button><button type="button" :class="BOUTON_LIBRAFRICA" @click="etape = 'dire'">{{ t('commun.actions.retour') }}</button></div>
    </form>
    <form v-else class="grid gap-5" @submit.prevent="envoyer">
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.droits.vous_etes') }}<select v-model="f.qualite" required :class="CHAMP_LIBRAFRICA"><option value="" disabled>{{ t('librafrica.droits.choisir') }}</option><option v-for="q in QUALITES_DROITS" :key="q" :value="q">{{ t(`librafrica.droits.qualite.${q}`) }}</option></select></label>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.droits.motif') }}<textarea v-model="f.motif" rows="4" maxlength="2000" required :class="CHAMP_LIBRAFRICA" /></label>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.nom_complet') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.vaut_signature') }}</small><input v-model="f.nom" maxlength="160" autocomplete="name" required :class="CHAMP_LIBRAFRICA"></label>
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.votre_courriel') }}<input v-model="f.courriel" type="email" autocomplete="email" dir="ltr" required :class="CHAMP_LIBRAFRICA"></label>
      <label class="flex items-center gap-3 font-semibold"><input v-model="f.vrai" type="checkbox" required class="size-5 shrink-0 accent-af-chocolat">{{ t('librafrica.droits.vrai') }}</label>
      <p v-if="erreur" role="alert" class="font-semibold text-af-faux">{{ erreur }}</p>
      <button class="justify-self-start" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
      <p class="text-af-atone">{{ t('librafrica.droits.suite') }}</p>
    </form>
  </AfricansModale>
</template>
