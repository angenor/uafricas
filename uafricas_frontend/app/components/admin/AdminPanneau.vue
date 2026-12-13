<script setup lang="ts">
/**
 * Panneau latéral du back-office : on lit une ligne (détail, historique) et on
 * agit sans quitter la liste. Échap ou un clic sur le voile le ferme ; le focus
 * part dans le panneau à l'ouverture et revient où il était à la fermeture.
 */
const props = defineProps<{
  ouvert: boolean
  titre?: string
  sousTitre?: string
  /** Largeur : 'md' (30 rem, défaut) ou 'lg' (42 rem, pour juger une photo) */
  largeur?: 'md' | 'lg'
}>()

const emit = defineEmits<{ fermer: [] }>()

const feuille = ref<HTMLElement | null>(null)
let precedent: HTMLElement | null = null

const surTouche = (e: KeyboardEvent) => {
  if (e.key === 'Escape' && props.ouvert) {
    e.stopPropagation()
    emit('fermer')
  }
}

watch(() => props.ouvert, async (o) => {
  if (!import.meta.client) return
  if (o) {
    precedent = document.activeElement as HTMLElement | null
    document.addEventListener('keydown', surTouche)
    await nextTick()
    feuille.value?.focus()
  }
  else {
    document.removeEventListener('keydown', surTouche)
    precedent?.focus?.()
  }
})

onBeforeUnmount(() => {
  if (import.meta.client) document.removeEventListener('keydown', surTouche)
})
</script>

<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition-opacity duration-150 ease-out"
      enter-from-class="opacity-0"
      leave-active-class="transition-opacity duration-100 ease-in"
      leave-to-class="opacity-0"
    >
      <div v-if="ouvert" class="fixed inset-0 z-[60] bg-black/30" aria-hidden="true" @click="emit('fermer')" />
    </Transition>
    <Transition
      enter-active-class="transition-transform duration-200 ease-out"
      enter-from-class="translate-x-full"
      leave-active-class="transition-transform duration-150 ease-in"
      leave-to-class="translate-x-full"
    >
      <aside
        v-if="ouvert"
        ref="feuille"
        tabindex="-1"
        role="dialog"
        aria-modal="true"
        :aria-label="titre"
        class="af-admin fixed inset-y-0 right-0 z-[61] flex w-full flex-col border-s border-base-300 bg-base-100 shadow-md outline-none"
        :class="largeur === 'lg' ? 'sm:w-[42rem]' : 'sm:w-[30rem]'"
      >
        <header class="flex items-start gap-3 border-b border-base-300 px-5 py-4">
          <div class="min-w-0 flex-1">
            <h2 class="font-display text-lg leading-snug text-base-content">
              <slot name="titre">{{ titre }}</slot>
            </h2>
            <p v-if="sousTitre" class="mt-0.5 text-sm text-base-content/60">
              {{ sousTitre }}
            </p>
          </div>
          <button type="button" class="btn btn-ghost btn-sm btn-square" aria-label="Fermer" @click="emit('fermer')">
            <font-awesome-icon icon="xmark" />
          </button>
        </header>

        <div class="flex-1 overflow-y-auto px-5 py-4">
          <slot />
        </div>

        <footer v-if="$slots.pied" class="flex flex-wrap items-center gap-2 border-t border-base-300 px-5 py-3">
          <slot name="pied" />
        </footer>
      </aside>
    </Transition>
  </Teleport>
</template>
