<script setup lang="ts">
import type { PersonneListe, CreerLienForm, TypeLien } from '~/mocks/arbre-genealogique'
import { useArbreGenealogique } from '~/composables/useArbreGenealogique'

interface Props {
  rattachementSourceId: string
  loading?: boolean
}

const props = withDefaults(defineProps<Props>(), { loading: false })
const emit = defineEmits<{
  submit: [form: CreerLienForm]
  annuler: []
}>()

// ─── État ─────────────────────────────────────────────────────────────────

const { t } = useI18n()
const { listerPersonnes } = useArbreGenealogique()

const personnes = ref<PersonneListe['personnes']>([])
const rattachementCibleId = ref('')
const typeLien = ref<TypeLien | ''>('')
const erreurApi = ref('')
const recherchePersonne = ref('')
const chargementPersonnes = ref(false)

// ─── Charger la liste des personnes au montage ────────────────────────────

onMounted(async () => {
  chargementPersonnes.value = true
  try {
    const res = await listerPersonnes({ par_page: 50 })
    if (res.success && res.data) {
      personnes.value = res.data.personnes
    }
  } catch {
    // silencieux
  } finally {
    chargementPersonnes.value = false
  }
})

// ─── Personnes filtrées (exclure la source) ───────────────────────────────

const personnesFiltrees = computed(() => {
  const terme = recherchePersonne.value.toLowerCase()
  return personnes.value.filter((p) => {
    if (p.id === props.rattachementSourceId) return false
    if (!terme) return true
    return (
      p.nom.toLowerCase().includes(terme) ||
      p.prenoms?.toLowerCase().includes(terme)
    )
  })
})

const typesLien = computed<{ valeur: TypeLien; libelle: string }[]>(() => [
  { valeur: 'pere', libelle: t('arbre.lien.pere') },
  { valeur: 'mere', libelle: t('arbre.lien.mere') },
  { valeur: 'parent', libelle: t('arbre.lien.parent_non_precise') },
  { valeur: 'conjoint', libelle: t('arbre.lien.conjoint') },
])

// ─── Soumission ────────────────────────────────────────────────────────────

function soumettre() {
  erreurApi.value = ''
  if (!rattachementCibleId.value) {
    erreurApi.value = t('arbre.lien_form.selectionner_personne')
    return
  }
  if (!typeLien.value) {
    erreurApi.value = t('arbre.lien_form.choisir_type')
    return
  }

  emit('submit', {
    rattachement_source_id: props.rattachementSourceId,
    rattachement_cible_id: rattachementCibleId.value,
    type_lien: typeLien.value,
  })
}

// Permet au parent d'afficher une erreur API (409 doublon, 422 cycle)
defineExpose({ afficherErreur: (msg: string) => { erreurApi.value = msg } })
</script>

<template>
  <form class="space-y-4" @submit.prevent="soumettre">
    <p v-if="erreurApi" class="text-sm text-af-faux bg-af-faux/10 border border-af-faux/30 rounded-lg px-3 py-2">
      {{ erreurApi }}
    </p>

    <!-- Recherche + sélection de la personne cible -->
    <div>
      <label class="block text-sm font-semibold text-af-corps mb-1">
        {{ t('arbre.lien_form.relier_avec') }} <span class="text-af-faux">*</span>
      </label>
      <input
        v-model="recherchePersonne"
        type="text"
        :placeholder="t('arbre.lien_form.rechercher_personne')"
        class="w-full px-3 py-2 border border-af-bordure rounded-lg text-sm text-af-encre placeholder-af-atone-2 focus:outline-none focus:ring-2 focus:ring-custom-chocolat/50 mb-2"
      />
      <div v-if="chargementPersonnes" class="text-sm text-af-atone text-center py-4">
        {{ t('arbre.lien_form.chargement_personnes') }}
      </div>
      <div
        v-else
        class="border border-af-bordure rounded-lg max-h-48 overflow-y-auto divide-y divide-af-bordure"
      >
        <label
          v-for="p in personnesFiltrees"
          :key="p.id"
          class="flex items-center gap-3 px-3 py-2.5 cursor-pointer hover:bg-af-fond transition-colors"
          :class="rattachementCibleId === p.id ? 'bg-custom-chocolat/5' : ''"
        >
          <input
            v-model="rattachementCibleId"
            type="radio"
            :value="p.id"
            class="accent-custom-chocolat"
          />
          <span class="text-sm text-af-encre">
            {{ p.prenoms ? `${p.prenoms} ${p.nom}` : p.nom }}
            <span v-if="p.naissance?.annee" class="text-af-atone text-xs ms-1">({{ p.naissance.annee }})</span>
          </span>
        </label>
        <div v-if="personnesFiltrees.length === 0" class="text-sm text-af-atone text-center py-4">
          {{ t('arbre.lien_form.aucune_personne') }}
        </div>
      </div>
    </div>

    <!-- Type de lien -->
    <div>
      <label class="block text-sm font-semibold text-af-corps mb-1">
        {{ t('arbre.lien_form.type_lien') }} <span class="text-af-faux">*</span>
      </label>
      <div class="grid grid-cols-2 gap-2">
        <label
          v-for="t in typesLien"
          :key="t.valeur"
          class="flex items-center gap-2 border rounded-lg px-3 py-2 cursor-pointer transition-colors"
          :class="typeLien === t.valeur
            ? 'border-custom-chocolat bg-custom-chocolat/5 text-custom-chocolat'
            : 'border-af-bordure hover:border-af-bordure text-af-corps'"
        >
          <input v-model="typeLien" type="radio" :value="t.valeur" class="sr-only" />
          <span class="text-sm font-medium">{{ t.libelle }}</span>
        </label>
      </div>
    </div>

    <!-- Actions -->
    <div class="flex gap-3 pt-2">
      <button
        type="submit"
        :disabled="loading"
        class="flex-1 py-2.5 bg-custom-chocolat text-white font-semibold rounded-lg hover:opacity-90 transition-opacity disabled:opacity-50"
      >
        <span v-if="loading">{{ t('arbre.lien_form.creation') }}</span>
        <span v-else>{{ t('arbre.lien_form.creer_lien') }}</span>
      </button>
      <button
        type="button"
        class="px-4 py-2.5 border border-af-bordure text-af-corps font-semibold rounded-lg hover:bg-af-fond transition-colors"
        @click="emit('annuler')"
      >
        {{ t('commun.actions.annuler') }}
      </button>
    </div>
  </form>
</template>
