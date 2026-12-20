<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useAfricantives'
import { THEME_AUTRE } from '~/utils/themesAfricalive'

interface Props {
  isOpen: boolean
  /** Thème déjà choisi sur la page des thèmes. */
  themeInitial?: string
}

const props = defineProps<Props>()
const { t } = useI18n()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'submit', data: {
    titre: string
    description: string
    theme: string
    domaine_autre: string
    pays: string
    ville: string
    site_web_url: string
    lien_reseau_social: string
    youtube_url: string
    videoFile: File | null
    contact1_courriel: string
    contact1_telephone: string
    contact1_adresse: string
    contact2_courriel: string
    contact2_telephone: string
    contact2_adresse: string
    couvertureFile: File | null
  }): void
}>()

const form = reactive({
  titre: '',
  description: '',
  theme: '',
  domaine_autre: '',
  pays: '',
  ville: '',
  site_web_url: '',
  lien_reseau_social: '',
  youtube_url: '',
  videoFile: null as File | null,
  problemeVideo: '',
  contact1_courriel: '',
  contact1_telephone: '',
  contact1_adresse: '',
  contact2_courriel: '',
  contact2_telephone: '',
  contact2_adresse: '',
  couvertureFile: null as File | null,
  couverturePreview: '' as string,
  loading: false,
  submitted: false,
  error: false,
  errorMessage: '',
})

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const pays = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

const precisionManquante = computed(() => form.theme === THEME_AUTRE && !form.domaine_autre.trim())
/** Une vidéo paraît aussi sur Africalive, où le thème est obligatoire. */
const erreurVideo = computed(() => {
  if (form.problemeVideo) return form.problemeVideo
  return (form.videoFile || form.youtube_url.trim()) && !form.theme ? t('africalive.erreurs.theme') : ''
})

const isFormValid = computed(() => {
  return form.titre.trim().length >= 5 && form.description.trim().length >= 20
})

const ETAPES = computed(() => [
  { titre: t('africantives.publier.etape_initiative') },
  { titre: t('themes.etape_lieu') },
  { titre: t('africantives.publier.etape_contacts') },
])
const etapeCourante = ref(0)
const progression = ref<number | null>(null)
const messageSucces = ref('')

function suivant() {
  // Les deux seuls champs obligatoires vivent à l'étape 1 : `isFormValid`
  // reste l'autorité, l'étape ne fait que dire où l'erreur se corrige.
  if (etapeCourante.value === 0 && !isFormValid.value) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.etape1')
    return
  }
  if (etapeCourante.value === 0 && precisionManquante.value) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.domaine_autre')
    return
  }
  if (etapeCourante.value === 1 && erreurVideo.value) {
    form.error = true
    form.errorMessage = erreurVideo.value
    return
  }
  form.error = false
  etapeCourante.value = Math.min(etapeCourante.value + 1, ETAPES.value.length - 1)
}

/** Pendant l'envoi, fermer ferait croire qu'il est abandonné. */
const fermer = () => { if (!form.loading) emit('close') }

const resetForm = () => {
  etapeCourante.value = 0
  form.titre = ''
  form.description = ''
  form.theme = ''
  form.domaine_autre = ''
  form.pays = ''
  form.ville = ''
  form.site_web_url = ''
  form.lien_reseau_social = ''
  form.youtube_url = ''
  form.videoFile = null
  form.problemeVideo = ''
  form.contact1_courriel = ''
  form.contact1_telephone = ''
  form.contact1_adresse = ''
  form.contact2_courriel = ''
  form.contact2_telephone = ''
  form.contact2_adresse = ''
  form.couvertureFile = null
  form.couverturePreview = ''
  form.loading = false
  form.submitted = false
  form.error = false
  form.errorMessage = ''
}

