<template>
  <div class="flex flex-col gap-4">
    <p v-if="!solution" class="text-[14px]/[1.4] text-af-corps">
      <template v-if="nbAttendus === 1">Une seule bonne réponse.</template>
      <template v-else-if="nbAttendus">{{ nbAttendus }} bonnes réponses : cochez-les toutes.</template>
      <template v-else>Cochez toutes les bonnes réponses.</template>
    </p>

    <ul class="grid grid-cols-1 gap-3 sm:grid-cols-2" role="list">
      <li v-for="p in propositions" :key="p.cle">
        <button
          type="button"
          role="checkbox"
          class="flex min-h-14 w-full items-center gap-3 rounded-lg border-2 px-4 py-3 text-left text-[16px]/[1.35] font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          :class="classes(p.cle)"
          :aria-checked="cochees.includes(p.cle)"
          :disabled="verrouillee || !!solution"
          @click="basculer(p.cle)"
        >
          <span
            class="grid size-6 shrink-0 place-items-center rounded-sm border-2"
            :class="cochees.includes(p.cle) ? 'border-current' : 'border-af-bordure'"
          >
            <font-awesome-icon v-if="cochees.includes(p.cle)" icon="fa-solid fa-check" class="size-3.5" />
          </span>
          <span class="flex-1">{{ p.texte }}</span>
          <template v-if="solution">
            <font-awesome-icon v-if="bonnes.has(p.cle)" icon="fa-solid fa-circle-check" class="text-[18px] text-af-vert" />
            <font-awesome-icon v-else-if="cochees.includes(p.cle)" icon="fa-solid fa-circle-xmark" class="text-[18px] text-af-live" />
          </template>
        </button>
      </li>
    </ul>

    <div v-if="!solution && !sansBouton" class="flex justify-end">
      <AfricansBouton icone="fa-solid fa-check" :desactive="verrouillee || !cochees.length" @click="valider">Valider</AfricansBouton>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { PropositionServieAPI, ReponseJoueur, SolutionAPI } from '~/composables/useJeu'

/**
 * Épreuve « plusieurs bonnes réponses » (migration 60) : cocher toutes les
 * bonnes propositions (« Qui sont les alliés à plaisanterie des Sérères ? »).
 * Juste si l'ensemble coché est exactement le bon.
 */
const props = defineProps<{
  propositions: PropositionServieAPI[]
  verrouillee?: boolean
  sansBouton?: boolean
  nbAttendus?: number
  solution?: SolutionAPI | null
  jouee?: ReponseJoueur | null
}>()

const emit = defineEmits<{ repondre: [reponse: ReponseJoueur] }>()

const choix = ref<number[]>([])
// Après la correction, on montre ce qui a été joué (relecture d'une partie).
const cochees = computed(() => (props.solution ? props.jouee?.cles ?? choix.value : choix.value))
const bonnes = computed(() => new Set(props.solution?.solution ?? []))

const basculer = (cle: number) => {
  if (props.verrouillee || props.solution) return
  choix.value = choix.value.includes(cle) ? choix.value.filter(c => c !== cle) : [...choix.value, cle]
}

const valider = () => {
  if (choix.value.length && !props.verrouillee) emit('repondre', { cles: [...choix.value] })
}
defineExpose({ valider, pret: computed(() => choix.value.length > 0) })

const classes = (cle: number) => {
  const cochee = cochees.value.includes(cle)
  if (props.solution) {
    if (bonnes.value.has(cle)) return cochee ? 'border-af-vert bg-af-vert/10 text-af-encre' : 'border-af-vert border-dashed text-af-encre'
    return cochee ? 'border-af-live bg-af-live/[0.07] text-af-encre' : 'border-af-bordure bg-af-surface text-af-atone'
  }
  if (cochee) return 'border-af-chocolat bg-af-chocolat/[0.08] text-af-encre'
  return props.verrouillee
    ? 'border-af-bordure bg-af-surface text-af-atone'
    : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat/60'
}
</script>
