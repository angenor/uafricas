<script setup lang="ts">
import type { TableColumn, FilterDefinition } from '~/types/admin'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { bonnesPratiques, filtres, pagination, sort, loading, chargerListe, supprimer, allerPage, changerTri, reinitialiserPagination } = useAdminGoodhabits()

const showDelete = ref(false)
const deleteTarget = ref<{ id: string; nom: string } | null>(null)
const deleteLoading = ref(false)

const tronquer = (texte: string, max: number = 60): string => {
  return texte.length > max ? texte.substring(0, max) + '...' : texte
}

const colonnes: TableColumn[] = [
  { key: 'titre', label: 'Titre' },
  { key: 'categorie_probleme', label: 'Catégorie', width: 'w-44' },
  { key: 'impact', label: 'Impact', width: 'w-24' },
  { key: 'etat', label: 'État', width: 'w-24' },
  { key: 'nombre_soutiens', label: 'Félicitations', width: 'w-20', align: 'center' },
  { key: 'publication_anonyme', label: 'Anonyme', width: 'w-20', align: 'center' },
  { key: 'created_at', label: 'Creation', sortable: true, width: 'w-28',
    format: (v: string) => new Date(v).toLocaleDateString('fr-FR') },
]

const filterDefs: FilterDefinition[] = [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Titre, description...' },
  { key: 'categorie_probleme', label: 'Catégorie', type: 'select', placeholder: 'Toutes', options: CATEGORIES_GOODHABITS },
  { key: 'impact', label: 'Impact', type: 'select', placeholder: 'Tous', options: IMPACTS_GOODHABITS },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'Tous', options: [
    { label: 'En attente', value: 'en_attente' },
    { label: 'Publié', value: 'publie' },
    { label: 'Suspendu', value: 'suspendu' },
  ]},
]

const confirmerSuppression = (item: any) => {
  deleteTarget.value = { id: item.id, nom: tronquer(item.titre, 50) }
  showDelete.value = true
}

const executerSuppression = async () => {
  if (!deleteTarget.value) return
  deleteLoading.value = true
  try {
    await supprimer(deleteTarget.value.id)
    showDelete.value = false
    await chargerListe()
  } catch {} finally { deleteLoading.value = false }
}

const reinitialiser = () => {
  filtres.recherche = ''
  filtres.categorie_probleme = ''
  filtres.impact = ''
  filtres.etat = ''
  reinitialiserPagination()
  chargerListe()
}

onMounted(() => chargerListe())
watch([() => pagination.page, () => pagination.parPage, () => sort.column, () => sort.direction], () => chargerListe())
</script>

<template>
  <div>
    <AdminPageHeader titre="Bonnes pratiques" sous-titre="Goodhabits : actions exemplaires partagées par les membres">
      <template #actions>
        <NuxtLink to="/admin/goodhabits/create" class="btn btn-primary btn-sm">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle bonne pratique
        </NuxtLink>
      </template>
    </AdminPageHeader>

    <AdminFilters
      :filtres="filterDefs"
      v-model="filtres"
      @rechercher="() => { reinitialiserPagination(); chargerListe() }"
      @reinitialiser="reinitialiser"
    />

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="bonnesPratiques"
      :pagination="pagination"
      :tri-colonne="sort.column"
      :tri-direction="sort.direction"
      :loading="loading"
      @trier="changerTri"
      @aller-page="allerPage"
    >
      <template #cell-titre="{ value }">
        <span class="text-sm font-medium">{{ tronquer(value) }}</span>
      </template>
      <template #cell-categorie_probleme="{ value }">
        <span class="badge badge-sm badge-outline">
          {{ libelleCategorieGoodhabit(value) }}
        </span>
      </template>
      <template #cell-impact="{ value }">
        <span class="badge badge-sm">
          {{ libelleImpactGoodhabit(value) }}
        </span>
      </template>
      <template #cell-etat="{ value }">
        <AdminStatusBadge :statut="value" />
      </template>
      <template #cell-nombre_soutiens="{ value }">
        <span class="flex items-center justify-center gap-1">
          <font-awesome-icon icon="thumbs-up" class="text-xs text-base-content/50" />
          {{ value }}
        </span>
      </template>
      <template #cell-publication_anonyme="{ value }">
        <font-awesome-icon
          :icon="value ? 'user-secret' : 'user'"
          class="text-sm"
          :class="value ? 'text-warning' : 'text-base-content/40'"
        />
      </template>
      <template #actions="{ item }">
        <div class="flex gap-1">
          <NuxtLink :to="`/admin/goodhabits/${item.id}`" class="btn btn-ghost btn-xs">
            <font-awesome-icon icon="pen-to-square" />
          </NuxtLink>
          <button class="btn btn-ghost btn-xs text-error" @click="confirmerSuppression(item)">
            <font-awesome-icon icon="trash" />
          </button>
        </div>
      </template>
    </AdminDataTable>

    <AdminDeleteConfirm
      v-model:visible="showDelete"
      :titre="deleteTarget?.nom"
      :loading="deleteLoading"
      @confirmer="executerSuppression"
    />
  </div>
</template>
