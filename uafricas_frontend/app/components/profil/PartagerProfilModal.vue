<script setup lang="ts">
/**
 * Partage d'un profil sur le mur communautaire.
 *
 * Cette modale et `UniversiteGouvernancePartagerContributionModal` étaient
 * IDENTIQUES à quatre phrases près, 145 lignes chacune. Elles se réduisent à
 * ce qui les distingue vraiment ; la coquille est commune.
 */
defineProps<{ isOpen: boolean, profilNom: string, profilPrenom: string }>()

defineEmits<{ (e: 'close'): void, (e: 'submit', legende: string): void }>()

const { t } = useI18n()

// Les pages pilotent l'envoi par `ref` : la référence est relayée telle quelle.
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
    :titre="t('profil.partager.titre')"
    :succes-texte="t('profil.partager.succes')"
    @close="$emit('close')"
    @submit="$emit('submit', $event)"
  >
    <i18n-t scope="global" keypath="profil.partager.texte" tag="span">
      <template #nom>
        <strong class="font-bold text-af-encre">{{ profilPrenom }} {{ profilNom }}</strong>
      </template>
    </i18n-t>
  </AfricansModalePartage>
</template>
