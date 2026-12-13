<script setup lang="ts">
/**
 * Sélection des thématiques d'un support (feature 009, US3).
 *
 * **Multiple par défaut, unique pour un support thématique** (09v) : là, cliquer
 * REMPLACE la sélection au lieu de s'y ajouter — proposer de cocher librement
 * puis refuser l'enregistrement ferait découvrir la règle après coup.
 *
 * Tailwind v4 pur, sans daisyUI : le composant sert les deux mondes, l'espace
 * membre `/mon-compte/mes-supports` (page publique, principe VI) et le
 * back-office. Une variante daisyUI aurait dupliqué la logique de sélection
 * pour n'en changer que la peinture.
 *
 * Le composant ne persiste rien : il émet `update:modelValue`. L'écriture
 * (`PUT …/thematiques`) appartient à l'écran qui l'accueille, seul à savoir
 * s'il enregistre en membre ou en administration.
 */
import type { ThematiquePublique } from '~/composables/useMediaSupport'

const props = withDefaults(defineProps<{
  /** Identifiants sélectionnés. */
  modelValue: string[]
  /** Catalogue complet ; chargé par l'appelant, ou ici à défaut. */
  options?: ThematiquePublique[]
  /** Rend l'absence de sélection fautive à l'écran (support publié, FR-029). */
  requis?: boolean
  /** Support thématique (09v) : une seule thématique, le clic remplace. */
  unique?: boolean
  disabled?: boolean
  /** Palette sombre pour les pages publiques médias. */
  sombre?: boolean
}>(), {
  options: undefined,
  requis: false,
  unique: false,
  disabled: false,
  sombre: false,
})

const emit = defineEmits<{ 'update:modelValue': [string[]] }>()
const { t } = useI18n()

const { listerReferentielsEdition } = useMediaSupport()

const catalogue = ref<ThematiquePublique[]>(props.options ?? [])
const recherche = ref('')

// Chargement autonome seulement si l'appelant n'a rien fourni : deux écrans
// voisins ne doivent pas retélécharger les 44 thèmes chacun de leur côté.
onMounted(async () => {
  if (props.options === undefined && !catalogue.value.length) {
    const ref_ = await listerReferentielsEdition()
    catalogue.value = ref_.thematiques
  }
})

watch(() => props.options, (valeur) => {
  if (valeur) catalogue.value = valeur
})

const filtrees = computed(() => {
  const q = recherche.value.trim().toLowerCase()
  if (!q) return catalogue.value
  return catalogue.value.filter(t => t.nom.toLowerCase().includes(q))
})

const estSelectionne = (id: string) => props.modelValue.includes(id)

const basculer = (id: string) => {
  if (props.disabled) return
  if (props.unique) {
    // Recliquer la thématique retenue la retire : sans cela, une sélection
    // faite par erreur ne pourrait plus être défaite.
    emit('update:modelValue', estSelectionne(id) ? [] : [id])
    return
  }
  emit(
    'update:modelValue',
    estSelectionne(id)
      ? props.modelValue.filter(x => x !== id)
      : [...props.modelValue, id],
  )
}

const viderSelection = () => emit('update:modelValue', [])

/** Faute affichée seulement quand elle est réelle : requis ET vide. */
const enDefaut = computed(() => props.requis && props.modelValue.length === 0)
</script>

<template>
  <div>
    <div class="flex flex-wrap items-baseline justify-between gap-2 mb-2">
      <p :class="sombre ? 'text-sm text-af-atone-2' : 'text-sm text-af-corps'">
        {{ unique ? t('media.selecteur_thematiques.thematique_chaine') : t('media.nav.thematiques') }}
        <span v-if="requis" class="text-af-live">*</span>
        <span class="text-af-atone">
          {{ unique
            ? (modelValue.length ? t('media.selecteur_thematiques.une_selectionnee') : t('media.selecteur_thematiques.aucune'))
            : t('media.selecteur_thematiques.selectionnees', modelValue.length) }}
        </span>
      </p>
      <button
        v-if="modelValue.length && !disabled"
        type="button"
        class="text-xs underline"
        :class="sombre ? 'text-af-atone hover:text-white' : 'text-af-atone hover:text-af-encre'"
        @click="viderSelection"
      >
        {{ t('media.barre_filtres_support.tout_decocher') }}
      </button>
    </div>

    <input
      v-model="recherche"
      type="search"
      :placeholder="t('media.selecteur_thematiques.filtrer')"
      :disabled="disabled"
      class="w-full rounded-lg px-3 py-2 text-sm mb-3 border outline-none transition-colors disabled:opacity-50"
      :class="sombre
        ? 'bg-white/5 border-white/15 text-white placeholder-af-atone-2 focus:border-af-chocolat'
        : 'bg-af-surface border-af-bordure text-af-encre placeholder-af-atone-2 focus:border-af-chocolat'"
    >

    <div
      class="flex flex-wrap gap-2 max-h-64 overflow-y-auto p-1 rounded-lg"
      :class="enDefaut ? 'ring-1 ring-af-live/60' : ''"
    >
      <button
        v-for="theme in filtrees"
        :key="theme.id"
        type="button"
        :disabled="disabled"
        class="rounded-full px-3 py-1.5 text-sm border transition-colors disabled:opacity-50"
        :class="estSelectionne(theme.id)
          ? (sombre
            ? 'bg-af-chocolat border-af-chocolat text-af-encre font-semibold'
            : 'bg-af-chocolat border-af-chocolat text-white font-semibold')
          : (sombre
            ? 'bg-white/5 border-white/15 text-af-atone-2 hover:border-af-chocolat'
            : 'bg-af-surface border-af-bordure text-af-corps hover:border-af-chocolat')"
        @click="basculer(theme.id)"
      >
        {{ theme.nom }}
      </button>

      <p
        v-if="!filtrees.length"
        :class="sombre ? 'text-sm text-af-atone' : 'text-sm text-af-atone'"
      >
        {{ t('media.selecteur_thematiques.aucune_recherche') }}
      </p>
    </div>

    <p v-if="enDefaut" class="text-xs text-af-live mt-2">
      {{ unique
        ? t('media.selecteur_thematiques.requis_unique')
        : t('media.selecteur_thematiques.requis') }}

    </p>
  </div>
</template>
