<script setup lang="ts">
import type { TableColumn, PaginationState } from '~/types/admin'
import { TAILLES_PAGE } from '~/composables/useAdmin'

/**
 * Tableau commun du back-office.
 *
 * - Lecture d'abord : une ligne peut s'ouvrir (`cliquable` + `@ouvrir`) dans un
 *   panneau latéral plutôt que d'être modifiée dans ses cellules.
 * - Sélection multiple (`selectable` + `v-model:selection`) : une barre
 *   d'actions groupées apparaît dès la première case cochée (slot
 *   `actions-groupees`).
 * - Pagination lisible (« 1–25 sur 312 »), taille de page 25 / 50 / 100 gardée
 *   par écran (voir useAdmin), colonnes masquables gardées sur l'appareil.
 * - États : squelette au chargement, liste vide qui dit quoi faire, erreur
 *   avec « Réessayer ».
 */
const props = defineProps<{
  colonnes: TableColumn[]
  donnees: any[]
  pagination: PaginationState
  triColonne?: string
  triDirection?: 'asc' | 'desc'
  loading?: boolean
  /** Message d'erreur du dernier chargement */
  erreur?: string | null
  /** Phrase affichée quand la liste est vide */
  vide?: string
  selectable?: boolean
  selection?: string[]
  cleUnique?: string
  /** Une ligne s'ouvre au clic (émet `ouvrir`) */
  cliquable?: boolean
  /** Masque le choix de la taille de page (liste non paginée côté serveur) */
  sansTaille?: boolean
}>()

const emit = defineEmits<{
  trier: [colonne: string]
  'aller-page': [page: number]
  'changer-taille': [taille: number]
  'update:selection': [ids: string[]]
  'action-ligne': [action: string, item: any]
  ouvrir: [item: any]
  reessayer: []
}>()

defineSlots<{
  [key: `cell-${string}`]: (props: { item: any, value: any }) => any
  actions?: (props: { item: any }) => any
  'actions-groupees'?: (props: { ids: string[], vider: () => void }) => any
  vide?: () => any
}>()

const route = useRoute()
const cleId = computed(() => props.cleUnique || 'id')

// ── Colonnes masquables ────────────────────────────────────
const cleColonnes = `admin-colonnes:${route.path}`
const masquees = ref<string[]>([])
onMounted(() => {
  try { masquees.value = JSON.parse(localStorage.getItem(cleColonnes) || '[]') }
  catch { masquees.value = [] }
})
const basculerColonne = (key: string) => {
  masquees.value = masquees.value.includes(key)
    ? masquees.value.filter(k => k !== key)
    : [...masquees.value, key]
  if (masquees.value.length) localStorage.setItem(cleColonnes, JSON.stringify(masquees.value))
  else localStorage.removeItem(cleColonnes)
}
const colonnesVisibles = computed(() => props.colonnes.filter(c => !masquees.value.includes(c.key)))

const slots = useSlots()
const nbColonnes = computed(() =>
  colonnesVisibles.value.length + (props.selectable ? 1 : 0) + (slots.actions ? 1 : 0),
)

// ── Sélection ──────────────────────────────────────────────
const ids = computed(() => props.donnees.map(d => String(d[cleId.value])))
// Copie locale : deux clics rapprochés liraient sinon la sélection d'avant,
// la prop n'étant remise à jour qu'au rendu suivant du parent.
const choisis = ref<string[]>([...(props.selection || [])])
watch(() => props.selection, (v) => { choisis.value = [...(v || [])] })
const publier = (v: string[]) => {
  choisis.value = v
  emit('update:selection', v)
}
const toutSelectionne = computed(() => ids.value.length > 0 && ids.value.every(id => choisis.value.includes(id)))
const enPartie = computed(() => !toutSelectionne.value && ids.value.some(id => choisis.value.includes(id)))

const basculerTout = () => {
  publier(toutSelectionne.value ? [] : [...ids.value])
}
const basculerLigne = (id: string) => {
  publier(choisis.value.includes(id)
    ? choisis.value.filter(s => s !== id)
    : [...choisis.value, id])
}
const vider = () => publier([])

// La sélection ne survit pas à un changement de page : elle ne porterait
// plus sur ce qu'on voit.
watch(() => props.donnees, () => {
  if (!choisis.value.length) return
  const restants = choisis.value.filter(id => ids.value.includes(id))
  if (restants.length !== choisis.value.length) publier(restants)
})

const caseTout = ref<HTMLInputElement | null>(null)
watchEffect(() => { if (caseTout.value) caseTout.value.indeterminate = enPartie.value })

// ── Cellules ───────────────────────────────────────────────
const valeurCellule = (item: any, col: TableColumn) => {
  const value = item[col.key]
  return col.format ? col.format(value, item) : value
}

