<template>
  <!-- Panneau de modération (organisateur uniquement). Demandes de parole →
       promouvoir ; participants présents → rétrograder / retirer. Tailwind v4 pur. -->
  <aside class="flex w-full max-w-xs flex-col border-s border-af-encre bg-af-encre/95">
    <div class="flex items-center justify-between border-b border-af-encre px-4 py-2">
      <span class="flex items-center gap-2 text-sm font-semibold text-af-surface">
        <font-awesome-icon :icon="['fas', 'shield-halved']" class="h-4 w-4 text-af-or" />
        {{ t('evenements.direct.moderation.titre') }}
      </span>
      <button type="button" class="text-af-atone hover:text-white" :aria-label="t('commun.actions.fermer')" @click="emit('fermer')">
        <font-awesome-icon :icon="['fas', 'xmark']" class="h-4 w-4" />
      </button>
    </div>

    <div class="flex-1 overflow-y-auto px-4 py-3">
      <!-- Demandes de parole -->
      <div class="mb-5">
        <h4 class="mb-2 flex items-center gap-2 text-xs font-bold uppercase tracking-wide text-af-or">
          <font-awesome-icon :icon="['fas', 'hand']" class="h-3.5 w-3.5" />
          {{ t('evenements.direct.moderation.demandes') }}
          <span v-if="demandes.length" class="rounded-full bg-af-or px-1.5 text-[10px] text-white">{{ demandes.length }}</span>
        </h4>
        <p v-if="demandes.length === 0" class="text-xs text-af-atone">{{ t('evenements.direct.moderation.aucune_demande') }}</p>
        <ul class="space-y-2">
          <li
            v-for="d in demandes"
            :key="d.utilisateur_id"
            class="flex items-center justify-between gap-2 rounded-lg bg-af-encre/60 px-3 py-2"
          >
            <span class="min-w-0 truncate text-sm text-af-surface">{{ d.nom }}</span>
            <button
              type="button"
              class="shrink-0 rounded-md bg-custom-green px-2.5 py-1 text-xs font-semibold text-white transition hover:brightness-110"
              @click="emit('promouvoir', d.utilisateur_id)"
            >
              {{ t('evenements.direct.moderation.promouvoir') }}
            </button>
          </li>
        </ul>
      </div>

      <!-- Participants présents -->
      <div>
        <h4 class="mb-2 flex items-center gap-2 text-xs font-bold uppercase tracking-wide text-af-atone-2">
          <font-awesome-icon :icon="['fas', 'users']" class="h-3.5 w-3.5" />
          {{ t('evenements.direct.moderation.participants') }}
        </h4>
        <p v-if="participants.length === 0" class="text-xs text-af-atone">{{ t('evenements.direct.moderation.aucun_participant') }}</p>
        <ul class="space-y-2">
          <li
            v-for="p in participants"
            :key="p.identity"
            class="flex items-center justify-between gap-2 rounded-lg bg-af-encre/40 px-3 py-2"
          >
            <span class="flex min-w-0 flex-col">
              <span class="truncate text-sm text-af-surface">{{ p.nom }}</span>
              <span class="text-[10px] uppercase tracking-wide" :class="p.role === 'intervenant' ? 'text-custom-green' : 'text-af-atone'">
                {{ p.role === 'intervenant' ? t('evenements.direct.roles.intervenant') : t('evenements.direct.roles.spectateur') }}
              </span>
            </span>
            <div class="flex shrink-0 items-center gap-1">
              <button
                v-if="p.role === 'intervenant'"
                type="button"
                class="rounded-md bg-af-encre px-2 py-1 text-xs font-medium text-white transition hover:bg-af-atone"
                :title="t('evenements.direct.moderation.retrograder_titre')"
                @click="emit('retrograder', p.identity)"
              >
                {{ t('evenements.direct.moderation.retrograder') }}
              </button>
              <button
                type="button"
                class="rounded-md bg-af-faux/80 px-2 py-1 text-xs font-medium text-white transition hover:bg-af-faux"
                :title="t('evenements.direct.moderation.retirer_titre')"
                @click="emit('retirer', p.identity)"
              >
                {{ t('commun.actions.retirer') }}
              </button>
            </div>
          </li>
        </ul>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import type { DemandeParole } from '~/composables/useEvenements'

export interface ParticipantModeration {
  identity: string
  nom: string
  role: 'organisateur' | 'intervenant' | 'spectateur'
}

defineProps<{
  demandes: DemandeParole[]
  participants: ParticipantModeration[]
}>()

const emit = defineEmits<{
  promouvoir: [uid: string]
  retrograder: [uid: string]
  retirer: [uid: string]
  fermer: []
}>()

const { t } = useI18n()
</script>
