<template>
  <div class="bg-af-surface rounded-lg shadow-md p-6 sticky top-24">
    <h3 class="font-semibold text-af-encre mb-6 flex items-center gap-2">
      <font-awesome-icon :icon="['fas', 'filter']" class="w-4 h-4 text-custom-chocolat" />
      {{ t('africantives.liste.filtres') }}
    </h3>

    <!-- Domaine : filtré via la barre de puces de la page (dédup, audit #8) -->

    <!-- Pays -->
    <div class="mb-6">
      <h4 class="text-sm font-medium text-af-corps mb-3">{{ t('commun.general.territoire') }}</h4>
      <select
        :value="modelValue.pays"
        @change="updatePays"
        class="w-full px-3 py-2 text-sm border border-af-bordure rounded-lg focus:ring-2 focus:ring-af-chocolat focus:border-af-chocolat bg-af-surface"
      >
        <option value="">{{ t('africantives.liste.tous_territoires') }}</option>
        <option v-for="p in pays" :key="p" :value="p">
          {{ nomTerritoire(p) }}
        </option>
      </select>
    </div>

    <!-- Separateur -->
    <hr class="my-6 border-af-bordure" />

    <!-- Tri -->
    <div class="mb-6">
      <h4 class="text-sm font-medium text-af-corps mb-3">{{ t('africantives.liste.trier_par') }}</h4>
      <select
        :value="modelValue.tri"
        @change="updateTri"
        class="w-full px-3 py-2 text-sm border border-af-bordure rounded-lg focus:ring-2 focus:ring-af-chocolat focus:border-af-chocolat bg-af-surface"
      >
        <option value="recent">{{ t('africantives.liste.tri_recent') }}</option>
        <option value="ancien">{{ t('africantives.liste.tri_ancien') }}</option>
        <option value="titre">{{ t('africantives.liste.tri_titre') }}</option>
      </select>
    </div>

    <!-- Bouton reinitialiser -->
    <button
      @click="$emit('reset')"
      class="w-full py-2.5 text-sm font-medium text-af-corps bg-af-fond rounded-lg hover:bg-af-bordure transition-colors flex items-center justify-center gap-2"
    >
      <font-awesome-icon :icon="['fas', 'rotate-left']" class="w-3 h-3" />
      {{ t('africantives.liste.reinitialiser_filtres') }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useAfricantives'

export interface FiltresAfricantive {
  domaine: string
  pays: string
  recherche: string
  tri: string
}

const props = defineProps<{
  modelValue: FiltresAfricantive
}>()

const emit = defineEmits<{
  'update:modelValue': [value: FiltresAfricantive]
  'reset': []
}>()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const pays = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))
const { t } = useI18n()

const updatePays = (event: Event) => {
  emit('update:modelValue', {
    ...props.modelValue,
    pays: (event.target as HTMLSelectElement).value,
  })
}

const updateTri = (event: Event) => {
  emit('update:modelValue', {
    ...props.modelValue,
    tri: (event.target as HTMLSelectElement).value,
  })
}
</script>
