<template>
  <!-- La Fresque d'Afrique dans le fil (feature 019) : ouverte, on invite à
       poser son pixel ; la veille, on annonce l'ouverture. -->
  <NuxtLink
    :id="`carte-jeu-${carte.id}`"
    :to="`/activites/fresques/${carte.fresque.id}`"
    class="flex scroll-mt-24 items-center gap-4 overflow-hidden rounded-[10px] border bg-af-surface p-4 transition hover:border-af-chocolat"
    :class="carte.phase === 'ouverte' ? 'border-af-chocolat' : 'border-af-bordure'"
  >
    <span class="grid size-14 shrink-0 grid-cols-4 overflow-hidden rounded-lg" aria-hidden="true">
      <span v-for="(c, i) in mosaique" :key="i" :style="{ backgroundColor: c }" />
    </span>
    <span class="min-w-0 flex-1">
      <span class="block text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">
        Fresque d'Afrique · {{ carte.phase === 'ouverte' ? 'ouverte' : 'bientôt' }}
      </span>
      <span class="block text-[16px]/[1.3] font-bold text-af-encre">{{ carte.fresque.titre }}</span>
      <span class="block text-[13px]/[1.4] text-af-corps">
        <template v-if="carte.phase === 'ouverte'">{{ carte.participants }} artiste{{ carte.participants > 1 ? 's' : '' }} · posez votre pixel, un toutes les {{ carte.fresque.delai_pose_s }} s</template>
        <template v-else>Ouverture le {{ new Date(carte.fresque.debut_at).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' }) }}</template>
      </span>
    </span>
    <font-awesome-icon icon="fa-solid fa-paintbrush" class="shrink-0 text-af-chocolat" />
  </NuxtLink>
</template>

<script setup lang="ts">
import type { FresqueAPI, PhaseFresque } from '~/composables/useJeuEvenements'
import { PALETTE_FRESQUE } from '~/composables/useJeuEvenements'

defineProps<{ carte: { id: string, fresque: FresqueAPI, phase: PhaseFresque, fin_at: string, participants: number } }>()

/** Une petite mosaïque décorative, toujours la même. */
const mosaique = [5, 6, 8, 10, 12, 7, 5, 14, 10, 0, 6, 12, 8, 5, 13, 6].map(i => PALETTE_FRESQUE[i])
</script>
