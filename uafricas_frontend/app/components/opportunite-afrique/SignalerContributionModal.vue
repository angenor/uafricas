<script setup lang="ts">
/** Signalement d'une contribution Afripulse. */
defineProps<{ isOpen: boolean, libelle: string }>()

defineEmits<{
  (e: 'close'): void
  (e: 'submit', payload: { motif: string, description: string }): void
}>()

const { t } = useI18n()

// La valeur envoyée à l'API reste le code ; seul le libellé suit la langue.
const MOTIFS = computed(() => [
  { value: 'contenu_faux', label: t('opportunite.signalement.motifs.contenu_faux') },
  { value: 'infos_erronees', label: t('opportunite.signalement.motifs.infos_erronees') },
  { value: 'inapproprie', label: t('opportunite.signalement.motifs.inapproprie') },
  { value: 'doublon', label: t('opportunite.signalement.motifs.doublon') },
  { value: 'spam', label: t('opportunite.signalement.motifs.spam') },
  { value: 'autre', label: t('opportunite.signalement.motifs.autre') },
])

const coquille = ref<{ setLoading: (v: boolean) => void, setError: (m: string) => void, setSuccess: (m: string) => void } | null>(null)
defineExpose({
  setLoading: (v: boolean) => coquille.value?.setLoading(v),
  setError: (m: string) => coquille.value?.setError(m),
  setSuccess: (m: string) => coquille.value?.setSuccess(m),
})
</script>

<template>
  <AfricansModaleSignalement
    ref="coquille"
    :is-open="isOpen"
    :titre="t('opportunite.signalement.signaler_contribution')"
    :motifs="MOTIFS"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t scope="global" keypath="opportunite.signalement.vous_signalez" tag="span">
      <template #element>
        <strong class="font-bold text-af-encre">{{ libelle }}</strong>
      </template>
    </i18n-t>
  </AfricansModaleSignalement>
</template>
