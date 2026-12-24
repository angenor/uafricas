<script setup lang="ts">
/** « Tous les sujets » : la réponse ne se montre que si le lecteur la demande. */
import type { PorteeFactcheck, Sujet, Verite } from '~/composables/useAfrofactcheck'

const { t, locale } = useI18n()
const api = useAfrofactcheck()
const userStore = useUserStore()
const { route, filtre, pays, theme, portee, aller, nom, lieu, credit, image } = useEcranFactcheck()
const { lancer, ouvrirFiche } = useContexteFactcheck()

const origine = computed(() => (['membres', 'moi'] as const).find(o => o === route.query.origine) ?? 'africans')
const q = ref('')
const recherche = ref('')
let attente: ReturnType<typeof setTimeout> | undefined
watch(q, (v) => { clearTimeout(attente); attente = setTimeout(() => { recherche.value = v.trim().length >= 2 ? v.trim() : '' }, 300) })
onBeforeUnmount(() => clearTimeout(attente))

const { data: reperes } = await useAsyncData('factcheck-reperes-liste', () => api.reperes(theme.value), { watch: [theme] })
/** Sans autre choix, la liste s'ouvre sur l'Afrique : le compte annoncé est celui de l'échelle allumée. */
const echelle = computed<PorteeFactcheck | null>(() => portee.value ?? (origine.value === 'africans' && !pays.value && !theme.value && !recherche.value ? 'afrique' : null))
const { data, status } = await useAsyncData('factcheck-liste', () => api.sujets({ ...filtre.value, portee: echelle.value, origine: origine.value, q: recherche.value }), { watch: [filtre, origine, recherche] })
const suite = ref<Sujet[]>([])
const page = ref(1)
const erreur = ref('')
watch(data, () => { suite.value = []; page.value = 1; ouvertes.value = {} })
const sujets = computed(() => [...(data.value?.sujets ?? []), ...suite.value])
const reste = computed(() => (data.value?.total ?? 0) - sujets.value.length)
async function plus() {
  try {
    const r = await api.sujets({ ...filtre.value, portee: echelle.value, origine: origine.value, q: recherche.value, page: page.value + 1 })
    page.value++
    const vus = new Set(sujets.value.map(s => s.id))
    suite.value.push(...r.sujets.filter(s => !vus.has(s.id)))
  }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
}

// ── Retourner une photo ──
const ouvertes = ref<Record<string, Verite>>({})
const refus = ref<{ id: string, texte: string } | null>(null)
async function tourner(s: Sujet) {
  refus.value = null
  if (s.origine === 'membre') return ouvrirFiche(s)
  if (ouvertes.value[s.id]) { const { [s.id]: _, ...r } = ouvertes.value; ouvertes.value = r; return }
  try { ouvertes.value = { ...ouvertes.value, [s.id]: await api.reponse(s.id) } }
  catch (e) { refus.value = { id: s.id, texte: messageErreur(e, t('factcheck.commun.erreur')) } }
}
const marque = (s: Sujet) => s.etat !== 'publie' ? t(`factcheck.etat.${s.etat}`)
  : s.vote_ouvert ? t('factcheck.etat.vote')
    : s.origine === 'membre' && s.facon === 'arguments' ? t('factcheck.etat.arguments')
      : s.origine === 'membre' && s.facon !== 'vote' ? t('factcheck.etat.bientot') : t(cleTheme(s.theme))
const JEUX_SUJET: Jeu[] = ['pagne', 'perles', 'vote']
const jouer = (s: Sujet, jeu: Jeu) => aller({ vue: 'jeu', jeu, sujet: s.id })

const choisir = (c: Record<string, string | null>) => aller({ origine: origine.value === 'africans' ? null : origine.value, ...c }, true)
const titre = computed(() => pays.value ? t('factcheck.liste.titre_pays', { lieu: auPays(pays.value, nom(pays.value), locale.value) }) : portee.value === 'afrodescendants' ? t('factcheck.liste.titre_afro') : t('factcheck.liste.titre'))
const banniere = computed(() => pays.value
  ? photoDuPays(pays.value, locale.value)
  : photo(portee.value === 'afrodescendants' ? 'goree' : THEMES_FACTCHECK.find(x => x.cle === theme.value)?.photo ?? 'mara', locale.value))
