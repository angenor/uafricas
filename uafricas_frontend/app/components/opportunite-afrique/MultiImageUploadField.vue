<script setup lang="ts">
import {
  useOpportuniteAfrique,
  preparerImageContribution,
  IMAGE_TAILLE_MAX,
} from '~/composables/useOpportuniteAfrique'

interface Props {
  modelValue: string[]
  label?: string
  max?: number
}

// `label` sans défaut figé : le libellé par défaut est traduit à l'affichage.
const props = withDefaults(defineProps<Props>(), {
  label: undefined,
  max: 3,
})

const { t } = useI18n()

const emit = defineEmits<{
  (e: 'update:modelValue', value: string[]): void
}>()

const { uploaderImageContribution, resoudreUrlImage, erreur } = useOpportuniteAfrique()

const FORMATS = ['image/jpeg', 'image/png']
const enChargement = ref(false)
const erreurLocale = ref('')

const images = computed(() => props.modelValue ?? [])
const placesRestantes = computed(() => Math.max(0, props.max - images.value.length))

const onChange = async (event: Event) => {
  const input = event.target as HTMLInputElement
  const fichiers = Array.from(input.files ?? [])
  if (fichiers.length === 0) return

  erreurLocale.value = ''
  const aTraiter = fichiers.slice(0, placesRestantes.value)
  if (fichiers.length > aTraiter.length) {
    erreurLocale.value = t('opportunite.upload.max_images', { n: props.max })
  }

  enChargement.value = true
  const ajoutees: string[] = []
  try {
    for (const fichier of aTraiter) {
      if (!FORMATS.includes(fichier.type)) {
        erreurLocale.value = t('opportunite.upload.format')
        continue
      }
      const prepare = await preparerImageContribution(fichier)
      if (prepare.size > IMAGE_TAILLE_MAX) {
        erreurLocale.value = t('opportunite.upload.trop_volumineuse')
        continue
      }
      const url = await uploaderImageContribution(prepare)
      if (url) ajoutees.push(url)
      else erreurLocale.value = erreur.value || t('opportunite.upload.echec')
    }
    if (ajoutees.length) {
      emit('update:modelValue', [...images.value, ...ajoutees].slice(0, props.max))
    }
  }
  catch {
    erreurLocale.value = t('opportunite.upload.lecture')
  }
  finally {
    enChargement.value = false
    input.value = ''
  }
}

const retirer = (index: number) => {
  emit('update:modelValue', images.value.filter((_, i) => i !== index))
}

const definirCouverture = (index: number) => {
  if (index === 0) return
  const copie = [...images.value]
  const [img] = copie.splice(index, 1)
  emit('update:modelValue', [img!, ...copie])
}
</script>

<template>
  <div>
    <label class="block text-sm font-medium text-af-corps mb-1">{{ label ?? t('opportunite.upload.label_images', { n: max }) }}</label>

    <div v-if="images.length" class="grid grid-cols-3 gap-3 mb-3">
      <div v-for="(url, i) in images" :key="url" class="relative group">
        <img
          :src="resoudreUrlImage(url)"
          :alt="t('opportunite.upload.image_n', { n: i + 1 })"
          class="h-24 w-full object-cover rounded-md border border-af-bordure"
        />
        <span
          v-if="i === 0"
          class="absolute top-1 left-1 px-1.5 py-0.5 rounded bg-custom-chocolat text-white text-[10px] font-medium"
        >
          {{ t('opportunite.upload.couverture') }}
        </span>
        <div class="absolute inset-x-1 bottom-1 flex justify-between gap-1">
          <button
            v-if="i !== 0"
            type="button"
            class="px-1.5 py-0.5 rounded bg-white/90 text-custom-chocolat text-[10px] font-medium hover:bg-af-surface"
            @click="definirCouverture(i)"
          >
            {{ t('opportunite.upload.couverture') }}
          </button>
          <button
            type="button"
            class="ms-auto px-1.5 py-0.5 rounded bg-white/90 text-af-faux text-[10px] font-medium hover:bg-af-surface"
            @click="retirer(i)"
          >
            {{ t('commun.actions.retirer') }}
          </button>
        </div>
      </div>
    </div>

    <label
      v-if="placesRestantes > 0"
      class="flex items-center justify-center gap-2 w-full px-3 py-4 border border-dashed border-af-bordure rounded-md cursor-pointer hover:border-custom-chocolat hover:bg-custom-chocolat/5 transition-colors text-sm text-af-corps"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
      </svg>
      <span>{{ t('opportunite.upload.ajouter_image', { n: placesRestantes }, placesRestantes) }}</span>
      <input type="file" accept="image/jpeg,image/png" multiple class="hidden" @change="onChange" />
    </label>

    <p v-if="enChargement" class="text-xs text-af-atone mt-1">{{ t('opportunite.upload.en_cours') }}</p>
    <p v-if="erreurLocale" class="text-xs text-af-faux mt-1">{{ erreurLocale }}</p>
  </div>
</template>
