<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useEvenements'

const props = defineProps<{
  modelValue: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [valeur: boolean]
  'soumis': [resultat: { id: string; slug: string; titre: string }]
}>()

const { proposerVideo } = useVidafricaContribution()
const { listerLangues } = useAfrolang()
const { t } = useI18n()

const titre = ref('')
const description = ref('')
const territoires = ref<string[]>([])
const territoireAAjouter = ref('')
const auteurReel = ref('')
// Langue initiale (parlée/chantée) de la vidéo. Choix par défaut = langues Afrolang ;
// valeur sentinelle « __autre__ » → saisie libre d'une langue absente de la liste.
const AUTRE_LANGUE = '__autre__'
const langueChoisie = ref('')
const langueAutre = ref('')
const languesAfrolang = ref<string[]>([])
const dechargeAcceptee = ref(false)
const fichierVideo = ref<File | null>(null)
const vignette = ref<File | null>(null)
const erreur = ref('')
const chargement = ref(false)
const succes = ref(false)

const MAX_VIDEO = 500 * 1024 * 1024
const MAX_VIGNETTE = 5 * 1024 * 1024

// Langue initiale finale envoyée au backend (sélection ou saisie libre).
const langueOriginale = computed(() =>
  langueChoisie.value === AUTRE_LANGUE ? langueAutre.value.trim() : langueChoisie.value,
)

// Charger les langues Afrolang à l'ouverture (une seule fois).
watch(
  () => props.modelValue,
  async (ouvert) => {
    if (ouvert && languesAfrolang.value.length === 0) {
      languesAfrolang.value = await listerLangues()
    }
  },
  { immediate: true },
)

// Territoires encore disponibles dans le sélecteur (non déjà ajoutés).
// Territoires : nom affiché localisé, tri sur ce nom ; la valeur envoyée reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const territoiresDisponibles = computed(() =>
  PAYS_AFRICAINS.filter(p => !territoires.value.includes(p))
    .sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)),
)

const ajouterTerritoire = () => {
  const choix = territoireAAjouter.value
  if (choix && !territoires.value.includes(choix)) territoires.value.push(choix)
  territoireAAjouter.value = ''
}

const retirerTerritoire = (territoire: string) => {
  territoires.value = territoires.value.filter(x => x !== territoire)
}

const reinitialiser = () => {
  titre.value = ''
  description.value = ''
  territoires.value = []
  territoireAAjouter.value = ''
  auteurReel.value = ''
  langueChoisie.value = ''
  langueAutre.value = ''
  dechargeAcceptee.value = false
  fichierVideo.value = null
  vignette.value = null
  erreur.value = ''
  chargement.value = false
  succes.value = false
}

const fermer = () => {
  if (chargement.value) return
  emit('update:modelValue', false)
  // Laisser l'animation se terminer avant de réinitialiser
  setTimeout(reinitialiser, 200)
}

const onVideoChange = (e: Event) => {
  const input = e.target as HTMLInputElement
  const f = input.files?.[0] || null
  erreur.value = ''
  if (!f) {
    fichierVideo.value = null
    return
  }
  const ext = f.name.split('.').pop()?.toLowerCase() || ''
  if (!['mp4', 'webm'].includes(ext)) {
    erreur.value = t('vidafrica.proposer.erreurs.format_video')
    input.value = ''
    return
  }
  if (f.size > MAX_VIDEO) {
    erreur.value = t('vidafrica.proposer.erreurs.taille_video')
    input.value = ''
    return
  }
  fichierVideo.value = f
}

const onVignetteChange = (e: Event) => {
  const input = e.target as HTMLInputElement
  const f = input.files?.[0] || null
  erreur.value = ''
  if (!f) {
    vignette.value = null
    return
  }
  const ext = f.name.split('.').pop()?.toLowerCase() || ''
  if (!['jpg', 'jpeg', 'png', 'webp'].includes(ext)) {
    erreur.value = t('vidafrica.proposer.erreurs.format_vignette')
    input.value = ''
    return
  }
  if (f.size > MAX_VIGNETTE) {
    erreur.value = t('vidafrica.proposer.erreurs.taille_vignette')
    input.value = ''
    return
  }
  vignette.value = f
}

