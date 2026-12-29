<script setup lang="ts">
import { urlMedia } from '~/utils/media'
import { useUserStore } from '~/stores/user'
import type { MembreTrouve } from '~/composables/useModerationAfrolang'

/** Choisir un membre par son nom, soi-même excepté. */
defineProps<{ id: string }>()
const membre = defineModel<MembreTrouve | null>({ required: true })

const { t } = useI18n()
const { chercherMembres } = useModerationAfrolang()
const userStore = useUserStore()

const terme = ref('')
const resultats = ref<MembreTrouve[]>([])
const actif = ref(0)
const ferme = ref(true)
// La recherche affichée, et non celle en cours : « aucun résultat » attend la réponse.
const cherche = ref('')
const ouvert = computed(() => !ferme.value && cherche.value !== '' && cherche.value === terme.value.trim())
const nomDe = (m: MembreTrouve) => `${m.prenom} ${m.nom}`

let minuterie: ReturnType<typeof setTimeout> | undefined
function saisir(v: string) {
  terme.value = v
  ferme.value = false
  clearTimeout(minuterie)
  const q = v.trim()
  if (q.length < 2) {
    cherche.value = ''
    return
  }
  minuterie = setTimeout(async () => {
    const trouves = await chercherMembres(q).catch(() => [])
    if (q !== terme.value.trim()) return
    resultats.value = trouves.filter(m => m.id !== userStore.user?.id)
    actif.value = 0
    cherche.value = q
  }, 250)
}
onBeforeUnmount(() => clearTimeout(minuterie))

function prendre(m: MembreTrouve) {
  terme.value = ''
  cherche.value = ''
  membre.value = m
}
function clavier(e: KeyboardEvent) {
  if (e.key === 'Escape' && ouvert.value) {
    e.stopPropagation()
    ferme.value = true
  }
  // Entrée choisit une personne, elle n'envoie jamais le formulaire d'ici.
  if (e.key === 'Enter') e.preventDefault()
  const n = resultats.value.length
  if (!ouvert.value || !n) return
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault()
    actif.value = (actif.value + (e.key === 'ArrowDown' ? 1 : n - 1)) % n
  }
  else if (e.key === 'Enter') prendre(resultats.value[actif.value]!)
}
</script>

<template>
  <div v-if="membre" class="ac-membre">
    <AfricansAvatar :nom="nomDe(membre)" :src="urlMedia(membre.photoUrl)" :taille="36" />
    <b>{{ nomDe(membre) }}</b>
    <button type="button" class="ac-texte" :aria-label="`${t('commun.actions.retirer')} : ${nomDe(membre)}`" @click="membre = null">
      {{ t('commun.actions.modifier') }}
    </button>
  </div>
  <div v-else class="ac-combo">
    <input
      :id="id"
      type="text"
      :value="terme"
      role="combobox"
      autocomplete="off"
      :aria-expanded="ouvert"
      :aria-controls="`${id}-liste`"
      :aria-activedescendant="ouvert && resultats.length ? `${id}-${actif}` : undefined"
      @input="saisir(($event.target as HTMLInputElement).value)"
      @keydown="clavier"
      @focus="ferme = false"
      @blur="ferme = true"
    >
    <ul v-if="ouvert" :id="`${id}-liste`" role="listbox">
      <li
        v-for="(m, i) in resultats"
        :id="`${id}-${i}`"
        :key="m.id"
        role="option"
        :aria-selected="i === actif"
        @mousedown.prevent="prendre(m)"
        @mouseenter="actif = i"
      >
        <AfricansAvatar :nom="nomDe(m)" :src="urlMedia(m.photoUrl)" :taille="36" />
        <span><b>{{ nomDe(m) }}</b><small v-if="m.ville || m.pays">{{ [m.ville, m.pays].filter(Boolean).join(', ') }}</small></span>
      </li>
      <li v-if="!resultats.length" class="ac-aide">{{ t('commun.etats.aucun_resultat_pour', { terme: terme.trim() }) }}</li>
    </ul>
  </div>
</template>
