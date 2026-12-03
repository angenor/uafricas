<template>
  <!-- La Journée d'un pays dans le fil (feature 019) : l'annonce la veille,
       « C'est aujourd'hui » le jour J. -->
  <NuxtLink
    :id="`carte-jeu-${carte.id}`"
    :to="`/activites/journees/${carte.journee.id}`"
    class="relative block scroll-mt-24 overflow-hidden rounded-[10px] bg-gradient-to-br from-af-orange to-af-chocolat p-5 text-white transition hover:brightness-105"
  >
    <span class="pointer-events-none absolute -right-2 -top-4 text-[96px]/[1] opacity-25" aria-hidden="true">{{ drapeau(carte.journee.code_iso2) }}</span>
    <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-white/85">
      {{ carte.phase === 'aujourdhui' ? 'C\'est aujourd\'hui' : 'Demain' }} · Journée d'un pays
    </p>
    <h3 class="mt-1 text-[20px]/[1.25] font-bold">{{ carte.journee.titre }}</h3>
    <p class="mt-1 max-w-md text-[14px]/[1.5] text-white/90">{{ carte.journee.accroche }}</p>
    <p class="mt-3 inline-flex items-center gap-2 rounded-full bg-white/20 px-3 py-1 text-[13px]/[1.3] font-semibold">
      <font-awesome-icon icon="fa-solid fa-bolt" />
      Score ×{{ carte.journee.multiplicateur }} sur le {{ carte.journee.pays }}{{ carte.phase === 'aujourdhui' ? ' jusqu\'à minuit' : ' demain' }}
    </p>
  </NuxtLink>
</template>

<script setup lang="ts">
import type { JourneeAPI, PhaseJournee } from '~/composables/useJeuEvenements'
import { drapeau } from '~/composables/useDirect'

defineProps<{ carte: { id: string, journee: JourneeAPI, phase: PhaseJournee } }>()
</script>
