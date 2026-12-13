<script setup lang="ts">
/**
 * Sélecteur de membre : on tape un nom ou une adresse, on choisit une personne
 * (avatar, nom, e-mail). Remplace partout la saisie d'un identifiant UUID.
 * `v-model` porte l'identifiant ; un identifiant collé tel quel reste accepté.
 */
interface MembreTrouve {
  id: string
  nom: string
  prenom: string
  email: string
  photo_url?: string | null
}

const props = defineProps<{
  modelValue: string | null | undefined
  placeholder?: string
  /** Libellé accessible du champ */
  libelle?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [id: string]
  choisi: [membre: MembreTrouve | null]
}>()

const { adminFetch } = useAdmin()

const terme = ref('')
const resultats = ref<MembreTrouve[]>([])
const choisi = ref<MembreTrouve | null>(null)
const ouvert = ref(false)
const actif = ref(-1)
const recherche = ref(false)
const idListe = `membres-${useId()}`

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i

let minuterie: ReturnType<typeof setTimeout> | null = null
let jeton = 0

const chercher = async (q: string) => {
  const n = ++jeton
  recherche.value = true
  try {
    const r = await adminFetch<{ data: { data: MembreTrouve[] } | null }>(
      '/api/admin/utilisateurs', { params: { recherche: q, par_page: 8, page: 1 } },
    )
    if (n !== jeton) return
    resultats.value = r.data?.data ?? []
    actif.value = resultats.value.length ? 0 : -1
  }
  catch {
    if (n === jeton) resultats.value = []
  }
  finally {
    if (n === jeton) recherche.value = false
  }
}

const saisir = (v: string) => {
  terme.value = v
  ouvert.value = true
  if (minuterie) clearTimeout(minuterie)
  const q = v.trim()
  if (UUID.test(q)) {
    emit('update:modelValue', q)
    resultats.value = []
    return
  }
  if (q.length < 2) { resultats.value = []; return }
  minuterie = setTimeout(() => chercher(q), 250)
}

const prendre = (m: MembreTrouve) => {
  choisi.value = m
  terme.value = ''
  ouvert.value = false
  emit('update:modelValue', m.id)
  emit('choisi', m)
}

const retirer = () => {
  choisi.value = null
  emit('update:modelValue', '')
  emit('choisi', null)
}

const clavier = (e: KeyboardEvent) => {
  if (!resultats.value.length) return
  if (e.key === 'ArrowDown') { e.preventDefault(); actif.value = (actif.value + 1) % resultats.value.length }
  else if (e.key === 'ArrowUp') { e.preventDefault(); actif.value = (actif.value - 1 + resultats.value.length) % resultats.value.length }
  else if (e.key === 'Enter' && actif.value >= 0) { e.preventDefault(); prendre(resultats.value[actif.value]!) }
  else if (e.key === 'Escape') { ouvert.value = false }
}

// Remis à zéro par le parent (formulaire vidé).
watch(() => props.modelValue, (v) => {
  if (!v) choisi.value = null
})

// Laisse passer le clic sur une proposition avant de refermer la liste.
const fermerPlusTard = () => { setTimeout(() => { ouvert.value = false }, 150) }

const initiales = (m: MembreTrouve) => `${m.prenom?.[0] ?? ''}${m.nom?.[0] ?? ''}`.toUpperCase()
</script>

<template>
  <div class="relative w-full sm:w-80">
    <!-- Membre choisi -->
    <div
      v-if="choisi"
      class="flex h-8 items-center gap-2 rounded-field border border-base-300 bg-base-100 ps-1 pe-1 text-sm"
    >
      <img v-if="choisi.photo_url" :src="choisi.photo_url" alt="" class="size-6 rounded-full object-cover">
      <span v-else class="grid size-6 place-items-center rounded-full bg-base-200 text-[10px] font-semibold">{{ initiales(choisi) }}</span>
      <span class="min-w-0 flex-1 truncate">{{ choisi.prenom }} {{ choisi.nom }}
        <span class="text-base-content/50">· {{ choisi.email }}</span>
      </span>
      <button type="button" class="btn btn-ghost btn-xs btn-square" aria-label="Changer de membre" @click="retirer">
        <font-awesome-icon icon="xmark" />
      </button>
    </div>

    <!-- Recherche -->
    <label v-else class="input input-sm w-full">
      <font-awesome-icon icon="user" class="text-base-content/40" />
      <input
        role="combobox"
        :aria-label="libelle || 'Membre'"
        :aria-expanded="ouvert && resultats.length > 0"
        :aria-controls="idListe"
        :aria-activedescendant="actif >= 0 ? `${idListe}-${actif}` : undefined"
        class="grow"
        :placeholder="placeholder || 'Nom ou adresse e-mail'"
        :value="terme || modelValue || ''"
        @input="saisir(($event.target as HTMLInputElement).value)"
        @keydown="clavier"
        @focus="ouvert = true"
        @blur="fermerPlusTard"
      >
      <span v-if="recherche" class="loading loading-spinner loading-xs" />
    </label>

    <ul
      v-if="ouvert && !choisi && (resultats.length || terme.trim().length >= 2)"
      :id="idListe"
      role="listbox"
      class="absolute z-30 mt-1 w-full overflow-hidden rounded-box border border-base-300 bg-base-100 shadow-md"
    >
      <li
        v-for="(m, i) in resultats"
        :id="`${idListe}-${i}`"
        :key="m.id"
        role="option"
        :aria-selected="i === actif"
        class="flex cursor-pointer items-center gap-2 px-3 py-2 text-sm"
        :class="i === actif ? 'bg-base-200' : 'hover:bg-base-200/60'"
        @mousedown.prevent="prendre(m)"
        @mouseenter="actif = i"
      >
        <img v-if="m.photo_url" :src="m.photo_url" alt="" class="size-7 rounded-full object-cover">
        <span v-else class="grid size-7 place-items-center rounded-full bg-base-200 text-xs font-semibold">{{ initiales(m) }}</span>
        <span class="min-w-0">
          <span class="block truncate">{{ m.prenom }} {{ m.nom }}</span>
          <span class="block truncate text-xs text-base-content/60">{{ m.email }}</span>
        </span>
      </li>
      <li v-if="!resultats.length && !recherche" class="px-3 py-2 text-sm text-base-content/60">
        Personne ne correspond à « {{ terme.trim() }} ».
      </li>
    </ul>
  </div>
</template>
