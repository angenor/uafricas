<template>
  <!-- Une question du Grand Quiz (feature 018, US2). Pendant la question, on
       choisit ; à la révélation, la bonne réponse s'allume et le choix du
       joueur se colore. Le chrono vient de la page, recalé sur le serveur. -->
  <section class="flex flex-col gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-4 sm:p-5">
    <header class="flex items-center justify-between gap-3">
      <p class="text-[13px]/[1.4] font-bold uppercase tracking-wide text-af-atone">Question {{ numero }} / {{ total }}</p>
      <p
        v-if="restant !== null"
        class="grid size-11 place-items-center rounded-full text-[18px]/[1] font-bold tabular-nums"
        :class="restant <= 3 ? 'bg-af-live text-white' : 'bg-af-fond text-af-encre'"
        aria-live="off"
      >
        {{ restant }}
      </p>
    </header>

    <!-- Le temps qui reste, en un coup d'œil. -->
    <div v-if="restant !== null && duree" class="h-1.5 overflow-hidden rounded-full bg-af-fond" aria-hidden="true">
      <div class="h-full bg-af-chocolat transition-[width] duration-300 ease-linear" :style="{ width: `${Math.min(100, (restant / duree) * 100)}%` }" />
    </div>

    <h2 class="text-[19px]/[1.35] font-bold text-af-encre">{{ enonce }}</h2>

    <div class="grid gap-2 sm:grid-cols-2">
      <button
        v-for="(p, i) in propositions"
        :key="i"
        type="button"
        :disabled="!actif || choix !== null"
        class="flex min-h-12 items-center gap-3 rounded-lg border-2 px-3 py-2 text-left text-[15px]/[1.35] font-semibold transition"
        :class="classe(i + 1)"
        :aria-pressed="choix === i + 1"
        @click="$emit('choisir', i + 1)"
      >
        <span class="grid size-7 shrink-0 place-items-center rounded-full bg-black/5 text-[13px]/[1] font-bold">{{ 'ABCD'[i] ?? i + 1 }}</span>
        <span class="min-w-0 flex-1">{{ p }}</span>
        <font-awesome-icon v-if="bonne === i + 1" icon="fa-solid fa-check" class="shrink-0" />
      </button>
    </div>
  </section>
</template>

<script setup lang="ts">
const props = defineProps<{
  numero: number
  total: number
  enonce: string
  propositions: string[]
  /** Secondes restantes ; `null` à la révélation. */
  restant: number | null
  duree?: number
  /** Le choix du joueur (1…n), s'il a répondu. */
  choix: number | null
  /** La bonne réponse, à la révélation seulement. */
  bonne: number | null
  /** Faux pour un spectateur, un éliminé ou une fois le temps écoulé. */
  actif: boolean
}>()
defineEmits<{ choisir: [proposition: number] }>()

const classe = (n: number) => {
  if (props.bonne !== null) {
    if (n === props.bonne) return 'border-af-vert bg-af-vert/10 text-af-vert'
    if (n === props.choix) return 'border-af-live bg-af-live/10 text-af-live'
    return 'border-af-bordure text-af-atone'
  }
  if (n === props.choix) return 'border-af-chocolat bg-af-chocolat/10 text-af-chocolat'
  return props.actif && props.choix === null
    ? 'border-af-bordure text-af-encre hover:border-af-chocolat'
    : 'border-af-bordure text-af-corps'
}
</script>
