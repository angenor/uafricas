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
const territoiresDisponibles = computed(() =>
  PAYS_AFRICAINS.filter(p => !territoires.value.includes(p)),
)

const ajouterTerritoire = () => {
  const t = territoireAAjouter.value
  if (t && !territoires.value.includes(t)) territoires.value.push(t)
  territoireAAjouter.value = ''
}

const retirerTerritoire = (t: string) => {
  territoires.value = territoires.value.filter(x => x !== t)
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
    erreur.value = 'Format vidéo invalide. Formats acceptés : MP4, WebM.'
    input.value = ''
    return
  }
  if (f.size > MAX_VIDEO) {
    erreur.value = 'Le fichier vidéo dépasse la limite de 500 Mo.'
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
    erreur.value = 'Format vignette invalide. Formats acceptés : JPG, PNG, WebP.'
    input.value = ''
    return
  }
  if (f.size > MAX_VIGNETTE) {
    erreur.value = 'La vignette dépasse la limite de 5 Mo.'
    input.value = ''
    return
  }
  vignette.value = f
}

const soumettre = async () => {
  erreur.value = ''
  if (!titre.value.trim()) {
    erreur.value = 'Le titre est requis.'
    return
  }
  if (!fichierVideo.value) {
    erreur.value = 'Le fichier vidéo est requis.'
    return
  }
  if (langueChoisie.value === AUTRE_LANGUE && !langueAutre.value.trim()) {
    erreur.value = 'Veuillez préciser la langue initiale de la vidéo.'
    return
  }
  if (!dechargeAcceptee.value) {
    erreur.value = 'Vous devez accepter la mention de décharge de droits.'
    return
  }

  chargement.value = true
  try {
    const formData = new FormData()
    formData.append('titre', titre.value.trim())
    if (description.value.trim()) formData.append('description', description.value.trim())
    territoires.value.forEach(t => formData.append('territoires', t))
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
    erreur.value = e?.data?.error || e?.message || 'Erreur lors de l\'envoi de la vidéo.'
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
          <h2 class="text-lg font-bold text-af-encre font-['Oswald']">Proposer une vidéo</h2>
          <button
            class="text-af-atone hover:text-af-corps transition-colors"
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
            <p class="text-lg font-semibold text-af-encre">Vidéo envoyée !</p>
            <p class="text-sm text-af-atone mt-2">
              Votre vidéo a été soumise et sera publiée après validation par un administrateur.
            </p>
            <button
              class="mt-5 px-5 py-2 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors"
              @click="fermer"
            >
              Fermer
            </button>
          </div>

          <!-- Formulaire -->
          <form v-else class="space-y-4" @submit.prevent="soumettre">
            <div v-if="erreur" class="rounded-lg bg-af-faux/10 border border-af-faux/30 px-3 py-2 text-sm text-af-faux">
              {{ erreur }}
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Titre <span class="text-af-faux">*</span></label>
              <input
                v-model="titre"
                type="text"
                maxlength="300"
                placeholder="Titre de la vidéo"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Description</label>
              <textarea
                v-model="description"
                rows="3"
                placeholder="Décrivez brièvement la vidéo (optionnel)"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              />
            </div>

            <!-- Territoires -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Territoires</label>
              <select
                v-model="territoireAAjouter"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
                @change="ajouterTerritoire"
              >
                <option value="">Ajouter un territoire…</option>
                <option v-for="p in territoiresDisponibles" :key="p" :value="p">{{ p }}</option>
              </select>
              <div v-if="territoires.length" class="flex flex-wrap gap-2 mt-2">
                <span
                  v-for="t in territoires" :key="t"
                  class="inline-flex items-center gap-1.5 pl-3 pr-2 py-1 rounded-full bg-custom-chocolat/10 text-custom-chocolat text-xs font-medium"
                >
                  {{ t }}
                  <button type="button" class="hover:text-af-faux" @click="retirerTerritoire(t)">
                    <font-awesome-icon icon="xmark" />
                  </button>
                </span>
              </div>
            </div>

            <!-- Langue initiale de la vidéo -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Langue initiale de la vidéo</label>
              <select
                v-model="langueChoisie"
                class="w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
                <option value="">Sélectionner la langue…</option>
                <option v-for="l in languesAfrolang" :key="l" :value="l">{{ l }}</option>
                <option :value="AUTRE_LANGUE">Autre (préciser)…</option>
              </select>
              <input
                v-if="langueChoisie === AUTRE_LANGUE"
                v-model="langueAutre"
                type="text"
                maxlength="80"
                placeholder="Précisez la langue de la vidéo"
                class="mt-2 w-full px-3 py-2 rounded-lg border border-af-bordure text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-custom-chocolat/40 focus:border-custom-chocolat"
              >
              <p class="text-xs text-af-atone mt-1">Langue parlée ou chantée dans la vidéo.</p>
            </div>

            <!-- Auteur réel -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Auteur réel</label>
              <input
                v-model="auteurReel"
                type="text"
                maxlength="300"
                placeholder="Nom de l'auteur réel de la chanson (le cas échéant)"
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
                Je ne suis pas l'auteur de cette chanson et ne revendique aucun droit à ce sujet.
                <span class="text-af-faux">*</span>
              </span>
            </label>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Fichier vidéo <span class="text-af-faux">*</span></label>
              <input
                type="file"
                accept=".mp4,.webm"
                class="block w-full text-sm text-af-corps file:mr-3 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-custom-chocolat/10 file:text-custom-chocolat hover:file:bg-custom-chocolat/20 cursor-pointer"
                @change="onVideoChange"
              >
              <p class="text-xs text-af-atone mt-1">MP4 ou WebM, 500 Mo maximum.</p>
            </div>

            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">Vignette</label>
              <input
                type="file"
                accept=".jpg,.jpeg,.png,.webp"
                class="block w-full text-sm text-af-corps file:mr-3 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-af-fond file:text-af-corps hover:file:bg-af-bordure cursor-pointer"
                @change="onVignetteChange"
              >
              <p class="text-xs text-af-atone mt-1">JPG, PNG ou WebP, 5 Mo maximum (optionnel).</p>
            </div>

            <div class="flex justify-end gap-2 pt-2">
              <button
                type="button"
                class="px-4 py-2 rounded-lg text-sm font-medium text-af-corps hover:bg-af-fond transition-colors"
                :disabled="chargement"
                @click="fermer"
              >
                Annuler
              </button>
              <button
                type="submit"
                class="px-5 py-2 rounded-lg bg-custom-chocolat text-white text-sm font-medium hover:bg-custom-chocolat/90 transition-colors disabled:opacity-60 inline-flex items-center gap-2"
                :disabled="chargement"
              >
                <span v-if="chargement" class="animate-spin rounded-full h-4 w-4 border-b-2 border-white" />
                {{ chargement ? 'Envoi…' : 'Envoyer' }}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  </Teleport>
</template>
