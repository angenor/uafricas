<script setup lang="ts">
import type { RouteLocationRaw } from 'vue-router'
import { NuxtLink } from '#components'
/** Pastille d'un choix (thème, lieu, avec qui…). */
defineProps<{ actif?: boolean, to?: RouteLocationRaw }>()
</script>

<template>
  <component
    :is="to ? NuxtLink : 'button'"
    v-bind="to ? { to, 'aria-current': actif ? 'true' : undefined } : { type: 'button', 'aria-pressed': !!actif }"
    class="inline-flex min-h-11 shrink-0 items-center gap-2 rounded-lg border px-[15px] py-1 text-base leading-tight font-bold transition-colors duration-150"
    :class="actif ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat [&>svg]:text-af-chocolat'"
  >
    <slot />
  </component>
</template>