const puce = (actif: boolean) => ['min-h-12 rounded-lg border px-4 text-[16px] font-bold transition-colors duration-150', actif ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface hover:border-af-chocolat']
const echelles = computed(() => (['afrique', 'continent'] as PorteeFactcheck[]).map(p => ({ p, n: reperes.value?.portees[p] ?? 0, actif: echelle.value === p })))
const idees = computed(() => IDEES_FACTCHECK.filter(i => (!theme.value || i.theme === theme.value) && (!pays.value || i.pays === pays.value)).slice(0, 3))
</script>

<template>
  <div class="mx-auto w-full max-w-[1240px] px-4 pt-3 pb-14">
    <FactcheckRetour />
    <section class="mt-4 grid overflow-hidden rounded-lg border border-af-bordure bg-af-surface md:grid-cols-2">
      <div class="flex flex-col items-start justify-center gap-3 p-5 md:min-h-[320px] md:p-10">
        <img v-if="pays" :src="drapeauFactcheck(pays)" alt="" class="h-14 w-20 rounded border border-af-bordure object-cover">
        <h1 class="text-[34px]/[1.1] text-balance md:text-[50px]/[1.1]">{{ titre }}</h1>
        <p class="text-[18px]">{{ $t('factcheck.liste.compte', { n: data?.total ?? 0 }, data?.total ?? 0) }}</p>
        <FactcheckBouton ton="plein" @click="aller({ vue: 'jeu', jeu: 'pagne' })">{{ $t('factcheck.liste.jouer') }}</FactcheckBouton>
      </div>
      <figure class="relative min-h-[170px] bg-af-sable-fonce">
        <template v-if="banniere"><img :src="banniere.src" :alt="banniere.alt" class="absolute inset-0 size-full object-cover"><figcaption class="absolute end-2.5 bottom-2.5 rounded-lg bg-af-surface px-2.5 py-0.5 text-[13px]">{{ credit(banniere) }}</figcaption></template>
        <img v-else :src="dessin('i-logo')" alt="" class="absolute inset-0 m-auto size-32">
      </figure>
    </section>

    <div class="-mx-4 mt-5 flex gap-2 overflow-x-auto px-4 pb-1 lg:mx-0 lg:grid lg:grid-cols-7 lg:overflow-visible lg:px-0" role="group" :aria-label="$t('factcheck.carte.theme')">
      <FactcheckTheme :theme="null" :actif="!theme && portee !== 'afrodescendants'" @choisir="choisir({ theme: null, portee: portee === 'afrodescendants' ? null : portee })" />
      <FactcheckTheme v-for="x in THEMES_FACTCHECK" :key="x.cle" :theme="x.cle" :actif="theme === x.cle" @choisir="choisir({ theme: x.cle })" />
      <FactcheckTheme :theme="null" afro :actif="portee === 'afrodescendants'" @choisir="choisir({ theme: null, pays: null, portee: 'afrodescendants' })" />
    </div>

    <div v-if="!pays && portee !== 'afrodescendants' && origine === 'africans'" class="mt-4 grid gap-2.5 sm:grid-cols-2" role="group" :aria-label="$t('factcheck.liste.echelle')">
      <button v-for="e in echelles" :key="e.p" type="button" :aria-pressed="e.actif" class="rounded-lg border px-4 py-2.5 text-start transition-colors duration-150" :class="e.actif ? 'border-af-chocolat bg-af-sable-fonce' : 'border-af-bordure bg-af-surface hover:border-af-chocolat'" @click="choisir({ portee: e.p })">
        <strong class="block text-[17px]">{{ $t(`factcheck.liste.${e.p}`) }}</strong><span class="text-[15px]">{{ $t(`factcheck.liste.${e.p}_compte`, { n: e.n }, e.n) }}</span>
      </button>
    </div>

    <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap gap-2" role="group" :aria-label="$t('factcheck.liste.origine')">
        <button type="button" :aria-pressed="origine === 'africans'" :class="puce(origine === 'africans')" @click="choisir({ origine: null })">{{ $t('factcheck.liste.africans') }}</button>
        <button type="button" :aria-pressed="origine === 'membres'" :class="puce(origine === 'membres')" @click="choisir({ origine: 'membres' })">{{ $t('factcheck.liste.membres') }}</button>
        <button v-if="userStore.isAuthenticated" type="button" :aria-pressed="origine === 'moi'" :class="puce(origine === 'moi')" @click="choisir({ origine: 'moi' })">{{ $t('factcheck.liste.moi') }}</button>
      </div>
      <input v-model="q" type="search" class="min-h-13 w-full rounded-lg border-2 border-af-chocolat/40 bg-af-surface px-4 text-[17px] placeholder:text-af-atone focus-visible:border-af-chocolat md:w-[340px]" :aria-label="$t('factcheck.liste.chercher_nom')" :placeholder="$t('factcheck.liste.chercher')">
      <button v-if="pays" type="button" :class="puce(false)" @click="choisir({ pays: null })">{{ lieu }} <font-awesome-icon icon="fa-solid fa-xmark" class="ms-1.5" /><span class="sr-only">{{ $t('factcheck.liste.retirer') }}</span></button>
    </div>
    <p class="mt-3 text-[17px] text-af-atone">{{ $t(origine === 'africans' ? 'factcheck.liste.aide' : 'factcheck.liste.aide_membres') }}</p>
    <p v-if="erreur" class="mt-2 font-semibold text-af-faux" role="alert">{{ erreur }}</p>

    <div v-if="status === 'pending' && !sujets.length" class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4"><div v-for="n in 4" :key="n" class="h-[340px] animate-pulse rounded-lg bg-af-bordure" /></div>
    <div v-else-if="!sujets.length" class="mt-4 rounded-lg border border-af-bordure bg-af-surface p-7 text-center">
      <FilAnimal nom="bizarre" :taille="96" class="mx-auto" />
      <p class="mt-2 text-[18px]"><strong>{{ $t('factcheck.liste.vide') }}</strong> {{ $t('factcheck.liste.vide_aide') }}</p>
      <FactcheckBouton ton="plein" class="mt-4" @click="lancer({ phrase: q.trim(), theme: theme ?? undefined, pays, afro: portee === 'afrodescendants' })">{{ $t('factcheck.liste.lancer') }}</FactcheckBouton>
    </div>
    <div v-else class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4" :class="status === 'pending' ? 'opacity-60' : ''">
      <article v-for="s in sujets" :key="s.id" class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
        <button type="button" class="flex flex-1 flex-col text-start focus-visible:outline-3 focus-visible:-outline-offset-3 focus-visible:outline-af-encre" :aria-expanded="s.origine === 'africans' ? !!ouvertes[s.id] : undefined" @click="tourner(s)">
          <span class="relative block h-[170px] w-full">
            <img :src="image(s, ouvertes[s.id]).src" :alt="image(s, ouvertes[s.id]).alt" class="size-full object-cover" loading="lazy">
            <span class="absolute start-2.5 top-2.5 rounded-lg bg-af-surface px-2.5 py-0.5 text-[14px] font-bold">{{ marque(s) }}</span>
            <FactcheckTampon v-if="ouvertes[s.id]" :verdict="ouvertes[s.id]!.verdict" class="absolute end-3 bottom-3" />
          </span>
          <span class="flex flex-1 flex-col gap-1.5 px-3.5 pt-3 pb-2">
            <span class="font-(family-name:--font-af-titre) text-[19px]/[1.25]"><bdi>{{ s.phrase }}</bdi></span>
            <span v-if="ouvertes[s.id]" class="text-[16px]/[1.4]" aria-live="polite"><bdi>{{ ouvertes[s.id]!.reponse }}</bdi></span>
            <span v-else class="mt-auto text-[15px] font-bold text-af-chocolat">{{ $t(s.origine === 'africans' ? 'factcheck.liste.voir' : s.vote_ouvert ? 'factcheck.fiche.voter' : s.etat === 'corriger' ? 'factcheck.lancer.corriger' : 'factcheck.liste.argument') }}</span>
            <span v-if="refus?.id === s.id" class="text-[15px] font-semibold text-af-faux" role="alert">{{ refus.texte }}</span>
            <span class="text-[12px]/[1.3] text-af-atone">{{ image(s, ouvertes[s.id]).credit }}</span>
          </span>
        </button>
        <div v-if="s.origine === 'africans'" class="flex items-center gap-1.5 border-t border-af-bordure px-2.5 py-1.5" role="group" :aria-label="$t('factcheck.liste.jouer_avec')">
          <FactcheckBouton v-if="ouvertes[s.id]" class="flex-1" @click="ouvrirFiche(s, ouvertes[s.id])">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
          <template v-else>
            <button v-for="j in JEUX_SUJET" :key="j" type="button" :title="$t(`factcheck.jeux.${j}.nom`)" :aria-label="$t(`factcheck.jeux.${j}.nom`)" class="grid min-h-11 flex-1 place-items-center rounded-lg transition-colors duration-150 hover:bg-af-fond" @click="jouer(s, j)"><img :src="iconeJeu(j)" alt="" class="size-8"></button>
          </template>
        </div>
      </article>
    </div>
    <FactcheckBouton v-if="reste > 0" class="mx-auto mt-6 flex" @click="plus">{{ $t('factcheck.liste.plus', { n: Math.min(24, reste) }) }}</FactcheckBouton>

    <section v-if="idees.length && locale === 'fr'" class="mt-10">
      <h2 class="text-[27px]/[1.2]">{{ $t('factcheck.liste.idees') }}</h2>
      <p class="text-[16px] text-af-atone">{{ $t('factcheck.liste.idees_aide') }}</p>
      <div class="mt-3 grid gap-3 md:grid-cols-3">
        <button v-for="i in idees" :key="i.phrase" type="button" class="flex items-center gap-3.5 rounded-lg border border-af-bordure bg-af-surface p-4 text-start transition-colors duration-150 hover:border-af-chocolat" @click="lancer(i)">
          <img :src="iconeJeu(i.facon)" alt="" class="size-10 shrink-0"><span class="font-(family-name:--font-af-titre) text-[18px]/[1.25]">« <bdi>{{ i.phrase }}</bdi> »</span>
        </button>
      </div>
    </section>
  </div>
</template>
