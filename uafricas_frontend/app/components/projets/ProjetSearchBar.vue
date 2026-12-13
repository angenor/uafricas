<template>
  <div class="relative">
    <div class="relative">
      <font-awesome-icon
        :icon="['fas', 'search']"
        class="absolute left-4 top-1/2 transform -translate-y-1/2 text-af-atone w-5 h-5"
      />
      <input
        v-model="searchQuery"
        type="text"
        :placeholder="t('projets.recherche.placeholder_court')"
        class="w-full ps-12 pe-4 py-3 bg-af-surface border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all shadow-xs"
        @input="onInput"
      />
      <button
        v-if="searchQuery"
        class="absolute right-4 top-1/2 transform -translate-y-1/2 text-af-atone hover:text-af-corps"
        :aria-label="t('commun.actions.effacer')"
        @click="clearSearch"
      >
        <font-awesome-icon :icon="['fas', 'times']" class="w-4 h-4" />
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
const { t } = useI18n()

const searchQuery = defineModel<string>({ default: '' })

const emit = defineEmits<{
  search: []
}>()

let debounceTimer: ReturnType<typeof setTimeout> | null = null

const onInput = () => {
  if (debounceTimer) {
    clearTimeout(debounceTimer)
  }
  debounceTimer = setTimeout(() => {
    emit('search')
  }, 500)
}

const clearSearch = () => {
  searchQuery.value = ''
  emit('search')
}

onUnmounted(() => {
  if (debounceTimer) {
    clearTimeout(debounceTimer)
  }
})
</script>
