<template>
  <fieldset class="flex flex-col gap-3">
    <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">
      {{ t('themes.video.titre') }}<span v-if="obligatoire" class="not-italic text-af-live"> *</span>
    </legend>

    <div class="flex flex-wrap gap-x-6 gap-y-2">
      <label v-for="s in SOURCES" :key="s.valeur" class="flex cursor-pointer items-center gap-2 text-[14px]/[1.4] text-af-encre">
        <input v-model="source" type="radio" :name="nom" :value="s.valeur" class="accent-af-chocolat">
        {{ t(s.cle) }}
      </label>
    </div>

    <div v-if="source === 'fichier'" class="flex flex-col gap-2">
      <video
        v-if="apercu"
        :src="apercu"
        controls
        playsinline
        preload="metadata"
        class="max-h-72 w-full rounded-lg bg-black object-contain"
        @loadedmetadata="controlerDuree"
        @error="lisible = false"
      />
      <p v-if="fichier && !lisible" class="truncate text-[14px]/[1.4] text-af-encre">{{ fichier.name }}</p>
      <label class="flex cursor-pointer flex-col items-center gap-1 rounded-lg border-2 border-dashed border-af-bordure p-5 text-center transition focus-within:border-af-chocolat hover:border-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-video" class="mb-1 text-2xl text-af-chocolat" />
        <span class="text-[14px]/[1.4] font-bold">{{ t(fichier ? 'africalive.formulaire.changer' : 'africalive.formulaire.choisir') }}</span>
        <span class="text-[12px]/[1.4] text-af-atone">{{ t('africalive.formulaire.formats') }}</span>
        <input type="file" accept="video/mp4,video/quicktime,video/webm,video/3gpp,.mp4,.mov,.webm,.3gp" class="sr-only" @change="choisir">
      </label>
    </div>

    <AfricansChamp
      v-else
      v-model="youtube"
      :libelle="t('africalive.formulaire.youtube')"
      type="url"
      :maxlength="500"
      placeholder="https://youtu.be/…"
    />

    <p v-if="probleme" role="alert" class="text-[13px]/[1.4] text-af-live">{{ probleme }}</p>
    <p class="text-[12px]/[1.5] text-af-atone">{{ t('themes.page.conseil') }}</p>
  </fieldset>
</template>

<script setup lang="ts">
import { youtubeEmbedUrl } from '~/utils/media'
import { VIDEO_DUREE_MAX_S, VIDEO_POIDS_MAX } from '~/composables/useVideosAfricalive'

/**
 * Une vidéo : fichier du téléphone ou lien YouTube. Le parent garde le choix
 * (le formulaire d'initiative démonte cette étape) et lit `probleme`, vide quand
 * tout va bien. Ces contrôles évitent d'envoyer 300 Mo pour se les voir refuser.
 */
defineProps<{ obligatoire?: boolean }>()

const fichier = defineModel<File | null>('fichier', { required: true })
const youtube = defineModel<string>('youtube', { required: true })
const probleme = defineModel<string>('probleme', { required: true })

const { t } = useI18n()
const nom = useId()
const SOURCES = [
  { valeur: 'fichier', cle: 'africalive.formulaire.fichier' },
  { valeur: 'youtube', cle: 'africalive.formulaire.youtube' },
] as const

const source = ref<'fichier' | 'youtube'>(youtube.value ? 'youtube' : 'fichier')
// Une seule source part au serveur : changer d'avis vide l'autre.
watch(source, (s) => {
  if (s === 'fichier') youtube.value = ''
  else fichier.value = null
  probleme.value = ''
})

const apercu = ref('')
const lisible = ref(true)
const liberer = () => { if (apercu.value) URL.revokeObjectURL(apercu.value) }
watch(fichier, (f) => {
  liberer()
  lisible.value = true
  apercu.value = f && import.meta.client ? URL.createObjectURL(f) : ''
  if (f) probleme.value = f.size > VIDEO_POIDS_MAX ? t('africalive.erreurs.poids') : ''
}, { immediate: true })
onBeforeUnmount(liberer)

const choisir = (e: Event) => {
  const champ = e.target as HTMLInputElement
  if (champ.files?.[0]) fichier.value = champ.files[0]
  champ.value = ''
}

const controlerDuree = (e: Event) => {
  const { duration } = e.target as HTMLVideoElement
  if (Number.isFinite(duration) && duration > VIDEO_DUREE_MAX_S) probleme.value = t('africalive.erreurs.duree')
}

watch(youtube, (lien) => {
  if (source.value === 'youtube') probleme.value = lien.trim() && !youtubeEmbedUrl(lien) ? t('themes.video.erreur') : ''
})
</script>