const ouvrir = (item: any, e: MouseEvent) => {
  if (!props.cliquable) return
  // Un clic sur un lien, un bouton ou une case garde son propre effet.
  if ((e.target as HTMLElement).closest('a, button, input, select, label, textarea')) return
  emit('ouvrir', item)
}

// ── Pagination ─────────────────────────────────────────────
const debut = computed(() => props.pagination.total ? (props.pagination.page - 1) * props.pagination.parPage + 1 : 0)
const fin = computed(() => Math.min(props.pagination.page * props.pagination.parPage, props.pagination.total))

const pages = computed(() => {
  const total = props.pagination.totalPages
  const courante = props.pagination.page
  const r: (number | '…')[] = []
  if (total <= 7) {
    for (let i = 1; i <= total; i++) r.push(i)
    return r
  }
  r.push(1)
  if (courante > 3) r.push('…')
  for (let i = Math.max(2, courante - 1); i <= Math.min(total - 1, courante + 1); i++) r.push(i)
  if (courante < total - 2) r.push('…')
  r.push(total)
  return r
})

const changerTaille = (n: number) => {
  // Muté sur place (objet réactif du composable) : les pages surveillent
  // `pagination.parPage` et rechargent d'elles-mêmes.
  const p = props.pagination as PaginationState
  p.parPage = n
  p.page = 1
  emit('changer-taille', n)
}
</script>

