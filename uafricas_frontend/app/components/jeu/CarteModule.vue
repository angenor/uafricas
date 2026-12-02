<template>
  <!-- Carte d'un module ouvert au jeu. Un module qui n'a pas encore de quoi
       composer une partie n'est pas masqué (FR-005) : ses épreuves naissent des
       contenus publiés dans le module, la carte invite donc à y contribuer
       plutôt qu'à attendre un « bientôt disponible » sans issue. -->
  <NuxtLink
    :to="module.disponible ? `/activites/${module.code}` : module.route"
    class="flex items-center gap-4 rounded-[10px] border bg-af-surface p-5 transition hover:border-af-chocolat focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
    :class="module.disponible ? 'border-af-bordure' : 'border-dashed border-af-bordure'"
  >
    <span
      class="grid size-12 shrink-0 place-items-center rounded-full"
      :class="module.disponible ? 'bg-af-chocolat/10 text-af-chocolat' : 'bg-af-bordure/60 text-af-atone'"
    >
      <font-awesome-icon :icon="`fa-solid fa-${module.icone || 'gamepad'}`" class="text-xl" />
    </span>
    <span class="min-w-0 flex-1">
      <span class="block truncate text-[17px]/[1.4] font-bold text-af-encre">{{ module.libelle }}</span>
      <span class="block text-[14px]/[1.4] text-af-atone">
        <template v-if="module.disponible">
          {{ module.epreuves_jouables }} épreuve{{ module.epreuves_jouables > 1 ? 's' : '' }}
        </template>
        <template v-else>
          En préparation : <span class="font-semibold text-af-chocolat">contribuez pour l'ouvrir</span>
        </template>
      </span>
    </span>
    <font-awesome-icon
      :icon="module.disponible ? 'fa-solid fa-chevron-right' : 'fa-solid fa-plus'"
      class="shrink-0 text-af-atone"
    />
  </NuxtLink>
</template>

<script setup lang="ts">
import type { ModuleJeuAPI } from '~/composables/useJeu'

defineProps<{ module: ModuleJeuAPI }>()
</script>
