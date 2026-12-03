<template>
  <!--
    Le griot montre le geste au premier passage, une seule fois par jeu, à la
    place d'un bloc « Comment ça marche » qu'on ne lit pas. Le « vu » est
    retenu dans le navigateur (`localStorage`) : rien n'est écrit côté serveur.
  -->
  <ClientOnly>
    <Transition
      enter-active-class="transition duration-300 ease-out motion-reduce:transition-none"
      enter-from-class="translate-y-4 opacity-0"
      leave-active-class="transition duration-200 ease-in motion-reduce:transition-none"
      leave-to-class="translate-y-4 opacity-0"
    >
      <div
        v-if="visible"
        class="fixed inset-x-3 z-30 mx-auto flex max-w-md items-center gap-3 rounded-[18px] border-2 border-af-orange/60 bg-af-surface p-3 shadow-xl"
        :class="haut ? 'top-20' : 'bottom-24'"
        role="status"
      >
        <img src="/images/jeu/griot/accueil.svg" alt="" class="w-14 shrink-0" aria-hidden="true">
        <p class="flex-1 text-[15px]/[1.35] font-extrabold text-af-encre">{{ texte }}</p>
        <button
          type="button"
          class="shrink-0 rounded-full bg-af-orange px-3.5 py-2 text-[13px] font-extrabold text-af-encre shadow-[0_3px_0_#b4561f] active:translate-y-0.5"
          @click="fermer"
        >
          Compris
        </button>
      </div>
    </Transition>
  </ClientOnly>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  /** Identifiant du jeu : une astuce par clé, montrée une fois. */
  cle: string
  /** Le geste, en une phrase : « Touchez le pays sur la carte. » */
  texte: string
  /** En haut de l'écran plutôt qu'au-dessus de la barre du bas. */
  haut?: boolean
}>(), { haut: false })

const visible = ref(false)
const CLE = computed(() => `uafricas:astuce:${props.cle}`)

onMounted(() => {
  try {
    visible.value = localStorage.getItem(CLE.value) !== 'vu'
  }
  catch {
    visible.value = false
  }
})

const fermer = () => {
  visible.value = false
  try {
    localStorage.setItem(CLE.value, 'vu')
  }
  catch { /* navigation privée : l'astuce reviendra, sans gravité */ }
}
</script>
