<template>
  <!-- Menu public (maquette du fil v2, annexe § 1.3) : Fil d'actualité, Agir
       (la page), S'engager (la fenêtre), Se divertir et Réseauter (nouvel
       onglet, décision n° 10). Sous 1024 px il se réduit à une barre d'icônes
       et s'ouvre PAR-DESSUS la page : le contenu ne bouge pas. -->
  <nav :aria-label="t('coquille.nav.aria_principale')">
    <!-- ── Barre d'icônes (téléphone et tablette) ── -->
    <div class="flex flex-col items-center gap-1 lg:hidden">
      <button
        type="button"
        class="mb-1 grid size-9 place-items-center rounded-full border border-af-bordure bg-af-surface text-af-atone hover:text-af-chocolat"
        :aria-label="t('menu.nav.rouvrir_aria')"
        :aria-expanded="tiroirOuvert"
        aria-controls="menu-colonne"
        @click="ouvrirTiroir"
      >
        <AfricansIconeMenu nom="layout-sidebar-left-expand" class="size-[18px] rtl:-scale-x-100" />
      </button>

      <NuxtLink to="/" :class="classeIcone(choisi === 'fil')" :aria-label="t('coquille.nav.fil')">
        <AfricansIconeMenu nom="home" class="size-5" />
      </NuxtLink>
      <NuxtLink to="/agir" :class="classeIcone(choisi === 'agir')" :aria-label="t('menu.nav.agir')">
        <AfricansIconeMenu nom="hand-finger" class="size-5" />
      </NuxtLink>
      <button type="button" :class="classeIcone(choisi === 'engager')" :aria-label="t('menu.nav.engager')" aria-haspopup="dialog" @click="ouvrirEngager">
        <AfricansIconeMenu nom="heart" class="size-5" />
      </button>
      <a
        v-for="e in ENTREES"
        :key="e.id"
        :href="e.vers"
        target="_blank"
        rel="noopener"
        :class="classeIcone(choisi === e.id)"
        :aria-label="`${t(e.cle)} (${t('menu.nav.nouvel_onglet')})`"
      >
        <AfricansIconeMenu :nom="e.icone" class="size-5" />
      </a>
    </div>

    <Transition name="af-voile">
      <div v-if="tiroirOuvert" class="fixed inset-0 bg-af-encre/40 lg:hidden" aria-hidden="true" @click="fermerTiroir(true)" />
    </Transition>

    <!-- ── Le menu : colonne sur ordinateur, tiroir en dessous. `invisible` le
         sort aussi de la tabulation quand il est fermé. ── -->
    <div
      id="menu-colonne"
      ref="colonneRef"
      tabindex="-1"
      class="outline-none max-lg:fixed max-lg:start-0 max-lg:bottom-0 max-lg:w-[300px] max-lg:max-w-[85vw] max-lg:overflow-y-auto max-lg:border-e max-lg:border-af-bordure max-lg:bg-af-fond max-lg:p-3 max-lg:shadow-md max-lg:transition-[transform,visibility] max-lg:duration-200 max-lg:ease-out motion-reduce:transition-none"
      :class="!tiroirOuvert && 'max-lg:invisible max-lg:-translate-x-full max-lg:rtl:translate-x-full'"
      style="top: var(--spacing-af-barre)"
    >
      <div class="mb-1 flex justify-end lg:hidden">
        <button
          type="button"
          class="flex items-center gap-1.5 rounded-full border border-af-bordure bg-af-surface px-3 py-1.5 text-[12px]/[1.3] text-af-atone hover:text-af-chocolat"
          :aria-label="t('menu.nav.ranger_aria')"
          @click="fermerTiroir(true)"
        >
          <AfricansIconeMenu nom="layout-sidebar-left-collapse" class="size-3.5 rtl:-scale-x-100" />
          {{ t('menu.nav.ranger') }}
        </button>
      </div>

      <!-- Cinq entrées de 54 px, icône sur un disque de 44 px (sable, trait
           brun). Seule l'entrée choisie est pleine ; le survol et le clavier
           passent le disque au brun. -->
      <ul class="grid gap-0.5">
        <li>
          <NuxtLink to="/" :class="classeLigne(choisi === 'fil')" :aria-current="actif === 'fil' ? 'page' : undefined">
            <span :class="classePastille(choisi === 'fil')"><AfricansIconeMenu nom="home" class="size-6" /></span>
            <span class="min-w-0">{{ t('coquille.nav.fil') }}</span>
          </NuxtLink>
        </li>
        <li>
          <NuxtLink to="/agir" :class="classeLigne(choisi === 'agir')" :aria-current="actif === 'agir' ? 'page' : undefined">
            <span :class="classePastille(choisi === 'agir')"><AfricansIconeMenu nom="hand-finger" class="size-6" /></span>
            <span class="min-w-0">{{ t('menu.nav.agir') }}</span>
          </NuxtLink>
        </li>
        <li>
          <button type="button" class="text-start" :class="classeLigne(choisi === 'engager')" aria-haspopup="dialog" @click="ouvrirEngager">
            <span :class="classePastille(choisi === 'engager')"><AfricansIconeMenu nom="heart" class="size-6" /></span>
            <span class="min-w-0">{{ t('menu.nav.engager') }}</span>
          </button>
        </li>
        <li v-for="e in ENTREES" :key="e.id">
          <a
            :href="e.vers"
            target="_blank"
            rel="noopener"
            :class="classeLigne(choisi === e.id)"
            :title="t('menu.nav.ouvre_onglet', { page: e.vers })"
          >
            <span :class="classePastille(choisi === e.id)"><AfricansIconeMenu :nom="e.icone" class="size-6" /></span>
            <span class="min-w-0">{{ t(e.cle) }} <span aria-hidden="true">↗</span><span class="sr-only"> ({{ t('menu.nav.nouvel_onglet') }})</span></span>
          </a>
        </li>
      </ul>

      <hr class="my-3 border-af-bordure">

      <AfricansTelechargerApplication />
    </div>

    <AfricansFenetreEngager />
  </nav>
