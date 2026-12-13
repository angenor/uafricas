<script setup lang="ts">
import type { Invitation } from '~/mocks/collaboration'

defineProps<{
  invitation: Invitation
}>()

const emit = defineEmits<{
  accepter: [id: string]
  refuser: [id: string]
}>()

const { t } = useI18n()
</script>

<template>
  <div class="flex items-center justify-between rounded-lg border border-[var(--color-custom-green)]/30 bg-[var(--color-custom-green)]/5 p-4">
    <div>
      <p class="text-sm font-semibold text-af-encre">
        {{ t('arbre.invitation.invite', { nom: invitation.proprietaire_nom }) }}
      </p>
      <p class="text-xs text-af-atone">
        {{ t('arbre.invitation.permission', { permission: t(`arbre.permission.${invitation.permission}`) }) }}
      </p>
    </div>
    <div class="flex gap-2">
      <button
        class="rounded-lg bg-[var(--color-custom-green)] px-4 py-1.5 text-sm font-semibold text-white transition-colors hover:bg-[var(--color-custom-green)]/90"
        @click="emit('accepter', invitation.id)"
      >
        {{ t('arbre.invitation.accepter') }}
      </button>
      <button
        class="rounded-lg border border-af-bordure px-4 py-1.5 text-sm text-af-corps transition-colors hover:bg-af-fond"
        @click="emit('refuser', invitation.id)"
      >
        {{ t('arbre.invitation.refuser') }}
      </button>
    </div>
  </div>
</template>
