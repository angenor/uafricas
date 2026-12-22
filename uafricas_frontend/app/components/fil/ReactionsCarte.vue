<template>
  <!-- Les réactions d'une carte du fil (note, partie 7). Le composant rend
       trois morceaux, posés dans une barre en `flex-wrap` : le résumé passe
       en tête (`order-first`), la ronde en fin (`order-last`), sur toute la
       largeur. La carte coupe ce qui dépasse : la ronde s'ouvre donc dans
       la carte, pas par-dessus. -->
  <p v-if="resume.total" class="order-first flex basis-full items-center gap-2 text-[13px]/[1.4] text-af-atone">
    <span class="flex" aria-hidden="true">
      <FilAnimal v-for="a in resume.tetes" :key="a" :nom="a" :taille="24" class="-me-1" />
    </span>
    <span class="tabular-nums">{{ t('accueil.animaux.nombre', { nb: resume.total }, resume.total) }}</span>
    <span class="sr-only">: {{ resume.tetes.map(nomAnimal).join(', ') }}</span>
  </p>

  <div role="group" :aria-label="t('accueil.animaux.reagir')" class="-ms-2 flex items-center">
    <button
      v-for="a in rapides"
      :key="a"
      type="button"
      class="grid h-[46px] w-10 place-items-center rounded transition-colors duration-150 hover:bg-af-fond focus-visible:outline-2 focus-visible:outline-af-chocolat"
      :class="resume.mien === a && 'bg-af-fond'"
      :aria-pressed="resume.mien === a"
      :aria-label="nomAnimal(a)"
      :title="nomAnimal(a)"
      @click="choisir(a)"
    >
      <FilAnimal :nom="a" :taille="32" :class="saute === a && 'reaction-saute'" />
    </button>
    <button
      ref="boutonPlus"
      type="button"
      class="grid h-[46px] w-10 place-items-center rounded text-af-atone transition-colors duration-150 hover:bg-af-fond hover:text-af-chocolat focus-visible:outline-2 focus-visible:outline-af-chocolat"
      :aria-expanded="ouvert"
      :aria-controls="idRonde"
      :aria-label="t('accueil.animaux.tous')"
      :title="t('accueil.animaux.tous')"
      @click="ouvert ? fermer() : ouvrir()"
      @keydown.esc="fermer"
    >
      <font-awesome-icon icon="fa-solid fa-plus" class="size-4" aria-hidden="true" />
    </button>
    <span v-if="resume.mien" class="ms-1 text-[14px] font-semibold whitespace-nowrap text-af-chocolat">{{ nomAnimal(resume.mien) }}</span>
  </div>

  <div
    v-if="ouvert"
    :id="idRonde"
    ref="panneauRonde"
    role="group"
    :aria-label="t('accueil.animaux.ronde')"
    class="order-last basis-full rounded-lg border border-af-bordure bg-af-fond p-3"
    @keydown.esc.stop="fermer"
  >
    <div class="grid gap-1" :class="contexte.sobre ? 'grid-cols-3' : 'grid-cols-4 sm:grid-cols-5'">
      <button
        v-for="a in ronde"
        :key="a"
        type="button"
        class="relative grid justify-items-center gap-1 rounded px-1 py-1.5 text-center text-[13px]/[1.2] font-semibold text-af-encre transition-colors duration-150 hover:bg-af-surface focus-visible:outline-2 focus-visible:outline-af-chocolat"
        :class="resume.mien === a && 'bg-af-surface outline-1 outline-af-chocolat'"
        :aria-pressed="resume.mien === a"
        @click="choisir(a, true)"
      >
        <FilAnimal :nom="a" :taille="48" />
        {{ nomAnimal(a) }}
        <template v-if="ANIMAUX_NOUVEAUX.includes(a)">
          <span class="absolute top-1 end-[calc(50%-28px)] size-2 rounded-full bg-af-orange" aria-hidden="true" />
          <span class="sr-only">({{ t('accueil.animaux.nouveau') }})</span>
        </template>
      </button>
    </div>
    <p class="mt-2 flex flex-wrap items-center justify-between gap-2 border-t border-af-bordure pt-2 text-[13px]/[1.4] text-af-atone">
      <span class="flex items-center gap-1.5">
        <span class="size-2 rounded-full bg-af-orange" aria-hidden="true" />
        {{ t('accueil.animaux.nouveaux') }}
      </span>
      <button type="button" class="font-semibold text-af-chocolat hover:underline" @click="proposer">
        {{ t('accueil.animaux.proposer.ouvrir') }}
      </button>
    </p>
  </div>

  <!-- Ce que le lecteur d'écran annonce après un geste. -->
  <span class="sr-only" aria-live="polite">{{ annonce }}</span>
  <p v-if="erreur" class="order-last basis-full text-[13px] text-af-faux" role="alert">{{ erreur }}</p>

  <FilProposerAnimal v-model="propositionOuverte" />
