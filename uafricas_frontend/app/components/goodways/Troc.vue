<script setup lang="ts">
import type { Troc } from '~/composables/useGoodways'
import type { ObjetTroc } from '~/utils/goodways'
/** Le troc : du temps et du savoir, jamais d'argent. Le premier « oui » ouvre une conversation. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, relireMoi } = useEcranGoodways()
const { noter } = useActivitesGoodways()
const don = ref<ObjetTroc | null>(null)
const voeu = ref<ObjetTroc | null>(null)
const fini = ref(false)
const envoi = ref(false)
const erreur = ref('')
const dit = ref('')
const listes = ref<{ miens: Troc[], ouverts: Troc[] }>({ miens: [], ouverts: [] })
const CLE = 'goodways-troc'
const DONS = (Object.keys(TROCS) as ObjetTroc[]).filter(x => x !== 'surprise')
const etape = computed(() => (fini.value ? 'fini' : !don.value ? 'don' : !voeu.value ? 'voeu' : 'accord'))
const relire = async () => { if (userStore.isAuthenticated) listes.value = await api.trocs().catch(() => listes.value) }
onMounted(() => {
  try { const g = JSON.parse(sessionStorage.getItem(CLE) ?? 'null'); if (g?.don in TROCS && g?.voeu in TROCS) { don.value = g.don; voeu.value = g.voeu } sessionStorage.removeItem(CLE) }
  catch { /* rien de gardé */ }
  watch(() => userStore.isAuthenticated, relire, { immediate: true })
})
async function faire(f: () => Promise<unknown>) {
  envoi.value = true
  erreur.value = ''
  dit.value = ''
  try { await f(); await relire(); return true }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')); await relire(); return false }
  finally { envoi.value = false }
}
async function proposer() {
  if (!userStore.isAuthenticated) {
    try { sessionStorage.setItem(CLE, JSON.stringify({ don: don.value, voeu: voeu.value })) }
    catch { /* stockage fermé */ }
    return redirigerVersConnexion()
  }
  if (await faire(() => api.proposerTroc(don.value!, voeu.value!))) { fini.value = true; noter('troc'); relireMoi() }
}
const direOui = async (x: Troc) => { if (await faire(() => api.direOui(x.id))) dit.value = t('goodways.troc.accepte', { nom: x.membre?.prenom ?? '' }) }
const refaire = () => { don.value = null; voeu.value = null; fini.value = false; erreur.value = '' }
const nom = (x: ObjetTroc) => t(`goodways.troc.objet.${x}`)
const TUILE = 'flex min-h-28 flex-col items-center justify-center gap-[7px] rounded-lg border-2 border-af-bordure bg-af-surface px-2 py-3 text-center leading-tight hover:border-af-chocolat hover:bg-af-sable md:min-h-[178px] md:gap-3 md:px-3 md:py-[18px]'
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <div class="flex flex-col items-center gap-3 text-center">
      <template v-if="etape === 'don' || etape === 'voeu'">
        <p class="text-lg font-bold" :class="etape === 'don' ? 'text-af-chocolat' : 'text-af-vert'">{{ t('goodways.troc.etape', { n: etape === 'don' ? 1 : 2 }) }}</p>
        <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t(`goodways.troc.${etape}`) }}</h1>
        <p v-if="etape === 'don'" class="text-af-corps md:text-lg">{{ t('goodways.troc.regle') }}</p><p v-else class="text-af-corps md:text-lg">{{ t('goodways.troc.vous_donnez') }} <strong>{{ nom(don!) }}</strong></p>
        <div class="mt-2 grid w-full grid-cols-2 gap-[9px] md:grid-cols-3 md:gap-3.5">
          <button v-for="x in etape === 'don' ? DONS : [...DONS.filter(d => d !== don), 'surprise' as const]" :key="x" type="button" :class="TUILE" @click="etape === 'don' ? don = x : voeu = x"><GoodwaysIcone :d="TROCS[x]" :taille="48" :trait="1.6" class="!size-[34px] md:!size-12" :class="etape === 'don' ? 'text-af-chocolat' : 'text-af-vert'" /><span><b class="block text-base md:text-[22px]">{{ nom(x) }}</b><small class="mt-1 block text-sm text-af-atone md:text-base">{{ t(`goodways.troc.sous.${x}`) }}</small></span></button>
        </div>
      </template>
      <template v-else-if="etape === 'accord'">
        <h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.troc.votre') }}</h1>
        <div class="mt-1.5 grid w-full max-w-[900px] items-center justify-items-center gap-2.5 text-af-chocolat md:grid-cols-[minmax(0,1fr)_46px_minmax(0,1fr)] md:gap-[18px]">
          <div v-for="(x, i) in [don!, voeu!]" :key="i" class="flex w-full flex-col items-center gap-1.5 rounded-lg p-4 text-af-surface md:gap-3 md:px-5 md:py-[30px]" :class="i ? 'bg-af-vert md:order-3' : 'bg-af-chocolat md:order-1'"><small class="text-lg font-bold">{{ t(i ? 'goodways.troc.je_cherche' : 'goodways.troc.je_donne') }}</small><GoodwaysIcone :d="TROCS[x]" :taille="84" :trait="1.5" class="!size-[54px] md:!size-[84px]" /><p class="font-(family-name:--font-af-titre) text-[22px] leading-[1.1] md:text-[28px]">{{ nom(x) }}</p></div>
          <GoodwaysIcone :d="ICONES.echange" :taille="46" :trait="2.2" class="hidden md:order-2 md:block" />
        </div>
        <div class="mt-2 flex w-full flex-wrap justify-center gap-3"><GoodwaysBouton plein :inactif="envoi" class="w-full !text-lg md:w-auto" @click="proposer">{{ t('goodways.troc.proposer') }}</GoodwaysBouton><GoodwaysBouton class="w-full md:w-auto" @click="refaire">{{ t('goodways.troc.modifier') }}</GoodwaysBouton></div>
      </template>
      <template v-else><GoodwaysTampon :mot="t('goodways.commun.bravo')" class="size-[130px]" /><h1 class="text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.troc.propose') }}</h1><p class="text-lg">{{ t('goodways.troc.ecrirons') }}</p><div class="flex w-full flex-wrap justify-center gap-3"><GoodwaysBouton plein :to="lien('accueil')" class="w-full md:w-auto">{{ t('goodways.commun.accueil') }}</GoodwaysBouton><GoodwaysBouton class="w-full md:w-auto" @click="refaire">{{ t('goodways.troc.autre') }}</GoodwaysBouton></div></template>
      <p v-if="erreur || dit" :role="erreur ? 'alert' : 'status'" class="font-bold" :class="erreur ? 'text-af-faux' : 'text-af-vert'">{{ erreur || dit }}</p>
    </div>

    <section v-for="l in (['ouverts', 'miens'] as const).filter(x => listes[x].length)" :key="l" class="pt-6 md:pt-[30px]">
      <h2 class="mb-3.5 text-[22px] leading-[1.15] md:text-[28px]">{{ t(`goodways.troc.${l}`) }}</h2>
      <ul class="grid gap-2.5 md:grid-cols-2"><li v-for="x in listes[l]" :key="x.id" class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-af-bordure bg-af-surface px-4 py-3">
        <p class="min-w-0 flex-1"><b v-if="x.membre?.prenom" class="block">{{ x.membre.prenom }}</b>{{ t('goodways.troc.ligne', { don: nom(x.don), voeu: nom(x.voeu) }) }}</p>
        <GoodwaysBouton v-if="l === 'ouverts'" :inactif="envoi" @click="direOui(x)">{{ t('goodways.troc.oui') }}</GoodwaysBouton><span v-else-if="x.etat === 'accepte'" class="font-bold text-af-vert">{{ t('goodways.troc.conclu') }}</span><GoodwaysBouton v-else :inactif="envoi" @click="faire(() => api.retirerTroc(x.id))">{{ t('goodways.troc.retirer') }}</GoodwaysBouton>
      </li></ul>
    </section>
  </div>
</template>
