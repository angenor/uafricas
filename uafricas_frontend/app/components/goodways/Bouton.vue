<script setup lang="ts">
import type { RouteLocationRaw } from 'vue-router'
import { NuxtLink } from '#components'
/** Bouton de Goodways, plein (un seul par écran) ou bordé ; lien quand `to` est donné. */
defineProps<{ to?: RouteLocationRaw, plein?: boolean, inactif?: boolean }>()
</script>

<template>
  <component
    :is="to ? NuxtLink : 'button'" v-bind="to ? { to } : { type: 'button', disabled: inactif }"
    class="inline-flex min-h-[50px] items-center justify-center gap-2.5 rounded-lg border-2 px-[22px] py-2 text-center text-base leading-tight font-bold transition-colors duration-150 disabled:cursor-default disabled:opacity-40"
    :class="plein ? 'border-transparent bg-af-chocolat text-af-surface enabled:hover:bg-af-chocolat-fonce [a]:hover:bg-af-chocolat-fonce' : 'border-af-bordure bg-af-surface text-af-chocolat hover:border-af-chocolat'"
  >
    <slot />
  </component>
</template>
