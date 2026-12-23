<template>
  <!-- Une photo du fil en grand : fond nuit, flèches entre les photos, et,
       dans une carte du fil, ses animaux dessous. `FilReactionsCarte` lit le
       contexte fourni par la carte : la téléportation garde l'injection, la
       réaction posée ici est donc celle de la carte, mise à jour des deux côtés. -->
  <Teleport to="body">
    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="opacity-0"
      leave-active-class="transition duration-100 ease-in"
      leave-to-class="opacity-0"
    >
      <div
        v-if="modelValue !== null && images[modelValue]"
        ref="boite"
        class="fixed inset-0 z-[1000] flex flex-col bg-black/95 font-af"
        role="dialog"
        aria-modal="true"
        tabindex="-1"
        :aria-label="t('accueil.visionneuse.aria')"
        @keydown.esc.stop="fermer"
        @keydown.left="aller(-1)"
        @keydown.right="aller(1)"
        @click.self="fermer"
      >
        <div class="flex items-center justify-between px-4 py-3 text-white">
          <span v-if="images.length > 1" class="text-[14px]/[1.4] tabular-nums">{{ modelValue + 1 }} / {{ images.length }}</span>
          <span v-else />
          <button
            type="button"
            class="grid size-11 place-items-center rounded-full bg-white/10 text-white transition-colors duration-150 hover:bg-white/20 focus-visible:outline-2 focus-visible:outline-white"
            :aria-label="t('commun.actions.fermer')"
            @click="fermer"
          >
            <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
          </button>
        </div>

        <div class="relative flex min-h-0 flex-1 flex-col items-center justify-center gap-3 px-3 pb-[max(0.75rem,env(safe-area-inset-bottom))]" @click.self="fermer">
          <img :src="images[modelValue]" :alt="alts?.[modelValue] || ''" class="min-h-0 max-w-full shrink rounded-sm object-contain" :class="avecReactions ? 'max-h-[calc(100%-96px)]' : 'max-h-full'" />
          <!-- Les animaux de la carte, juste sous la photo : on l'apprécie sans la refermer. -->
          <div v-if="avecReactions" class="flex w-full max-w-[640px] shrink-0 flex-wrap items-center gap-x-2 gap-y-1 rounded-lg bg-af-surface px-4 py-2">
            <FilReactionsCarte />
          </div>
          <template v-if="images.length > 1">
            <button type="button" :class="[FLECHE, 'start-3']" :aria-label="t('accueil.visionneuse.precedente')" @click="aller(-1)">
              <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current rtl:-scale-x-100" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
            </button>
            <button type="button" :class="[FLECHE, 'end-3']" :aria-label="t('accueil.visionneuse.suivante')" @click="aller(1)">
              <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current rtl:-scale-x-100" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
            </button>
          </template>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'

const props = defineProps<{ modelValue: number | null, images: string[], alts?: (string | null)[] }>()
const emit = defineEmits<{ 'update:modelValue': [number | null] }>()

const { t } = useI18n()
const FLECHE = 'absolute top-1/2 grid size-11 -translate-y-1/2 place-items-center rounded-full bg-white/15 text-white transition-colors duration-150 hover:bg-white/25 focus-visible:outline-2 focus-visible:outline-white'

/** Hors d'une carte du fil (Codimoi…), aucune réaction n'est fournie. */
const avecReactions = !!inject(CLE_REACTIONS_FIL, null)

const boite = ref<HTMLElement | null>(null)
const fermer = () => emit('update:modelValue', null)
const aller = (pas: number) => {
  if (props.modelValue === null || props.images.length < 2) return
  emit('update:modelValue', (props.modelValue + pas + props.images.length) % props.images.length)
}

// Focus dans la fenêtre à l'ouverture, page figée derrière.
watch(() => props.modelValue, async (v, avant) => {
  if (!import.meta.client) return
  document.documentElement.style.overflow = v === null ? '' : 'hidden'
  if (v !== null && avant === null) { await nextTick(); boite.value?.focus() }
})
onBeforeUnmount(() => { if (import.meta.client) document.documentElement.style.overflow = '' })
</script>
