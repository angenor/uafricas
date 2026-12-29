<script setup lang="ts">
import type { DonneesCarte, LangueCarte } from './donnees'
import { useTextesCarte } from './textes'
import VignetteLangue from './VignetteLangue.vue'

defineProps<{ donnees: DonneesCarte, langue: LangueCarte }>()
const { lieuDe } = useTextesCarte()
</script>

<template>
  <button type="button" class="ac-ligne">
    <VignetteLangue :donnees="donnees" :langue="langue" />
    <span><b>{{ langue.nom }}</b><small>{{ lieuDe(langue) }}</small></span>
  </button>
</template>
