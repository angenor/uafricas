<script setup lang="ts">
/** « Un travail ou une œuvre » : dire ce que l'on cherche. Avant l'envoi, ce qui est déjà dans la bibliothèque. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { RechercheLibrafrica } from '~/composables/useLectureLibrafrica'

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { classement, nomPays, nomType, nomLieu, chargerTitres } = useLibrafrica()
const { lireRecherches, lancerRecherche } = useLectureLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { data, error, refresh } = useAsyncData('librafrica-recherches', () => lireRecherches())
const suite = ref<RechercheLibrafrica[]>([])
const page = ref(1)
watch(data, () => { suite.value = []; page.value = 1 })
const demandes = computed(() => [...(data.value?.recherches ?? []), ...suite.value])
async function charger() {
  try { const r = await lireRecherches(page.value + 1); page.value++; suite.value.push(...r.recherches) }
  catch { /* le bouton reste */ }
}
useRelireConnecte(refresh)

const saisie = ref(typeof route.query.q === 'string' ? route.query.q.slice(0, 140) : '')
const deja = shallowRef<CarteLibrafrica[]>([])
let attente: ReturnType<typeof setTimeout> | undefined
watch(saisie, (v) => {
  clearTimeout(attente)
  attente = setTimeout(async () => {
    if (v.trim().length < 4) { deja.value = []; return }
    try { const r = await chargerTitres({ q: v.trim() }); if (v === saisie.value) deja.value = r.titres.slice(0, 3) }
    catch { deja.value = [] }
  }, 350)
}, { immediate: import.meta.client })
onBeforeUnmount(() => clearTimeout(attente))

