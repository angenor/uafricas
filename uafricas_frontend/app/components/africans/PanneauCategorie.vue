<template>
  <!-- Téléporté : la colonne du menu défile pour elle-même (`overflow-y: auto`),
       un panneau qui y vivrait serait rogné à sa largeur. -->
  <Teleport to="body">
    <div class="fixed inset-0 z-[55] bg-af-encre/40 lg:hidden" aria-hidden="true" />
    <div
      ref="panneauRef"
      role="dialog"
      :aria-label="t(`${categorie.cle}.label`)"
      tabindex="-1"
      class="af-panneau-menu fixed z-[56] overflow-y-auto border-af-bordure bg-af-surface font-af text-af-encre shadow-md outline-none max-lg:inset-x-0 max-lg:bottom-0 max-lg:max-h-[80svh] max-lg:rounded-t-lg max-lg:border-t lg:w-[340px] lg:rounded-lg lg:border"
      :style="position"
      @focusout="surSortieDuFocus"
    >
      <div class="p-5">
        <div class="flex items-start justify-between gap-3">
          <div>
            <p class="text-[12px]/[1.4] text-af-atone">{{ categorie.module }}</p>
            <h2 class="text-[17px]/[1.3]">{{ t(`${categorie.cle}.label`) }}</h2>
          </div>
          <button type="button" class="-me-1.5 -mt-1.5 grid size-10 place-items-center text-af-atone hover:text-af-encre lg:hidden" :aria-label="t('menu.nav.fermer_panneau')" @click="$emit('fermer', true)">
            <AfricansIconeMenu nom="x" class="size-5" />
          </button>
        </div>

        <ul class="-mx-2 mt-2 flex flex-col gap-0.5">
          <li v-for="app in categorie.items" :key="app.id">
            <NuxtLink
              :to="app.to"
              class="flex gap-3 rounded p-2 hover:bg-af-chocolat/[0.07]"
              :aria-current="situation.app?.id === app.id ? 'page' : undefined"
              @click="$emit('fermer')"
            >
              <AfricansIconeMenu :nom="app.icone" class="mt-0.5 size-[21px] text-af-chocolat" />
              <span class="min-w-0">
                <span class="block text-[14px]/[1.4] font-semibold" :class="situation.app?.id === app.id && 'text-af-chocolat'">{{ t(`${app.cle}.label`) }}</span>
                <span class="block text-[13px]/[1.4] text-af-atone">{{ t(`${app.cle}.description`) }}</span>
              </span>
            </NuxtLink>
          </li>
        </ul>

        <div class="mt-3 border-t border-af-bordure pt-3">
          <NuxtLink :to="categorie.to" class="inline-flex items-center gap-1.5 text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="$emit('fermer')">
            {{ t('menu.panneau.voir_tout', { categorie: t(`${categorie.cle}.label`) }) }}
            <AfricansIconeMenu nom="arrow-right" class="size-4 rtl:-scale-x-100" />
          </NuxtLink>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import type { ModuleAfricans } from '~/utils/navigation-modules'

const props = defineProps<{
  categorie: ModuleAfricans
  declencheur: HTMLElement | null
  colonne: HTMLElement | null
}>()
/** `true` : rendre le focus à la catégorie qui a ouvert le panneau. */
const emit = defineEmits<{ fermer: [rendreLeFocus?: boolean] }>()

const { t } = useI18n()
const { situation } = useMenu()

const panneauRef = ref<HTMLElement | null>(null)
const position = ref<Record<string, string>>({})

const ECART = 8
const MARGE = 12

/** Bureau : à côté de la colonne, en face de la catégorie, sans sortir de l'écran. */
function placer() {
  const panneau = panneauRef.value
  if (!panneau || !props.declencheur || !props.colonne) return
  if (!window.matchMedia('(min-width: 64rem)').matches) { position.value = {}; return }
  const ligne = props.declencheur.getBoundingClientRect()
  const colonne = props.colonne.getBoundingClientRect()
  const barre = document.querySelector('header')?.getBoundingClientRect().bottom ?? 0
  const hauteur = panneau.scrollHeight + 2
  const haut = Math.max(barre + MARGE, Math.min(ligne.top - 12, window.innerHeight - hauteur - MARGE))
  const rtl = document.documentElement.dir === 'rtl'
  position.value = {
    top: `${haut}px`,
    maxHeight: `${window.innerHeight - haut - MARGE}px`,
    ...(rtl
      ? { right: `${window.innerWidth - colonne.left + ECART}px` }
      : { left: `${colonne.right + ECART}px` }),
  }
}

function surPointeur(e: PointerEvent) {
  const cible = e.target as HTMLElement
  // Une autre catégorie remplace le panneau : c'est son clic qui s'en charge.
  if (panneauRef.value?.contains(cible) || cible.closest('[data-menu-categorie]')) return
  emit('fermer')
}

function surTouche(e: KeyboardEvent) {
  if (e.key !== 'Escape') return
  e.stopPropagation()
  emit('fermer', true)
}

/** Téléporté en fin de page : sortir au clavier doit ramener au menu. */
function surSortieDuFocus(e: FocusEvent) {
  const vers = e.relatedTarget as Node | null
  if (vers && !panneauRef.value?.contains(vers) && !(vers as HTMLElement).closest?.('[data-menu-categorie]')) emit('fermer', true)
}

onMounted(() => {
  placer()
  panneauRef.value?.focus({ preventScroll: true })
  document.addEventListener('pointerdown', surPointeur)
  document.addEventListener('keydown', surTouche)
  window.addEventListener('resize', placer)
  window.addEventListener('scroll', placer, { passive: true, capture: true })
})
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', surPointeur)
  document.removeEventListener('keydown', surTouche)
  window.removeEventListener('resize', placer)
  window.removeEventListener('scroll', placer, { capture: true })
})
</script>

<style scoped>
.af-panneau-menu { animation: af-panneau-entree 180ms ease-out; }
@keyframes af-panneau-entree {
  from { opacity: 0; transform: translateY(8px); }
}
@media (prefers-reduced-motion: reduce) {
  .af-panneau-menu { animation: none; }
}
</style>