const handleFileChange = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files[0]) {
    const file = target.files[0]

    // Verifier la taille (max 5 Mo)
    if (file.size > 5 * 1024 * 1024) {
      form.error = true
      form.errorMessage = t('africantives.publier.erreurs.image_taille')
      return
    }

    // Verifier le type
    if (!file.type.startsWith('image/')) {
      form.error = true
      form.errorMessage = t('africantives.publier.erreurs.image_type')
      return
    }

    form.couvertureFile = file
    form.error = false
    form.errorMessage = ''

    // Preview
    const reader = new FileReader()
    reader.onload = (e) => {
      form.couverturePreview = e.target?.result as string
    }
    reader.readAsDataURL(file)
  }
}

const removeImage = () => {
  form.couvertureFile = null
  form.couverturePreview = ''
}

const handleSubmit = async () => {
  form.error = false
  form.errorMessage = ''

  if (!form.titre.trim()) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.titre_requis')
    return
  }

  if (form.titre.trim().length < 5) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.titre_court')
    return
  }

  if (!form.description.trim()) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.description_requise')
    return
  }

  if (form.description.trim().length < 20) {
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.description_courte')
    return
  }

  if (precisionManquante.value) {
    etapeCourante.value = 0
    form.error = true
    form.errorMessage = t('africantives.publier.erreurs.domaine_autre')
    return
  }

  if (erreurVideo.value) {
    etapeCourante.value = 1
    form.error = true
    form.errorMessage = erreurVideo.value
    return
  }

  emit('submit', {
    titre: form.titre.trim(),
    description: form.description.trim(),
    theme: form.theme,
    domaine_autre: form.theme === THEME_AUTRE ? form.domaine_autre.trim() : '',
    pays: form.pays,
    ville: form.ville.trim(),
    site_web_url: form.site_web_url.trim(),
    lien_reseau_social: form.lien_reseau_social.trim(),
    youtube_url: form.youtube_url.trim(),
    videoFile: form.videoFile,
    contact1_courriel: form.contact1_courriel.trim(),
    contact1_telephone: form.contact1_telephone.trim(),
    contact1_adresse: form.contact1_adresse.trim(),
    contact2_courriel: form.contact2_courriel.trim(),
    contact2_telephone: form.contact2_telephone.trim(),
    contact2_adresse: form.contact2_adresse.trim(),
    couvertureFile: form.couvertureFile,
  })
}

// Exposer pour que le parent puisse piloter l'etat
defineExpose({
  setLoading: (val: boolean) => { form.loading = val },
  setError: (msg: string) => { form.error = true; form.errorMessage = msg; form.loading = false },
  /** Avancement de l'envoi de la vidéo, une fois l'initiative enregistrée. */
  setProgression: (n: number) => { progression.value = n },
  /** Avec un message à lire (sort de la vidéo), la fenêtre attend d'être fermée. */
  setSuccess: (message = '') => {
    form.submitted = true
    form.loading = false
    progression.value = null
    messageSucces.value = message
    if (message) return
    setTimeout(() => {
      resetForm()
      emit('close')
    }, 2000)
  },
})

watch(() => props.isOpen, (isOpen) => {
  if (isOpen && props.themeInitial) form.theme = props.themeInitial
  if (!isOpen) {
    resetForm()
  }
})
</script>

