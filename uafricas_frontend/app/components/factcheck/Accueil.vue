<script setup lang="ts">
/**
 * L'accueil d'Afrofactcheck (maquette v1) : « Je joue » et « Je lance mon
 * sujet » côte à côte, les choix par sujet et par jeu, puis les rangées que le
 * serveur recompose à chaque visite.
 */
import type { Choix, Correction, DuelOuvert, PartieFactcheck, Rangee, Sujet } from '~/composables/useAfrofactcheck'

const { t, locale } = useI18n()
const api = useAfrofactcheck()
const { aller, nom, image, credit } = useEcranFactcheck()
const { ouvrirFiche, lancer, exigerCompte } = useContexteFactcheck()
const commencee = usePartieCommencee()

const { data, refresh, status, error } = await useAsyncData('factcheck-accueil', async () => {
  const [accueil, reperes] = await Promise.all([api.accueil(), api.reperes()])
  return { accueil, reperes }
})
const reperes = computed(() => data.value?.reperes)

// ── Je joue : la première réponse compte, la suite se joue sur la page du jeu ──
const premier = ref<Sujet | null>(data.value?.accueil.premier ?? null)
watch(data, (d) => { if (!correction.value) premier.value = d?.accueil.premier ?? null })
const partie = shallowRef<PartieFactcheck | null>(null)
const correction = shallowRef<Correction | null>(null)
const envoi = ref(false)
const erreur = ref('')
const vue1 = computed(() => premier.value ? image(premier.value, correction.value?.verite) : null)

