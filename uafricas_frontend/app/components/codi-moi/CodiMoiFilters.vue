<template>
  <div class="max-w-5xl mx-auto -mt-6 relative z-10 px-4">
    <div class="bg-af-surface rounded-lg shadow-md p-3 flex flex-col sm:flex-row sm:items-center gap-2">
      <!-- Champ de recherche avec icône intégrée -->
      <div class="relative flex-1">
        <font-awesome-icon
          icon="fa-solid fa-search"
          class="absolute left-3 top-1/2 -translate-y-1/2 text-af-atone text-sm"
        />
        <input
          :value="searchKeywords"
          @input="emit('update:searchKeywords', ($event.target as HTMLInputElement).value)"
          type="text"
          class="w-full ps-9 pe-3 py-2 text-sm border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green transition-all"
          :placeholder="t('codimoi.filtres.recherche_placeholder')"
        />
      </div>

      <!-- Filtre pays -->
      <select
        :value="searchPays"
        @change="emit('update:searchPays', ($event.target as HTMLSelectElement).value)"
        class="px-3 py-2 text-sm border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green transition-all sm:w-44 bg-af-surface"
      >
        <option value="">{{ t('codimoi.page.tous_territoires') }}</option>
        <option v-for="pays in paysAfricainsTries" :key="pays" :value="pays">{{ nomTerritoire(pays) }}</option>
      </select>

      <!-- Catégories en pills compactes -->
      <div class="flex flex-wrap gap-1.5 sm:border-s sm:border-af-bordure sm:ps-2">
        <button
          v-for="category in CATEGORIES_POST"
          :key="category.value"
          @click="emit('update:activeCategory', activeCategory === category.value ? '' : category.value)"
          class="px-3 py-1.5 rounded-full text-xs cursor-pointer transition-all duration-200 whitespace-nowrap"
          :class="
            activeCategory === category.value
              ? 'bg-custom-chocolat text-white'
              : 'bg-af-fond text-af-corps hover:bg-af-bordure'
          "
        >
          <font-awesome-icon :icon="category.icon" class="me-1" />
          {{ t(category.cle) }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { CATEGORIES_POST, PAYS_AFRICAINS } from '~/composables/useCodiMoi'

defineProps<{
  activeCategory: string
  searchKeywords: string
  searchPays: string
}>()

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const paysAfricainsTries = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

const emit = defineEmits<{
  'update:activeCategory': [value: string]
  'update:searchKeywords': [value: string]
  'update:searchPays': [value: string]
}>()
</script>
