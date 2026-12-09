<template>
  <button
    v-if="!signalee"
    type="button"
    class="inline-flex items-center gap-2 text-[14px]/[1.4] text-af-atone underline-offset-2 transition hover:text-af-chocolat hover:underline"
    @click="ouverte = true"
  >
    <font-awesome-icon icon="fa-solid fa-flag" />
    {{ t('jeu.signaler_epreuve.titre') }}
  </button>
  <span v-else class="inline-flex items-center gap-2 text-[14px]/[1.4] text-af-atone">
    <font-awesome-icon icon="fa-solid fa-circle-check" class="text-af-vert" />
    {{ t('jeu.signaler_epreuve.signalee') }}
  </span>

  <AfricansModaleSignalement
    ref="modale"
    :is-open="ouverte"
    :titre="t('jeu.signaler_epreuve.titre')"
    :motifs="MOTIFS"
    @close="ouverte = false"
    @submit="envoyer"
  />
</template>

<script setup lang="ts">
import { messageErreurJeu } from '~/composables/useJeu'

/**
 * Signalement d'une épreuve par le membre qui vient d'y répondre : la réponse
 * donnée pour bonne est fausse, l'énoncé est ambigu, le contenu est déplacé.
 * Une seule fois par épreuve ; un signalement confirmé par l'équipe rapporte de
 * la réputation.
 */
const props = defineProps<{ epreuveId: string }>()

// Les valeurs sont celles du CHECK `ck_signalement_epreuve_motif`.
const { t } = useI18n()

const MOTIFS = computed(() => (['reponse_erronee', 'enonce_ambigu', 'contenu_deplace', 'autre'] as const)
  .map(value => ({ value, label: t(`jeu.signaler_epreuve.motifs.${value}`) })))

const { signalerEpreuve } = useJeu()

const ouverte = ref(false)
const signalee = ref(false)
const modale = ref<{
  setLoading: (v: boolean) => void
  setError: (m: string) => void
  setSuccess: (m: string) => void
} | null>(null)

const envoyer = async ({ motif, description }: { motif: string, description: string }) => {
  modale.value?.setLoading(true)
  try {
    await signalerEpreuve(props.epreuveId, motif, description)
    signalee.value = true
    modale.value?.setSuccess(t('jeu.signaler_epreuve.merci'))
  }
  catch (e) {
    modale.value?.setError(messageErreurJeu(e, t('jeu.signalement.echec')))
  }
}
</script>
