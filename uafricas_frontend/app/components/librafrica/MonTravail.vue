<script setup lang="ts">
/**
 * « C'est mon travail » : un code part à l'adresse de l'auteur, relevée dans le
 * document. Avec ce code, il reprend la fiche (puis signe) ou la fait retirer.
 */
import type { ReconnaissanceLibrafrica } from '~/composables/useVieLibrafrica'

const props = defineProps<{ livre: string, entier?: boolean }>()
const { t } = useI18n()
const { lireReconnaissance, demanderCode, reconnaitre } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const r = shallowRef<ReconnaissanceLibrafrica | null>(null)
const absente = ref(false)
const demande = ref('')
const code = ref('')
const erreur = ref('')
const enCours = ref(false)
const retirer = ref(false)
const retiree = ref(false)
const PAGE = '/bibliotheque/numerique'
const versPartager = computed(() => ({ path: PAGE, query: { vue: 'partager', livre: props.livre } }))

onMounted(async () => {
  await initAuth()
  try { r.value = await lireReconnaissance(props.livre) }
  catch (e) { if ((e as { status?: number }).status === 404) absente.value = true; else erreur.value = messageErreur(e) }
})
async function faire(action: () => Promise<unknown>) {
  erreur.value = ''
  enCours.value = true
  try { await action() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const envoyer = () => faire(async () => { demande.value = (await demanderCode(props.livre)).demande; code.value = '' })
const conclure = (choix: 'reprendre' | 'retirer') => faire(async () => {
  await reconnaitre(props.livre, { demande: demande.value, code: code.value.trim(), choix })
  clearNuxtData(cle => cle.startsWith('librafrica-'))
  if (choix === 'reprendre') await navigateTo(versPartager.value)
  else retiree.value = true
})
const connexion = () => redirigerVersConnexion(`${PAGE}?reprendre=${props.livre}`)
</script>

<template>
  <div class="text-[18px]" aria-live="polite">
    <p v-if="absente">{{ t('librafrica.mien.absente') }}</p>
    <p v-else-if="retiree" class="font-semibold text-af-vert">{{ t('librafrica.mien.retiree') }}</p>
    <template v-else-if="r">
      <p v-if="entier" class="mb-5"><b class="font-(family-name:--font-af-titre) text-[24px] leading-tight font-normal text-af-chocolat-fonce">{{ r.titre }}</b><span class="mt-1 block text-af-atone">{{ [r.auteurs, r.annee].filter(Boolean).join(', ') }}</span></p>
      <template v-if="r.etat === 'a_vous'"><p>{{ t('librafrica.mien.a_vous') }}</p><NuxtLink :to="versPartager" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.mien.continuer') }}</NuxtLink></template>
      <p v-else-if="r.etat === 'signe'">{{ t('librafrica.mien.signe') }}</p>
      <template v-else>
        <p>{{ t('librafrica.mien.texte') }}</p>
        <p class="mt-3">{{ t('librafrica.mien.sinon') }}</p>
        <template v-if="r.etat === 'sans_adresse'">
          <p class="mt-3 font-semibold">{{ t('librafrica.mien.sans_adresse') }}</p>
          <NuxtLink to="/a-propos/contact" class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.mien.nous_ecrire') }}</NuxtLink>
        </template>
        <template v-else-if="!demande">
          <button type="button" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="envoyer">{{ t('librafrica.mien.recevoir') }}</button>
          <p class="mt-2.5 text-af-atone">{{ t('librafrica.mien.part_a', { courriel: r.courriel }) }}</p>
        </template>
        <form v-else class="mt-5" @submit.prevent="userStore.isAuthenticated ? conclure('reprendre') : connexion()">
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.code') }}<input v-model="code" inputmode="numeric" maxlength="6" autocomplete="one-time-code" dir="ltr" class="mt-2 block min-h-14 w-44 rounded-lg border border-af-atone-2 bg-af-surface px-4 font-af text-[24px] tracking-[.2em] text-af-encre"></label>
          <p class="mt-2 text-af-atone">{{ t('librafrica.mien.parti', { courriel: r.courriel }) }}</p>
          <div v-if="!retirer" class="mt-5 flex flex-wrap gap-3">
            <button :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours || (userStore.isAuthenticated && code.trim().length !== 6)">{{ t(userStore.isAuthenticated ? 'librafrica.mien.reprendre' : 'librafrica.mien.se_connecter') }}</button>
            <button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours || code.trim().length !== 6" @click="retirer = true">{{ t('librafrica.mien.retirer') }}</button>
          </div>
          <div v-else class="mt-5">
            <p class="font-semibold">{{ t('librafrica.mien.retirer_sur') }}</p>
            <div class="mt-3 flex flex-wrap gap-3"><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="conclure('retirer')">{{ t('librafrica.mien.retirer_oui') }}</button><button type="button" :class="BOUTON_LIBRAFRICA" @click="retirer = false">{{ t('commun.actions.annuler') }}</button></div>
          </div>
          <button type="button" class="mt-3 min-h-11 font-semibold text-af-chocolat underline underline-offset-4" :disabled="enCours" @click="envoyer">{{ t('librafrica.mien.renvoyer') }}</button>
        </form>
      </template>
    </template>
    <div v-else-if="!erreur" class="h-[120px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
  </div>
</template>
