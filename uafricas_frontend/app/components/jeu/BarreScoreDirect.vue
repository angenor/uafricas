<template>
  <!-- Barre de score d'un match en direct (feature 018) : deux camps, le chrono,
       la part de chaque camp et les boutons de soutien. Réutilisée par la page
       du match et par la carte du fil (`compacte`). -->
  <div class="flex flex-col gap-3">
    <div class="flex items-center justify-between gap-3">
      <p class="flex min-w-0 flex-1 items-center gap-2">
        <span class="text-[24px]/[1]" aria-hidden="true">{{ drapeau(match.pays_a.code_iso2) }}</span>
        <span class="truncate font-bold text-af-chocolat" :class="compacte ? 'text-[15px]/[1.3]' : 'text-[18px]/[1.3]'">{{ match.pays_a.nom }}</span>
      </p>
      <p class="shrink-0 text-center">
        <span
          class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[12px]/[1] font-bold uppercase tracking-wide"
          :class="etiquette.classe"
        >
          <span v-if="enJeu" class="size-2 animate-pulse rounded-full bg-current" aria-hidden="true" />
          {{ etiquette.texte }}
        </span>
      </p>
      <p class="flex min-w-0 flex-1 items-center justify-end gap-2">
        <span class="truncate text-right font-bold text-af-vert" :class="compacte ? 'text-[15px]/[1.3]' : 'text-[18px]/[1.3]'">{{ match.pays_b.nom }}</span>
        <span class="text-[24px]/[1]" aria-hidden="true">{{ drapeau(match.pays_b.code_iso2) }}</span>
      </p>
    </div>

    <!-- La barre : la part de chaque camp, animée à chaque relecture. -->
    <div
      class="relative flex h-9 overflow-hidden rounded-full bg-af-bordure"
      role="img"
      :aria-label="`${match.pays_a.nom} ${etat.points_a} points, ${match.pays_b.nom} ${etat.points_b} points`"
    >
      <div class="flex items-center bg-af-chocolat pl-3 text-[14px]/[1] font-bold tabular-nums text-white transition-[width] duration-700 ease-out" :style="{ width: `${partA}%` }">
        <span v-if="partA >= 12">{{ etat.points_a }}</span>
      </div>
      <div class="flex flex-1 items-center justify-end bg-af-vert pr-3 text-[14px]/[1] font-bold tabular-nums text-white">
        <span v-if="100 - partA >= 12">{{ etat.points_b }}</span>
      </div>
      <span class="absolute inset-y-0 left-1/2 w-px bg-white/70" aria-hidden="true" />
    </div>
    <p class="flex justify-between text-[12px]/[1.4] text-af-atone">
      <span>{{ etat.soutiens_a }} soutien{{ etat.soutiens_a > 1 ? 's' : '' }}</span>
      <span>{{ etat.soutiens_b }} soutien{{ etat.soutiens_b > 1 ? 's' : '' }}</span>
    </p>

    <p v-if="etat.phase === 'sprint'" class="rounded-lg bg-af-live/10 px-3 py-2 text-center text-[13px]/[1.4] font-semibold text-af-live">
      Sprint final : chaque soutien compte double !
    </p>

    <!-- Soutenir : une fois par match, sans retour en arrière. -->
    <div v-if="enJeu && !etat.mon_camp" class="grid grid-cols-2 gap-2">
      <button
        type="button"
        :disabled="envoi"
        class="min-h-11 rounded-full bg-af-chocolat px-3 text-[14px]/[1.2] font-extrabold text-white shadow-[0_4px_0_#6e2f10] transition hover:brightness-110 active:translate-y-[3px] active:shadow-[0_1px_0_#6e2f10] disabled:opacity-60 motion-reduce:transition-none"
        @click="$emit('voter', 'a')"
      >
        Soutenir {{ match.pays_a.nom }}
      </button>
      <button
        type="button"
        :disabled="envoi"
        class="min-h-11 rounded-full bg-af-vert px-3 text-[14px]/[1.2] font-extrabold text-white shadow-[0_4px_0_#145214] transition hover:brightness-110 active:translate-y-[3px] active:shadow-[0_1px_0_#145214] disabled:opacity-60 motion-reduce:transition-none"
        @click="$emit('voter', 'b')"
      >
        Soutenir {{ match.pays_b.nom }}
      </button>
    </div>
    <p v-else-if="etat.mon_camp" class="text-center text-[13px]/[1.4] text-af-corps">
      Vous soutenez <strong :class="etat.mon_camp === 'a' ? 'text-af-chocolat' : 'text-af-vert'">{{ etat.mon_camp === 'a' ? match.pays_a.nom : match.pays_b.nom }}</strong>.
    </p>
    <p v-if="etat.phase === 'termine'" class="text-center text-[15px]/[1.4] font-semibold text-af-encre">
      <template v-if="etat.vainqueur">Victoire de {{ etat.vainqueur === 'a' ? match.pays_a.nom : match.pays_b.nom }} !</template>
      <template v-else>Match nul.</template>
    </p>
  </div>
</template>

<script setup lang="ts">
import type { CampDirect, EtatMatchAPI, MatchPublicAPI } from '~/composables/useDirect'
import { drapeau, formatChrono } from '~/composables/useDirect'

const props = defineProps<{
  match: MatchPublicAPI
  etat: EtatMatchAPI
  /** Secondes restantes avant le début (à venir) ou la fin (en jeu). */
  restant: number
  envoi?: boolean
  compacte?: boolean
}>()
defineEmits<{ voter: [camp: CampDirect] }>()

const enJeu = computed(() => props.etat.phase === 'en_cours' || props.etat.phase === 'sprint')

/** Sans voix, la barre reste au milieu. */
const partA = computed(() => {
  const total = props.etat.points_a + props.etat.points_b
  return total === 0 ? 50 : Math.round((props.etat.points_a / total) * 100)
})

const etiquette = computed(() => {
  switch (props.etat.phase) {
    case 'a_venir': return { texte: `Dans ${formatChrono(props.restant)}`, classe: 'bg-af-fond text-af-corps' }
    case 'en_cours': return { texte: `Direct · ${formatChrono(props.restant)}`, classe: 'bg-af-live text-white' }
    case 'sprint': return { texte: `Sprint · ${formatChrono(props.restant)}`, classe: 'bg-af-live text-white' }
    case 'termine': return { texte: 'Terminé', classe: 'bg-af-encre text-white' }
    default: return { texte: 'Annulé', classe: 'bg-af-bordure text-af-corps' }
  }
})
</script>
