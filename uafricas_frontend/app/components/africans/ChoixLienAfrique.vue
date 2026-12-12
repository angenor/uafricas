<template>
  <fieldset class="flex flex-col gap-3">
    <legend class="mb-1 text-[14px]/[1.4] text-af-atone italic">
      Votre lien avec l'Afrique
      <span v-if="obligatoire" class="not-italic text-af-live">*</span>
    </legend>

    <div class="grid gap-2 sm:grid-cols-2">
      <label
        v-for="option in LIENS_AFRIQUE"
        :key="option.valeur"
        class="flex cursor-pointer items-start gap-3 rounded border p-3 transition-colors duration-150 ease-out"
        :class="modelValue === option.valeur
          ? 'border-af-chocolat bg-af-chocolat/5'
          : 'border-af-bordure bg-af-surface hover:border-af-encre'"
      >
        <input
          type="radio"
          :name="nom"
          :value="option.valeur"
          :checked="modelValue === option.valeur"
          class="mt-1 accent-af-chocolat"
          @change="$emit('update:modelValue', option.valeur)"
        />
        <span class="flex flex-col gap-0.5">
          <span class="text-[15px]/[1.3] font-semibold text-af-encre">{{ option.libelle }}</span>
          <span class="text-[13px]/[1.4] text-af-atone">{{ option.description }}</span>
        </span>
      </label>
    </div>
    <p v-if="erreur" role="alert" class="text-[12px]/[1.4] text-af-live">{{ erreur }}</p>

    <!-- Le pays de naissance n'est demandé qu'à l'afro-descendant : c'est lui
         qui dit de quel territoire il vient (Brésil, États-Unis, France…). -->
    <div v-if="modelValue === 'afrodescendant'" class="flex flex-col gap-1">
      <AfricansChamp
        :model-value="paysNaissance"
        libelle="Pays de naissance"
        type="select"
        obligatoire
        @update:model-value="$emit('update:paysNaissance', $event)"
      >
        <option value="">Sélectionner</option>
        <optgroup v-if="paysHorsAfrique.length" label="Hors d'Afrique">
          <option v-for="p in paysHorsAfrique" :key="p.id" :value="p.id">{{ p.nom }}</option>
        </optgroup>
        <optgroup v-if="paysAfrique.length" label="Afrique">
          <option v-for="p in paysAfrique" :key="p.id" :value="p.id">{{ p.nom }}</option>
        </optgroup>
      </AfricansChamp>
      <p v-if="erreurPaysNaissance" role="alert" class="text-[12px]/[1.4] text-af-live">{{ erreurPaysNaissance }}</p>
    </div>
  </fieldset>
</template>

<script setup lang="ts">
import { LIENS_AFRIQUE } from '~/utils/lienAfrique'

interface PaysOption { id: string, nom: string, continent?: string }

const props = defineProps<{
  modelValue?: string
  paysNaissance?: string
  listePays: PaysOption[]
  obligatoire?: boolean
  erreur?: string
  erreurPaysNaissance?: string
}>()

defineEmits<{
  'update:modelValue': [string]
  'update:paysNaissance': [string]
}>()

// Un afro-descendant naît le plus souvent hors d'Afrique : ces pays d'abord.
const paysHorsAfrique = computed(() => props.listePays.filter(p => p.continent && p.continent !== 'Afrique'))
const paysAfrique = computed(() => props.listePays.filter(p => !p.continent || p.continent === 'Afrique'))

const nom = useId()
</script>
