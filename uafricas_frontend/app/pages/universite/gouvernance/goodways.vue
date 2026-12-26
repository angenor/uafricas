<script setup lang="ts">
/**
 * Goodways (maquette de l'équipe, `Bouillons/goodways-v1`) : une seule page,
 * l'écran est dans l'adresse (`?vue=`, `?pratique=`). Une pratique marche, se
 * prouve et se copie ; aucune dénonciation n'est publiée (migration 72).
 */
import {
  LazyGoodwaysAccueil, LazyGoodwaysEngage, LazyGoodwaysFiche, LazyGoodwaysGeste, LazyGoodwaysGraine, LazyGoodwaysJeuJarre, LazyGoodwaysListe,
  LazyGoodwaysMission, LazyGoodwaysPagne, LazyGoodwaysPays, LazyGoodwaysPreuve, LazyGoodwaysRaconter, LazyGoodwaysReprendre, LazyGoodwaysSolutions,
  LazyGoodwaysSuivi, LazyGoodwaysTambour, LazyGoodwaysTheme, LazyGoodwaysThemes, LazyGoodwaysTroc,
} from '#components'
import type { MoiGoodways, VueGoodways } from '~/composables/useGoodways'

definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const api = useGoodways()
const userStore = useUserStore()

// Les liens du fil et des notifications portent l'identifiant sous `pub`.
if (typeof route.query.pub === 'string') await navigateTo({ path: route.path, query: { pratique: route.query.pub } }, { replace: true })

const { data: pratiques, error } = await useAsyncData('goodways-pratiques', () => api.lister(), { default: () => [] })
const moi = ref<MoiGoodways | null>(null)
const relireMoi = async () => { moi.value = userStore.isAuthenticated ? await api.moi().catch(() => moi.value) : null }
onMounted(() => watch(() => userStore.isAuthenticated, relireMoi, { immediate: true }))
provide(CLE_GOODWAYS, { pratiques, moi, relireMoi })

const ECRANS: Record<VueGoodways, unknown> = {
  accueil: LazyGoodwaysAccueil, fiche: LazyGoodwaysFiche, carte: LazyGoodwaysSolutions, liste: LazyGoodwaysListe, themes: LazyGoodwaysThemes, theme: LazyGoodwaysTheme,
  pays: LazyGoodwaysPays, raconter: LazyGoodwaysRaconter, preuve: LazyGoodwaysPreuve, reprendre: LazyGoodwaysReprendre, engage: LazyGoodwaysEngage, mission: LazyGoodwaysMission,
  suivi: LazyGoodwaysSuivi, jarre: LazyGoodwaysJeuJarre, geste: LazyGoodwaysGeste, tambour: LazyGoodwaysTambour, graine: LazyGoodwaysGraine, pagne: LazyGoodwaysPagne, troc: LazyGoodwaysTroc,
}
const vue = computed<VueGoodways>(() => {
  const v = route.query.vue
  if (typeof v === 'string' && (VUES_GOODWAYS as readonly string[]).includes(v)) return v as VueGoodways
  return typeof route.query.pratique === 'string' ? 'fiche' : 'accueil'
})
const cle = computed(() => `${vue.value}-${route.query.pratique ?? ''}`)
watch([cle, () => route.query.etape, () => (vue.value === 'theme' ? route.query.theme : '')], () => { if (import.meta.client) window.scrollTo(0, 0) }, { flush: 'post' })

const partagee = computed(() => pratiques.value.find(p => p.ref === route.query.pratique || p.id === route.query.pratique) ?? null)
useHead({ title: () => (partagee.value ? `${partagee.value.titre} | Goodways` : t('goodways.meta.titre')) })
useApercuSocial(() => ({
  titre: partagee.value ? partagee.value.titre : t('goodways.meta.titre'),
  description: partagee.value ? [partagee.value.lieu, [partagee.value.chiffre, partagee.value.legende].filter(Boolean).join(' ')].filter(Boolean).join('. ') : t('goodways.meta.description'),
  image: partagee.value?.photo ? api.media(partagee.value.photo) : '/goodways/photos/ouganda-1000.webp',
}))
useOuvrirDepuisAdresse(() => { router.replace({ path: route.path, query: { vue: 'raconter' } }) })
</script>

<template>
  <NuxtLayout name="africans-large">
    <GoodwaysBarre />
    <p v-if="error" role="alert" class="mx-auto w-full max-w-[1280px] px-4 pt-4 font-bold text-af-faux md:px-8">{{ t('goodways.commun.erreur') }}</p>
    <Suspense>
      <div :key="cle" class="gw-ecran flex-1"><component :is="ECRANS[vue]" /></div>
    </Suspense>
  </NuxtLayout>
</template>

<style>
/* Les fiches sont en français : en arabe, chaque texte suit le sens de sa propre langue. */
[dir='rtl'] .gw-ecran :is(p, li) { unicode-bidi: plaintext; }
</style>
