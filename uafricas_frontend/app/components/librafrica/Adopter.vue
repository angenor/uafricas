<script setup lang="ts">
/** « Adopter un travail » : une institution promet ; dans six mois, on lui demande ce que cela a donné. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const { t } = useI18n()
const { lien } = useLibrafrica()
const { promettre } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const fiche = shallowRef<FicheLibrafrica | null>(null)
const qui = ref('')
const promesse = ref('')
const nom = ref('')
const auNom = ref(false)
const erreur = ref('')
const enCours = ref(false)
const signee = ref(false)
watch(() => fiche.value?.id, () => { signee.value = false; erreur.value = '' })
async function signer() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  if (!nom.value.trim()) { erreur.value = t('librafrica.adopter.manque_nom'); return }
  if (!auNom.value) { erreur.value = t('librafrica.adopter.manque_au_nom'); return }
  erreur.value = ''
  enCours.value = true
  try { await promettre(fiche.value!.id, { qui: qui.value, nom: nom.value, promesse: promesse.value, au_nom: auNom.value }); signee.value = true }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
useHead({ title: () => `${t('librafrica.adopter.titre')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.adopter.texte') })
const H2 = 'mb-3 font-(family-name:--font-af-titre) text-[24px] leading-tight text-af-chocolat-fonce'
</script>

<template>
  <LibrafricaEnTete cle="adopter" :titre="t('librafrica.adopter.titre')" :texte="t('librafrica.adopter.texte')" etapes>
    <LibrafricaChoisirTitre vue="adopter" @fiche="fiche = $event">
      <h2 :class="H2">{{ t('librafrica.adopter.qui') }}</h2>
      <div class="flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.adopter.qui')"><button v-for="x in INSTITUTIONS_LIBRAFRICA" :key="x" type="button" :class="PASTILLE_LIBRAFRICA" :aria-pressed="qui === x" @click="qui = x; signee = false">{{ t(`librafrica.adopter.institution.${x}`) }}</button></div>
      <h2 class="mt-6" :class="H2">{{ t('librafrica.adopter.promet') }}</h2>
      <div class="flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.adopter.promet')"><button v-for="x in PROMESSES_LIBRAFRICA" :key="x" type="button" :class="PASTILLE_LIBRAFRICA" :aria-pressed="promesse === x" @click="promesse = x; signee = false">{{ t(`librafrica.adopter.promesse.${x}`) }}</button></div>
      <section v-if="qui && promesse && fiche" class="mt-7 rounded-lg bg-af-surface px-4 py-6 md:px-[26px]" aria-live="polite">
        <template v-if="signee">
          <h3 class="font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.adopter.signee') }}</h3>
          <p class="mt-2 text-[18px]">{{ t('librafrica.adopter.signee_texte') }}</p>
          <NuxtLink :to="lien(fiche)" class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.depot.voir_fiche') }}</NuxtLink>
        </template>
        <form v-else novalidate @submit.prevent="signer">
          <p class="font-semibold text-af-chocolat">{{ t('librafrica.adopter.promesse_mot') }}</p>
          <h3 class="mt-1 mb-2 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.adopter.engage', { qui: nom.trim() || t(`librafrica.adopter.institution.${qui}`), promesse: t(`librafrica.adopter.engagement.${promesse}`) }) }}</h3>
          <p class="text-[18px]">« {{ fiche.titre_court ?? fiche.titre }} »<template v-if="fiche.auteurs">, {{ fiche.auteurs }}</template>. {{ t('librafrica.adopter.six_mois') }}</p>
          <label class="mt-5 max-w-[480px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.adopter.nom') }}<input v-model="nom" maxlength="160" autocomplete="organization" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.adopter.nom_place')"></label>
          <label class="mt-4 flex items-start gap-3 text-[18px]"><input v-model="auNom" type="checkbox" class="mt-1 size-5 shrink-0 accent-af-chocolat">{{ t('librafrica.adopter.au_nom') }}</label>
          <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
          <button class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.adopter.signer') }}</button>
        </form>
      </section>
    </LibrafricaChoisirTitre>
  </LibrafricaEnTete>
</template>
