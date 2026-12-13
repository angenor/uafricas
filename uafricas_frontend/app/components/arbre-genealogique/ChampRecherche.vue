<script setup lang="ts">
import { ref, watch } from 'vue'
import { useRechercheArbre, type ResultatRecherche } from '~/composables/useRechercheArbre'
import { useDecouvertes } from '~/composables/useDecouvertes'
import type { NoeudArbre } from '~/composables/useLayoutArbre'

const props = defineProps<{
  graphe: Map<string, NoeudArbre>
}>()

const emit = defineEmits<{
  'resultat-selectionne': [rattachementId: string]
}>()

const { t } = useI18n()
const { rechercherLocal } = useRechercheArbre()
const { rechercherPublique } = useDecouvertes()

const terme = ref('')
const modePublic = ref(false)
const resultats = ref<ResultatRecherche[]>([])
const chargement = ref(false)
const ouvert = ref(false)

let timerId: ReturnType<typeof setTimeout> | null = null

watch(terme, (val) => {
  if (timerId) clearTimeout(timerId)
  if (!val || val.length < 2) {
    resultats.value = []
    ouvert.value = false
    return
  }

  const delai = modePublic.value ? 500 : 300
  timerId = setTimeout(async () => {
    if (modePublic.value) {
      chargement.value = true
      try {
        const rep = await rechercherPublique(val)
        if (rep.success && rep.data) {
          resultats.value = rep.data.resultats.map((r: any) => ({
            id: '',
            personne_id: '',
            nom: r.nom,
            prenoms: r.prenoms,
            naissance_annee: r.naissance_annee,
            naissance_lieu: r.naissance_lieu,
            genre: r.genre,
            source: 'autre_arbre' as const,
          }))
        }
      } finally {
        chargement.value = false
      }
    } else {
      resultats.value = rechercherLocal(props.graphe, val)
    }
    ouvert.value = resultats.value.length > 0
  }, delai)
})

watch(modePublic, () => {
  if (terme.value.length >= 2) {
    // Re-trigger search when mode changes
    const val = terme.value
    terme.value = ''
    nextTick(() => { terme.value = val })
  }
})

const surSelection = (resultat: ResultatRecherche) => {
  if (resultat.source === 'mon_arbre' && resultat.id) {
    emit('resultat-selectionne', resultat.id)
  }
  ouvert.value = false
  terme.value = ''
}

const fermer = () => {
  ouvert.value = false
}
</script>

<template>
  <div class="relative">
    <!-- Toggle + Champ -->
    <div class="flex items-center gap-1 rounded-lg border border-af-bordure bg-af-surface px-2 py-1 focus-within:ring-2 focus-within:ring-[var(--color-custom-chocolat)]/30">
      <!-- Toggle Mon arbre / Tous -->
      <div class="flex shrink-0 items-center gap-0.5 rounded bg-af-fond p-0.5 text-[10px]">
        <button
          :class="[
            'rounded px-1.5 py-0.5 font-medium transition-all',
            !modePublic ? 'bg-af-surface text-af-encre shadow-sm' : 'text-af-atone',
          ]"
          @click="modePublic = false"
        >
          {{ t('arbre.mon_arbre') }}
        </button>
        <button
          :class="[
            'rounded px-1.5 py-0.5 font-medium transition-all',
            modePublic ? 'bg-[var(--color-custom-green)] text-white shadow-sm' : 'text-af-atone',
          ]"
          @click="modePublic = true"
        >
          {{ t('commun.general.tous') }}
        </button>
      </div>

      <!-- Input -->
      <input
        v-model="terme"
        type="text"
        :placeholder="t('commun.formulaire.recherche_placeholder')"
        class="w-32 border-none bg-transparent text-sm text-af-encre placeholder-af-atone-2 outline-none focus:w-48 transition-all max-sm:w-24"
        @focus="ouvert = resultats.length > 0"
        @blur="setTimeout(fermer, 200)"
      />

      <!-- Spinner -->
      <div v-if="chargement" class="h-4 w-4 animate-spin rounded-full border-2 border-af-bordure border-t-af-atone" />
    </div>

    <!-- Dropdown résultats -->
    <div
      v-if="ouvert && resultats.length > 0"
      class="absolute left-0 top-full z-50 mt-1 max-h-64 w-80 overflow-y-auto rounded-lg border border-af-bordure bg-af-surface shadow-md"
    >
      <button
        v-for="(r, i) in resultats"
        :key="i"
        class="flex w-full items-center gap-3 border-b border-af-bordure px-3 py-2 text-start transition-colors last:border-b-0 hover:bg-af-fond"
        @mousedown.prevent="surSelection(r)"
      >
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold text-af-encre">
            {{ r.prenoms }} {{ r.nom }}
          </p>
          <p class="truncate text-xs text-af-atone">
            <span v-if="r.naissance_annee">{{ r.naissance_annee }}</span>
            <span v-if="r.naissance_lieu">, {{ r.naissance_lieu }}</span>
          </p>
        </div>
        <span
          :class="[
            'shrink-0 rounded-full px-2 py-0.5 text-[10px] font-medium',
            r.source === 'mon_arbre' ? 'bg-af-fond text-af-corps' : 'bg-[var(--color-custom-green)]/10 text-[var(--color-custom-green)]',
          ]"
        >
          {{ r.source === 'mon_arbre' ? t('arbre.votre_arbre') : t('arbre.autre_arbre') }}
        </span>
      </button>
    </div>

    <!-- Aucun résultat -->
    <div
      v-if="ouvert && resultats.length === 0 && terme.length >= 2 && !chargement"
      class="absolute left-0 top-full z-50 mt-1 w-80 rounded-lg border border-af-bordure bg-af-surface p-4 text-center text-sm text-af-atone shadow-md"
    >
      {{ t('commun.etats.aucun_resultat_pour', { terme }) }}
    </div>
  </div>
</template>
