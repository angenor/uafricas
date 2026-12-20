<template>
  <!-- Décorative : le nom accessible vient du texte ou de l'`aria-label` voisin. -->
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.75"
    stroke-linecap="round"
    stroke-linejoin="round"
    class="shrink-0"
    aria-hidden="true"
  >
    <path v-for="(d, i) in ICONES_MENU[nom]" :key="i" :d="d" />
  </svg>
</template>

<script setup lang="ts">
import { ICONES_MENU, type NomIconeMenu } from '~/utils/iconesMenu'

defineProps<{ nom: NomIconeMenu }>()
</script>
