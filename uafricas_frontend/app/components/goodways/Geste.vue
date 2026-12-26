<script setup lang="ts">
import type { Trou } from './Jarre.vue'
import type { Geste } from '~/utils/goodways'
/** Le geste du jour : il bouche un trou de sa jarre. Le compte vient des vrais gestes du membre. */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, moi, relireMoi, router, connecte } = useEcranGoodways()
const { noter } = useActivitesGoodways()
const { brouillon } = useBrouillonGoodways()
const { eau } = useSonsGoodways()
const fait = ref<Geste | null>(null)
const change = ref(false)
const total = ref(0)
const erreur = ref('')
watch(moi, (m) => { if (m) { total.value = m.gestes; if (!change.value) fait.value = m.geste_du_jour } }, { immediate: true })
// Une jarre pleine le reste jusqu'au geste du lendemain, qui en ouvre une autre.
const bouches = computed(() => { const n = total.value % GESTES_PAR_JARRE; return n === 0 && total.value > 0 && fait.value ? GESTES_PAR_JARRE : n })
const reste = computed(() => GESTES_PAR_JARRE - bouches.value)
const trous = computed<Trou[]>(() => TROUS.map((_, i) => ({ etat: i < bouches.value ? 'plein' : i === bouches.value ? 'vif' : 'coule' })))
async function poser(g: Geste) {
  erreur.value = ''
  if (userStore.isAuthenticated) {
    try { total.value = (await api.noterGeste(g)).gestes; relireMoi() }
    catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')); return }
  }
  else total.value = 1
  eau()
  noter('geste')
  fait.value = g
  change.value = false
}
function raconter() {
  if (brouillon.value.recit.trim().length < 15 && fait.value) brouillon.value.recit = `${t('goodways.geste.jai', { geste: t(`goodways.geste.fait.${fait.value}`) })}. `
  router.push(lien('raconter'))
}
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <section class="grid items-center gap-2 rounded-lg border border-af-bordure bg-af-surface px-3.5 pt-3 pb-[18px] md:grid-cols-[minmax(0,.8fr)_minmax(0,1.2fr)] md:gap-11 md:py-[22px] md:ps-[26px] md:pe-10">
      <div class="mx-auto w-full max-w-[210px] md:max-w-[640px]"><GoodwaysJarre :dite="t('goodways.jarre.etat', { n: bouches, total: GESTES_PAR_JARRE }, bouches)" :trous="trous" :places="TROUS" :eau="262 - 46 * bouches" /></div>
      <div class="flex flex-col items-start gap-[9px] md:min-h-[430px] md:justify-center md:gap-3">
        <template v-if="fait && !change">
          <p class="font-bold text-af-vert" aria-live="polite">{{ t('goodways.geste.jai', { geste: t(`goodways.geste.fait.${fait}`) }) }}</p><h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ t('goodways.geste.bravo') }}</h1>
          <p class="text-lg">{{ reste ? t('goodways.geste.encore', { n: reste }, reste) : t('goodways.geste.pleine') }}</p>
          <p v-if="!connecte">{{ t('goodways.geste.compte') }} <button type="button" class="min-h-11 font-bold text-af-chocolat underline" @click="redirigerVersConnexion()">{{ t('goodways.commun.connexion') }}</button></p>
          <div class="mt-1.5 flex w-full flex-wrap gap-3"><GoodwaysBouton plein class="w-full !text-lg md:w-auto" @click="raconter">{{ t('goodways.geste.raconter') }}</GoodwaysBouton><GoodwaysBouton class="w-full md:w-auto" @click="change = true">{{ t('goodways.geste.changer') }}</GoodwaysBouton></div>
        </template>
        <template v-else>
          <h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ t('goodways.geste.titre') }}</h1><p class="text-af-corps md:text-lg">{{ t('goodways.geste.aide') }}</p>
          <div class="mt-1.5 grid w-full grid-cols-2 gap-[9px] md:gap-3.5 lg:grid-cols-3"><button v-for="(d, g) in GESTES" :key="g" type="button" class="flex min-h-24 flex-col items-center justify-center gap-[7px] rounded-lg border-2 border-af-bordure bg-af-surface px-2 py-3 text-center leading-tight font-bold first-letter:uppercase hover:border-af-chocolat hover:bg-af-sable md:min-h-[150px] md:gap-3 md:text-lg" @click="poser(g)"><GoodwaysIcone :d="d" :taille="42" :trait="1.6" class="text-af-chocolat" /><span class="first-letter:uppercase">{{ t(`goodways.geste.fait.${g}`) }}</span></button></div>
          <p v-if="erreur" role="alert" class="font-bold text-af-faux">{{ erreur }}</p>
        </template>
      </div>
    </section>
  </div>
</template>
