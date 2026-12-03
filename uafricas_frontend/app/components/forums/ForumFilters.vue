<template>
  <div class="py-4 border-b border-af-bordure relative z-50 shadow-md bg-af-fond">
    <div class="container mx-auto px-4">
      <!-- En-tête du menu -->
      <div class="flex items-center justify-between mb-6">
        <div class="flex items-center space-x-4">
          <div class="bg-custom-green p-2 rounded-lg">
            <font-awesome-icon icon="fa-solid fa-filter" class="text-white text-lg" />
          </div>
          <div>
            <h2 class="font-bold text-xl text-af-encre">Menu de navigation</h2>
            <p class="text-sm text-af-corps">Filtrez et organisez vos contenus</p>
          </div>
        </div>

        <!-- Profil utilisateur -->
        <div class="flex items-center bg-af-surface rounded-lg p-3 shadow-md border border-af-bordure">
          <div class="relative">
            <img
              class="h-12 w-12 rounded-full border-2 border-custom-green object-cover"
              :src="userPhoto || 'https://www.pngall.com/wp-content/uploads/5/Profile-PNG-Clipart.png'"
            />
            <div class="absolute -top-1 -right-1 bg-af-vert h-4 w-4 rounded-full border-2 border-white"></div>
          </div>
          <div class="ml-3">
            <div class="font-bold text-af-encre">{{ userName }}</div>
            <div class="text-sm text-af-atone">{{ userEmail }}</div>
          </div>
        </div>
      </div>

      <!-- Boutons de contrôle -->
      <div class="flex flex-wrap gap-3 mb-4">
        <button
          @click="showFilters = !showFilters"
          class="flex items-center space-x-2 px-4 py-2 rounded-lg transition-all duration-300 border-2"
          :class="showFilters
            ? 'bg-custom-green text-white border-custom-green shadow-md'
            : 'bg-af-surface text-custom-green border-custom-green hover:bg-custom-green hover:text-white'"
        >
          <font-awesome-icon icon="fa-solid fa-tags" class="text-sm" />
          <span class="font-medium">Filtres rapides</span>
          <font-awesome-icon :icon="showFilters ? 'fa-solid fa-chevron-up' : 'fa-solid fa-chevron-down'" class="text-sm" />
        </button>

        <button
          @click="showAdvancedSearch = !showAdvancedSearch"
          class="flex items-center space-x-2 px-4 py-2 rounded-lg transition-all duration-300 border-2"
          :class="showAdvancedSearch
            ? 'bg-custom-green text-white border-custom-green shadow-md'
            : 'bg-af-surface text-custom-green border-custom-green hover:bg-custom-green hover:text-white'"
        >
          <font-awesome-icon icon="fa-solid fa-search" class="text-sm" />
          <span class="font-medium">Recherche avancée</span>
          <font-awesome-icon :icon="showAdvancedSearch ? 'fa-solid fa-chevron-up' : 'fa-solid fa-chevron-down'" class="text-sm" />
        </button>
      </div>

      <!-- Section Filtres rapides -->
      <div v-if="showFilters" class="transform transition-all duration-500 ease-out mb-4">
        <div class="bg-af-surface rounded-lg p-6 shadow-md border border-af-bordure">
          <div class="flex items-center mb-4">
            <div class="bg-af-indigo/10 p-2 rounded-lg mr-3">
              <font-awesome-icon icon="fa-solid fa-tags" class="text-af-indigo text-lg" />
            </div>
            <h3 class="font-bold text-lg text-af-encre">Filtres rapides</h3>
          </div>
          <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-5 gap-3">
            <label
              v-for="filter in quickFilters"
              :key="filter.key"
              class="flex items-center space-x-3 p-3 rounded-lg border border-af-bordure hover:border-custom-green hover:bg-af-vert/10 transition-all cursor-pointer"
            >
              <input
                type="checkbox"
                class="w-4 h-4 text-custom-green bg-af-fond border-af-bordure rounded focus:ring-3 focus:ring-custom-green"
                :checked="filters[filter.key as keyof typeof filters]"
                @change="emit('update:filters', { ...filters, [filter.key]: ($event.target as HTMLInputElement).checked })"
              />
              <span class="text-sm font-medium text-af-corps">{{ filter.label }}</span>
            </label>
          </div>
        </div>
      </div>

      <!-- Section Recherche avancée -->
      <div v-if="showAdvancedSearch" class="transform transition-all duration-500 ease-out">
        <div class="bg-af-surface rounded-lg p-6 shadow-md border border-af-bordure">
          <div class="flex items-center mb-4">
            <div class="bg-af-indigo/10 p-2 rounded-lg mr-3">
              <font-awesome-icon icon="fa-solid fa-search" class="text-af-indigo text-lg" />
            </div>
            <h3 class="font-bold text-lg text-af-encre">Recherche avancée</h3>
          </div>
          <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
            <div class="space-y-2">
              <label class="block text-sm font-bold text-af-corps">
                <font-awesome-icon icon="fa-solid fa-flag" class="mr-2 text-custom-green" />Territoire:
              </label>
              <select
                :value="filterCountry"
                @change="emit('update:filterCountry', ($event.target as HTMLSelectElement).value)"
                class="w-full rounded-lg p-3 border border-af-bordure focus:border-custom-green focus:ring-2 focus:ring-custom-green/20 transition-all bg-af-surface"
              >
                <option value="">Choisir un territoire</option>
                <option v-for="pays in PAYS" :key="pays" :value="pays">{{ pays }}</option>
              </select>
            </div>
            <div class="space-y-2">
              <label class="block text-sm font-bold text-af-corps">
                <font-awesome-icon icon="fa-solid fa-users" class="mr-2 text-custom-green" />Groupe ethnique:
              </label>
              <select
                :value="filterEthnie"
                @change="emit('update:filterEthnie', ($event.target as HTMLSelectElement).value)"
                class="w-full rounded-lg p-3 border border-af-bordure focus:border-custom-green focus:ring-2 focus:ring-custom-green/20 transition-all bg-af-surface"
              >
                <option value="">Choisir une ethnie</option>
                <option v-for="ethnie in ETHNIES" :key="ethnie" :value="ethnie">{{ ethnie }}</option>
              </select>
            </div>
            <div class="space-y-2">
              <label class="block text-sm font-bold text-af-corps">
                <font-awesome-icon icon="fa-solid fa-tag" class="mr-2 text-custom-green" />Catégorie:
              </label>
              <select
                :value="filterCategory"
                @change="emit('update:filterCategory', ($event.target as HTMLSelectElement).value)"
                class="w-full rounded-lg p-3 border border-af-bordure focus:border-custom-green focus:ring-2 focus:ring-custom-green/20 transition-all bg-af-surface"
              >
                <option v-for="type in TYPES_FORUM" :key="type.value" :value="type.value">{{ type.label }}</option>
              </select>
            </div>
          </div>
          <div class="mt-6">
            <button
              @click="emit('applyFilters')"
              class="text-white py-3 px-8 rounded-lg transition-all duration-300 transform shadow-md font-medium bg-custom-green"
            >
              <font-awesome-icon icon="fa-solid fa-filter" class="mr-2" />
              Appliquer les filtres
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { TYPES_FORUM, PAYS, ETHNIES } from '~/mocks/forums'

const props = defineProps<{
  userName: string
  userEmail: string
  userPhoto: string | null
  filters: {
    mesPublications: boolean
    bonnesPratiques: boolean
    citations: boolean
    proverbesAdages: boolean
    histoire: boolean
  }
  filterCountry: string
  filterEthnie: string
  filterCategory: string
}>()

const emit = defineEmits<{
  'update:filters': [value: typeof props.filters]
  'update:filterCountry': [value: string]
  'update:filterEthnie': [value: string]
  'update:filterCategory': [value: string]
  applyFilters: []
}>()

const showFilters = ref(true)
const showAdvancedSearch = ref(false)

const quickFilters = [
  { key: 'mesPublications', label: 'Mes publications' },
  { key: 'bonnesPratiques', label: 'Bonnes pratiques' },
  { key: 'citations', label: 'Citations' },
  { key: 'proverbesAdages', label: 'Proverbes/Adages' },
  { key: 'histoire', label: 'Histoire' }
]
</script>
