<template>
  <div class="bg-af-surface rounded-lg shadow-md p-6">
    <h3 class="text-lg font-bold mb-4">{{ t('universite.filtres.titre') }}</h3>

    <!-- Type de formation -->
    <div class="mb-6">
      <h4 class="text-sm font-medium text-af-corps mb-2">{{ t('universite.filtres.type') }}</h4>
      <div class="space-y-2">
        <label v-for="type in typesFormation" :key="type.value" class="flex items-center">
          <input type="checkbox"
                 v-model="filtres.types"
                 :value="type.value"
                 class="me-2 rounded text-af-indigo focus:ring-3 focus:ring-af-indigo">
          <span class="text-sm">{{ type.label }}</span>
        </label>
      </div>
    </div>

    <!-- Statut -->
    <div class="mb-6">
      <h4 class="text-sm font-medium text-af-corps mb-2">{{ t('universite.filtres.statut') }}</h4>
      <div class="space-y-2">
        <label v-for="statut in statutsFormation" :key="statut.value" class="flex items-center">
          <input type="checkbox"
                 v-model="filtres.statuts"
                 :value="statut.value"
                 class="me-2 rounded text-af-indigo focus:ring-3 focus:ring-af-indigo">
          <span class="text-sm">{{ statut.label }}</span>
        </label>
      </div>
    </div>

    <!-- Bouton reinitialiser -->
    <button @click="reinitialiser"
            class="w-full py-2 text-sm text-af-corps hover:text-af-encre border border-af-bordure rounded-md hover:bg-af-fond transition">
      {{ t('universite.filtres.reinitialiser') }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { useLibellesFormation } from '~/composables/useFormations'

const { t } = useI18n()

interface Filtres {
  types: string[]
  statuts: string[]
  gratuit: boolean | null
}

const emit = defineEmits<{
  (e: 'filtres-changes', filtres: Filtres): void
}>()

const filtres = reactive<Filtres>({
  types: [],
  statuts: [],
  gratuit: null
})

const { typesFormation, statutsFormation } = useLibellesFormation()

const reinitialiser = () => {
  filtres.types = []
  filtres.statuts = []
  filtres.gratuit = null
}

// Emettre les changements de filtres
watch(filtres, (newFiltres) => {
  emit('filtres-changes', { ...newFiltres })
}, { deep: true })
</script>
