<template>
  <!-- Un Grand Quiz dans le fil (feature 018) : l'invitation avant le coup
       d'envoi, l'appel à rejoindre pendant, le podium après. -->
  <article :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border bg-af-surface" :class="enCours ? 'border-af-live' : 'border-af-bordure'">
    <div class="flex items-start gap-3 p-4">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-bolt" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide" :class="enCours ? 'text-af-live' : 'text-af-chocolat'">
          Grand Quiz · {{ libellePhase }}
        </p>
        <h3 class="text-[16px]/[1.35] font-bold text-af-encre">{{ carte.quiz.titre }}</h3>
        <p class="text-[13px]/[1.4] text-af-corps">
          {{ carte.quiz.nombre_questions }} questions, une erreur et c'est fini · {{ carte.inscrits }} participant{{ carte.inscrits > 1 ? 's' : '' }}
        </p>
        <p v-if="carte.phase === 'termine' && carte.resultat?.vainqueurs.length" class="mt-2 text-[14px]/[1.4] text-af-encre">
          <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-chocolat" />
          {{ carte.resultat.vainqueurs.slice(0, 3).map(v => v.nom).join(', ') }}<template v-if="carte.resultat.vainqueurs.length > 3"> et {{ carte.resultat.vainqueurs.length - 3 }} autres</template>
          <span v-if="carte.resultat.pays[0]" class="text-af-atone"> · pays en tête : {{ carte.resultat.pays[0].pays }}</span>
        </p>
      </div>
    </div>
    <p class="border-t border-af-bordure px-4 py-3 text-right text-[13px]/[1.4]">
      <NuxtLink :to="`/activites/quiz/${carte.quiz.id}`" class="font-semibold text-af-chocolat hover:underline">
        {{ carte.phase === 'termine' ? 'Voir les résultats' : enCours ? 'Rejoindre en direct' : 'Je participe' }}
      </NuxtLink>
    </p>
  </article>
</template>

<script setup lang="ts">
import type { PhaseQuiz, ResultatQuizAPI } from '~/composables/useDirect'

const props = defineProps<{
  carte: {
    id: string
    quiz: { id: string, titre: string, debut_at: string, nombre_questions: number }
    phase: PhaseQuiz
    inscrits: number
    resultat?: ResultatQuizAPI
  }
}>()

const enCours = computed(() => props.carte.phase === 'question' || props.carte.phase === 'revelation')
const libellePhase = computed(() => {
  if (enCours.value) return 'en direct'
  if (props.carte.phase === 'termine') return 'terminé'
  return new Date(props.carte.quiz.debut_at).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' })
})
</script>
