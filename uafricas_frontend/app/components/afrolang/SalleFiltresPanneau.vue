<template>
  <AfricansPanneau :titre="$t('afrolang.filtres.titre')" icone="fa-solid fa-sliders" :action-libelle="$t('commun.actions.reinitialiser')" en-ligne-sous-xl @action="$emit('reset')">
    <!-- Sous 1280 px : une rangée compacte sous la recherche. Au-delà : la
         colonne du panneau de rail. -->
    <div class="flex flex-wrap items-center gap-2 xl:flex-col xl:flex-nowrap xl:items-stretch xl:gap-5">
      <AfricansChamp v-model="langue" :libelle="$t('afrolang.filtres.langues')" type="select" libelle-discret class="max-xl:w-48">
        <option value="">{{ $t('afrolang.filtres.toutes_langues') }}</option>
        <option v-for="l in langues" :key="l" :value="l">{{ l }}</option>
      </AfricansChamp>

      <div v-if="pays.length" class="max-xl:contents xl:flex xl:flex-col xl:gap-2">
        <p id="af-zone-territoire" class="text-[14px]/[1.4] text-af-atone italic max-xl:sr-only">{{ $t('afrolang.filtres.territoires_origine') }}</p>

        <!-- La zone n'est pas qu'un filtre du menu déroulant : elle filtre
             aussi la liste des salles. Rendue en radiogroup : c'est un choix
             exclusif, et les flèches doivent passer d'une option à l'autre. -->
        <div role="radiogroup" aria-labelledby="af-zone-territoire" class="flex flex-wrap gap-2 max-xl:gap-1">
          <label
            v-for="option in ZONES_TERRITOIRE"
            :key="option.valeur"
            class="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-2 text-[12px]/[1.4] transition max-xl:h-11"
            :class="zone === option.valeur
              ? 'border-af-chocolat bg-af-chocolat/15 font-bold text-af-chocolat'
              : 'border-af-bordure bg-af-surface text-af-corps hover:bg-af-chocolat/[0.07]'"
          >
            <input v-model="zone" type="radio" :value="option.valeur" class="sr-only" />
            {{ $t(option.libelle) }}
          </label>
        </div>

        <AfricansChamp v-model="paysId" :libelle="$t('commun.general.territoire')" type="select" libelle-discret class="max-xl:w-48">
          <option value="">{{ $t('afrolang.filtres.tous_territoires') }}</option>
          <option v-for="p in territoiresDisponibles" :key="p.id" :value="p.id">{{ p.nomAffiche }}</option>
        </AfricansChamp>
      </div>

      <!-- Aucun bouton « Appliquer », contrairement à la maquette : les filtres
           s'appliquent à la sélection. Un bouton laisserait croire qu'un choix
           non validé n'a pas pris, alors que la liste a déjà changé. -->
      <p class="flex items-center gap-3 text-[12px]/[1.4] text-af-atone max-xl:ms-auto">
        {{ $t('afrolang.filtres.resultats', { n: resultats, total }, resultats) }}
        <!-- L'en-tête du panneau, et son « Réinitialiser », sont masqués en barre compacte. -->
        <button type="button" class="font-bold text-af-chocolat transition hover:opacity-70 xl:hidden" @click="$emit('reset')">
          {{ $t('commun.actions.reinitialiser') }}
        </button>
      </p>
    </div>
  </AfricansPanneau>
</template>

<script setup lang="ts">
import type { PaysOrigineLight, SalleFiltres } from '~/composables/useAfrolang'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

/**
 * Panneau de filtres du rail (maquette « Accueil Afrolang »). Reprend la
 * logique de `SalleFilters.vue`, dont il est la version portée sur le gabarit
 * de la refonte ; la recherche textuelle, elle, vit au-dessus dans le rail.
 */
const props = defineProps<{
  modelValue: SalleFiltres
  langues: string[]
  pays: PaysOrigineLight[]
  /** Nombre de salles au total, et nombre après filtrage. */
  total: number
  resultats: number
}>()

const emit = defineEmits<{
  'update:modelValue': [SalleFiltres]
  reset: []
}>()

const ZONES_TERRITOIRE = [
  { valeur: 'tout' as const, libelle: 'afrolang.filtres.zones.tout' },
  { valeur: 'afrique' as const, libelle: 'afrolang.filtres.zones.afrique' },
  { valeur: 'hors_afrique' as const, libelle: 'afrolang.filtres.zones.hors_afrique' }]

function maj(champs: Partial<SalleFiltres>) {
  emit('update:modelValue', { ...props.modelValue, ...champs })
}

const langue = computed({
  get: () => props.modelValue.langue ?? '',
  set: valeur => maj({ langue: valeur }),
})

const paysId = computed({
  get: () => props.modelValue.pays_id ?? '',
  set: valeur => maj({ pays_id: valeur }),
})

const zone = computed({
  get: () => props.modelValue.zone ?? 'tout',
  // Contenus disjoints : changer de zone vide le territoire déjà choisi, qui
  // ne figure plus dans le menu déroulant et filtrerait alors sans être visible.
  set: valeur => maj({ zone: valeur, pays_id: '' }),
})

const PAYS_AFRICAINS_SET = new Set<string>(PAYS_AFRICAINS_ISO2)

const estAfricain = (p: PaysOrigineLight): boolean =>
  !!p.code_iso2 && PAYS_AFRICAINS_SET.has(p.code_iso2.toLowerCase())

// Nom affiché localisé (code ISO2 du référentiel), tri sur ce nom ; la valeur reste l'id.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const territoiresDisponibles = computed(() => {
  const source = zone.value === 'tout'
    ? props.pays
    : props.pays.filter(p => (zone.value === 'afrique' ? estAfricain(p) : !estAfricain(p)))
  return source
    .map(p => ({ ...p, nomAffiche: nomTerritoire(p.nom, p.code_iso2) }))
    .sort((a, b) => a.nomAffiche.localeCompare(b.nomAffiche, localeTerritoires.value))
})
</script>
