<template>
  <AfricansModale
    :model-value="modelValue"
    :titre="t('africalive.videos.publier')"
    :sous-titre="t('africalive.formulaire.sous_titre')"
    icone="fa-solid fa-video"
    @update:model-value="fermer"
  >
    <p v-if="envoyee" role="status" class="flex items-start gap-3 rounded-lg border border-af-vert/30 bg-af-vert/5 px-4 py-3 text-[15px]/[1.5] text-af-encre">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-1 text-af-vert" />
      {{ t('africalive.formulaire.succes') }}
    </p>

    <form v-else id="form-video" class="flex flex-col gap-5" @submit.prevent="envoyer">
      <ThemesChoixTheme v-model="form.theme" :titre="form.titre" obligatoire @idee="form.titre = $event" />
      <AfricansChamp
        v-if="form.theme === THEME_AUTRE"
        v-model="form.theme_autre"
        :libelle="t('africantives.publier.champ_domaine_autre')"
        :maxlength="200"
        obligatoire
      />
      <AfricansChamp v-model="form.titre" :libelle="t('africalive.formulaire.titre')" :maxlength="350" obligatoire />
      <AfricaliveChoixVideo v-model:fichier="fichier" v-model:youtube="youtube" v-model:probleme="probleme" obligatoire />
      <AfricansChamp v-model="form.description" :libelle="t('commun.general.description')" type="textarea" :maxlength="5000" obligatoire />
      <div class="grid gap-5 sm:grid-cols-2">
        <AfricansChamp v-model="form.pays" :libelle="t('commun.general.territoire')" type="select">
          <option value="">{{ t('africantives.publier.territoire_choisir') }}</option>
          <option v-for="p in pays" :key="p" :value="p">{{ nomTerritoire(p) }}</option>
        </AfricansChamp>
        <AfricansChamp v-model="form.ville" :libelle="t('africantives.publier.champ_ville')" :maxlength="200" />
      </div>
      <AfricaliveProgressionEnvoi v-if="envoi" :pourcent="progression" />
      <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-live">{{ erreur }}</p>
    </form>

    <template #actions>
      <template v-if="envoyee">
        <AfricansBouton variante="secondaire" @click="fermer">{{ t('commun.actions.fermer') }}</AfricansBouton>
      </template>
      <template v-else>
        <button type="button" class="text-base font-bold text-af-corps transition hover:opacity-70" :disabled="envoi" @click="fermer">
          {{ t('commun.actions.annuler') }}
        </button>
        <AfricansBouton icone="fa-solid fa-paper-plane" :desactive="envoi" @click="envoyer">
          {{ t('africalive.formulaire.envoyer') }}
        </AfricansBouton>
      </template>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useEvenements'
import { THEME_AUTRE } from '~/utils/themesAfricalive'

const props = defineProps<{ modelValue: boolean, themeInitial?: string }>()
const emit = defineEmits<{ 'update:modelValue': [boolean], 'envoyee': [] }>()

const { t } = useI18n()
const { deposer } = useVideosAfricalive()
const nomTerritoire = useNomTerritoire()
const { localeIntl } = useFormatLocale()
const pays = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeIntl.value)))

const VIDE = { theme: '', theme_autre: '', titre: '', description: '', pays: '', ville: '' }
const form = reactive({ ...VIDE })
const fichier = ref<File | null>(null)
const youtube = ref('')
const probleme = ref('')
const erreur = ref('')
const envoi = ref(false)
const envoyee = ref(false)
const progression = ref(0)

watch(() => props.modelValue, (ouvert) => {
  if (!ouvert) return
  if (envoyee.value) {
    Object.assign(form, VIDE)
    fichier.value = null
    youtube.value = ''
    envoyee.value = false
  }
  erreur.value = ''
  if (props.themeInitial && !form.theme) form.theme = props.themeInitial
}, { immediate: true })

// Fermer pendant l'envoi ferait croire qu'il est abandonné : il continuerait.
const fermer = () => { if (!envoi.value) emit('update:modelValue', false) }

const manque = (): string => {
  if (!form.theme) return t('africalive.erreurs.theme')
  if (form.theme === THEME_AUTRE && !form.theme_autre.trim()) return t('africalive.erreurs.theme')
  if (form.titre.trim().length < 5) return t('africantives.publier.erreurs.titre_court')
  if (!fichier.value && !youtube.value.trim()) return t('africalive.erreurs.video')
  if (probleme.value) return probleme.value
  if (form.description.trim().length < 20) return t('africantives.publier.erreurs.description_courte')
  return ''
}

const envoyer = async () => {
  erreur.value = manque()
  if (erreur.value || envoi.value) return
  envoi.value = true
  progression.value = 0
  try {
    await deposer({
      ...form,
      titre: form.titre.trim(),
      description: form.description.trim(),
      theme_autre: form.theme === THEME_AUTRE ? form.theme_autre.trim() : '',
      ville: form.ville.trim(),
      youtube_url: youtube.value.trim(),
      fichier: fichier.value,
    }, (n) => { progression.value = n })
    envoyee.value = true
    emit('envoyee')
  }
  catch (e) {
    erreur.value = (e as Error).message
  }
  finally {
    envoi.value = false
  }
}
</script>
