<template>
  <!-- Overlay -->
  <Transition
    enter-active-class="transition-opacity duration-300"
    enter-from-class="opacity-0"
    enter-to-class="opacity-100"
    leave-active-class="transition-opacity duration-300"
    leave-from-class="opacity-100"
    leave-to-class="opacity-0"
  >
    <div
      v-if="isOpen"
      class="fixed inset-0 bg-black/50 z-40"
      @click="$emit('close')"
    />
  </Transition>

  <!-- Drawer -->
  <Transition
    enter-active-class="transition-transform duration-300"
    enter-from-class="-translate-x-full"
    enter-to-class="translate-x-0"
    leave-active-class="transition-transform duration-300"
    leave-from-class="translate-x-0"
    leave-to-class="-translate-x-full"
  >
    <div
      v-if="isOpen"
      class="fixed top-0 left-0 h-full w-80 max-w-[85vw] bg-af-surface z-50 shadow-md overflow-y-auto"
    >
      <!-- Header -->
      <div class="flex items-center justify-between p-4 border-b border-af-bordure">
        <h3 class="text-lg font-semibold text-af-encre flex items-center gap-2">
          <font-awesome-icon :icon="['fas', 'filter']" class="w-5 h-5 text-custom-green" />
          {{ t('projets.filtres.titre') }}
        </h3>
        <button
          class="p-2 text-af-atone hover:text-af-corps hover:bg-af-fond rounded-lg transition-colors"
          :aria-label="t('commun.actions.fermer')"
          @click="$emit('close')"
        >
          <font-awesome-icon :icon="['fas', 'times']" class="w-5 h-5" />
        </button>
      </div>

      <!-- Filtres -->
      <div class="p-4 space-y-6">
        <!-- Filtre par pays -->
        <div>
          <label class="block text-sm font-medium text-af-corps mb-2">
            <font-awesome-icon :icon="['fas', 'globe-africa']" class="w-4 h-4 me-2 text-af-atone" />
            {{ t('commun.general.territoire') }}
          </label>
          <select
            v-model="localFiltres.pays"
            class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent"
            @change="emitChange"
          >
            <option v-for="pays in paysAfricains" :key="pays.value" :value="pays.value">
              {{ pays.cle ? t(pays.cle) : nomTerritoire(pays.value) }}
            </option>
          </select>
        </div>

        <!-- Filtre par budget -->
        <div>
          <label class="block text-sm font-medium text-af-corps mb-2">
            <font-awesome-icon :icon="['fas', 'coins']" class="w-4 h-4 me-2 text-af-atone" />
            {{ t('projets.filtres.budget_max') }}
          </label>
          <select
            v-model="localFiltres.budgetMax"
            class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent"
            @change="emitChange"
          >
            <option v-for="budget in budgets" :key="budget.value" :value="budget.value">
              {{ t(budget.cle) }}
            </option>
          </select>
        </div>

        <!-- Filtre par durée -->
        <div>
          <label class="block text-sm font-medium text-af-corps mb-2">
            <font-awesome-icon :icon="['fas', 'clock']" class="w-4 h-4 me-2 text-af-atone" />
            {{ t('projets.filtres.duree') }}
          </label>
          <select
            v-model="localFiltres.duree"
            class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent"
            @change="emitChange"
          >
            <option v-for="duree in durees" :key="duree.value" :value="duree.value">
              {{ t(duree.cle) }}
            </option>
          </select>
        </div>

        <!-- Tri -->
        <div>
          <label class="block text-sm font-medium text-af-corps mb-2">
            <font-awesome-icon :icon="['fas', 'sort']" class="w-4 h-4 me-2 text-af-atone" />
            {{ t('projets.filtres.trier_par') }}
          </label>
          <select
            v-model="localFiltres.sortBy"
            class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent"
            @change="emitChange"
          >
            <option v-for="option in sortOptions" :key="option.value" :value="option.value">
              {{ t(option.cle) }}
            </option>
          </select>
        </div>

        <!-- Statistiques -->
        <div class="pt-4 border-t border-af-bordure">
          <div class="space-y-3">
            <div class="flex justify-between items-center p-3 bg-af-fond rounded-lg">
              <span class="text-sm text-af-corps">{{ t('projets.statistiques.total_projets') }}</span>
              <span class="font-bold text-af-encre">{{ totalProjets }}</span>
            </div>
            <div class="flex justify-between items-center p-3 bg-af-vert/10 rounded-lg">
              <span class="text-sm text-af-vert">{{ t('projets.statistiques.resultats') }}</span>
              <span class="font-bold text-af-vert">{{ filteredCount }}</span>
            </div>
          </div>
        </div>

        <!-- Boutons d'action -->
        <div class="space-y-3 pt-4">
          <button
            class="w-full p-3 text-white rounded-lg font-medium hover:shadow-md transition-all bg-custom-green"
            @click="$emit('close')"
          >
            {{ t('projets.filtres.appliquer') }}
          </button>
          <button
            class="w-full p-3 bg-af-fond text-af-corps rounded-lg font-medium hover:bg-af-bordure transition-all"
            @click="resetAndClose"
          >
            {{ t('commun.actions.reinitialiser') }}
          </button>
        </div>
      </div>
    </div>
  </Transition>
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
  isOpen: boolean
  totalProjets: number
  filteredCount: number
  modelValue: FiltresProjetPage
}>()

const emit = defineEmits<{
  'update:modelValue': [filtres: FiltresProjetPage]
  close: []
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

const resetAndClose = () => {
  emit('reset')
  emit('close')
}
</script>
