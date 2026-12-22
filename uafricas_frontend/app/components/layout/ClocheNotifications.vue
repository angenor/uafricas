<script setup lang="ts">
/** La cloche de la barre : le compteur, et le panneau `LayoutListeCloche`. */
const { nbNonLues, compteurNonLues } = useNotifications()
const { t } = useI18n()
const ouvert = ref(false)
const racine = ref<HTMLElement | null>(null)

const dehors = (e: MouseEvent) => {
  if (ouvert.value && racine.value && !racine.value.contains(e.target as Node)) ouvert.value = false
}
onMounted(() => {
  compteurNonLues()
  document.addEventListener('click', dehors)
})
onBeforeUnmount(() => document.removeEventListener('click', dehors))
</script>

<template>
  <div ref="racine" class="relative" @keydown.esc="ouvert = false">
    <button
      type="button"
      class="relative grid size-10 place-items-center rounded-full border text-af-atone transition-colors duration-150 hover:border-af-chocolat hover:text-af-chocolat"
      :class="ouvert ? 'border-af-chocolat text-af-chocolat' : 'border-af-bordure'"
      :aria-expanded="ouvert"
      :aria-label="nbNonLues ? t('coquille.cloche.aria_nouvelles', { n: nbNonLues }, nbNonLues) : t('coquille.cloche.titre')"
      @click="ouvert = !ouvert"
    >
      <font-awesome-icon :icon="['fas', 'bell']" class="text-[16px]" />
      <span
        v-if="nbNonLues > 0"
        class="absolute -end-1 -top-1 grid h-5 min-w-5 place-items-center rounded-full bg-af-faux px-1 text-[10px] font-bold tabular-nums text-white"
        aria-hidden="true"
      >
        {{ nbNonLues > 9 ? '9+' : nbNonLues }}
      </span>
    </button>

    <div
      v-if="ouvert"
      role="dialog"
      :aria-label="t('coquille.cloche.titre')"
      class="absolute end-0 top-full z-50 mt-2 w-[min(400px,calc(100vw-16px))] rounded-lg border border-af-bordure bg-af-surface shadow-md max-sm:fixed max-sm:inset-x-2 max-sm:top-16 max-sm:w-auto"
    >
      <LayoutListeCloche compact @fermer="ouvert = false" />
    </div>
  </div>
</template>
