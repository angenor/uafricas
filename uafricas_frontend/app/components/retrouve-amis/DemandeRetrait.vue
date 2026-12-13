<script setup lang="ts">
import type { MotifSignalement } from '~/composables/useRetrouvAmis'

const props = defineProps<{
  slug: string
}>()

const userStore = useUserStore()
const router = useRouter()
const { signalerAvisPublic, demanderRetrait, chargement, erreur } = useRetrouvAmis()
const { t } = useI18n()

// ── Etat local ────────────────────────────────────────────
const formulaireRetraitOuvert = ref(false)
const formulaireSignalementOuvert = ref(false)
const motifRetrait = ref('')
const motifSignalement = ref<MotifSignalement>('contenu_abusif')
const descriptionSignalement = ref('')
const messageSucces = ref('')
const retraitEnvoye = ref(false)
const signalementEnvoye = ref(false)

const emit = defineEmits<{
  (e: 'suspendu'): void
}>()

// `label` = clé de traduction
const motifsSignalement: { value: MotifSignalement; label: string }[] = [
  { value: 'contenu_abusif', label: 'amis.retrait.motif_contenu_abusif' },
  { value: 'usurpation_identite', label: 'amis.motifs.usurpation_identite' },
  { value: 'harcelement', label: 'amis.motifs.harcelement' },
  { value: 'autre', label: 'amis.retrait.motif_autre' },
]

// ── Verifier connexion avant action ───────────────────────
const verifierConnexion = (): boolean => {
  if (!userStore.isAuthenticated) {
    router.push(`/login?redirect=${encodeURIComponent(`/retrouve-amis/public/${props.slug}`)}`)
    return false
  }
  return true
}

// ── Ouvrir formulaire de retrait ──────────────────────────
const ouvrirRetrait = () => {
  if (!verifierConnexion()) return
  formulaireRetraitOuvert.value = true
  formulaireSignalementOuvert.value = false
}

// ── Ouvrir formulaire de signalement ──────────────────────
const ouvrirSignalement = () => {
  if (!verifierConnexion()) return
  formulaireSignalementOuvert.value = true
  formulaireRetraitOuvert.value = false
}

// ── Soumettre demande de retrait ──────────────────────────
const soumettreRetrait = async () => {
  if (!motifRetrait.value.trim()) return

  const resultat = await demanderRetrait(props.slug, motifRetrait.value.trim())
  if (resultat) {
    messageSucces.value = resultat.message
    retraitEnvoye.value = true
    formulaireRetraitOuvert.value = false
    emit('suspendu')
  }
}

// ── Soumettre signalement ─────────────────────────────────
const soumettreSignalement = async () => {
  const resultat = await signalerAvisPublic(props.slug, {
    motif: motifSignalement.value,
    description: descriptionSignalement.value.trim() || undefined,
  })
  if (resultat) {
    messageSucces.value = t('amis.retrait.signalement_enregistre')
    signalementEnvoye.value = true
    formulaireSignalementOuvert.value = false
  }
}

const fermerTout = () => {
  formulaireRetraitOuvert.value = false
  formulaireSignalementOuvert.value = false
}
</script>

