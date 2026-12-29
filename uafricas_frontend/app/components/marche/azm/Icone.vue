<script setup lang="ts">
/** Icône Tabler d'AfroZmarket (`nom`) ou pictogramme d'une filière (`filiere`). Toujours décorative : le texte est à côté. */
import { ICONES, ICONES_FILIERE } from '~/marche/icones'

const props = defineProps<{ nom?: string, filiere?: string | null }>()
const trace = computed(() => (props.filiere !== undefined ? ICONES_FILIERE[props.filiere ?? ''] ?? ICONES.package : ICONES[props.nom ?? '']) ?? '')
</script>

<template>
  <svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path :d="trace" /></svg>
</template>
