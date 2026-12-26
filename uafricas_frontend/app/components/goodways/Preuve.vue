<script setup lang="ts">
/** La preuve que l'équipe a demandée pour un récit déjà envoyé. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, relireMoi } = useEcranGoodways()
const { fiche: f, charge, pret } = useFicheGoodways()
await pret
onMounted(() => { if (!userStore.isAuthenticated) redirigerVersConnexion() })
const photo = ref<File | null>(null)
const doc = ref<File | null>(null)
const adresse = ref('')
const envoi = ref(false)
const fait = ref(false)
const erreur = ref('')
const complet = computed(() => !!photo.value || !!doc.value || lienPreuve(adresse.value))
async function envoyer() {
  if (!f.value || !complet.value) return
  const corps = new FormData()
  if (photo.value) corps.append('photo', photo.value)
  if (doc.value) corps.append('document', doc.value)
  if (adresse.value.trim()) corps.append('lien', adresse.value.trim())
  envoi.value = true
  erreur.value = ''
  try { await api.ajouterPreuve(f.value.id, corps); fait.value = true; relireMoi() }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')) }
  finally { envoi.value = false }
}
</script>

<template>
  <GoodwaysVide v-if="!f" :charge="charge === 'pending'" />
  <div v-else class="mx-auto max-w-[1280px] px-4 pb-10 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <form class="mx-auto flex max-w-[760px] flex-col gap-[22px] rounded-lg border border-af-bordure bg-af-surface px-4 pt-[26px] pb-7 md:px-9" novalidate @submit.prevent="envoyer">
      <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t(fait ? 'goodways.controle.recu' : 'goodways.controle.ajouter') }}</h1>
      <GoodwaysRappel :p="f" />
      <template v-if="fait"><p class="text-lg">{{ t('goodways.controle.suite') }}</p><GoodwaysBouton plein :to="lien('accueil')">{{ t('goodways.commun.accueil') }}</GoodwaysBouton></template>
      <p v-else-if="!f.preuve_attendue" class="text-lg">{{ t('goodways.preuve.pas_demandee') }}</p>
      <template v-else>
        <GoodwaysChampsPreuve v-model:photo="photo" v-model:document="doc" v-model:lien="adresse" />
        <p v-if="erreur" role="alert" class="font-bold text-af-faux">{{ erreur }}</p>
        <GoodwaysBouton plein type="submit" :inactif="!complet || envoi" class="min-h-14 !text-lg">{{ t(envoi ? 'goodways.raconter.envoi' : 'goodways.raconter.envoyer') }}</GoodwaysBouton>
      </template>
    </form>
  </div>
</template>
