<script setup lang="ts">
/**
 * Signalement d'un profil de membre.
 *
 * Quatre modales de signalement portaient la même mécanique ; seuls les
 * motifs et la phrase d'accroche les distinguaient.
 */
defineProps<{ isOpen: boolean, profilNom: string, profilPrenom: string }>()

defineEmits<{
  (e: 'close'): void
  (e: 'submit', payload: { motif: string, description: string }): void
}>()

const { t } = useI18n()

// La valeur part à l'API telle quelle ; seul le libellé est traduit.
const VALEURS_MOTIFS = ['faux_profil', 'arnaque', 'usurpation', 'harcelement', 'contenu_abusif', 'autre'] as const
const MOTIFS = computed(() => VALEURS_MOTIFS.map(value => ({ value, label: t(`profil.signaler.motifs.${value}`) })))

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
    :titre="t('profil.signaler.titre')"
    :motifs="MOTIFS"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t scope="global" keypath="profil.signaler.texte" tag="span">
      <template #nom>
        <strong class="font-bold text-af-encre">{{ profilPrenom }} {{ profilNom }}</strong>
      </template>
    </i18n-t>
  </AfricansModaleSignalement>
</template>