const ouvert = ref(false)
const merci = ref(false)
const erreur = ref('')
const enCours = ref(false)
const f = reactive({ genre: route.query.vue === 'perdu' ? 'perdu' : 'travail', qui: 'per', pays: '', pourquoi: '' })
const pays = computed(() => (classement.value?.territoires ?? []).map(x => ({ code: x.code, nom: nomPays(x.code) })).sort((a, b) => a.nom.localeCompare(b.nom, locale.value)))
const champ = useTemplateRef<HTMLInputElement>('champ')
function preparer() {
  if (!saisie.value.trim()) { champ.value?.focus(); return }
  if (!userStore.isAuthenticated) { redirigerVersConnexion(router.resolve({ path: route.path, query: { ...route.query, q: saisie.value } }).fullPath); return }
  erreur.value = ''
  merci.value = false
  ouvert.value = true
}
async function envoyer() {
  erreur.value = ''
  enCours.value = true
  try { await lancerRecherche({ ...f, texte: saisie.value }); ouvert.value = false; saisie.value = ''; f.pourquoi = ''; merci.value = true; await router.replace({ path: route.path, query: { vue: 'cherche' } }); await refresh() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
useHead({ title: () => `${t('librafrica.cherche.un_travail')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.perdu') })
const ETAPES = [['loupe', 1], ['cadenas', 2], ['', 3]] as const
</script>

<template>
  <div>
    <section class="bg-af-chocolat pt-[30px] pb-[46px] text-af-surface md:pt-[46px]">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,62px)] leading-[1.06]">{{ t('librafrica.questions.titre') }}</h1>
        <LibrafricaOngletsDemandes actif="cherche" />
        <form class="flex flex-col gap-2 rounded-lg bg-af-surface p-2 focus-within:outline-4 focus-within:outline-af-or md:flex-row" @submit.prevent="preparer">
          <input ref="champ" v-model="saisie" autocomplete="off" maxlength="140" class="min-h-[54px] min-w-0 flex-1 bg-transparent px-4 text-[19px] text-af-encre placeholder:text-af-atone focus:outline-none md:text-[21px]" :aria-label="t('librafrica.cherche.document')" :placeholder="t('librafrica.cherche.place')">
          <button class="min-h-[54px] rounded bg-af-or px-[18px] text-[18px] font-semibold text-af-chocolat-fonce hover:bg-af-sable">{{ t('librafrica.cherche.envoyer') }}</button>
        </form>
        <div v-if="deja.length" aria-live="polite" class="mt-5"><p class="mb-3 text-[19px]">{{ t('librafrica.cherche.deja') }}</p><div class="grid gap-3 md:grid-cols-3"><LibrafricaPetit v-for="c in deja" :key="c.ref" :titre="c" :texte="[nomType(c), nomLieu(c)].filter(Boolean).join(', ')" /></div></div>
      </div>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 pb-[70px] md:px-6">
      <ol class="mt-6 grid gap-5 rounded-lg border border-af-bordure bg-af-surface px-5 py-5 md:grid-cols-3 md:px-[26px]">
        <li v-for="[icone, n] in ETAPES" :key="n" class="flex items-center gap-4 leading-snug"><LibrafricaIcone v-if="icone" :nom="icone" class="size-10 shrink-0 text-af-chocolat" /><LibrafricaVisage v-else nom="merci" class="size-[46px]" /><span><b class="block font-(family-name:--font-af-titre) text-[22px] leading-tight font-normal text-af-chocolat-fonce">{{ t(`librafrica.cherche.etape.${n}`) }}</b>{{ t(`librafrica.cherche.etape_texte.${n}`) }}</span></li>
      </ol>
      <p v-if="merci" role="status" class="mt-6 text-[19px] font-semibold text-af-vert">{{ t('librafrica.cherche.lancee') }}</p>
      <h2 class="mt-9 font-(family-name:--font-af-titre) text-[30px] leading-tight text-af-chocolat-fonce md:text-[34px]">{{ t('librafrica.cherche.ils') }}</h2>
      <p v-if="error" role="alert" class="mt-6 font-semibold text-af-faux">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
      <ul v-else-if="demandes.length" class="mt-7 grid grid-cols-[minmax(0,1fr)] items-start gap-6 md:grid-cols-2 lg:grid-cols-3"><LibrafricaCarteRecherche v-for="d in demandes" :key="d.id" :demande="d" @change="refresh()" /></ul>
      <p v-else-if="data" class="mt-5 max-w-[34em] text-[19px]">{{ t('librafrica.cherche.vide') }}</p>
      <button v-if="data && page < data.pages" type="button" class="mt-7" :class="BOUTON_LIBRAFRICA" @click="charger">{{ t('librafrica.suite') }}</button>
    </section>

    <AfricansModale v-model="ouvert" :titre="saisie" ton="chocolat">
      <form class="grid gap-5" @submit.prevent="envoyer">
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.cherche.plutot') }}<select v-model="f.genre" :class="CHAMP_LIBRAFRICA"><option v-for="g in GENRES_RECHERCHE_LIBRAFRICA" :key="g" :value="g">{{ t(`librafrica.cherche.genre.${g}`) }}</option></select></label>
        <div class="grid gap-5 sm:grid-cols-2">
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.vous_etes') }}<select v-model="f.qui" :class="CHAMP_LIBRAFRICA"><option v-for="(_, k) in QUI_RECHERCHE_LIBRAFRICA" :key="k" :value="k">{{ t(`librafrica.cherche.qui.${k}`) }}</option></select></label>
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.pays') }}<select v-model="f.pays" required :class="CHAMP_LIBRAFRICA"><option value="" disabled>{{ t('librafrica.pays.choisir') }}</option><option v-for="p in pays" :key="p.code" :value="p.code">{{ p.nom }}</option></select></label>
        </div>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.cherche.pourquoi') }}<textarea v-model="f.pourquoi" rows="2" maxlength="160" required :class="CHAMP_LIBRAFRICA" /></label>
        <p class="text-af-atone">{{ t('librafrica.cherche.sans_nom') }}</p>
        <p v-if="erreur" role="alert" class="font-semibold text-af-faux">{{ erreur }}</p>
        <button class="justify-self-start" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.cherche.envoyer') }}</button>
      </form>
    </AfricansModale>
  </div>
</template>