<template>
  <div class="mt-8 space-y-4">
    <!-- Message de succes -->
    <div
      v-if="messageSucces"
      class="bg-af-vert/5 border border-af-vert/30 rounded-lg p-4 flex items-start gap-3"
    >
      <font-awesome-icon :icon="['fas', 'circle-check']" class="text-af-vert text-lg mt-0.5 shrink-0" />
      <p class="text-af-vert text-sm">{{ messageSucces }}</p>
    </div>

    <!-- Erreur -->
    <div
      v-if="erreur"
      class="bg-af-live/5 border border-af-live/30 rounded-lg p-4 flex items-start gap-3"
    >
      <font-awesome-icon :icon="['fas', 'circle-exclamation']" class="text-af-live text-lg mt-0.5 shrink-0" />
      <p class="text-af-live text-sm">{{ erreur }}</p>
    </div>

    <!-- Boutons d'action (masques apres envoi) -->
    <div v-if="!retraitEnvoye && !signalementEnvoye" class="flex flex-col sm:flex-row gap-3">
      <!-- Bouton demande de retrait -->
      <button
        type="button"
        class="flex items-center justify-center gap-2 px-5 py-3 bg-af-chocolat text-white font-medium rounded-lg hover:opacity-90 transition-colors text-sm"
        @click="ouvrirRetrait"
      >
        <font-awesome-icon :icon="['fas', 'user-shield']" />
        {{ t('amis.retrait.bouton_retrait') }}
      </button>

      <!-- Bouton signalement -->
      <button
        type="button"
        class="flex items-center justify-center gap-2 px-5 py-3 border border-af-bordure text-af-corps font-medium rounded-lg hover:bg-af-fond transition-colors text-sm"
        @click="ouvrirSignalement"
      >
        <font-awesome-icon :icon="['fas', 'flag']" />
        {{ t('amis.retrait.signaler') }}
      </button>
    </div>

    <!-- Formulaire demande de retrait -->
    <div
      v-if="formulaireRetraitOuvert"
      class="bg-af-surface border border-af-bordure rounded-lg shadow-sm p-6 space-y-4"
    >
      <div class="flex items-center justify-between">
        <h3 class="text-lg font-semibold text-af-encre">
          {{ t('amis.retrait.titre_retrait') }}
        </h3>
        <button type="button" class="text-af-atone-2 hover:text-af-corps" :aria-label="t('commun.actions.fermer')" @click="fermerTout">
          <font-awesome-icon :icon="['fas', 'xmark']" class="text-xl" />
        </button>
      </div>

      <div class="bg-af-chocolat/5 border border-af-chocolat/20 rounded-lg p-3">
        <p class="text-af-chocolat text-sm">
          <font-awesome-icon :icon="['fas', 'circle-info']" class="me-1" />
          {{ t('amis.retrait.info_retrait') }}
        </p>
      </div>

      <div>
        <label for="motif-retrait" class="block text-sm font-medium text-af-corps mb-1">
          {{ t('amis.retrait.expliquez') }} <span class="text-af-live">*</span>
        </label>
        <textarea
          id="motif-retrait"
          v-model="motifRetrait"
          rows="4"
          class="w-full rounded-lg border border-af-bordure px-4 py-3 text-sm text-af-encre placeholder:text-af-atone-2 focus:border-af-chocolat focus:ring-2 focus:border-af-chocolat/20 focus:outline-none transition-colors resize-none"
          :placeholder="t('amis.retrait.expliquez_placeholder')"
        />
      </div>

      <div class="flex justify-end gap-3">
        <button
          type="button"
          class="px-4 py-2 text-sm text-af-corps hover:text-af-encre transition-colors"
          @click="fermerTout"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <button
          type="button"
          class="px-5 py-2 bg-af-chocolat text-white text-sm font-medium rounded-lg hover:opacity-90 transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
          :disabled="!motifRetrait.trim() || chargement"
          @click="soumettreRetrait"
        >
          <font-awesome-icon v-if="chargement" :icon="['fas', 'spinner']" class="animate-spin" />
          {{ t('amis.retrait.envoyer_demande') }}
        </button>
      </div>
    </div>

    <!-- Formulaire signalement -->
    <div
      v-if="formulaireSignalementOuvert"
      class="bg-af-surface border border-af-bordure rounded-lg shadow-sm p-6 space-y-4"
    >
      <div class="flex items-center justify-between">
        <h3 class="text-lg font-semibold text-af-encre">
          {{ t('amis.retrait.signaler') }}
        </h3>
        <button type="button" class="text-af-atone-2 hover:text-af-corps" :aria-label="t('commun.actions.fermer')" @click="fermerTout">
          <font-awesome-icon :icon="['fas', 'xmark']" class="text-xl" />
        </button>
      </div>

      <div>
        <label for="motif-signalement" class="block text-sm font-medium text-af-corps mb-1">
          {{ t('amis.retrait.motif') }} <span class="text-af-live">*</span>
        </label>
        <select
          id="motif-signalement"
          v-model="motifSignalement"
          class="w-full rounded-lg border border-af-bordure px-4 py-3 text-sm text-af-encre focus:border-af-chocolat focus:ring-2 focus:border-af-chocolat/20 focus:outline-none transition-colors bg-af-surface"
        >
          <option
            v-for="m in motifsSignalement"
            :key="m.value"
            :value="m.value"
          >
            {{ t(m.label) }}
          </option>
        </select>
      </div>

      <div>
        <label for="description-signalement" class="block text-sm font-medium text-af-corps mb-1">
          {{ t('amis.retrait.description_facultatif') }}
        </label>
        <textarea
          id="description-signalement"
          v-model="descriptionSignalement"
          rows="3"
          class="w-full rounded-lg border border-af-bordure px-4 py-3 text-sm text-af-encre placeholder:text-af-atone-2 focus:border-af-chocolat focus:ring-2 focus:border-af-chocolat/20 focus:outline-none transition-colors resize-none"
          :placeholder="t('amis.retrait.description_placeholder')"
        />
      </div>

      <div class="flex justify-end gap-3">
        <button
          type="button"
          class="px-4 py-2 text-sm text-af-corps hover:text-af-encre transition-colors"
          @click="fermerTout"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <button
          type="button"
          class="px-5 py-2 bg-af-live text-white text-sm font-medium rounded-lg hover:opacity-90 transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
          :disabled="chargement"
          @click="soumettreSignalement"
        >
          <font-awesome-icon v-if="chargement" :icon="['fas', 'spinner']" class="animate-spin" />
          {{ t('amis.retrait.envoyer_signalement') }}
        </button>
      </div>
    </div>
  </div>
</template>