const soumettre = async () => {
  erreur.value = ''
  if (!titre.value.trim()) {
    erreur.value = t('vidafrica.proposer.erreurs.titre_requis')
    return
  }
  if (!fichierVideo.value) {
    erreur.value = t('vidafrica.proposer.erreurs.video_requise')
    return
  }
  if (langueChoisie.value === AUTRE_LANGUE && !langueAutre.value.trim()) {
    erreur.value = t('vidafrica.proposer.erreurs.langue_requise')
    return
  }
  if (!dechargeAcceptee.value) {
    erreur.value = t('vidafrica.proposer.erreurs.decharge_requise')
    return
  }

  chargement.value = true
  try {
    const formData = new FormData()
    formData.append('titre', titre.value.trim())
    if (description.value.trim()) formData.append('description', description.value.trim())
    territoires.value.forEach(territoire => formData.append('territoires', territoire))
    if (auteurReel.value.trim()) formData.append('auteur_reel', auteurReel.value.trim())
    if (langueOriginale.value) formData.append('langue_originale', langueOriginale.value)
    formData.append('decharge_droits', 'true')
    formData.append('fichier_video', fichierVideo.value)
    if (vignette.value) formData.append('vignette', vignette.value)

    const resultat = await proposerVideo(formData)
    if (resultat) {
      succes.value = true
      emit('soumis', { id: resultat.id, slug: resultat.slug, titre: resultat.titre })
    }
  } catch (e: any) {
    erreur.value = e?.data?.error || e?.message || t('vidafrica.proposer.erreurs.envoi')
  } finally {
    chargement.value = false
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="props.modelValue"
      class="fixed inset-0 z-50 flex items-center justify-center p-4"
      role="dialog"
      aria-modal="true"
    >
      <!-- Fond -->
      <div class="absolute inset-0 bg-black/50" @click="fermer" />

      <!-- Boîte -->
      <div class="relative w-full max-w-lg bg-af-surface rounded-lg shadow-md max-h-[90vh] overflow-y-auto">
        <!-- En-tête -->
        <div class="flex items-center justify-between px-6 py-4 border-b border-af-bordure">
          <h2 class="text-lg font-bold text-af-encre font-['Oswald']">{{ $t('vidafrica.proposer.titre') }}</h2>
          <button
            class="text-af-atone hover:text-af-corps transition-colors"
            :aria-label="$t('commun.actions.fermer')"
            :disabled="chargement"
            @click="fermer"
          >
            <font-awesome-icon icon="xmark" class="text-xl" />
          </button>
        </div>

        <!-- Corps -->
        <div class="px-6 py-5">
          <!-- Succès -->
          <div v-if="succes" class="text-center py-6">
            <div class="mx-auto w-14 h-14 rounded-full bg-custom-green/10 flex items-center justify-center mb-4">
              <font-awesome-icon icon="check" class="text-2xl text-custom-green" />
            </div>
            <p class="text-lg font-semibold text-af-encre">{{ $t('vidafrica.proposer.succes_titre') }}</p>
            <p class="text-sm text-af-atone mt-2">
              {{ $t('vidafrica.proposer.succes_texte') }}
            </p>
            <button
              class="mt-5 px-5 py-2 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors"
              @click="fermer"
            >
              {{ $t('commun.actions.fermer') }}
            </button>
          </div>

          <!-- Formulaire -->
          <form v-else class="space-y-4" @submit.prevent="soumettre">
            <div v-if="erreur" class="rounded-lg bg-af-faux/10 border border-af-faux/30 px-3 py-2 text-sm text-af-faux">
              {{ erreur }}
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('commun.general.titre') }} <span class="text-af-faux">*</span></label>
              <input
                v-model="titre"
                type="text"
                maxlength="300"
                :placeholder="$t('vidafrica.proposer.titre_placeholder')"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('commun.general.description') }}</label>
              <textarea
                v-model="description"
                rows="3"
                :placeholder="$t('vidafrica.proposer.description_placeholder')"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              />
            </div>

            <!-- Territoires -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.proposer.territoires') }}</label>
              <select
                v-model="territoireAAjouter"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
                @change="ajouterTerritoire"
              >
                <option value="">{{ $t('vidafrica.proposer.ajouter_territoire') }}</option>
                <option v-for="p in territoiresDisponibles" :key="p" :value="p">{{ nomTerritoire(p) }}</option>
              </select>
              <div v-if="territoires.length" class="flex flex-wrap gap-2 mt-2">
                <span
                  v-for="t in territoires" :key="t"
                  class="inline-flex items-center gap-1.5 ps-3 pe-2 py-1 rounded-full bg-custom-chocolat/10 text-custom-chocolat text-xs font-medium"
                >
                  {{ nomTerritoire(t) }}
                  <button type="button" class="hover:text-af-faux" :aria-label="$t('commun.actions.retirer')" @click="retirerTerritoire(t)">
                    <font-awesome-icon icon="xmark" />
                  </button>
                </span>
              </div>
            </div>

            <!-- Langue initiale de la vidéo -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.proposer.langue_initiale') }}</label>
              <select
                v-model="langueChoisie"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
                <option value="">{{ $t('vidafrica.proposer.selectionner_langue') }}</option>
                <option v-for="l in languesAfrolang" :key="l" :value="l">{{ l }}</option>
                <option :value="AUTRE_LANGUE">{{ $t('vidafrica.proposer.autre_langue') }}</option>
              </select>
              <input
                v-if="langueChoisie === AUTRE_LANGUE"
                v-model="langueAutre"
                type="text"
                maxlength="80"
                :placeholder="$t('vidafrica.proposer.preciser_langue')"
                class="mt-2 w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
              <p class="text-xs text-af-atone mt-1">{{ $t('vidafrica.proposer.langue_aide') }}</p>
            </div>

            <!-- Auteur réel -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.proposer.auteur_reel') }}</label>
              <input
                v-model="auteurReel"
                type="text"
                maxlength="300"
                :placeholder="$t('vidafrica.proposer.auteur_reel_placeholder')"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
            </div>

            <!-- Décharge de droits -->
            <label class="flex items-start gap-2 rounded-lg bg-af-or/15 border border-af-or/40 px-3 py-2.5 cursor-pointer">
              <input
                v-model="dechargeAcceptee"
                type="checkbox"
                class="mt-0.5 h-4 w-4 rounded border-af-bordure text-custom-chocolat focus:ring-custom-chocolat/40"
              >
              <span class="text-sm text-af-chocolat">
                {{ $t('vidafrica.proposer.decharge') }}
                <span class="text-af-faux">*</span>
              </span>
            </label>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.proposer.fichier_video') }} <span class="text-af-faux">*</span></label>
              <input
                type="file"
                accept=".mp4,.webm"
                class="block w-full text-sm text-af-corps file:me-3 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-custom-chocolat/10 file:text-custom-chocolat hover:file:bg-custom-chocolat/20 cursor-pointer"
                @change="onVideoChange"
              >
              <p class="text-xs text-af-atone mt-1">{{ $t('vidafrica.proposer.fichier_video_aide') }}</p>
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ $t('vidafrica.proposer.vignette') }}</label>
              <input
                type="file"
                accept=".jpg,.jpeg,.png,.webp"
                class="block w-full text-sm text-af-corps file:me-3 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-af-fond file:text-af-corps hover:file:bg-af-bordure cursor-pointer"
                @change="onVignetteChange"
              >
              <p class="text-xs text-af-atone mt-1">{{ $t('vidafrica.proposer.vignette_aide') }}</p>
            </div>

            <div class="flex justify-end gap-2 pt-2">
              <button
                type="button"
                class="px-4 py-2 rounded-lg text-sm font-medium text-af-corps hover:bg-af-fond transition-colors"
                :disabled="chargement"
                @click="fermer"
              >
                {{ $t('commun.actions.annuler') }}
              </button>
              <button
                type="submit"
                class="px-5 py-2 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors disabled:opacity-60 inline-flex items-center gap-2"
                :disabled="chargement"
              >
                <span v-if="chargement" class="animate-spin rounded-full h-4 w-4 border-b-2 border-white" />
                {{ chargement ? $t('commun.etats.envoi') : $t('commun.actions.envoyer') }}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  </Teleport>
</template>
