<script setup lang="ts">
import type { AdminRole, ApiResponse, PaginatedResponse } from '~/types/admin'
import { useUserStore } from '~/stores/user'

/**
 * Choix d'un rôle par son nom. Le serveur refuse d'attribuer un rôle plus
 * puissant que soi ; on ne propose donc « Super Administrateur » qu'à l'un
 * d'eux.
 */
defineOptions({ inheritAttrs: false })
const props = withDefaults(defineProps<{
  /** Rôles déjà portés, à ne pas reproposer */
  exclus?: string[]
  /** Libellé du choix vide */
  vide?: string
}>(), { exclus: () => [], vide: 'Choisir un rôle' })
const modele = defineModel<string>({ default: '' })

const { adminFetch } = useAdmin()
const userStore = useUserStore()
const roles = ref<AdminRole[]>([])
const erreur = ref(false)

const proposes = computed(() => {
  const superAdmin = userStore.user?.roles.includes('super_admin')
  return roles.value.filter(r => !props.exclus.includes(r.id) && (superAdmin || r.slug !== 'super_admin'))
})
const description = computed(() => roles.value.find(r => r.id === modele.value)?.description)

onMounted(async () => {
  try {
    const rep = await adminFetch<ApiResponse<PaginatedResponse<AdminRole>>>('/api/admin/roles', { params: { par_page: 50 } })
    roles.value = rep.data?.data ?? []
  }
  catch {
    erreur.value = true
  }
})
</script>

<template>
  <div class="min-w-0 flex-1">
    <select v-model="modele" v-bind="$attrs" class="select select-bordered w-full" aria-label="Rôle">
      <option value="">{{ vide }}</option>
      <option v-for="r in proposes" :key="r.id" :value="r.id">{{ r.nom }}</option>
    </select>
    <p v-if="erreur" class="mt-1 text-xs text-error">Les rôles n'ont pas pu être lus.</p>
    <p v-else-if="description" class="mt-1 text-xs text-base-content/60">{{ description }}</p>
  </div>
</template>
