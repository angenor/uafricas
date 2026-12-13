<script setup lang="ts">
/**
 * Choix affichés en pleine page sur les pages dédiées de la Télé : lignes
 * éditoriales, genres de grille ou territoires.
 *
 * Ils remplacent le panneau qui s'ouvrait par-dessus la vidéo : sur une page
 * à part, tout le référentiel tient à l'écran, sans feuille à ouvrir.
 *
 * Un choix encore vide reste affiché « 0 » plutôt que de disparaître, ce qui
 * laisserait croire qu'il n'existe pas ; il est seulement atténué.
 */
const props = withDefaults(defineProps<{
  items: { id: string, nom: string, nombre_supports: number, description?: string | null }[]
  selection: string[]
  /** Sélection unique : le clic REMPLACE (territoires, que l'API filtre un
   *  par un). Multiple sinon, entendue comme un OU. */
  unique?: boolean
  /** Libellé du choix « tout », qui vide la sélection. */
  libelleTous?: string
}>(), {
  unique: false,
  libelleTous: undefined,
})

const { t } = useI18n()

const emit = defineEmits<{ 'update:selection': [valeur: string[]] }>()

const estChoisi = (id: string) => props.selection.includes(id)

const basculer = (id: string) => {
  if (props.unique) {
    emit('update:selection', estChoisi(id) ? [] : [id])
    return
  }
  emit('update:selection', estChoisi(id)
    ? props.selection.filter(s => s !== id)
    : [...props.selection, id])
}

const classeChoix = (actif: boolean, vide = false) => [
  'inline-flex items-center gap-2 rounded-full px-3.5 py-1.5 text-[13px]/[1.4] font-semibold transition-colors cursor-pointer',
  'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-orange',
  actif
    ? 'bg-af-orange text-black'
    : 'bg-white/8 text-white ring-1 ring-white/15 hover:bg-white/15 hover:ring-white/30',
  vide && !actif ? 'opacity-50' : '',
]
</script>

<template>
  <div class="flex flex-wrap gap-2" role="group">
    <button
      type="button"
      :class="classeChoix(selection.length === 0)"
      :aria-pressed="selection.length === 0"
      @click="emit('update:selection', [])"
    >
      {{ libelleTous ?? t('media.choix_famille_tele.tout') }}

    </button>
    <button
      v-for="item in items"
      :key="item.id"
      type="button"
      :class="classeChoix(estChoisi(item.id), item.nombre_supports === 0)"
      :aria-pressed="estChoisi(item.id)"
      :title="item.description ?? undefined"
      @click="basculer(item.id)"
    >
      <font-awesome-icon v-if="estChoisi(item.id) && !unique" icon="fa-solid fa-check" class="w-3 h-3" />
      {{ item.nom }}
      <span
        class="rounded-full px-1.5 text-[11px]/[1.5] font-bold"
        :class="estChoisi(item.id) ? 'bg-black/15' : 'bg-white/10 text-white/70'"
      >
        {{ item.nombre_supports }}
      </span>
    </button>
  </div>
</template>
