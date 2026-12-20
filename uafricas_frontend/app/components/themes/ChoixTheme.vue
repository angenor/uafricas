<template>
  <div class="flex flex-col gap-3">
    <AfricansChamp
      :model-value="modelValue"
      :libelle="t('themes.choix.libelle')"
      type="select"
      :obligatoire="obligatoire"
      @update:model-value="$emit('update:modelValue', $event)"
    >
      <option value="">{{ t('themes.choix.choisir') }}</option>
      <option v-for="theme in themes" :key="theme.id" :value="theme.id">{{ theme.nom }}</option>
      <option :value="THEME_AUTRE">{{ t('themes.choix.autre') }}</option>
    </AfricansChamp>

    <div v-if="idees.length">
      <p class="text-[12px]/[1.4] text-af-atone">{{ t('themes.choix.idees') }}</p>
      <ul class="mt-2 max-h-56 divide-y divide-af-bordure overflow-y-auto rounded-lg border border-af-bordure">
        <li v-for="idee in idees" :key="idee">
          <button
            type="button"
            class="w-full px-3 py-2.5 text-start text-[14px]/[1.4] hover:bg-af-chocolat/[0.07] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat"
            :class="idee === titre ? 'bg-af-chocolat/15 font-semibold text-af-chocolat' : 'text-af-encre'"
            :aria-pressed="idee === titre"
            @click="$emit('idee', idee)"
          >
            {{ idee }}
          </button>
        </li>
      </ul>
    </div>
  </div>
</template>

<script setup lang="ts">
import { THEME_AUTRE } from '~/utils/themesAfricalive'
import type { SujetsParTheme } from '~/composables/useThemesAfricalive'

const props = defineProps<{
  modelValue: string
  /** Titre saisi : l'idée choisie reste marquée. */
  titre?: string
  obligatoire?: boolean
}>()
defineEmits<{ 'update:modelValue': [string], 'idee': [string] }>()

const { t, locale } = useI18n()
const { themes, chargerSujets } = useThemesAfricalive()

const sujets = shallowRef<SujetsParTheme>({})
const idees = computed(() => sujets.value[props.modelValue] ?? [])

watch([() => props.modelValue, locale], async () => {
  if (props.modelValue) sujets.value = await chargerSujets()
}, { immediate: true })
</script>
