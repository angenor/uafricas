<template>
  <!--
    Limite entre le Maroc et le Sahara occidental, en POINTILLÉ comme sur la
    carte des Nations Unies (demande d'Issa du 2026-12-03 : ne prendre parti
    ni pour le Maroc ni pour l'Algérie). Le Sahara occidental reste un
    territoire distinct, ni rattaché au Maroc ni présenté comme un État.

    Les frontières de nos cartes sont des traits pleins (le contour de chaque
    pays). Ici, on recouvre ce trait par une bande de chaque pays, peinte avec
    SA couleur, puis on retrace la limite en tirets : les vides laissent voir
    les deux pays, comme ailleurs entre deux pays.
  -->
  <g pointer-events="none" aria-hidden="true">
    <defs>
      <clipPath :id="idBande">
        <rect :x="LIMITE.x1" :y="LIMITE.y - epaisseur" :width="LIMITE.x2 - LIMITE.x1 - epaisseur / 2" :height="epaisseur * 2" />
      </clipPath>
    </defs>
    <path
      v-for="iso in ['ma', 'eh']"
      :key="iso"
      :d="CONTOURS[iso]"
      :fill="remplissage(iso)"
      :class="[classeTrait, classe?.(iso)]"
      style="stroke: none"
      :clip-path="`url(#${idBande})`"
    />
    <line
      :class="[classeTrait, classe?.('ma'), classe?.('eh')]"
      :x1="LIMITE.x1" :y1="LIMITE.y" :x2="LIMITE.x2" :y2="LIMITE.y"
      :stroke="trait"
      :stroke-width="epaisseur"
      :stroke-dasharray="`${epaisseur * 1.8} ${epaisseur * 1.4}`"
    />
  </g>
</template>

<script setup lang="ts">
import World from '@svg-maps/world'

withDefaults(defineProps<{
  /** Couleur de remplissage d'un pays, la même fonction que la carte. */
  remplissage: (iso: string) => string
  /** Classes d'un pays, si la carte en pose (états de jeu…). */
  classe?: (iso: string) => unknown
  epaisseur?: number
  trait?: string
  /**
   * Classe des contours de la carte (`map-path`) : les pages qui en changent
   * le trait (carte de nuit, puzzle aux frontières cachées) changent aussi
   * celui-ci. Les bandes la portent pour les mêmes couleurs, sans trait.
   */
  classeTrait?: string
}>(), { epaisseur: 0.5, trait: '#fff', classe: undefined, classeTrait: undefined })

/**
 * Limite commune aux contours `ma` et `eh` de `@svg-maps/world` : un segment
 * horizontal (27° 40′ N) de la côte atlantique au coin algérien, calculé une
 * fois depuis les deux tracés.
 */
const LIMITE = { x1: 437.913, x2: 450.526, y: 382.61 }

const CONTOURS: Record<string, string> = Object.fromEntries(
  (World.locations as Array<{ id: string, path: string }>)
    .filter(l => l.id === 'ma' || l.id === 'eh')
    .map(l => [l.id, l.path]),
)

const idBande = `bande-sahara-${useId().replace(/[^a-zA-Z0-9_-]/g, '')}`
</script>
