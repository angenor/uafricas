<template>
  <!-- Menu public (cahier des charges « nouveau menu », 12/12/2026) : quatre
       entrées, les six catégories sous « Agir », leurs applications dans un
       panneau. Sous 1024 px il se réduit à une barre d'icônes et s'ouvre PAR-DESSUS
       la page : le contenu ne bouge pas. -->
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

      <NuxtLink to="/" :class="classeIcone(actif === 'fil')" :aria-label="t('coquille.nav.fil')">
        <AfricansIconeMenu nom="home" class="size-5" />
      </NuxtLink>
      <button type="button" :class="classeIcone(actif === 'agir' || !!situation.categorie)" :aria-label="t('menu.nav.agir')" @click="rouvrirSurAgir">
        <AfricansIconeMenu nom="hand-finger" class="size-5" />
      </button>
      <NuxtLink to="/devenir-expert" :class="classeIcone(actif === 'devenir-expert')" :aria-label="t('menu.nav.devenir_expert')">
        <AfricansIconeMenu nom="user-plus" class="size-5" />
      </NuxtLink>
      <NuxtLink v-for="e in ENTREES" :key="e.id" :to="e.vers" :class="classeIcone(actif === e.id)" :aria-label="t(e.cle)">
        <AfricansIconeMenu :nom="e.icone" class="size-5" />
      </NuxtLink>

      <template v-if="nombreExplorer">
        <span class="my-1 h-px w-7 bg-af-bordure" aria-hidden="true" />
        <button type="button" :class="classeIcone(false)" :aria-label="t('menu.explorer.titre')" @click="rouvrirSurExplorer">
          <AfricansIconeMenu nom="compass" class="size-5" />
        </button>
      </template>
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

      <!-- Le retrait est porté par le padding de chaque ligne : le fond d'état et
           la zone cliquable occupent toute la largeur de la colonne. -->
      <ul>
        <li>
          <NuxtLink to="/" class="ps-4 pe-4" :class="classeLigne(actif === 'fil')">
            <AfricansIconeMenu nom="home" :class="classeGlyphe(actif === 'fil')" />
            <span class="min-w-0">{{ t('coquille.nav.fil') }}</span>
          </NuxtLink>
        </li>

        <li>
          <!-- Deux commandes sur une ligne : le libellé déplie ET mène à /agir, la
               flèche déplie seulement. -->
          <div class="relative">
            <NuxtLink
              to="/agir"
              class="ps-9 pe-11"
              :class="[classeLigne(actif === 'agir'), agirOuvert && 'font-semibold']"
              @click="agirOuvert = true"
            >
              <AfricansIconeMenu nom="hand-finger" :class="classeGlyphe(actif === 'agir' || agirOuvert)" />
              <span class="min-w-0">{{ t('menu.nav.agir') }}</span>
            </NuxtLink>
            <button
              type="button"
              class="absolute inset-y-0 end-0 grid w-11 place-items-center rounded"
              :class="agirOuvert ? 'text-af-chocolat' : 'text-af-atone hover:text-af-chocolat'"
              :aria-expanded="agirOuvert"
              aria-controls="menu-categories"
              :aria-label="agirOuvert ? t('menu.nav.replier_agir') : t('menu.nav.deplier_agir')"
              @click="basculerAgir"
            >
              <AfricansIconeMenu
                nom="chevron-down"
                class="size-4 transition-transform duration-200 ease-out motion-reduce:transition-none"
                :class="agirOuvert && 'rotate-180'"
              />
            </button>
          </div>

          <!-- Hauteur animée par 0fr → 1fr ; `inert` retire la liste repliée de la
               tabulation sans la sortir du DOM. -->
          <div
            id="menu-categories"
            class="grid transition-[grid-template-rows] duration-200 ease-out motion-reduce:transition-none"
            :class="agirOuvert ? 'grid-rows-[1fr]' : 'grid-rows-[0fr]'"
            :inert="!agirOuvert || undefined"
          >
            <div class="min-h-0 overflow-hidden">
              <ul class="my-0.5 ms-[46px] border-s border-af-bordure">
                <li v-for="categorie in MODULES_AFRICANS" :key="categorie.id">
                  <button
                    type="button"
                    data-menu-categorie
                    class="flex w-full items-center gap-2.5 rounded px-3.5 py-2 text-start text-[14px]/[1.4]"
                    :class="panneau?.id === categorie.id
                      ? 'bg-af-chocolat/[0.07] font-semibold text-af-encre'
                      : situation.categorie?.id === categorie.id
                        ? 'bg-af-chocolat/15 font-semibold text-af-chocolat'
                        : 'text-af-encre hover:bg-af-chocolat/[0.07]'"
                    :aria-expanded="panneau?.id === categorie.id"
                    aria-haspopup="dialog"
                    :aria-current="situation.categorie?.id === categorie.id ? 'true' : undefined"
                    @click="ouvrirPanneau(categorie, $event)"
                  >
                    <AfricansIconeMenu
                      :nom="categorie.icone"
                      class="size-[19px]"
                      :class="panneau?.id === categorie.id || situation.categorie?.id === categorie.id ? 'text-af-chocolat' : 'text-af-atone'"
                    />
                    <span class="min-w-0 flex-1">{{ t(`${categorie.cle}.label`) }}</span>
                    <AfricansIconeMenu v-if="panneau?.id === categorie.id" nom="chevron-right" class="size-4 text-af-chocolat rtl:-scale-x-100" />
                    <span v-else class="shrink-0 text-[12px] font-normal text-af-atone">{{ categorie.module }}</span>
                  </button>
                </li>
              </ul>
            </div>
          </div>
        </li>

        <!-- Appel à rejoindre Diapertise, posé sous le bloc « Agir ». Bouton
             secondaire : le menu ne porte pas l'action principale de la page. -->
        <li class="px-2 py-2">
          <NuxtLink
            to="/devenir-expert"
            class="flex w-full items-center justify-center gap-2 rounded border px-3 py-2 text-[14px]/[1.4] font-semibold transition-colors duration-150 ease-out"
            :class="actif === 'devenir-expert'
              ? 'border-af-chocolat bg-af-chocolat/15 text-af-chocolat'
              : 'border-af-encre text-af-encre hover:bg-af-chocolat/[0.07]'"
          >
            <AfricansIconeMenu nom="user-plus" class="size-[18px] text-af-chocolat" />
            <span class="min-w-0">{{ t('menu.nav.devenir_expert') }}</span>
          </NuxtLink>
        </li>

        <li v-for="e in ENTREES" :key="e.id">
          <NuxtLink :to="e.vers" class="ps-9 pe-4" :class="classeLigne(actif === e.id)">
            <AfricansIconeMenu :nom="e.icone" :class="classeGlyphe(actif === e.id)" />
            <span class="min-w-0">{{ t(e.cle) }}</span>
          </NuxtLink>
        </li>
      </ul>

      <AfricansBlocExplorer ref="explorerRef" />

      <AfricansTelechargerApplication />

      <NuxtLink to="/decouvrir" class="flex items-center gap-3 px-4 py-2 text-[14px]/[1.4] text-af-atone hover:text-af-chocolat">
        <AfricansIconeMenu nom="info-circle" class="size-[18px]" />
        {{ t('coquille.barre.decouvrir') }}
      </NuxtLink>
    </div>

    <AfricansPanneauCategorie
      v-if="panneau"
      :key="panneau.id"
      :categorie="panneau"
      :declencheur="declencheur"
      :colonne="colonneRef"
      @fermer="fermerPanneau"
    />
  </nav>
