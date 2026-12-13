<template>
  <div class="relative">
    <!-- Ligne verticale -->
    <div class="absolute left-4 top-0 bottom-0 w-0.5 bg-af-bordure" />

    <!-- Sessions -->
    <div class="space-y-6">
      <div
        v-for="session in sessions"
        :key="session.id"
        class="relative ps-10"
      >
        <!-- Point sur la timeline -->
        <div
          class="absolute left-2.5 w-3 h-3 rounded-full border-2 border-white"
          :class="dotClass(session.etat)"
        />

        <AfrolangSessionCard :session="session" />
      </div>
    </div>

    <!-- Vide -->
    <div v-if="sessions.length === 0" class="text-center py-8 text-af-atone">
      <font-awesome-icon :icon="['fas', 'video']" class="w-8 h-8 text-af-atone-2 mb-3" />
      <p>{{ $t('afrolang.sessions.aucune') }}</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { EtatSession, SessionAPI } from '~/composables/useAfrolang'

defineProps<{
  sessions: SessionAPI[]
}>()

const dotClass = (etat: EtatSession): string => {
  switch (etat) {
    case 'en_cours': return 'bg-af-vert'
    case 'planifiee': return 'bg-af-indigo'
    case 'terminee': return 'bg-af-atone'
    case 'annulee': return 'bg-af-faux'
    default: return 'bg-af-bordure'
  }
}
</script>
