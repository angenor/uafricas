<script setup lang="ts">
import { MOTIFS_SIGNALEMENT_MEDIA } from '~/composables/useMediaSocial'

/** Signalement d'un contenu média (chaîne, station, émission, épisode). */
defineProps<{
  isOpen: boolean
  /** Titre du contenu visé, rappelé au membre avant qu'il ne confirme. */
  titre: string
}>()

defineEmits<{
  (e: 'close'): void
  (e: 'submit', payload: { motif: string, description: string }): void
}>()

const { t } = useI18n()
const libelle = useLibelleMedia()
/** Motifs traduits ; les valeurs envoyées à l'API restent celles de `MOTIFS_SIGNALEMENT_MEDIA`. */
const motifs = computed(() => MOTIFS_SIGNALEMENT_MEDIA.map(m => ({ value: m.value, label: libelle('motif_signalement', m.value) })))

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
    :titre="t('media.signaler.titre')"
    :motifs="motifs"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t keypath="media.signaler.vous_signalez" scope="global">
      <template #titre><strong class="font-bold text-af-encre">{{ titre }}</strong></template>
    </i18n-t>

  </AfricansModaleSignalement>
</template>
