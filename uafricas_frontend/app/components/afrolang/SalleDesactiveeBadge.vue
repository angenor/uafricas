<script setup lang="ts">
// Badge "Désactivée par administration", Tailwind v4 pur (principe VI).
// Feature 001-ressources-fermeture-session, US2, T054.

interface Props {
  /** Information de désactivation. Si null/undefined, le composant ne s'affiche pas. */
  desactivation: {
    desactivee_at: string
    motif: string | null
  } | null
  /** Mode compact pour insertion dans une card (icône seule). */
  compact?: boolean
}

const props = withDefaults(defineProps<Props>(), { compact: false })

const motifTooltip = computed(() => props.desactivation?.motif ?? '')
const { t } = useI18n()
const tooltipFallback = computed(() => t('afrolang.salle_desactivee.libelle'))
</script>

<template>
  <span
    v-if="desactivation"
    class="inline-flex items-center gap-1.5 rounded-full border-2 border-af-faux/40 bg-af-faux/10 px-2.5 py-1 text-xs font-semibold text-af-faux"
    :title="motifTooltip || tooltipFallback"
  >
    <font-awesome-icon :icon="['fas', 'ban']" class="h-3 w-3" />
    <span v-if="!compact">{{ $t('afrolang.salle_desactivee.libelle') }}</span>
  </span>
</template>