<template>
  <div class="relative rounded-box border border-base-300 bg-base-100">
    <div class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th v-if="selectable" class="w-10">
              <input
                ref="caseTout"
                type="checkbox"
                class="checkbox checkbox-sm"
                aria-label="Tout sélectionner sur cette page"
                :checked="toutSelectionne"
                :disabled="!donnees.length"
                @change="basculerTout"
              >
            </th>
            <th
              v-for="col in colonnesVisibles"
              :key="col.key"
              :class="[
                col.width,
                col.align === 'center' && 'text-center',
                col.align === 'right' && 'text-right',
              ]"
              :aria-sort="col.sortable && triColonne === col.key ? (triDirection === 'asc' ? 'ascending' : 'descending') : undefined"
            >
              <button
                v-if="col.sortable"
                type="button"
                class="inline-flex items-center gap-1 hover:text-base-content"
                @click="emit('trier', col.key)"
              >
                {{ col.label }}
                <font-awesome-icon
                  :icon="triColonne === col.key ? (triDirection === 'asc' ? 'arrow-up' : 'arrow-down') : 'sort'"
                  class="text-xs"
                  :class="triColonne === col.key ? 'text-primary' : 'text-base-content/25'"
                />
              </button>
              <template v-else>
                {{ col.label }}
              </template>
            </th>
            <th v-if="$slots.actions" class="w-20 text-end">
              <span class="sr-only">Actions</span>
            </th>
          </tr>
        </thead>

        <tbody>
          <!-- Erreur -->
          <tr v-if="erreur && !loading">
            <td :colspan="nbColonnes" class="py-10 text-center">
              <p class="text-error">
                <font-awesome-icon icon="triangle-exclamation" class="me-1" />
                {{ erreur }}
              </p>
              <button type="button" class="btn btn-sm mt-3" @click="emit('reessayer')">
                Réessayer
              </button>
            </td>
          </tr>

          <!-- Chargement : squelette -->
          <template v-else-if="loading && !donnees.length">
            <tr v-for="n in 6" :key="`s${n}`" aria-hidden="true">
              <td v-if="selectable"><div class="skeleton h-4 w-4" /></td>
              <td v-for="col in colonnesVisibles" :key="col.key">
                <div class="skeleton h-4" :class="n % 2 ? 'w-3/4' : 'w-1/2'" />
              </td>
              <td v-if="$slots.actions"><div class="skeleton ms-auto h-4 w-10" /></td>
            </tr>
          </template>

          <!-- Vide -->
          <tr v-else-if="!donnees.length">
            <td :colspan="nbColonnes" class="py-12 text-center">
              <slot name="vide">
                <font-awesome-icon icon="inbox" class="mb-2 text-2xl text-base-content/25" />
                <p class="text-base-content/60">
                  {{ vide || 'Aucun élément ne correspond. Retirez un filtre pour élargir la liste.' }}
                </p>
              </slot>
            </td>
          </tr>

          <!-- Lignes -->
          <tr
            v-for="item in donnees"
            v-else
            :key="item[cleId]"
            class="h-10 hover:bg-base-200/60"
            :class="[
              cliquable && 'cursor-pointer',
              selectable && choisis.includes(String(item[cleId])) && 'bg-primary/5',
              loading && 'opacity-60',
            ]"
            @click="ouvrir(item, $event)"
          >
            <td v-if="selectable">
              <input
                type="checkbox"
                class="checkbox checkbox-sm"
                aria-label="Sélectionner la ligne"
                :checked="choisis.includes(String(item[cleId]))"
                @change="basculerLigne(String(item[cleId]))"
              >
            </td>
            <td
              v-for="col in colonnesVisibles"
              :key="col.key"
              :class="[
                col.align === 'center' && 'text-center tabular-nums',
                col.align === 'right' && 'text-right tabular-nums',
              ]"
            >
              <slot :name="`cell-${col.key}`" :item="item" :value="valeurCellule(item, col)">
                {{ valeurCellule(item, col) ?? '–' }}
              </slot>
            </td>
            <td v-if="$slots.actions" class="text-end whitespace-nowrap">
              <slot name="actions" :item="item" />
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <!-- Pied : décompte, taille, colonnes, pages -->
    <div
      v-if="pagination.total > 0 || colonnes.length > 3"
      class="flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-base-300 px-4 py-2.5 text-sm"
    >
      <p v-if="pagination.total > 0" class="tabular-nums text-base-content/70">
        {{ debut }}–{{ fin }} sur {{ pagination.total.toLocaleString('fr-FR') }}
      </p>

      <label v-if="!sansTaille && pagination.total > TAILLES_PAGE[0]!" class="flex items-center gap-1.5 text-base-content/70">
        <select
          class="select select-xs w-auto"
          :value="pagination.parPage"
          @change="changerTaille(Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="t in TAILLES_PAGE" :key="t" :value="t">{{ t }}</option>
        </select>
        par page
      </label>

      <div v-if="colonnes.length > 3" class="dropdown dropdown-top">
        <div tabindex="0" role="button" class="btn btn-ghost btn-xs">
          <font-awesome-icon icon="table-columns" />
          Colonnes
          <span v-if="masquees.length" class="badge badge-xs">{{ masquees.length }} masquée{{ masquees.length > 1 ? 's' : '' }}</span>
        </div>
        <ul tabindex="0" class="dropdown-content menu z-20 w-56 rounded-box border border-base-300 bg-base-100 p-2 shadow-md">
          <li v-for="col in colonnes" :key="col.key">
            <label class="flex items-center gap-2">
              <input
                type="checkbox"
                class="checkbox checkbox-xs"
                :checked="!masquees.includes(col.key)"
                :disabled="!masquees.includes(col.key) && colonnesVisibles.length === 1"
                @change="basculerColonne(col.key)"
              >
              {{ col.label }}
            </label>
          </li>
        </ul>
      </div>

      <div v-if="pagination.totalPages > 1" class="join ms-auto">
        <button
          type="button"
          class="join-item btn btn-sm"
          aria-label="Page précédente"
          :disabled="pagination.page <= 1"
          @click="emit('aller-page', pagination.page - 1)"
        >
          <font-awesome-icon icon="chevron-left" />
        </button>
        <template v-for="(p, i) in pages" :key="`${p}-${i}`">
          <span v-if="p === '…'" class="join-item btn btn-sm btn-disabled">…</span>
          <button
            v-else
            type="button"
            class="join-item btn btn-sm tabular-nums"
            :class="{ 'btn-active': p === pagination.page }"
            :aria-current="p === pagination.page ? 'page' : undefined"
            @click="emit('aller-page', p)"
          >
            {{ p }}
          </button>
        </template>
        <button
          type="button"
          class="join-item btn btn-sm"
          aria-label="Page suivante"
          :disabled="pagination.page >= pagination.totalPages"
          @click="emit('aller-page', pagination.page + 1)"
        >
          <font-awesome-icon icon="chevron-right" />
        </button>
      </div>
    </div>

    <!-- Barre d'actions groupées -->
    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="translate-y-2 opacity-0"
      leave-active-class="transition duration-100 ease-in"
      leave-to-class="translate-y-2 opacity-0"
    >
      <div
        v-if="selectable && choisis.length"
        class="sticky bottom-3 z-10 mx-3 mb-3 flex flex-wrap items-center gap-2 rounded-box border border-base-300 bg-neutral px-3 py-2 text-neutral-content shadow-md"
        role="region"
        aria-label="Actions sur la sélection"
      >
        <span class="tabular-nums font-semibold">
          {{ choisis.length }} sélectionné{{ choisis.length > 1 ? 's' : '' }}
        </span>
        <div class="flex flex-wrap items-center gap-2">
          <slot name="actions-groupees" :ids="choisis" :vider="vider" />
        </div>
        <button type="button" class="btn btn-ghost btn-sm ms-auto text-neutral-content" @click="vider">
          Annuler
        </button>
      </div>
    </Transition>
  </div>
</template>
