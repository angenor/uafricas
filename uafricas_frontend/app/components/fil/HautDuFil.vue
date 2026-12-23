<template>
  <!-- « Haut du fil » : paraît après un écran et demi de lecture (maquette). -->
  <button
    type="button"
    class="fixed start-1/2 bottom-20 z-40 inline-flex min-h-11 -translate-x-1/2 items-center gap-2 rounded-full bg-af-encre ps-3.5 pe-[18px] text-[14px] font-bold text-af-surface shadow-md transition duration-200 ease-out hover:bg-af-chocolat md:bottom-6 rtl:translate-x-1/2"
    :class="vu ? 'opacity-100' : 'pointer-events-none translate-y-3 opacity-0'"
    :aria-label="t('accueil.haut_du_fil.aria')"
    :tabindex="vu ? 0 : -1"
    @click="remonter"
  >
    <svg viewBox="0 0 24 24" class="size-[18px] fill-none stroke-current" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M12 19V5M5 12l7-7 7 7" />
    </svg>
    {{ t('accueil.haut_du_fil.libelle') }}
  </button>
</template>

<script setup lang="ts">
const { t } = useI18n()
const vu = ref(false)

const regarder = () => { vu.value = window.scrollY > window.innerHeight * 1.5 }

const remonter = () => {
  const doux = !window.matchMedia('(prefers-reduced-motion: reduce)').matches
  window.scrollTo({ top: 0, behavior: doux ? 'smooth' : 'auto' })
}

onMounted(() => {
  window.addEventListener('scroll', regarder, { passive: true })
  regarder()
})
onBeforeUnmount(() => window.removeEventListener('scroll', regarder))
</script>
