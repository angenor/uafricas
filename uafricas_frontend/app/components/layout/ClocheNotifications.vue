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
      class="relative grid size-10 place-items-center rounded text-af-chocolat transition-colors duration-150 ease-out hover:bg-af-fond"
      :class="ouvert && 'bg-af-fond'"
      :aria-expanded="ouvert"
      :aria-label="nbNonLues ? t('coquille.cloche.aria_nouvelles', { n: nbNonLues }, nbNonLues) : t('coquille.cloche.titre')"
      @click="ouvert = !ouvert"
    >
      <AfricansIconeMenu nom="bell" class="size-[22px]" />
      <span
        v-if="nbNonLues > 0"
        class="absolute end-0.5 top-[5px] h-[18px] min-w-[18px] rounded-full border-2 border-af-surface bg-af-chocolat px-[5px] text-center text-[11px]/[14px] font-bold tabular-nums text-af-surface"
        aria-hidden="true"
      >
        {{ nbNonLues > 9 ? '9+' : nbNonLues }}
      </span>
    </button>

    <div
      v-if="ouvert"
      role="dialog"
      :aria-label="t('coquille.cloche.titre')"
      class="absolute -end-16 top-full z-50 mt-2.5 flex max-h-[min(600px,calc(100vh-110px))] w-[min(400px,calc(100vw-16px))] flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface shadow-md max-sm:fixed max-sm:inset-x-2 max-sm:top-16 max-sm:w-auto"
    >
      <LayoutListeCloche compact @fermer="ouvert = false" />
    </div>
  </div>
</template>