</template>

<script setup lang="ts">
import type { NomIconeMenu } from '~/utils/iconesMenu'

const route = useRoute()
const { t } = useI18n()
const { situation } = useMenu()
const { engagerOuvert, ouvrirEngager } = useEngager()

const ENTREES: Array<{ id: string, cle: string, icone: NomIconeMenu, vers: string }> = [
  { id: 'divertir', cle: 'menu.nav.se_divertir', icone: 'device-gamepad-2', vers: '/activites' },
  { id: 'reseauter', cle: 'menu.nav.reseauter', icone: 'users', vers: '/profil' },
]

const actif = computed(() => {
  if (route.path === '/') return 'fil'
  if (route.path === '/agir') return 'agir'
  return ENTREES.find(e => route.path === e.vers || route.path.startsWith(`${e.vers}/`))?.id ?? null
})

/**
 * L'entrée CHOISIE, une seule (note, partie 4) : « S'engager » tant que sa
 * fenêtre est ouverte, sinon « Agir » sur sa page ou dans une de ses
 * applications, sinon la page ouverte. Seule elle a sa pastille pleine ; au survol et au clavier, les
 * autres passent au marron.
 */
const choisi = computed(() => {
  if (engagerOuvert.value) return 'engager'
  if (actif.value === 'agir' || situation.value.categorie) return 'agir'
  return actif.value
})

const classeLigne = (c: boolean) => [
  'group flex min-h-[54px] w-full items-center gap-3 rounded-lg px-2 text-[16px]/[1.3] font-bold outline-none transition-colors duration-150 ease-out motion-reduce:transition-none',
  c
    ? 'bg-af-sable-fonce text-af-chocolat'
    : 'text-af-encre hover:text-af-chocolat focus-visible:text-af-chocolat',
]
const classePastille = (c: boolean) => [
  'grid size-11 shrink-0 place-items-center rounded-full transition-colors duration-150 ease-out motion-reduce:transition-none',
  c
    ? 'bg-af-chocolat text-af-surface'
    : 'bg-af-sable text-af-chocolat group-hover:bg-af-chocolat group-hover:text-af-surface group-focus-visible:bg-af-chocolat group-focus-visible:text-af-surface',
]
const classeIcone = (c: boolean) => [
  'grid size-11 place-items-center rounded-full transition-colors duration-150 ease-out motion-reduce:transition-none',
  c
    ? 'bg-af-chocolat text-af-surface'
    : 'bg-af-sable text-af-chocolat hover:bg-af-chocolat hover:text-af-surface focus-visible:bg-af-chocolat focus-visible:text-af-surface',
]

const colonneRef = ref<HTMLElement | null>(null)
watch(() => route.fullPath, () => fermerTiroir())

// ── Tiroir (téléphone et tablette) ──
const tiroirOuvert = ref(false)
let origine: HTMLElement | null = null

function ouvrirTiroir(evenement: MouseEvent) {
  origine = evenement.currentTarget as HTMLElement
  tiroirOuvert.value = true
  nextTick(() => colonneRef.value?.focus({ preventScroll: true }))
}

function fermerTiroir(rendreLeFocus = false) {
  if (!tiroirOuvert.value) return
  tiroirOuvert.value = false
  if (rendreLeFocus) origine?.focus()
}

// Échap ferme le tiroir.
const surEchap = (e: KeyboardEvent) => {
  if (e.key === 'Escape') fermerTiroir(true)
}
onMounted(() => document.addEventListener('keydown', surEchap))
onBeforeUnmount(() => document.removeEventListener('keydown', surEchap))
</script>

<style scoped>
.af-voile-enter-active, .af-voile-leave-active { transition: opacity 200ms ease-out; }
.af-voile-enter-from, .af-voile-leave-to { opacity: 0; }
</style>
