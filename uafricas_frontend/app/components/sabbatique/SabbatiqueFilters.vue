<template>
  <div class="flex flex-wrap gap-2 items-center mb-6 bg-af-surface rounded-lg shadow-sm p-3">
    <!-- Filtre par type -->
    <select
      v-model="localFiltres.type"
      class="font-medium px-3 py-2 text-sm rounded-lg cursor-pointer bg-af-surface border border-af-chocolat text-af-chocolat focus:outline-hidden"
      @change="emitUpdate"
    >
      <option
        v-for="type in TYPES_PROGRAMME"
        :key="type.value"
        :value="type.value"
      >
        {{ t(type.cle) }}
      </option>
    </select>

    <!-- Filtre par pays -->
    <select
      v-model="localFiltres.pays"
      class="font-medium px-3 py-2 text-sm rounded-lg cursor-pointer bg-af-surface border border-af-chocolat text-af-chocolat focus:outline-hidden"
      @change="emitUpdate"
    >
      <option
        v-for="pays in paysTries"
        :key="pays.value"
        :value="pays.value"
      >
        {{ pays.value ? nomTerritoire(pays.value) : t('sabbatique.tous_territoires') }}
      </option>
    </select>

    <!-- Filtre par domaine -->
    <select
      v-model="localFiltres.domaine"
      class="font-medium px-3 py-2 text-sm rounded-lg cursor-pointer bg-af-surface border border-af-chocolat text-af-chocolat focus:outline-hidden"
      @change="emitUpdate"
    >
      <option
        v-for="domaine in DOMAINES"
        :key="domaine.value"
        :value="domaine.value"
      >
        {{ t(domaine.cle) }}
      </option>
    </select>

    <!-- Recherche textuelle -->
    <div class="relative flex-1 min-w-48">
      <input
        v-model="localFiltres.recherche"
        type="text"
        :placeholder="t('commun.formulaire.recherche_placeholder')"
        class="w-full ps-9 pe-3 py-2 text-sm rounded-lg border border-af-bordure focus:border-af-vert focus:outline-hidden"
        @input="emitUpdate"
      />
      <font-awesome-icon
        class="absolute left-3 top-1/2 -translate-y-1/2 text-af-atone-2 h-4"
        :icon="['fas', 'search']"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, watch } from 'vue'
import {
  TYPES_PROGRAMME,
  PAYS_AFRICAINS,
  DOMAINES,
  type SabbatiqueFiltres,
} from '~/composables/useSabbatiques'

const props = defineProps<{
  modelValue: SabbatiqueFiltres
}>()

const { t } = useI18n()
const nomTerritoire = useNomTerritoire()
const { localeIntl } = useFormatLocale()
/** « Tous » en tête, puis les territoires triés sur leur nom affiché. */
const paysTries = computed(() => [
  PAYS_AFRICAINS[0]!,
  ...PAYS_AFRICAINS.slice(1).sort((a, b) => nomTerritoire(a.value).localeCompare(nomTerritoire(b.value), localeIntl.value)),
])

const emit = defineEmits<{
  (e: 'update:modelValue', filtres: SabbatiqueFiltres): void
}>()

const localFiltres = reactive<SabbatiqueFiltres>({
  type: props.modelValue.type,
  pays: props.modelValue.pays,
  domaine: props.modelValue.domaine,
  recherche: props.modelValue.recherche
})

watch(() => props.modelValue, (newVal) => {
  localFiltres.type = newVal.type
  localFiltres.pays = newVal.pays
  localFiltres.domaine = newVal.domaine
  localFiltres.recherche = newVal.recherche
}, { deep: true })

const emitUpdate = () => {
  emit('update:modelValue', { ...localFiltres })
}
</script>
