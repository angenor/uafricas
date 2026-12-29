<script setup lang="ts">
/** « La minute la plus claire » : deux résumés face à face, trois votes par mois, jamais pour le sien. */
import type { MinuteLibrafrica } from '~/composables/useJeuxLibrafrica'

const { t } = useI18n()
const { lireConcours, voter } = useJeuxLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const { data, refresh } = useAsyncData('librafrica-concours', lireConcours, { server: false })
onMounted(async () => { await initAuth(); await refresh() })
const paire = computed(() => data.value?.paires[0])
const total = computed(() => (data.value ? data.value.faits + data.value.paires.length : 0))
const erreur = ref('')
const enCours = ref(false)
async function choisir(m: MinuteLibrafrica, contre: MinuteLibrafrica) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  enCours.value = true
  try { await voter(m.id, contre.id) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { await refresh(); enCours.value = false }
}
useHead({ title: () => `${t('librafrica.activites.nom.concours')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.concours') })
</script>

<template>
  <LibrafricaEnTete cle="concours" :titre="t('librafrica.activites.nom.concours')" :texte="paire && data ? t('librafrica.concours.laquelle', { n: data.faits + 1, total }) : ''">
    <p v-if="erreur" role="alert" class="mb-4 font-semibold text-af-faux">{{ erreur }}</p>
    <div v-if="paire" class="grid max-w-[900px] gap-[18px] md:grid-cols-2">
      <button v-for="(m, i) in paire" :key="m.id" type="button" :disabled="enCours" class="flex flex-col justify-center rounded-lg border border-af-bordure bg-af-surface p-5 text-start text-[19px] leading-[1.45] hover:border-af-chocolat hover:bg-af-sable md:p-[26px] md:text-[20px]" @click="choisir(m, paire[1 - i]!)"><b class="mb-3 block font-(family-name:--font-af-titre) text-[25px] leading-[1.2] font-normal">{{ m.titre.titre_court ?? m.titre.titre }}</b>{{ m.probleme }} {{ m.trouve }}</button>
    </div>
    <section v-else-if="data?.faits" class="max-w-[760px]" aria-live="polite">
      <h2 class="font-(family-name:--font-af-titre) text-[clamp(30px,4vw,46px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.concours.merci', data.faits) }}</h2>
      <p class="mt-3 text-[20px]">{{ t('librafrica.concours.fin_du_mois') }}</p>
      <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'etageres' } }" class="mt-6" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.activites.lire_un') }}</NuxtLink>
    </section>
    <LibrafricaRienEncore v-else-if="data" />
    <div v-else class="h-[300px] max-w-[900px] rounded-lg bg-af-bordure" aria-hidden="true" />
  </LibrafricaEnTete>
</template>
