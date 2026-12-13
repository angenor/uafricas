<script setup lang="ts">
/**
 * Avertissement de phase de test : Tailwind v4 pur (Principe VI).
 *
 * Ouvrir un parcours de paiement sans dire qu'aucun argent ne circule serait
 * trompeur : le membre croirait soutenir financièrement un auteur. Ce bandeau
 * doit donc précéder toute étape de paiement, jamais la suivre.
 *
 * Il dit aussi qu'un cadeau simulé ne rapporte aucun point (le serveur ne les
 * crédite pas : l'offreur choisissant l'issue du paiement, ce serait des points
 * gratuits), et que les cagnottes simulées seront purgées à la mise en service
 * de l'encaissement réel.
 */
const { t } = useI18n()

withDefaults(defineProps<{
  /** `false` masque entièrement le bandeau (paiement réel branché). */
  simule?: boolean
  /** Version compacte, pour un encart déjà dense. */
  compact?: boolean
}>(), {
  simule: true,
  compact: false,
})
</script>

<template>
  <div
    v-if="simule"
    class="flex items-start gap-3 rounded-lg border border-af-or/40 bg-af-or/15 text-af-chocolat"
    :class="compact ? 'px-3 py-2' : 'px-4 py-3'"
    role="status"
  >
    <font-awesome-icon
      icon="fa-solid fa-triangle-exclamation"
      class="mt-0.5 shrink-0 text-af-chocolat"
    />
    <div :class="compact ? 'text-[11px] leading-relaxed' : 'text-xs leading-relaxed'">
      <p class="font-semibold">{{ t('engagement.paiement_simule.titre') }}</p>
      <p class="mt-0.5">
        {{ t('engagement.paiement_simule.texte') }}
        <template v-if="!compact">
          Les cadeaux offerts pendant cette phase <strong>ne rapportent aucun point</strong>
          à leur destinataire. Les cagnottes correspondantes seront retirées à la mise en
          service du paiement réel.
        </template>
      </p>
    </div>
  </div>
</template>
