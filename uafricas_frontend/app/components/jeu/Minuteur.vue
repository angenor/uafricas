<template>
  <!-- Anneau : posé sur le média de l'épreuve, il se lit sans quitter l'image des yeux. -->
  <div
    v-if="variante === 'anneau'"
    class="relative grid size-14 place-items-center rounded-full bg-black/45 backdrop-blur-sm"
    role="timer"
    :aria-label="`${secondes} seconde${secondes > 1 ? 's' : ''} restante${secondes > 1 ? 's' : ''}`"
  >
    <svg viewBox="0 0 56 56" class="absolute inset-0 size-full -rotate-90" aria-hidden="true">
      <circle cx="28" cy="28" r="24" fill="none" stroke="rgb(255 255 255 / 0.25)" stroke-width="4" />
      <circle
        cx="28" cy="28" r="24" fill="none" stroke-width="4" stroke-linecap="round"
        :stroke="urgent ? 'var(--color-af-live)' : 'var(--color-af-orange)'"
        :stroke-dasharray="CIRCONFERENCE"
        :stroke-dashoffset="CIRCONFERENCE * (1 - fraction)"
        class="transition-[stroke-dashoffset] duration-200 ease-linear"
      />
    </svg>
    <span class="relative text-[17px] font-extrabold tabular-nums text-white">{{ secondes }}</span>
  </div>

  <div
    v-else
    class="flex items-center gap-3"
    role="timer"
    :aria-label="`${secondes} seconde${secondes > 1 ? 's' : ''} restante${secondes > 1 ? 's' : ''}`"
  >
    <div class="h-2 flex-1 overflow-hidden rounded-full bg-af-bordure">
      <div
        class="h-full rounded-full transition-[width] duration-200 ease-linear"
        :class="urgent ? 'bg-af-live' : 'bg-af-chocolat'"
        :style="{ width: `${fraction * 100}%` }"
      />
    </div>
    <span
      class="w-10 shrink-0 text-right text-[14px]/[1.4] font-bold tabular-nums"
      :class="urgent ? 'text-af-live' : 'text-af-encre'"
    >{{ secondes }} s</span>
  </div>
</template>

<script setup lang="ts">
/**
 * Compte à rebours d'une épreuve.
 *
 * Il se cale sur l'horloge du SERVEUR : `maintenant` est l'heure du serveur à
 * l'instant où il a délivré l'épreuve, `expireA` l'instant où le temps
 * s'achève. On en déduit le décalage avec l'horloge locale une fois pour
 * toutes ; un appareil dont l'horloge est fausse affiche quand même le bon
 * temps restant. C'est le serveur qui tranche de toute façon : ce minuteur
 * n'est qu'un affichage.
 */
const props = defineProps<{
  expireA: string
  maintenant: string
  /** Durée totale de l'épreuve, pour la jauge. */
  dureeS: number
  /** Fige l'affichage (réponse envoyée, correction affichée). */
  arrete?: boolean
  /** `barre` (défaut) ou `anneau`, posé sur le média de l'épreuve. */
  variante?: 'barre' | 'anneau'
}>()

const CIRCONFERENCE = 2 * Math.PI * 24

const emit = defineEmits<{ expire: [] }>()

const restantMs = ref(0)
let minuterie: ReturnType<typeof setInterval> | null = null
let decalageMs = 0
let dejaExpire = false

const calculer = () => {
  const reste = new Date(props.expireA).getTime() - (Date.now() + decalageMs)
  restantMs.value = Math.max(0, reste)
  if (reste <= 0 && !dejaExpire && !props.arrete) {
    dejaExpire = true
    arreter()
    emit('expire')
  }
}

const arreter = () => {
  if (minuterie) {
    clearInterval(minuterie)
    minuterie = null
  }
}

const demarrer = () => {
  arreter()
  dejaExpire = false
  decalageMs = new Date(props.maintenant).getTime() - Date.now()
  calculer()
  if (!props.arrete) minuterie = setInterval(calculer, 200)
}

watch(() => [props.expireA, props.maintenant], demarrer)
watch(() => props.arrete, (arrete) => {
  if (arrete) arreter()
})

onMounted(demarrer)
onBeforeUnmount(arreter)

const secondes = computed(() => Math.ceil(restantMs.value / 1000))
// La jauge se mesure sur le temps réellement accordé (une épreuve à média a une
// marge de chargement en plus), sans jamais dépasser 100 %.
const totalMs = computed(() =>
  Math.max(props.dureeS * 1000, new Date(props.expireA).getTime() - new Date(props.maintenant).getTime()),
)
const fraction = computed(() => Math.min(1, restantMs.value / totalMs.value))
const urgent = computed(() => secondes.value <= 5)
</script>
