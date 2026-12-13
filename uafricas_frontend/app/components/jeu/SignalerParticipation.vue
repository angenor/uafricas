<template>
  <span class="inline-flex">
    <button
      type="button"
      class="inline-flex items-center gap-1 text-[12px]/[1.3] text-af-atone hover:text-af-live focus-visible:outline-2 focus-visible:outline-af-chocolat"
      :aria-label="fait ? t('jeu.signaler_participation.photo_signalee') : t('jeu.signaler_participation.titre')"
      :disabled="fait"
      @click.stop="ouvert = true"
    >
      <font-awesome-icon icon="fa-solid fa-flag" />
      {{ fait ? t('jeu.signaler_participation.signalee') : t('commun.actions.signaler') }}
    </button>
    <AfricansModaleSignalement
      :is-open="ouvert"
      :titre="t('jeu.signaler_participation.titre')"
      :motifs="MOTIFS"
      @close="ouvert = false"
      @submit="envoyer"
    />
    <span v-if="erreur" class="ms-2 text-[12px] text-af-live" role="alert">{{ erreur }}</span>
  </span>
</template>

<script setup lang="ts">
import { messageErreurJeu } from '~/composables/useJeu'

/**
 * Signaler une photo de concours (feature 014, US9). Une fois par membre ; au
 * 11ᵉ signalement distinct, la photo est suspendue et l'équipe la relit.
 */
const props = defineProps<{ concoursId: string, participationId: string }>()

const { t } = useI18n()

const CODES_MOTIF = ['inapproprie', 'mineur', 'hors_sujet', 'plagiat', 'autre'] as const
const MOTIFS = computed(() => CODES_MOTIF.map(value => ({ value, label: t(`jeu.signaler_participation.motifs.${value}`) })))

const { signaler } = useConcours()
const ouvert = ref(false)
const fait = ref(false)
const erreur = ref('')

const envoyer = async ({ motif, description }: { motif: string, description: string }) => {
  erreur.value = ''
  // Le motif part en texte dans le signalement relu par l'équipe : toujours en
  // français, quelle que soit la langue affichée.
  const libelle = (CODES_MOTIF as readonly string[]).includes(motif)
    ? t(`jeu.signaler_participation.motifs.${motif}`, {}, { locale: 'fr' })
    : motif
  try {
    await signaler(props.concoursId, props.participationId, description ? `${libelle} : ${description}` : libelle)
    fait.value = true
    ouvert.value = false
  }
  catch (e) {
    ouvert.value = false
    erreur.value = messageErreurJeu(e, t('jeu.signalement.echec'))
  }
}
</script>
