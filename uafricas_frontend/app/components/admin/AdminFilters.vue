<script setup lang="ts">
import type { FilterDefinition } from '~/types/admin'

/**
 * Barre de filtres du back-office.
 *
 * Le filtre part tout seul : à la frappe (300 ms) pour un texte, au choix pour
 * une liste ou une date. Les valeurs vivent aussi dans l'adresse, ce qui permet
 * d'envoyer un lien filtré à un collègue ou de revenir en arrière sans perdre
 * sa sélection. Les filtres actifs restent visibles en pastilles retirables.
 */
const props = defineProps<{
  /** Définitions des filtres à afficher */
  filtres: FilterDefinition[]
  /** Valeurs actuelles des filtres (objet réactif, muté sur place) */
  modelValue: Record<string, string>
  /** Ne pas écrire les filtres dans l'adresse (plusieurs barres sur un écran) */
  sansAdresse?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: Record<string, string>]
  rechercher: []
  reinitialiser: []
}>()

const route = useRoute()
const router = useRouter()

const valeurs = computed(() => props.modelValue || {})

const ecrire = (key: string, value: string) => {
  if (props.modelValue && typeof props.modelValue === 'object') {
    (props.modelValue as Record<string, string>)[key] = value
  }
}

// ── Adresse ────────────────────────────────────────────────
// Lu dès la mise en place : la page charge sa liste dans son propre
// onMounted, qui passe APRÈS celui-ci, avec les filtres déjà posés.
if (!props.sansAdresse) {
  for (const f of props.filtres) {
    const v = route.query[f.key]
    if (typeof v === 'string' && v !== '') ecrire(f.key, v)
  }
}

const versAdresse = () => {
  if (props.sansAdresse) return
  const query: Record<string, any> = { ...route.query }
  for (const f of props.filtres) {
    const v = valeurs.value[f.key]
    if (v && v !== (f.defaultValue || '')) query[f.key] = v
    else delete query[f.key]
  }
  router.replace({ query })
}

// ── Application ────────────────────────────────────────────
let minuterie: ReturnType<typeof setTimeout> | null = null

const appliquer = () => {
  if (minuterie) { clearTimeout(minuterie); minuterie = null }
  versAdresse()
  emit('rechercher')
}

const saisir = (key: string, value: string) => {
  ecrire(key, value)
  if (minuterie) clearTimeout(minuterie)
  minuterie = setTimeout(appliquer, 300)
}

const choisir = (key: string, value: string) => {
  ecrire(key, value)
  appliquer()
}

onBeforeUnmount(() => { if (minuterie) clearTimeout(minuterie) })

// ── Pastilles ──────────────────────────────────────────────
const actifs = computed(() =>
  props.filtres
    .filter(f => {
      const v = valeurs.value[f.key]
      return v && v !== (f.defaultValue || '')
    })
    .map((f) => {
      const v = valeurs.value[f.key]!
      const libelle = f.type === 'select'
        ? (f.options?.find(o => String(o.value) === v)?.label ?? v)
        : f.type === 'date'
          ? new Date(v).toLocaleDateString('fr-FR')
          : `« ${v} »`
      return { key: f.key, label: f.label, valeur: libelle }
    }),
)

const retirer = (key: string) => {
  const f = props.filtres.find(x => x.key === key)
  ecrire(key, f?.defaultValue || '')
  appliquer()
}

const reinitialiser = () => {
  for (const f of props.filtres) ecrire(f.key, f.defaultValue || '')
  versAdresse()
  emit('reinitialiser')
}
</script>

<template>
  <div class="mb-3 space-y-2">
    <div class="flex flex-wrap items-center gap-2">
      <template v-for="filtre in filtres" :key="filtre.key">
        <!-- Texte : recherche à la frappe -->
        <label
          v-if="filtre.type === 'text'"
          class="input input-sm w-full sm:w-72"
        >
          <font-awesome-icon icon="magnifying-glass" class="text-base-content/40" />
          <input
            type="search"
            class="grow"
            :aria-label="filtre.label"
            :placeholder="filtre.placeholder || 'Rechercher…'"
            :value="valeurs[filtre.key] || ''"
            @input="saisir(filtre.key, ($event.target as HTMLInputElement).value)"
            @keydown.enter="appliquer"
          >
        </label>

        <!-- Liste -->
        <select
          v-else-if="filtre.type === 'select'"
          class="select select-sm w-auto min-w-36"
          :class="valeurs[filtre.key] && valeurs[filtre.key] !== filtre.defaultValue ? 'border-primary text-base-content' : 'text-base-content/70'"
          :aria-label="filtre.label"
          @change="choisir(filtre.key, ($event.target as HTMLSelectElement).value)"
        >
          <!-- Un filtre à valeur par défaut n'a pas d'option vide : son
               défaut est l'une des options. `selected` par option, car un
               `:value` posé sur le select précède ses options et ne prend pas. -->
          <option v-if="!filtre.defaultValue" value="" :selected="!valeurs[filtre.key]">
            {{ filtre.label }} : {{ (filtre.placeholder || 'tous').toLowerCase() }}
          </option>
          <option
            v-for="opt in filtre.options"
            :key="opt.value"
            :value="opt.value"
            :selected="(valeurs[filtre.key] || filtre.defaultValue || '') === String(opt.value)"
          >
            {{ filtre.defaultValue ? `${filtre.label} : ${opt.label.toLowerCase()}` : opt.label }}
          </option>
        </select>

        <!-- Date -->
        <label
          v-else-if="filtre.type === 'date'"
          class="input input-sm w-auto"
        >
          <span class="text-base-content/60 text-xs">{{ filtre.label }}</span>
          <input
            type="date"
            :value="valeurs[filtre.key] || ''"
            @change="choisir(filtre.key, ($event.target as HTMLInputElement).value)"
          >
        </label>
      </template>
    </div>

    <!-- Filtres actifs -->
    <div v-if="actifs.length" class="flex flex-wrap items-center gap-1.5 text-sm">
      <button
        v-for="a in actifs"
        :key="a.key"
        type="button"
        class="inline-flex items-center gap-1.5 rounded-full border border-base-300 bg-base-200 py-0.5 ps-2.5 pe-2 hover:border-primary"
        :aria-label="`Retirer le filtre ${a.label}`"
        @click="retirer(a.key)"
      >
        <span class="text-base-content/60">{{ a.label }} :</span>
        <span>{{ a.valeur }}</span>
        <font-awesome-icon icon="xmark" class="text-xs text-base-content/50" />
      </button>
      <button
        v-if="actifs.length > 1"
        type="button"
        class="btn btn-ghost btn-xs"
        @click="reinitialiser"
      >
        Tout effacer
      </button>
    </div>
  </div>
</template>
