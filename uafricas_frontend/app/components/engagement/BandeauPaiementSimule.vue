<script setup lang="ts">
/**
 * Avertissement de phase de test : Tailwind v4 pur (Principe VI).
 *
 * Ouvrir un parcours de paiement sans dire qu'aucun argent ne circule serait
 * trompeur : le membre croirait soutenir financièrement un auteur. Ce bandeau
 * doit donc précéder toute étape de paiement, jamais la suivre.
 *
 * Il mentionne aussi la purge à venir : les points obtenus par cadeau simulé
 * seront retirés à la mise en service de l'encaissement réel. Le dire à
 * l'avance est la seule façon que cette purge ne soit pas ressentie comme une
 * sanction arbitraire.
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
    class="flex items-start gap-3 rounded-xl border border-amber-200 bg-amber-50 text-amber-900"
    :class="compact ? 'px-3 py-2' : 'px-4 py-3'"
    role="status"
  >
    <font-awesome-icon
      icon="fa-solid fa-triangle-exclamation"
      class="mt-0.5 shrink-0 text-amber-600"
    />
    <div :class="compact ? 'text-[11px] leading-relaxed' : 'text-xs leading-relaxed'">
      <p class="font-semibold">{{ t('engagement.paiement_simule.titre') }}</p>
      <p class="mt-0.5">
        {{ t('engagement.paiement_simule.texte') }}
        <template v-if="!compact">
          <i18n-t scope="global" keypath="engagement.paiement_simule.purge" tag="span">
            <template #retires><strong>{{ t('engagement.paiement_simule.retires') }}</strong></template>
          </i18n-t>
        </template>
      </p>
    </div>
  </div>
</template>