</template>

<script setup lang="ts">
import type { ComponentPublicInstance } from 'vue'
import { MODULES_AFRICANS, type ModuleAfricans } from '~/utils/navigation-modules'
import type { NomIconeMenu } from '~/utils/iconesMenu'

const route = useRoute()
const { t } = useI18n()
const { situation, agirOuvert, synchroniserAgir } = useMenu()
const { nombre: nombreExplorer } = useExplorer()

const ENTREES: Array<{ id: string, cle: string, icone: NomIconeMenu, vers: string }> = [
  { id: 'jouer', cle: 'menu.nav.jouer', icone: 'device-gamepad-2', vers: '/activites' },
  { id: 'reseauter', cle: 'menu.nav.reseauter', icone: 'users', vers: '/profil' },
]

const actif = computed(() => {
  if (route.path === '/') return 'fil'
  if (route.path === '/agir') return 'agir'
  if (route.path === '/devenir-expert' || route.path.startsWith('/devenir-expert/')) return 'devenir-expert'
  return ENTREES.find(e => route.path === e.vers || route.path.startsWith(`${e.vers}/`))?.id ?? null
})

synchroniserAgir()
watch(() => route.path, synchroniserAgir)

const classeLigne = (active: boolean) => [
  'flex w-full items-center gap-3 rounded py-2.5 text-[15px]/[1.4]',
  active ? 'bg-af-chocolat/15 font-semibold text-af-chocolat' : 'text-af-encre hover:bg-af-chocolat/[0.07]',
]
const classeGlyphe = (active: boolean) => ['size-[21px]', active ? 'text-af-chocolat' : 'text-af-atone']
const classeIcone = (active: boolean) => [
  'grid size-[42px] place-items-center rounded',
  active ? 'bg-af-chocolat/15 text-af-chocolat' : 'text-af-atone hover:text-af-chocolat',
]

// ── Panneau d'une catégorie ──
const colonneRef = ref<HTMLElement | null>(null)
const panneau = ref<ModuleAfricans | null>(null)
const declencheur = shallowRef<HTMLElement | null>(null)

function ouvrirPanneau(categorie: ModuleAfricans, evenement: MouseEvent) {
  if (panneau.value?.id === categorie.id) return fermerPanneau()
  declencheur.value = evenement.currentTarget as HTMLElement
  panneau.value = categorie
}

function fermerPanneau(rendreLeFocus = false) {
  panneau.value = null
  if (rendreLeFocus) declencheur.value?.focus()
}

watch(() => route.fullPath, () => { fermerPanneau(); fermerTiroir() })

function basculerAgir() {
  agirOuvert.value = !agirOuvert.value
  if (!agirOuvert.value) fermerPanneau()
}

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

function rouvrirSurAgir(evenement: MouseEvent) {
  agirOuvert.value = true
  ouvrirTiroir(evenement)
}

const explorerRef = ref<ComponentPublicInstance | null>(null)
function rouvrirSurExplorer(evenement: MouseEvent) {
  ouvrirTiroir(evenement)
  // Sur un petit écran, « Agir » déplié peut repousser le bloc sous le bord.
  nextTick(() => (explorerRef.value?.$el as HTMLElement | undefined)?.scrollIntoView?.({ block: 'nearest' }))
}

// Échap ferme d'abord le panneau d'une catégorie (il écoute de son côté), puis
// le tiroir.
const surEchap = (e: KeyboardEvent) => {
  if (e.key === 'Escape' && !panneau.value) fermerTiroir(true)
}
onMounted(() => document.addEventListener('keydown', surEchap))
onBeforeUnmount(() => document.removeEventListener('keydown', surEchap))
</script>

<style scoped>
.af-voile-enter-active, .af-voile-leave-active { transition: opacity 200ms ease-out; }
.af-voile-enter-from, .af-voile-leave-to { opacity: 0; }
</style>
