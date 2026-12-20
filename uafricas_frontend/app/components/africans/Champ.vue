<template>
  <div class="flex flex-col gap-2" :class="libelleDiscret && 'max-xl:gap-0'">
    <!-- Libellé en italique au-dessus du champ : c'est le seul emploi de
         l'italique dans la maquette, avec l'horodatage des publications. -->
    <label :for="id" class="text-[14px]/[1.4] text-af-atone italic" :class="libelleDiscret && 'max-xl:sr-only'">
      {{ libelle }}
      <!-- L'astérisque est la SEULE marque du caractère obligatoire : sans
           elle, `required` ne se voit qu'au moment du refus de l'envoi. -->
      <span v-if="obligatoire" class="not-italic text-af-live">*</span>
    </label>

    <select
      v-if="type === 'select'"
      :id="id"
      :value="modelValue"
      :required="obligatoire"
      :disabled="desactive"
      class="h-11 rounded-md border border-af-bordure bg-af-surface px-3 disabled:opacity-50 text-[14px]/[1.4] focus:border-af-chocolat focus:outline-none"
      @change="$emit('update:modelValue', ($event.target as HTMLSelectElement).value)"
    >
      <slot />
    </select>

    <textarea
      v-else-if="type === 'textarea'"
      :id="id"
      :value="modelValue"
      :placeholder="placeholder"
      :rows="lignes"
      :required="obligatoire"
      :disabled="desactive"
      :maxlength="maxlength"
      class="rounded-md border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none disabled:opacity-50"
      @input="$emit('update:modelValue', ($event.target as HTMLTextAreaElement).value)"
    />

    <!-- L'icône est posée EN INCRUSTATION, pas devant le champ : elle doit
         rester dans la boîte pour que le clic n'importe où la traverse et
         atteigne l'input. -->
    <div v-else class="relative">
      <font-awesome-icon
        v-if="icone"
        :icon="icone"
        class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-af-atone-2"
      />
      <input
        :id="id"
        :type="revelable && visible ? 'text' : type"
        :value="modelValue"
        :placeholder="placeholder"
        :required="obligatoire"
        :disabled="desactive"
        :autocomplete="autocomplete"
        :minlength="minlength"
        :maxlength="maxlength"
        class="h-11 w-full rounded-md border border-af-bordure bg-af-surface text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none disabled:opacity-50"
        :class="[icone ? 'ps-11' : 'ps-4', revelable ? 'pe-11 [&::-ms-reveal]:hidden' : 'pe-4']"
        @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      />
      <!-- `type="button"` est indispensable : sans lui, l'œil soumettrait le
           formulaire. L'œil natif d'Edge est masqué, il ferait doublon. -->
      <button
        v-if="revelable"
        type="button"
        :disabled="desactive"
        :aria-controls="id"
        :aria-label="libelleBascule"
        :title="libelleBascule"
        class="absolute top-0 right-0 flex h-11 w-11 items-center justify-center rounded-md text-af-atone transition-colors hover:text-af-chocolat focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat disabled:opacity-50"
        @click="visible = !visible"
      >
        <font-awesome-icon :icon="visible ? 'fa-solid fa-eye-slash' : 'fa-solid fa-eye'" />
      </button>
    </div>

    <p v-if="aide" class="text-[12px]/[1.4] text-af-atone">{{ aide }}</p>
  </div>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  libelle: string
  modelValue?: string
  type?: 'text' | 'email' | 'password' | 'tel' | 'url' | 'select' | 'textarea'
  placeholder?: string
  aide?: string
  /** Icône posée en tête du champ (types simples uniquement). */
  icone?: string
  obligatoire?: boolean
  desactive?: boolean
  autocomplete?: string
  /** Longueur minimale, refusée par le navigateur à l'envoi. */
  minlength?: number
  /** Borne DURE de saisie : le compteur affiché à côté doit citer la même. */
  maxlength?: number
  /** Hauteur du `textarea`, en lignes. */
  lignes?: number
  /** Libellé masqué visuellement sous 1280 px (barre de filtres compacte) :
      la première option du menu doit alors dire seule ce qu'il filtre. */
  libelleDiscret?: boolean
  /** Mot de passe : bouton « œil » pour lire la saisie en clair. */
  revelable?: boolean
}>(), { type: 'text', lignes: 4 })

defineEmits<{ 'update:modelValue': [string] }>()

// useId() garantit l'appariement label/champ même si le composant est monté
// plusieurs fois sur une page : le cas du panneau Filtres, répété par module.
const id = useId()

const { t } = useI18n()
const visible = ref(false)
const libelleBascule = computed(() =>
  `${t(visible.value ? 'commun.actions.masquer' : 'commun.actions.afficher')} : ${props.libelle}`,
)
</script>
