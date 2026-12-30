<script setup lang="ts">
/** La fenêtre du site, avec le style d'Afroconnect à l'intérieur (elle s'ouvre hors de la page). */
defineProps<{ titre: string, large?: boolean }>()
const ouverte = defineModel<boolean>({ required: true })
/**
 * La fenêtre du site ne pose Échap, le focus et le blocage du défilement qu'au
 * PASSAGE à l'ouverture. Plusieurs des nôtres naissent déjà ouvertes (`v-if`) :
 * on ne la lui annonce donc qu'une fois montée.
 */
const montee = ref(false)
let avant: HTMLElement | null = null
onMounted(() => { avant = document.activeElement as HTMLElement | null; montee.value = true })
/** Retirée d’un coup par son `v-if`, elle rend le clavier au bouton qui l’a ouverte. */
onUnmounted(() => { if (avant?.isConnected) avant.focus() })
</script>

<template>
  <AfricansModale :model-value="montee && ouverte" :titre="titre" ton="chocolat" :taille="large ? 'large' : 'normale'" @update:model-value="v => ouverte = v"><div class="azm afc dans"><slot /></div></AfricansModale>
</template>
