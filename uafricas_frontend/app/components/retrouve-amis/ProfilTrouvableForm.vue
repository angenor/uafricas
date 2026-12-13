<script setup lang="ts">
import type { ParcoursTrouvable, PaysInfo } from '~/composables/useRetrouvAmis'

// ── Types ────────────────────────────────────────────────────
type TypeEntree = 'ecole' | 'ville_residence'

interface DonneesParcours {
  type_entree: TypeEntree
  nom: string
  ville: string
  pays_id: string
  periode_debut: number | undefined
  periode_fin: number | undefined
}

// ── Props & Emits ────────────────────────────────────────────
defineProps<{
  estTrouvable: boolean
  parcours: ParcoursTrouvable[]
  chargement: boolean
}>()

const emit = defineEmits<{
  'basculer-trouvable': []
  'ajouter-parcours': [data: DonneesParcours]
  'modifier-parcours': [id: string, data: DonneesParcours]
  'supprimer-parcours': [id: string]
}>()

const { t } = useI18n()

// ── Chargement des pays ──────────────────────────────────────
const listePays = ref<PaysInfo[]>([])
// Nom de territoire affiché localisé, tri sur ce nom ; la valeur reste l'id.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const listePaysTries = computed(() => listePays.value
  .map(p => ({ ...p, nomAffiche: nomTerritoire(p.nom) }))
  .sort((a, b) => a.nomAffiche.localeCompare(b.nomAffiche, localeTerritoires.value)))

onMounted(async () => {
  try {
    const config = useRuntimeConfig()
    const apiBase = config.public.apiBaseUrl as string
    const reponse = await $fetch<{ success: boolean; data: PaysInfo[] }>(
      `${apiBase}/api/retrouve-amis/pays`,
    )
    if (reponse.success && reponse.data) {
      listePays.value = reponse.data
    }
  }
  catch {
    // Silencieux
  }
})

// ── Etat local ───────────────────────────────────────────────
const formulaireOuvert = ref(false)
const modeEdition = ref(false)
const idEdition = ref<string | null>(null)

const formulaire = reactive<DonneesParcours>({
  type_entree: 'ecole',
  nom: '',
  ville: '',
  pays_id: '',
  periode_debut: undefined,
  periode_fin: undefined,
})

// ── Helpers (`label` = clé de traduction) ──────────────────────────────────────────────────
const typesEntree: { valeur: TypeEntree; label: string }[] = [
  { valeur: 'ecole', label: 'amis.profil_trouvable.type_ecole' },
  { valeur: 'ville_residence', label: 'amis.parcours.ville_residence' },
]

const iconeTypeEntree = (type: TypeEntree): string => {
  const icones: Record<TypeEntree, string> = {
    ecole: 'graduation-cap',
    ville_residence: 'building',
  }
  return icones[type] ?? 'circle'
}

const labelTypeEntree = (type: TypeEntree): string => {
  const entree = typesEntree.find(e => e.valeur === type)
  return entree ? t(entree.label) : type
}

const formaterPeriode = (debut?: number, fin?: number): string => {
  if (debut && fin) return `${debut} - ${fin}`
  if (debut) return t('amis.periode.depuis', { annee: debut })
  if (fin) return t('amis.periode.jusqu_en', { annee: fin })
  return ''
}

// ── Actions formulaire ───────────────────────────────────────
const reinitialiserFormulaire = () => {
  formulaire.type_entree = 'ecole'
  formulaire.nom = ''
  formulaire.ville = ''
  formulaire.pays_id = ''
  formulaire.periode_debut = undefined
  formulaire.periode_fin = undefined
  modeEdition.value = false
  idEdition.value = null
}

const ouvrirAjout = () => {
  reinitialiserFormulaire()
  formulaireOuvert.value = true
}

const ouvrirEdition = (p: ParcoursTrouvable) => {
  formulaire.type_entree = p.type_entree as TypeEntree
  formulaire.nom = p.nom
  formulaire.ville = p.ville ?? ''
  formulaire.pays_id = p.pays?.id ?? ''
  formulaire.periode_debut = p.periode_debut ?? undefined
  formulaire.periode_fin = p.periode_fin ?? undefined
  modeEdition.value = true
  idEdition.value = p.id
  formulaireOuvert.value = true
}

const annuler = () => {
  formulaireOuvert.value = false
  reinitialiserFormulaire()
}

const soumettre = () => {
  if (!formulaire.nom.trim()) return

  const donnees: DonneesParcours = {
    type_entree: formulaire.type_entree,
    nom: formulaire.nom.trim(),
    ville: formulaire.ville.trim(),
    pays_id: formulaire.pays_id.trim(),
    periode_debut: formulaire.periode_debut,
    periode_fin: formulaire.periode_fin,
  }

  if (modeEdition.value && idEdition.value) {
    emit('modifier-parcours', idEdition.value, donnees)
  }
  else {
    emit('ajouter-parcours', donnees)
  }

  formulaireOuvert.value = false
  reinitialiserFormulaire()
}
</script>

