<template>
  <div aria-live="polite">
    <div
      class="h-2 overflow-hidden rounded-full bg-af-bordure"
      role="progressbar"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-valuenow="pourcent"
      :aria-label="t('africalive.formulaire.envoi', { n: pourcent })"
    >
      <div class="h-full bg-af-chocolat transition-[width] duration-200 ease-out" :style="{ width: `${pourcent}%` }" />
    </div>
    <p class="mt-2 text-[13px]/[1.4] text-af-corps tabular-nums">
      {{ t('africalive.formulaire.envoi', { n: pourcent }) }}
      <span class="text-af-atone">{{ t('africalive.formulaire.ne_pas_fermer') }}</span>
    </p>
  </div>
</template>

<script setup lang="ts">
defineProps<{ pourcent: number }>()
const { t } = useI18n()

// Quitter la page coupe l'envoi : le navigateur demande confirmation.
const retenir = (e: BeforeUnloadEvent) => e.preventDefault()
onMounted(() => window.addEventListener('beforeunload', retenir))
onBeforeUnmount(() => window.removeEventListener('beforeunload', retenir))
</script>
