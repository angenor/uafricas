<script setup lang="ts">
/** Signalement d'une salle ou d'une session Afrolang. */
defineProps<{
  isOpen: boolean
  /** Nom de la salle / session affiché dans le texte d'aide. */
  libelle: string
}>()

defineEmits<{
  (e: 'close'): void
  (e: 'submit', payload: { motif: string, description: string }): void
}>()

const { t } = useI18n()
const MOTIFS_CLES = ['propos_haineux', 'harcelement', 'contenu_inapproprie', 'spam', 'hors_sujet', 'autre'] as const
const MOTIFS = computed(() => MOTIFS_CLES.map(value => ({ value, label: t(`afrolang.signalement.motifs.${value}`) })))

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
    :titre="$t('afrolang.signalement.titre')"
    :motifs="MOTIFS"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t scope="global" keypath="afrolang.signalement.texte" tag="span">
      <template #libelle>
        <strong class="font-bold text-af-encre">{{ libelle }}</strong>
      </template>
    </i18n-t>
  </AfricansModaleSignalement>
</template>
