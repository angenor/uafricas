<script setup lang="ts">
/**
 * Choix d'un membre par recherche dans l'annuaire IAM du back-office
 * (`useAdminUtilisateurs`, comme les panneaux de modération Afrolang).
 * `v-model` porte l'identifiant ; `nomInitial` affiche le membre déjà choisi
 * avant toute recherche.
 */
import { useAdminUtilisateurs } from '~/composables/useAdminUtilisateurs'

const props = defineProps<{
  modelValue: string | null
  nomInitial?: string | null
  disabled?: boolean
}>()

const emit = defineEmits<{ 'update:modelValue': [valeur: string | null] }>()

const { utilisateurs, filtres, chargerListe } = useAdminUtilisateurs()

const recherche = ref('')
const recherchee = ref(false)
const enCours = ref(false)

const rechercher = async () => {
  enCours.value = true
  try {
    filtres.recherche = recherche.value.trim()
    await chargerListe()
    recherchee.value = true
  }
  finally {
    enCours.value = false
  }
}

const options = computed(() => {
  const liste = utilisateurs.value.map(u => ({ id: u.id, libelle: `${u.prenom} ${u.nom} — ${u.email}` }))
  if (props.modelValue && !liste.some(o => o.id === props.modelValue)) {
    liste.unshift({ id: props.modelValue, libelle: props.nomInitial || 'Membre choisi' })
  }
  return liste
})

const choix = computed({
  get: () => props.modelValue ?? '',
  set: (v: string) => emit('update:modelValue', v || null),
})
</script>

<template>
  <div class="flex flex-col gap-2">
    <div class="join w-full">
      <input
        v-model="recherche"
        type="search"
        class="input input-bordered input-sm join-item w-full"
        placeholder="Nom ou e-mail"
        :disabled="disabled"
        @keydown.enter.prevent="rechercher"
      >
      <button type="button" class="btn btn-sm join-item" :disabled="disabled || enCours" @click="rechercher">
        <font-awesome-icon icon="magnifying-glass" />
      </button>
    </div>
    <select v-model="choix" class="select select-bordered select-sm w-full" :disabled="disabled">
      <option value="">{{ recherchee ? 'Choisir un membre' : 'Recherchez un membre' }}</option>
      <option v-for="o in options" :key="o.id" :value="o.id">{{ o.libelle }}</option>
    </select>
    <span v-if="recherchee && !utilisateurs.length" class="text-xs text-base-content/60">Aucun membre trouvé.</span>
  </div>
</template>
