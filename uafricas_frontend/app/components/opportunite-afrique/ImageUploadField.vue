<script setup lang="ts">
import {
  useOpportuniteAfrique,
  preparerImageContribution,
  IMAGE_TAILLE_MAX,
} from '~/composables/useOpportuniteAfrique'

interface Props {
  modelValue: string
  label?: string
}

// `label` sans défaut figé : le libellé par défaut est traduit à l'affichage.
const props = withDefaults(defineProps<Props>(), {
  label: undefined,
})

const { t } = useI18n()

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
}>()

const { uploaderImageContribution, resoudreUrlImage, erreur } = useOpportuniteAfrique()

const FORMATS = ['image/jpeg', 'image/png']

const enChargement = ref(false)
const erreurLocale = ref('')

const apercu = computed(() => resoudreUrlImage(props.modelValue))

const onChange = async (event: Event) => {
  const input = event.target as HTMLInputElement
  const fichier = input.files?.[0]
  if (!fichier) return

  erreurLocale.value = ''
  if (!FORMATS.includes(fichier.type)) {
    erreurLocale.value = t('opportunite.upload.format')
    input.value = ''
    return
  }

  enChargement.value = true
  try {
    const prepare = await preparerImageContribution(fichier)
    if (prepare.size > IMAGE_TAILLE_MAX) {
      erreurLocale.value = t('opportunite.upload.trop_volumineuse')
      return
    }
    const url = await uploaderImageContribution(prepare)
    if (url) {
      emit('update:modelValue', url)
    }
    else {
      erreurLocale.value = erreur.value || t('opportunite.upload.echec_reessayer')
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

const retirer = () => {
  emit('update:modelValue', '')
}
</script>

<template>
  <div>
    <label class="block text-sm font-medium text-af-corps mb-1">{{ label ?? t('opportunite.upload.label_image') }}</label>

    <!-- Aperçu si une image est définie -->
    <div v-if="modelValue" class="flex items-center gap-3">
      <img
        :src="apercu"
        :alt="t('opportunite.upload.apercu')"
        class="h-20 w-20 object-cover rounded-md border border-af-bordure"
      />
      <div class="flex flex-col gap-2">
        <label
          class="inline-flex items-center px-3 py-1.5 text-xs font-medium text-custom-chocolat border border-custom-chocolat/40 rounded-md cursor-pointer hover:bg-custom-chocolat/5 transition-colors"
        >
          {{ t('opportunite.upload.remplacer') }}
          <input type="file" accept="image/jpeg,image/png" class="hidden" @change="onChange" />
        </label>
        <button
          type="button"
          class="inline-flex items-center px-3 py-1.5 text-xs font-medium text-af-faux hover:underline"
          @click="retirer"
        >
          {{ t('commun.actions.retirer') }}
        </button>
      </div>
    </div>

    <!-- Sélecteur si aucune image -->
    <label
      v-else
      class="flex items-center justify-center gap-2 w-full px-3 py-4 border border-dashed border-af-bordure rounded-md cursor-pointer hover:border-custom-chocolat hover:bg-custom-chocolat/5 transition-colors text-sm text-af-corps"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
      </svg>
      <span>{{ t('opportunite.upload.choisir_image') }}</span>
      <input type="file" accept="image/jpeg,image/png" class="hidden" @change="onChange" />
    </label>

    <p v-if="enChargement" class="text-xs text-af-atone mt-1">{{ t('opportunite.upload.en_cours') }}</p>
    <p v-if="erreurLocale" class="text-xs text-af-faux mt-1">{{ erreurLocale }}</p>
  </div>
</template>
