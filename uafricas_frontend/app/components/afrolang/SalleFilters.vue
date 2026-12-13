<template>
  <div class="bg-af-surface rounded-lg shadow-md p-6 sticky top-24">
    <!-- Header -->
    <div class="flex items-center justify-between mb-6">
      <h3 class="text-lg font-semibold text-af-encre flex items-center gap-2">
        <font-awesome-icon :icon="['fas', 'filter']" class="w-5 h-5 text-af-indigo" />
        {{ $t('afrolang.filtres.titre') }}
      </h3>
      <button
        class="text-sm text-af-atone hover:text-af-indigo transition-colors"
        @click="$emit('reset')"
      >
        {{ $t('commun.actions.reinitialiser') }}
      </button>
    </div>

    <!-- Filtre par langue -->
    <div class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'language']" class="w-4 h-4 me-2 text-af-atone" />
        {{ $t('commun.general.langue') }}
      </label>
      <select
        v-model="localFiltres.langue"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-af-indigo focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option value="">{{ $t('afrolang.filtres.toutes_langues') }}</option>
        <option v-for="langue in langues" :key="langue" :value="langue">
          {{ langue }}
        </option>
      </select>
    </div>

    <!-- Filtre par pays d'origine (feature 001-afrolang-pays-origine) -->
    <div v-if="pays.length > 0" class="mb-6">
      <label class="block text-sm font-medium text-af-corps mb-2">
        <font-awesome-icon :icon="['fas', 'globe']" class="w-4 h-4 me-2 text-af-atone" />
        {{ $t('afrolang.filtres.territoire_origine') }}
      </label>

      <!-- Choix de la zone (radio) qui pilote le contenu du menu déroulant -->
      <div class="grid grid-cols-3 gap-2 mb-3">
        <label
          v-for="option in ZONES_TERRITOIRE"
          :key="option.value"
          :class="[
            'flex items-center justify-center px-2 py-2 rounded-lg text-xs font-medium whitespace-nowrap cursor-pointer transition-all',
            zoneTerritoire === option.value
              ? 'bg-af-indigo text-white shadow-sm'
              : 'bg-af-fond text-af-corps hover:bg-af-bordure',
          ]"
        >
          <input
            v-model="zoneTerritoire"
            type="radio"
            :value="option.value"
            class="sr-only"
          />
          {{ $t(option.label) }}
        </label>
      </div>

      <select
        v-model="localFiltres.pays_id"
        class="w-full p-3 bg-af-fond border border-af-bordure rounded-lg focus:outline-hidden focus:ring-2 focus:ring-af-indigo focus:border-transparent transition-all"
        @change="emitChange"
      >
        <option value="">{{ $t('afrolang.filtres.tous_territoires') }}</option>
        <option v-for="p in territoiresDisponibles" :key="p.id" :value="p.id">
          {{ p.nomAffiche }}
        </option>
      </select>
    </div>

    <!-- Statistiques -->
    <div class="pt-6 border-t border-af-bordure">
      <h4 class="text-sm font-medium text-af-atone uppercase tracking-wider mb-4">{{ $t('afrolang.filtres.statistiques') }}</h4>
      <div class="space-y-3">
        <div class="flex justify-between items-center p-3 bg-af-fond rounded-lg">
          <span class="text-sm text-af-corps">{{ $t('afrolang.filtres.total_salles') }}</span>
          <span class="font-bold text-af-encre text-lg">{{ totalSalles }}</span>
        </div>
        <div class="flex justify-between items-center p-3 bg-af-indigo/10 rounded-lg">
          <span class="text-sm text-af-indigo">{{ $t('afrolang.filtres.resultats_filtres') }}</span>
          <span class="font-bold text-af-indigo text-lg">{{ filteredCount }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { PaysOrigineLight, SalleFiltres } from '~/composables/useAfrolang'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

const props = defineProps<{
  totalSalles: number
  filteredCount: number
  modelValue: SalleFiltres
  langues: string[]
  pays: PaysOrigineLight[]
}>()

const emit = defineEmits<{
  'update:modelValue': [filtres: SalleFiltres]
  reset: []
}>()

const localFiltres = ref<SalleFiltres>({ ...props.modelValue })

// Zone géographique qui pilote le contenu du menu déroulant des territoires
const ZONES_TERRITOIRE = [
  { value: 'tout' as const, label: 'afrolang.filtres.zones.tout' },
  { value: 'afrique' as const, label: 'afrolang.filtres.zones.afrique' },
  { value: 'hors_afrique' as const, label: 'afrolang.filtres.zones.hors_afrique' },
]
type ZoneTerritoire = (typeof ZONES_TERRITOIRE)[number]['value']

// La zone est portée par le modèle (`filtres.zone`) : elle filtre aussi la
// liste des salles, pas seulement le contenu du menu déroulant des territoires.
const zoneTerritoire = computed<ZoneTerritoire>({
  get: () => localFiltres.value.zone ?? 'tout',
  set: (valeur) => {
    localFiltres.value.zone = valeur
    // Contenus disjoints : changer de zone réinitialise le territoire choisi.
    if (localFiltres.value.pays_id) localFiltres.value.pays_id = ''
    emitChange()
  },
})

const PAYS_AFRICAINS_SET = new Set<string>(PAYS_AFRICAINS_ISO2)

const estAfricain = (p: PaysOrigineLight): boolean =>
  !!p.code_iso2 && PAYS_AFRICAINS_SET.has(p.code_iso2.toLowerCase())

// Nom affiché localisé (code ISO2 du référentiel), tri sur ce nom ; la valeur reste l'id.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const territoiresDisponibles = computed(() => {
  const source = zoneTerritoire.value === 'tout'
    ? props.pays
    : props.pays.filter(p => (zoneTerritoire.value === 'afrique' ? estAfricain(p) : !estAfricain(p)))
  return source
    .map(p => ({ ...p, nomAffiche: nomTerritoire(p.nom, p.code_iso2) }))
    .sort((a, b) => a.nomAffiche.localeCompare(b.nomAffiche, localeTerritoires.value))
})

watch(
  () => props.modelValue,
  (newValue) => {
    localFiltres.value = { ...newValue }
    // Aligner la zone sur le territoire sélectionné (ex. reset externe), sans
    // repasser par le setter de la computed (qui émettrait / viderait pays_id).
    // En zone « Tout » on ne réaligne pas : le choix englobe les deux zones.
    const selection = newValue.zone === 'tout'
      ? undefined
      : props.pays.find(p => p.id === newValue.pays_id)
    if (selection) {
      localFiltres.value.zone = estAfricain(selection) ? 'afrique' : 'hors_afrique'
    }
  },
  { deep: true },
)

const emitChange = () => {
  emit('update:modelValue', { ...localFiltres.value })
}
</script>
