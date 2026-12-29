<script setup lang="ts">
/** « Que cherchez-vous ? » : poser une question d'ici, voir celles des autres et ce qui y répond déjà. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { QuestionLibrafrica } from '~/composables/useQuestionsLibrafrica'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { initAuth, redirigerVersConnexion } = useAuth()
const { nomType, nomLieu } = useLibrafrica()
const { chargerQuestions, proches } = useQuestionsLibrafrica()
const reponse = computed(() => (['oui', 'non'].includes(String(route.query.reponse)) ? String(route.query.reponse) : ''))
const { data, error, refresh } = useAsyncData('librafrica-questions', () => chargerQuestions({ reponse: reponse.value }), { watch: [reponse] })
const suite = ref<QuestionLibrafrica[]>([])
const page = ref(1)
watch(data, () => { suite.value = []; page.value = 1 })
const questions = computed(() => [...(data.value?.questions ?? []), ...suite.value])
async function charger() {
  try { const r = await chargerQuestions({ reponse: reponse.value, page: String(page.value + 1) }); page.value++; suite.value.push(...r.questions) }
  catch { /* le bouton reste */ }
}
// Rendue par le serveur sans compte : on relit pour savoir ce que j'ai déjà dit.
onMounted(async () => { await initAuth(); if (userStore.isAuthenticated) await refresh() })

const saisie = ref(typeof route.query.q === 'string' ? route.query.q.slice(0, 140) : '')
const deja = shallowRef<CarteLibrafrica[] | null>(null)
let attente: ReturnType<typeof setTimeout> | undefined
watch(saisie, (v) => {
  clearTimeout(attente)
  attente = setTimeout(async () => {
    if (v.trim().length < 4) { deja.value = null; return }
    try { const r = await proches(v); if (v === saisie.value) deja.value = r }
    catch { deja.value = null }
  }, 350)
}, { immediate: import.meta.client })
onBeforeUnmount(() => clearTimeout(attente))

const ouvert = ref(false)
const merci = ref(false)
function poser() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(router.resolve({ path: route.path, query: { ...route.query, ...(saisie.value ? { q: saisie.value } : {}) } }).fullPath); return }
  merci.value = false
  ouvert.value = true
}
async function posee() { saisie.value = ''; deja.value = null; merci.value = true; await router.replace({ path: route.path, query: { vue: 'demandes' } }); await refresh() }
const TRIS = [['', 'toutes'], ['oui', 'avec'], ['non', 'sans']] as const
useHead({ title: () => `${t('librafrica.barre.demandes')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.questions.meta') })
</script>

<template>
  <div>
    <section class="bg-af-chocolat pt-[30px] pb-4 text-af-surface md:pt-[46px]">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,62px)] leading-[1.06]">{{ t('librafrica.questions.titre') }}</h1>
        <div class="mt-[22px] flex max-w-[720px] items-center gap-5 rounded-lg bg-af-or px-5 py-4 text-af-chocolat-fonce md:px-6 md:py-5">
          <i class="grid size-[52px] shrink-0 place-items-center rounded-full bg-af-sable text-af-chocolat md:size-[66px]"><LibrafricaIcone nom="deviner" class="size-[34px]" /></i>
          <p><b class="block font-(family-name:--font-af-titre) text-[23px] leading-tight font-normal md:text-[26px]">{{ t('librafrica.questions.reponse') }}</b><span class="text-[17px] leading-snug">{{ t('librafrica.questions.reponse_texte') }}</span></p>
        </div>
        <form class="mt-5 flex flex-col gap-2 rounded-lg bg-af-surface p-2 focus-within:outline-4 focus-within:outline-af-or md:flex-row" @submit.prevent="poser">
          <input v-model="saisie" autocomplete="off" maxlength="140" class="min-h-[54px] min-w-0 flex-1 bg-transparent px-4 text-[19px] text-af-encre placeholder:text-af-atone focus:outline-none md:text-[21px]" :aria-label="t('librafrica.questions.votre')" :placeholder="t('librafrica.questions.exemple')">
          <button class="min-h-[54px] rounded bg-af-or px-[18px] text-[18px] font-semibold text-af-chocolat-fonce hover:bg-af-sable">{{ t('librafrica.questions.poser_ma') }}</button>
        </form>
        <div v-if="deja" aria-live="polite" class="mt-5">
          <p class="mb-3 text-[19px]">{{ deja.length ? t('librafrica.questions.deja', deja.length) : t('librafrica.questions.rien') }}</p>
          <div v-if="deja.length" class="grid gap-3 md:grid-cols-3"><LibrafricaPetit v-for="c in deja" :key="c.ref" :titre="c" :texte="[nomType(c), nomLieu(c)].filter(Boolean).join(', ')" /></div>
        </div>
        <h2 class="mt-9 font-(family-name:--font-af-titre) text-[27px]">{{ t('librafrica.questions.ils_posent') }}</h2>
      </div>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 pb-[70px] md:px-6">
      <div class="mt-4 flex w-fit max-w-full flex-wrap gap-1.5 rounded-lg bg-af-surface p-[7px]" role="group" :aria-label="t('commun.actions.trier')">
        <NuxtLink v-for="[k, nom] in TRIS" :key="k" :to="{ path: route.path, query: { vue: 'demandes', ...(k ? { reponse: k } : {}) } }" replace class="inline-flex min-h-12 items-center rounded px-3.5 font-semibold text-af-chocolat-fonce hover:bg-af-sable md:px-5" :class="{ 'bg-af-or': reponse === k }" :aria-current="reponse === k ? 'true' : undefined">{{ t(`librafrica.questions.${nom}`) }}{{ data ? ` · ${data.comptes[nom]}` : '' }}</NuxtLink>
      </div>
      <p v-if="merci" role="status" class="mt-5 text-[19px] font-semibold text-af-vert">{{ t('librafrica.questions.merci') }}</p>
      <p v-if="error" role="alert" class="mt-6 font-semibold text-af-faux">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
      <ul v-else-if="questions.length" class="mt-7 grid grid-cols-[minmax(0,1fr)] gap-x-[22px] gap-y-[26px] md:grid-cols-2">
        <LibrafricaQuestion v-for="(q, i) in questions" :key="q.id" :question="q" :fonce="i % 4 === 1 || i % 4 === 2" @change="refresh()" />
      </ul>
      <p v-else-if="data" class="mt-7 max-w-[34em] text-[19px]">{{ t(reponse ? 'librafrica.questions.vide_filtre' : 'librafrica.questions.vide') }}</p>
      <button v-if="data && page < data.pages" type="button" class="mt-7" :class="BOUTON_LIBRAFRICA" @click="charger">{{ t('librafrica.suite') }}</button>

      <div class="mt-10 flex flex-wrap items-center gap-x-6 gap-y-4 rounded-lg bg-af-or px-5 py-6 text-af-chocolat-fonce md:px-7">
        <LibrafricaIcone nom="sujet" class="size-11" />
        <p class="min-w-0 flex-1 basis-[260px]"><b class="block font-(family-name:--font-af-titre) text-[26px] leading-tight font-normal">{{ t('librafrica.sujet.titre') }}</b>{{ t('librafrica.sujet.texte') }}</p>
        <NuxtLink :to="{ path: route.path, query: { vue: 'sujet' } }" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.sujet.commencer') }}</NuxtLink>
      </div>
    </section>
    <LibrafricaPoserQuestion v-model="ouvert" :texte="saisie" @posee="posee" />
  </div>
</template>
