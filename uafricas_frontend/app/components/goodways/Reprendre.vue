<script setup lang="ts">
/** « Je la reprends chez moi » : une ville suffit. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, lienFiche, router, relireMoi } = useEcranGoodways()
const { fiche: f, charge, pret } = useFicheGoodways()
await pret
const r = useState('goodways-reprise', () => ({ ville: '', pays: '', qui: '', quand: '' }))
const complet = computed(() => r.value.ville.trim().length > 1 && r.value.pays && r.value.qui && r.value.quand)
const envoi = ref(false)
const erreur = ref('')
const CLE = 'goodways-reprise'
onMounted(() => {
  try { const g = sessionStorage.getItem(CLE); if (g) { r.value = JSON.parse(g); sessionStorage.removeItem(CLE) } }
  catch { /* rien de gardé */ }
  if (f.value?.ma_reprise && !r.value.ville) Object.assign(r.value, { ville: f.value.ma_reprise.ville, pays: f.value.ma_reprise.pays })
})
async function valider() {
  if (!complet.value || !f.value) return
  if (!userStore.isAuthenticated) {
    try { sessionStorage.setItem(CLE, JSON.stringify(r.value)) }
    catch { /* stockage fermé */ }
    return redirigerVersConnexion()
  }
  envoi.value = true
  erreur.value = ''
  try {
    await api.reprendre(f.value.ref, { ...r.value, ville: r.value.ville.trim() })
    r.value = { ville: '', pays: '', qui: '', quand: '' }
    relireMoi()
    await router.push(lien('engage', { pratique: f.value.ref }))
  }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')) }
  finally { envoi.value = false }
}
const NUM = 'me-2 inline-grid size-[30px] place-items-center rounded-full bg-af-chocolat font-(family-name:--font-af-titre) text-base font-normal text-af-surface'
</script>

<template>
  <GoodwaysVide v-if="!f" :charge="charge === 'pending'" />
  <div v-else class="mx-auto max-w-[1280px] px-4 pb-11 md:px-8">
    <GoodwaysRetour :to="lienFiche(f)" />
    <form class="mx-auto flex max-w-[860px] flex-col gap-[22px] rounded-lg border border-af-bordure bg-af-surface px-[18px] pt-[26px] pb-[30px] md:px-10" @submit.prevent="valider">
      <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.reprendre.titre') }}</h1>
      <GoodwaysRappel :p="f" />
      <div>
        <label for="gw-ville" class="mb-2 block text-lg font-bold"><span :class="NUM">1</span>{{ t('goodways.reprendre.ville') }}</label>
        <div class="grid gap-2.5 md:grid-cols-2"><input id="gw-ville" v-model="r.ville" type="text" maxlength="40" autocomplete="off" :placeholder="t('goodways.reprendre.ville_ex')" class="min-h-[54px] w-full rounded-lg border border-af-bordure bg-af-surface px-4 text-lg focus:border-af-chocolat"><GoodwaysChampPays v-model="r.pays" /></div>
      </div>
      <fieldset><legend class="mb-2 text-lg font-bold"><span :class="NUM">2</span>{{ t('goodways.reprendre.qui') }}</legend><div class="flex flex-wrap gap-2"><GoodwaysChoix v-for="q in ['famille', 'voisins', 'association', 'ecole']" :key="q" :actif="r.qui === q" @click="r.qui = q">{{ t(`goodways.reprendre.avec.${q}`) }}</GoodwaysChoix></div></fieldset>
      <fieldset><legend class="mb-2 text-lg font-bold"><span :class="NUM">3</span>{{ t('goodways.reprendre.quand') }}</legend><div class="flex flex-wrap gap-2"><GoodwaysChoix v-for="q in ['semaine', 'mois', 'annee']" :key="q" :actif="r.quand === q" @click="r.quand = q">{{ t(`goodways.reprendre.debut.${q}`) }}</GoodwaysChoix></div></fieldset>
      <p v-if="erreur" role="alert" class="font-bold text-af-faux">{{ erreur }}</p>
      <GoodwaysBouton plein type="submit" :inactif="!complet || envoi" class="min-h-[60px] !text-lg">{{ t('goodways.reprendre.engager') }}</GoodwaysBouton>
      <p class="text-sm text-af-atone">{{ t('goodways.reprendre.note') }}</p>
    </form>
  </div>
</template>