<template>
  <div class="space-y-6">
    <!-- Section bascule trouvable -->
    <div class="rounded-lg border border-af-bordure bg-af-surface p-6 shadow-sm">
      <div class="flex items-center justify-between gap-4">
        <div class="flex-1">
          <h3 class="text-lg font-bold text-af-encre">{{ t('amis.profil_trouvable.titre') }}</h3>
          <p class="mt-1 text-sm text-af-atone">
            {{ t('amis.profil_trouvable.explication') }}
          </p>
          <span
            class="mt-3 inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold"
            :class="estTrouvable
              ? 'bg-af-vert/10 text-af-vert'
              : 'bg-af-fond text-af-atone'"
          >
            <span
              class="h-2 w-2 rounded-full"
              :class="estTrouvable ? 'bg-af-vert' : 'bg-af-atone-2'"
            />
            {{ estTrouvable ? t('amis.profil_trouvable.visible') : t('amis.profil_trouvable.masque') }}
          </span>
        </div>
        <button
          type="button"
          class="relative inline-flex h-8 w-14 shrink-0 cursor-pointer items-center rounded-full transition-colors duration-200 focus:outline-none focus:ring-2 focus:ring-af-vert focus:ring-offset-1"
          :class="estTrouvable ? 'bg-af-vert' : 'bg-af-bordure'"
          :disabled="chargement"
          role="switch"
          :aria-checked="estTrouvable"
          :aria-label="t('amis.profil_trouvable.titre')"
          @click="emit('basculer-trouvable')"
        >
          <span
            class="inline-block h-6 w-6 transform rounded-full bg-af-surface shadow-md transition-transform duration-200"
            :class="estTrouvable ? 'translate-x-7' : 'translate-x-1'"
          />
        </button>
      </div>
    </div>

    <!-- Liste des parcours -->
    <div class="rounded-lg border border-af-bordure bg-af-surface p-6 shadow-sm">
      <div class="mb-4 flex items-center justify-between">
        <h3 class="text-lg font-bold text-af-encre">{{ t('amis.profil_trouvable.mon_parcours') }}</h3>
        <button
          v-if="!formulaireOuvert"
          type="button"
          class="inline-flex items-center gap-1.5 rounded-lg bg-af-chocolat px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-af-chocolat/90"
          :disabled="chargement"
          @click="ouvrirAjout"
        >
          <font-awesome-icon icon="plus" class="h-3 w-3" />
          {{ t('commun.actions.ajouter') }}
        </button>
      </div>

      <!-- Liste vide -->
      <div
        v-if="parcours.length === 0 && !formulaireOuvert"
        class="rounded-lg border border-dashed border-af-bordure py-10 text-center"
      >
        <font-awesome-icon icon="route" class="mx-auto mb-3 h-8 w-8 text-af-atone-2" />
        <p class="text-sm text-af-atone">{{ t('amis.profil_trouvable.aucun_parcours') }}</p>
        <p class="mt-1 text-xs text-af-atone-2">
          {{ t('amis.profil_trouvable.aucun_parcours_aide') }}
        </p>
      </div>

      <!-- Cartes parcours -->
      <div v-if="parcours.length > 0" class="space-y-3">
        <div
          v-for="item in parcours"
          :key="item.id"
          class="flex items-start justify-between gap-3 rounded-lg border border-af-bordure bg-af-fond p-4 transition-colors hover:bg-af-fond"
        >
          <div class="flex items-start gap-3">
            <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-af-chocolat/10 text-af-chocolat">
              <font-awesome-icon :icon="iconeTypeEntree(item.type_entree as TypeEntree)" class="h-4 w-4" />
            </div>
            <div>
              <p class="text-sm font-semibold text-af-encre">{{ item.nom }}</p>
              <p class="text-xs text-af-atone">{{ labelTypeEntree(item.type_entree as TypeEntree) }}</p>
              <div class="mt-1 flex flex-wrap gap-2">
                <span v-if="item.ville" class="inline-flex items-center gap-1 text-xs text-af-atone">
                  <font-awesome-icon icon="location-dot" class="h-3 w-3" />
                  {{ item.ville }}
                </span>
                <span v-if="item.pays" class="inline-flex items-center gap-1 text-xs text-af-atone">
                  <font-awesome-icon icon="earth-africa" class="h-3 w-3" />
                  {{ nomTerritoire(item.pays.nom) }}
                </span>
                <span
                  v-if="item.periode_debut || item.periode_fin"
                  class="inline-flex items-center gap-1 text-xs text-af-atone"
                >
                  <font-awesome-icon icon="calendar" class="h-3 w-3" />
                  {{ formaterPeriode(item.periode_debut, item.periode_fin) }}
                </span>
              </div>
            </div>
          </div>
          <div class="flex shrink-0 items-center gap-1">
            <button
              type="button"
              class="rounded-lg p-2 text-af-atone-2 transition-colors hover:bg-af-chocolat/10 hover:text-af-chocolat"
              :title="t('commun.actions.modifier')"
              :disabled="chargement"
              @click="ouvrirEdition(item)"
            >
              <font-awesome-icon icon="pen-to-square" class="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              class="rounded-lg p-2 text-af-atone-2 transition-colors hover:bg-af-live/5 hover:text-af-live"
              :title="t('commun.actions.supprimer')"
              :disabled="chargement"
              @click="emit('supprimer-parcours', item.id)"
            >
              <font-awesome-icon icon="trash" class="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      </div>

      <!-- Formulaire ajout / edition -->
      <div
        v-if="formulaireOuvert"
        class="mt-4 rounded-lg border border-af-bordure bg-af-surface p-5"
      >
        <h4 class="mb-4 text-sm font-semibold text-af-encre">
          {{ modeEdition ? t('amis.profil_trouvable.modifier_parcours') : t('amis.profil_trouvable.ajouter_parcours') }}
        </h4>

        <div class="space-y-4">
          <div>
            <label class="mb-1 block text-sm font-medium text-af-corps">{{ t('amis.profil_trouvable.type') }}</label>
            <select
              v-model="formulaire.type_entree"
              class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
            >
              <option v-for="type in typesEntree" :key="type.valeur" :value="type.valeur">
                {{ t(type.label) }}
              </option>
            </select>
          </div>

          <div>
            <label class="mb-1 block text-sm font-medium text-af-corps">
              {{ t('amis.form.nom') }} <span class="text-af-live">*</span>
            </label>
            <input
              v-model="formulaire.nom"
              type="text"
              maxlength="150"
              :placeholder="t('amis.form.exemple', { valeur: formulaire.type_entree === 'ecole' ? 'Université Cheikh Anta Diop' : 'Dakar' })"
              class="w-full rounded-lg border border-af-bordure px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
            >
          </div>

          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div>
              <label class="mb-1 block text-sm font-medium text-af-corps">{{ t('amis.page_publique.ville') }}</label>
              <input
                v-model="formulaire.ville"
                type="text"
                :placeholder="t('amis.form.exemple', { valeur: 'Dakar' })"
                class="w-full rounded-lg border border-af-bordure px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
              >
            </div>
            <div>
              <label class="mb-1 block text-sm font-medium text-af-corps">{{ t('commun.general.territoire') }}</label>
              <select
                v-model="formulaire.pays_id"
                class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
              >
                <option value="">{{ t('amis.form.selectionner_territoire') }}</option>
                <option v-for="pays in listePaysTries" :key="pays.id" :value="pays.id">
                  {{ pays.nomAffiche }}
                </option>
              </select>
            </div>
          </div>

          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div>
              <label class="mb-1 block text-sm font-medium text-af-corps">{{ t('amis.form.annee_debut') }}</label>
              <input
                v-model.number="formulaire.periode_debut"
                type="number"
                min="1900"
                :max="new Date().getFullYear()"
                :placeholder="t('amis.form.exemple', { valeur: 2005 })"
                class="w-full rounded-lg border border-af-bordure px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
              >
            </div>
            <div>
              <label class="mb-1 block text-sm font-medium text-af-corps">{{ t('amis.form.annee_fin') }}</label>
              <input
                v-model.number="formulaire.periode_fin"
                type="number"
                min="1900"
                :max="new Date().getFullYear()"
                :placeholder="t('amis.form.exemple', { valeur: 2010 })"
                class="w-full rounded-lg border border-af-bordure px-3 py-2 text-sm outline-none transition-shadow focus:ring-2 focus:ring-af-chocolat"
              >
            </div>
          </div>
        </div>

        <div class="mt-5 flex items-center justify-end gap-3">
          <button
            type="button"
            class="rounded-lg border border-af-bordure px-4 py-2 text-sm font-medium text-af-corps transition-colors hover:bg-af-fond"
            @click="annuler"
          >
            {{ t('commun.actions.annuler') }}
          </button>
          <button
            type="button"
            class="rounded-lg bg-af-vert px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-af-vert/90 disabled:opacity-50"
            :disabled="!formulaire.nom.trim() || chargement"
            @click="soumettre"
          >
            {{ modeEdition ? t('commun.actions.enregistrer') : t('commun.actions.ajouter') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