<template>
  <AfricansModale
    :model-value="isOpen"
    :titre="t('africantives.publier.titre')"
    :sous-titre="t('africantives.publier.sous_titre')"
    icone="fa-solid fa-lightbulb"
    taille="large"
    @update:model-value="fermer"
  >
    <AfricansEtapes v-if="!form.submitted" :etapes="ETAPES" :courante="etapeCourante" class="mb-6" @aller="etapeCourante = $event" />

    <form id="form-initiative" class="flex flex-col gap-5" @submit.prevent="handleSubmit">
      <p
        v-if="form.submitted"
        class="flex items-center gap-3 rounded-lg border border-af-vert/20 bg-af-vert/5 px-4 py-3 text-[14px]/[1.4] font-bold text-af-vert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-check" />
        {{ messageSucces || t('africantives.publier.succes') }}
      </p>

      <AfricaliveProgressionEnvoi v-if="progression !== null" :pourcent="progression" />

      <p
        v-if="form.error"
        class="flex items-center gap-3 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ form.errorMessage }}
      </p>

      <!-- ─── Étape 1 : l'initiative ─── -->
      <!-- Publiée : plus rien à remplir, ni à envoyer une seconde fois. -->
      <template v-if="form.submitted" />

      <template v-else-if="etapeCourante === 0">
        <ThemesChoixTheme v-model="form.theme" :titre="form.titre" @idee="form.titre = $event" />

        <AfricansChamp
          v-if="form.theme === THEME_AUTRE"
          v-model="form.domaine_autre"
          :libelle="t('africantives.publier.champ_domaine_autre')"
          :maxlength="200"
          :placeholder="t('africantives.publier.champ_domaine_autre_placeholder')"
          obligatoire
        />

        <div>
          <AfricansChamp
            v-model="form.titre"
            :libelle="t('africantives.publier.champ_titre')"
            :maxlength="350"
            :placeholder="t('africantives.publier.champ_titre_placeholder')"
            obligatoire
          />
          <p class="mt-1 text-[12px] text-af-atone-2">{{ t('africantives.publier.compteur_titre', { n: form.titre.length }) }}</p>
        </div>

        <div>
          <AfricansChamp
            v-model="form.description"
            :libelle="t('commun.general.description')"
            type="textarea"
            :lignes="5"
            :placeholder="t('africantives.publier.champ_description_placeholder')"
            obligatoire
          />
          <p class="mt-1 text-[12px] text-af-atone-2">{{ t('africantives.publier.compteur_description', { n: form.description.length }) }}</p>
        </div>
      </template>

      <!-- ─── Étape 2 : localisation, vidéo et liens ─── -->
      <template v-else-if="etapeCourante === 1">
        <div class="grid gap-5 md:grid-cols-2">
          <AfricansChamp v-model="form.pays" :libelle="t('commun.general.territoire')" type="select">
            <option value="">{{ t('africantives.publier.territoire_choisir') }}</option>
            <option v-for="p in pays" :key="p" :value="p">{{ nomTerritoire(p) }}</option>
          </AfricansChamp>
          <AfricansChamp v-model="form.ville" :libelle="t('africantives.publier.champ_ville')" :maxlength="200" :placeholder="t('africantives.publier.champ_ville_placeholder')" />
        </div>

        <AfricaliveChoixVideo v-model:fichier="form.videoFile" v-model:youtube="form.youtube_url" v-model:probleme="form.problemeVideo" />

        <div class="grid gap-5 md:grid-cols-2">
          <AfricansChamp
            v-model="form.site_web_url"
            :libelle="t('africantives.publier.champ_site_web')"
            type="url"
            :maxlength="500"
            placeholder="https://exemple.org"
          />
          <AfricansChamp
            v-model="form.lien_reseau_social"
            :libelle="t('africantives.publier.champ_reseau_social')"
            type="url"
            :maxlength="500"
            placeholder="https://facebook.com/…"
          />
        </div>
      </template>

      <!-- ─── Étape 3 : contacts et couverture ─── -->
      <template v-else>
        <div class="flex flex-col gap-4">
          <div>
            <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ t('africantives.publier.contacts') }}</p>
            <p class="text-[12px] text-af-atone">{{ t('africantives.publier.contacts_aide') }}</p>
          </div>

          <div class="flex flex-col gap-3 rounded-lg border border-af-bordure p-3">
            <p class="text-[14px]/[1.4] font-bold text-af-corps">{{ t('africantives.publier.contact_n', { n: 1 }) }}</p>
            <div class="grid gap-3 md:grid-cols-2">
              <AfricansChamp v-model="form.contact1_courriel" :libelle="t('africantives.publier.courriel')" type="email" :maxlength="255" />
              <AfricansChamp v-model="form.contact1_telephone" :libelle="t('africantives.publier.telephone')" type="tel" :maxlength="50" />
            </div>
            <AfricansChamp v-model="form.contact1_adresse" :libelle="t('africantives.publier.adresse')" :maxlength="350" />
          </div>

          <div class="flex flex-col gap-3 rounded-lg border border-af-bordure p-3">
            <p class="text-[14px]/[1.4] font-bold text-af-corps">{{ t('africantives.publier.contact_n', { n: 2 }) }}</p>
            <div class="grid gap-3 md:grid-cols-2">
              <AfricansChamp v-model="form.contact2_courriel" :libelle="t('africantives.publier.courriel')" type="email" :maxlength="255" />
              <AfricansChamp v-model="form.contact2_telephone" :libelle="t('africantives.publier.telephone')" type="tel" :maxlength="50" />
            </div>
            <AfricansChamp v-model="form.contact2_adresse" :libelle="t('africantives.publier.adresse')" :maxlength="350" />
          </div>
        </div>

        <div class="flex flex-col gap-3">
          <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ t('africantives.publier.image') }}</p>

          <div v-if="form.couverturePreview" class="relative">
            <img :src="form.couverturePreview" alt="" class="h-48 w-full rounded-lg border border-af-bordure object-cover" />
            <button
              type="button"
              class="absolute top-2 right-2 grid size-8 place-items-center rounded-full bg-af-live text-white transition hover:opacity-90"
              :aria-label="t('africantives.publier.retirer_image')"
              @click="removeImage"
            >
              <font-awesome-icon icon="fa-solid fa-xmark" />
            </button>
          </div>

          <div v-else class="rounded-lg border-2 border-dashed border-af-bordure p-6 text-center transition hover:border-af-chocolat">
            <font-awesome-icon icon="fa-solid fa-cloud-arrow-up" class="mb-3 text-3xl text-af-atone-2" />
            <p class="text-[14px]/[1.4] text-af-corps">{{ t('africantives.publier.ajouter_image') }}</p>
            <p class="mb-3 text-[12px] text-af-atone-2">{{ t('africantives.publier.formats_image') }}</p>
            <input
              type="file"
              accept="image/jpeg,image/png,image/webp"
              class="w-full cursor-pointer text-[14px]/[1.4] text-af-corps file:me-4 file:cursor-pointer file:rounded-lg file:border-0 file:bg-af-chocolat/10 file:px-4 file:py-2 file:text-[14px] file:font-bold file:text-af-chocolat hover:file:bg-af-chocolat/20"
              @change="handleFileChange"
            />
          </div>
        </div>
      </template>
    </form>

    <template v-if="form.submitted" #actions>
      <AfricansBouton variante="secondaire" @click="fermer">{{ t('commun.actions.fermer') }}</AfricansBouton>
    </template>
    <template v-else #actions>
      <button
        type="button"
        class="me-auto text-base font-bold text-af-corps transition hover:opacity-70"
        :disabled="form.loading"
        @click="fermer"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        v-if="etapeCourante > 0"
        variante="secondaire"
        icone="fa-solid fa-arrow-left"
        @click="etapeCourante -= 1"
      >
        {{ t('commun.actions.precedent') }}
      </AfricansBouton>
      <AfricansBouton
        v-if="etapeCourante < ETAPES.length - 1"
        icone="fa-solid fa-arrow-right"
        @click="suivant"
      >
        {{ t('commun.actions.suivant') }}
      </AfricansBouton>
      <AfricansBouton
        v-else
        type="submit"
        form="form-initiative"
        :desactive="form.loading || !isFormValid"
        :tourne="form.loading"
        :icone="form.loading ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
      >
        {{ form.loading ? t('africantives.publier.en_cours') : t('africantives.publier.soumettre') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