async function repondre(choix: Choix) {
  if (!premier.value || envoi.value || correction.value) return
  envoi.value = true
  erreur.value = ''
  try {
    partie.value ??= await api.creerPartie('pagne', {}, premier.value.id)
    if (!partie.value) throw new Error('vide')
    correction.value = await api.repondre(partie.value.id, premier.value.id, { choix })
  }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
function continuer() {
  if (partie.value) commencee.value = { partie: partie.value, note: correction.value?.juste ?? null }
  aller({ vue: 'jeu', jeu: 'pagne' })
}

// ── Rangées ──
const JEUX_CARTES: Jeu[] = ['pagne', 'perles', 'vote']
const jeuDe = (r: number, c: number): Jeu => JEUX_CARTES[(r + c) % JEUX_CARTES.length]!
const titreRangee = (r: Rangee) => ({
  continent: t('factcheck.lieu.afrique'),
  diaspora: t('factcheck.lieu.afro'),
  pays: r.genre === 'pays' && r.cle ? nom(r.cle) : '',
  theme: t(cleTheme(r.cle)),
}[r.genre])
const voirRangee = (r: Rangee) => aller({
  vue: 'liste',
  portee: r.genre === 'diaspora' ? 'afrodescendants' : r.genre === 'continent' ? 'afrique' : null,
  pays: r.genre === 'pays' ? r.cle : null,
  theme: r.genre === 'theme' ? r.cle : null,
})
const nombreRangee = (r: Rangee) => {
  const m = reperes.value
  if (!m) return 0
  return r.genre === 'diaspora' ? m.portees.afrodescendants : r.genre === 'continent' ? m.portees.afrique : r.genre === 'pays' ? m.pays[r.cle ?? ''] ?? 0 : m.themes[r.cle ?? ''] ?? 0
}
const toutVoir = ref(false)
const rangees = computed(() => (data.value?.accueil.rangees ?? []).slice(0, toutVoir.value ? undefined : 4))
async function melanger() {
  toutVoir.value = false
  await refresh()
}

async function accepter(d: DuelOuvert) {
  if (d.a_moi) return aller({ vue: 'duel', duel: d.id })
  if (!exigerCompte()) return
  try {
    const duel = await api.geste(d.id, 'accepter')
    aller({ vue: 'duel', duel: duel.id })
  }
  catch (e) {
    erreur.value = messageErreur(e, t('factcheck.commun.erreur'))
    refresh()
  }
}
const phrase = ref('')
const tuiles = computed(() => [
  { cle: 'afrique', photo: 'mara', nombre: reperes.value?.portees.afrique, faire: () => aller({ vue: 'liste', portee: 'afrique', pays: null, theme: null }) },
  { cle: 'afro', photo: 'goree', nombre: reperes.value?.portees.afrodescendants, faire: () => aller({ vue: 'liste', portee: 'afrodescendants', pays: null, theme: null }) },
  { cle: 'carte', photo: null, nombre: undefined, faire: () => aller({ vue: 'pays' }) },
])
</script>

<template>
  <div class="mx-auto w-full max-w-[1240px] px-4 pt-4 pb-14">
    <h1 class="flex flex-wrap items-baseline gap-x-4 text-[30px]/[1.15] text-af-encre md:text-[42px]/[1.15]">
      <span>{{ $t('factcheck.accueil.titre') }} <span class="text-af-chocolat underline decoration-af-or decoration-4 underline-offset-4">{{ $t('factcheck.accueil.titre_idees') }}</span></span>
      <span class="text-[20px]/[1.3] text-af-vert md:text-[26px]/[1.3]">{{ $t('factcheck.accueil.titre_lieu') }}</span>
    </h1>
    <p v-if="error" class="mt-4 rounded-lg border border-af-faux bg-af-surface p-4 text-af-encre" role="alert">
      {{ $t('factcheck.commun.erreur') }}
      <button type="button" class="ms-2 min-h-11 font-bold text-af-chocolat underline" @click="refresh()">{{ $t('factcheck.commun.reessayer') }}</button>
    </p>

    <!-- Je joue, ou je lance -->
    <section class="mt-3 grid items-stretch gap-4 lg:grid-cols-[minmax(0,2.15fr)_auto_minmax(0,1fr)]">
      <article v-if="premier && vue1" class="overflow-hidden rounded-lg border-2 border-af-chocolat bg-af-surface" :aria-label="$t('factcheck.accueil.je_joue')">
        <div class="flex flex-wrap items-center gap-x-3 bg-af-chocolat px-4 py-2 text-af-surface">
          <span class="grid size-9 place-items-center rounded-full bg-af-surface text-af-chocolat"><font-awesome-icon icon="fa-solid fa-play" class="rtl:-scale-x-100" /></span>
          <h2 class="text-[24px]/[1.2]">{{ $t('factcheck.accueil.je_joue') }}</h2>
          <p class="text-[16px]">{{ $t('factcheck.accueil.je_joue_aide') }}</p>
        </div>
        <div class="grid md:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]">
          <div class="relative h-[190px] md:h-[262px]">
            <img :src="vue1.src" :alt="vue1.alt" class="size-full object-cover">
            <span class="absolute start-3 top-3 rounded-lg bg-af-surface px-3 py-0.5 text-[15px] font-bold">{{ $t('factcheck.jeu.question', { n: 1, total: 10 }) }}</span>
            <FactcheckTampon v-if="correction?.verite" :verdict="correction.verite.verdict" class="absolute end-4 bottom-4" />
          </div>
          <div class="flex flex-col justify-center gap-3 p-4 md:p-5">
            <h3 class="text-[22px]/[1.2] md:text-[27px]/[1.2]"><bdi>{{ premier.phrase }}</bdi></h3>
            <FactcheckVraiFaux v-if="!correction" :bloque="envoi" @choisir="repondre" />
            <div v-else aria-live="polite">
              <p class="text-[17px]/[1.45]"><strong>{{ $t(`factcheck.jeu.${correction.juste === null ? 'nuance' : correction.juste ? 'bien_vu' : 'eh_non'}`) }}</strong> <bdi>{{ correction.verite?.reponse }}</bdi></p>
              <div class="mt-3 flex flex-wrap gap-2">
                <FactcheckBouton ton="plein" @click="continuer">{{ $t('factcheck.commun.continuer') }}</FactcheckBouton>
                <FactcheckBouton @click="ouvrirFiche(premier, correction.verite)">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
              </div>
            </div>
            <p v-if="erreur" class="text-[15px] font-semibold text-af-faux" role="alert">{{ erreur }}</p>
            <p class="text-[13px]/[1.35] text-af-atone">{{ credit(vue1) }}</p>
          </div>
        </div>
      </article>
      <div v-else class="grid min-h-[260px] place-items-center rounded-lg border border-af-bordure bg-af-surface p-6 text-center text-af-atone">
        <span v-if="status === 'pending'" class="h-6 w-2/3 animate-pulse rounded bg-af-bordure" />
        <span v-else>{{ $t('factcheck.accueil.aucun_jeu') }}</span>
      </div>

      <span class="self-center text-center font-(family-name:--font-af-titre) text-[22px] text-af-atone" aria-hidden="true">{{ $t('factcheck.commun.ou') }}</span>

      <form class="appel flex flex-col items-center justify-center gap-3 rounded-lg border-3 border-af-orange bg-af-or p-5 text-center" @submit.prevent="lancer({ phrase })">
        <span class="hidden size-16 place-items-center rounded-full bg-af-surface text-[28px] text-af-chocolat md:grid"><font-awesome-icon icon="fa-solid fa-bullhorn" /></span>
        <h2 class="text-[26px]/[1.15]">{{ $t('factcheck.accueil.je_lance') }}</h2>
        <label for="fc-idee" class="text-[17px]">{{ $t('factcheck.accueil.je_lance_aide') }}</label>
        <span class="flex w-full items-center rounded-lg border-2 border-af-chocolat bg-af-surface focus-within:outline-3 focus-within:outline-offset-2 focus-within:outline-af-encre">
          <input id="fc-idee" v-model="phrase" maxlength="200" autocomplete="off" class="min-h-12 min-w-0 flex-1 bg-transparent px-4 text-[17px] outline-none placeholder:text-af-atone" :placeholder="$t('factcheck.accueil.ecrivez')">
          <button type="submit" class="grid min-h-12 w-12 place-items-center text-af-chocolat" :aria-label="$t('factcheck.nav.lancer')"><font-awesome-icon icon="fa-solid fa-arrow-right" class="rtl:-scale-x-100" /></button>
        </span>
      </form>
    </section>

    <!-- Par le sujet -->
    <section class="mt-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h2 class="text-[25px]/[1.2] md:text-[29px]/[1.2]">{{ $t('factcheck.accueil.votre_sujet') }}</h2>
        <button type="button" class="flex min-h-14 items-center gap-3 rounded-lg border border-af-bordure bg-af-surface px-3 text-start transition-colors duration-150 hover:border-af-chocolat" @click="aller({ vue: 'duel' })">
          <span class="flex items-center" aria-hidden="true"><FilAnimal nom="fierte" :taille="40" /><FilAnimal nom="bravo" :taille="40" /></span>
          <span><span class="block font-(family-name:--font-af-titre) text-[20px]/[1.2]">{{ $t('factcheck.accueil.duel') }}</span><span class="text-[15px] text-af-atone">{{ $t('factcheck.accueil.duel_aide') }}</span></span>
          <font-awesome-icon icon="fa-solid fa-arrow-right" class="text-af-chocolat rtl:-scale-x-100" />
        </button>
      </div>
      <div class="mt-3 grid grid-cols-3 gap-2 md:gap-4">
        <button v-for="v in tuiles" :key="v.cle" type="button" class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface text-start transition-colors duration-150 hover:border-af-chocolat md:min-h-20 md:flex-row" @click="v.faire">
          <span class="relative h-16 w-full shrink-0 md:h-auto md:w-[118px]">
            <img v-if="v.photo" :src="photo(v.photo, locale).src" alt="" class="absolute inset-0 size-full object-cover">
            <span v-else class="absolute inset-0 grid place-items-center bg-af-or"><img :src="dessin('i-logo')" alt="" class="size-12"></span>
          </span>
          <span class="min-w-0 px-1.5 py-2 md:self-center md:px-3.5">
            <span class="block font-(family-name:--font-af-titre) text-[14px]/[1.2] sm:text-[17px]/[1.2] md:text-[21px]/[1.2] xl:text-[23px]/[1.2]">{{ $t(`factcheck.accueil.tuile.${v.cle}`).replace('odescend', 'o\u00ADdescend') }}</span>
            <span class="text-[14px] text-af-atone md:text-[16px]">{{ v.nombre === undefined ? $t('factcheck.accueil.sur_carte') : $t('factcheck.commun.sujets', { n: v.nombre }, v.nombre) }}</span>
          </span>
        </button>
      </div>
    </section>

    <!-- Par le jeu -->
    <section class="mt-5">
      <h2 class="text-[25px]/[1.2] md:text-[29px]/[1.2]">{{ $t('factcheck.accueil.votre_jeu') }}</h2>
      <div class="mt-3 grid grid-cols-4 gap-2 md:gap-4">
        <button v-for="j in JEUX" :key="j" type="button" class="flex flex-col items-center gap-2 rounded-lg border border-af-bordure bg-af-surface p-2 text-center transition-colors duration-150 hover:border-af-chocolat md:min-h-[86px] md:flex-row md:gap-4 md:px-4 md:text-start" @click="aller({ vue: 'jeu', jeu: j, pays: null, theme: null, portee: null })">
          <img :src="iconeJeu(j)" alt="" class="size-10 shrink-0 md:size-12">
          <span><span class="block font-(family-name:--font-af-titre) text-[15px]/[1.2] md:text-[21px]/[1.2]">{{ $t(`factcheck.jeux.${j}.nom`) }}</span><span class="hidden text-[15px]/[1.35] text-af-atone md:block">{{ $t(`factcheck.jeux.${j}.texte`) }}</span></span>
        </button>
      </div>
    </section>

    <!-- À jouer aujourd'hui -->
    <section class="mt-8 border-t border-af-bordure pt-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-[29px]/[1.2] md:text-[36px]/[1.2]">{{ $t('factcheck.accueil.aujourdhui') }}</h2>
          <p class="text-[16px] text-af-atone">{{ $t('factcheck.accueil.aujourdhui_aide') }}</p>
        </div>
        <FactcheckBouton icone="fa-solid fa-shuffle" :disabled="status === 'pending'" @click="melanger">{{ $t('factcheck.accueil.melanger') }}</FactcheckBouton>
      </div>

      <div class="mt-5">
        <div class="flex flex-wrap items-end justify-between gap-2">
          <div><p class="text-[14px] font-bold text-af-chocolat">{{ $t('factcheck.duel.ouverts') }}</p><h3 class="text-[23px]/[1.2]">{{ $t('factcheck.duel.qui_releve') }}</h3></div>
          <button type="button" class="min-h-11 font-bold text-af-chocolat hover:underline" @click="aller({ vue: 'duel' })">{{ $t('factcheck.duel.lancer_ouvert') }}</button>
        </div>
        <div v-if="data?.accueil.duels.length" class="mt-2 grid gap-3 md:grid-cols-3">
          <FactcheckDuelOuvert v-for="d in data.accueil.duels.slice(0, 3)" :key="d.id" :duel="d" long @accepter="accepter(d)" />
        </div>
        <p v-else class="mt-2 text-[16px] text-af-atone">{{ $t('factcheck.duel.aucun_ouvert') }}</p>
      </div>

      <div v-for="(r, i) in rangees" :key="`${r.genre}-${r.cle}`" class="mt-7">
        <div class="flex items-end justify-between gap-3">
          <div class="flex items-center gap-3">
            <FactcheckDrapeau v-if="r.genre === 'pays' && r.cle" :iso="r.cle" />
            <div><p class="text-[14px] font-bold text-af-chocolat">{{ $t(`factcheck.accueil.genre.${r.genre}`) }}</p><h3 class="text-[23px]/[1.2]">{{ titreRangee(r) }}</h3></div>
          </div>
          <button type="button" class="min-h-11 shrink-0 font-bold text-af-chocolat hover:underline" @click="voirRangee(r)">{{ $t('factcheck.accueil.voir_sujets', { n: nombreRangee(r) }, nombreRangee(r)) }}</button>
        </div>
        <div class="-mx-4 mt-2 flex snap-x gap-4 overflow-x-auto px-4 pb-2 lg:mx-0 lg:grid lg:grid-cols-4 lg:overflow-visible lg:px-0">
          <FactcheckCarteJeu v-for="(s, c) in r.sujets" :key="s.id" :sujet="s" :jeu="jeuDe(i, c)" class="w-[250px] shrink-0 snap-start lg:w-auto" />
        </div>
      </div>
      <div class="mt-7 text-center"><FactcheckBouton v-if="!toutVoir && (data?.accueil.rangees.length ?? 0) > 4" ton="plein" @click="toutVoir = true">{{ $t('factcheck.accueil.autres_jeux') }}</FactcheckBouton></div>
    </section>
  </div>
</template>

<style scoped>
/* La boîte ocre appelle doucement : seul son liseré change de ton. */
@media (prefers-reduced-motion: no-preference) {
  .appel { animation: appel 2.4s ease-in-out infinite; }
  .appel:hover, .appel:focus-within { animation: none; }
}
@keyframes appel { 50% { border-color: var(--color-af-chocolat); } }
</style>
