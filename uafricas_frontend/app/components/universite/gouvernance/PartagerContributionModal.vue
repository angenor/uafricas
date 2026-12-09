<script setup lang="ts">
/** Partage d'une contribution de gouvernance sur le mur communautaire. */
defineProps<{ isOpen: boolean, titre: string }>()

defineEmits<{ (e: 'close'): void, (e: 'submit', legende: string): void }>()

const { t } = useI18n()

const coquille = ref<{ setLoading: (v: boolean) => void, setError: (m: string) => void, setSuccess: () => void } | null>(null)
defineExpose({
  setLoading: (v: boolean) => coquille.value?.setLoading(v),
  setError: (m: string) => coquille.value?.setError(m),
  setSuccess: () => coquille.value?.setSuccess(),
})
</script>

<template>
  <AfricansModalePartage
    ref="coquille"
    :is-open="isOpen"
    :titre="t('universite.gouvernance.partage.titre_modale')"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t scope="global" keypath="universite.gouvernance.partage.vous_partagez" tag="span">
      <template #titre><strong class="font-bold text-af-encre">« {{ titre }} »</strong></template>
    </i18n-t>
  </AfricansModalePartage>
</template>
