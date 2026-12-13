<template>
  <div class="bg-af-surface rounded-lg shadow-md p-6 sticky top-24">
    <!-- Header -->
    <div class="flex items-center justify-between mb-6">
      <h3 class="text-lg font-semibold text-af-encre flex items-center gap-2">
        <font-awesome-icon :icon="['fas', 'filter']" class="w-5 h-5 text-custom-green" />
        {{ t('projets.filtres.titre') }}
      </h3>
      <button
        class="text-sm text-af-atone hover:text-custom-green transition-colors"
        @click="$emit('reset')"
      >
        {{ t('commun.actions.reinitialiser') }}
      </button>
    </div>

    <!-- Filtre par pays -->
    <div class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'globe-africa']" class="w-4 h-4 me-2 text-af-atone" />
        {{ t('commun.general.territoire') }}
      </label>
      <select
        v-model="localFiltres.pays"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option v-for="pays in paysAfricains" :key="pays.value" :value="pays.value">
          {{ pays.cle ? t(pays.cle) : nomTerritoire(pays.value) }}
        </option>
      </select>
    </div>

    <!-- Filtre par budget -->
    <div class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'coins']" class="w-4 h-4 me-2 text-af-atone" />
        {{ t('projets.filtres.budget_max') }}
      </label>
      <select
        v-model="localFiltres.budgetMax"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option v-for="budget in budgets" :key="budget.value" :value="budget.value">
          {{ t(budget.cle) }}
        </option>
      </select>
    </div>

    <!-- Filtre par durée -->
    <div class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'clock']" class="w-4 h-4 me-2 text-af-atone" />
        {{ t('projets.filtres.duree') }}
      </label>
      <select
        v-model="localFiltres.duree"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option v-for="duree in durees" :key="duree.value" :value="duree.value">
          {{ t(duree.cle) }}
        </option>
      </select>
    </div>

    <!-- Tri -->
    <div class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'sort']" class="w-4 h-4 me-2 text-af-atone" />
        {{ t('projets.filtres.trier_par') }}
      </label>
      <select
        v-model="localFiltres.sortBy"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option v-for="option in sortOptions" :key="option.value" :value="option.value">
          {{ t(option.cle) }}
        </option>
      </select>
    </div>

    <!-- Statistiques -->
    <div class="pt-6 border-t border-af-bordure">
      <h4 class="text-sm font-medium text-af-atone uppercase tracking-wider mb-4">{{ t('projets.statistiques.titre') }}</h4>
      <div class="space-y-3">
        <div class="flex justify-between items-center p-3 bg-af-fond rounded-lg">
          <span class="text-sm text-af-corps">{{ t('projets.statistiques.total_projets') }}</span>
          <span class="font-bold text-af-encre text-lg">{{ totalProjets }}</span>
        </div>
        <div class="flex justify-between items-center p-3 bg-af-vert/10 rounded-lg">
          <span class="text-sm text-af-vert">{{ t('projets.statistiques.resultats_filtres') }}</span>
          <span class="font-bold text-af-vert text-lg">{{ filteredCount }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { PAYS_PROJETS, BUDGETS, DUREES, OPTIONS_TRI, type FiltresProjetPage } from '~/composables/useProjets'

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom (options génériques en tête) ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const paysAfricains = computed(() => [...PAYS_PROJETS.filter(p => p.cle), ...PAYS_PROJETS.filter(p => !p.cle).sort((a, b) => nomTerritoire(a.value).localeCompare(nomTerritoire(b.value), localeTerritoires.value))])
const budgets = BUDGETS
const durees = DUREES
const sortOptions = OPTIONS_TRI

const props = defineProps<{
  totalProjets: number
  filteredCount: number
  modelValue: FiltresProjetPage
}>()

const emit = defineEmits<{
  'update:modelValue': [filtres: FiltresProjetPage]
  reset: []
}>()

const localFiltres = ref<FiltresProjetPage>({ ...props.modelValue })

watch(
  () => props.modelValue,
  (newValue) => {
    localFiltres.value = { ...newValue }
  },
  { deep: true }
)

const emitChange = () => {
  emit('update:modelValue', { ...localFiltres.value })
}
</script>