</template>

<script setup lang="ts">
import {
  ANIMAUX_NOUVEAUX, CLE_REACTIONS_FIL, animauxRapides, rondeDe,
  type Animal, type ResumeReactions,
} from '~/utils/reactionsFil'

const contexte = inject(CLE_REACTIONS_FIL)!

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const { poser, retirer } = useReactions()

const resume = contexte.resume
const ronde = computed(() => rondeDe(contexte.sobre))
const rapides = computed(() => animauxRapides(ronde.value, resume.value.mien))

const nomAnimal = (a: Animal) => t(`accueil.animaux.noms.${a}`)

const idRonde = useId()
const ouvert = ref(false)
const boutonPlus = ref<HTMLButtonElement | null>(null)
const panneauRonde = ref<HTMLElement | null>(null)
const propositionOuverte = ref(false)
const annonce = ref('')
const erreur = ref('')
const saute = ref<Animal | null>(null)
let enVol = false

async function ouvrir() {
  ouvert.value = true
  await nextTick()
  // Le focus va sur l'animal déjà choisi, sinon sur le premier.
  const boutons = panneauRonde.value?.querySelectorAll<HTMLButtonElement>('button[aria-pressed]')
  const choisi = [...(boutons ?? [])].find(b => b.getAttribute('aria-pressed') === 'true')
  ;(choisi ?? boutons?.[0])?.focus()
}

function fermer() {
  if (!ouvert.value) return
  ouvert.value = false
  boutonPlus.value?.focus()
}

function proposer() {
  if (!userStore.isAuthenticated) return allerSeConnecter()
  propositionOuverte.value = true
}

function allerSeConnecter() {
  navigateTo({ path: '/login', query: { redirect: route.fullPath } })
}

/** Toucher le même animal le retire ; un autre le remplace. */
async function choisir(animal: Animal, depuisLaRonde = false) {
  if (!userStore.isAuthenticated) return allerSeConnecter()
  if (enVol) return
  enVol = true
  erreur.value = ''
  const avant: ResumeReactions = { ...resume.value, tetes: [...resume.value.tetes] }
  const retrait = avant.mien === animal
  // Affichage immédiat, corrigé par la réponse du serveur.
  resume.value = provisoire(avant, retrait ? null : animal)
  if (!retrait) sauter(animal)
  if (depuisLaRonde) fermer()
  try {
    resume.value = retrait ? await retirer(contexte.cible) : await poser(contexte.cible, animal)
    annonce.value = retrait
      ? t('accueil.animaux.retiree')
      : t('accueil.animaux.choisie', { animal: nomAnimal(animal) })
  }
  catch {
    resume.value = avant
    erreur.value = t('accueil.animaux.erreur')
  }
  finally {
    enVol = false
  }
}

/** Le résumé tel qu'il sera, à l'œil, avant la réponse : « J'aime pas » ne compte pas. */
function provisoire(avant: ResumeReactions, mien: Animal | null): ResumeReactions {
  const compte = (a: Animal | null) => (a && a !== 'pasaime' ? 1 : 0)
  const total = Math.max(0, avant.total - compte(avant.mien) + compte(mien))
  const tetes = mien && mien !== 'pasaime' && !avant.tetes.includes(mien) && avant.tetes.length < 3
    ? [...avant.tetes, mien]
    : avant.tetes
  return { total, tetes, mien }
}

/** L'animal choisi saute un instant (rien si le mouvement est réduit, voir le style). */
function sauter(animal: Animal) {
  saute.value = null
  requestAnimationFrame(() => {
    saute.value = animal
    setTimeout(() => { if (saute.value === animal) saute.value = null }, 1000)
  })
}
</script>

<style scoped>
@media (prefers-reduced-motion: no-preference) {
  .reaction-saute {
    animation: reaction-saut 1s ease-out;
  }
}

@keyframes reaction-saut {
  0%, 100% { transform: translateY(0); }
  20% { transform: translateY(-10px); }
  40% { transform: translateY(0); }
  55% { transform: translateY(-4px); }
  70% { transform: translateY(0); }
}
</style>
