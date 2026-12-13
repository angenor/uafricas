<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { formaterDate as formaterDatePartielle, formeVide, getLibelleLien } from '~/mocks/arbre-genealogique'
import type { ModePanneau, ContexteAjout, CreerPersonneForm, TypeLien } from '~/mocks/arbre-genealogique'
import type { NoeudArbre } from '~/composables/useLayoutArbre'
import PersonneForm from '~/components/arbre-genealogique/PersonneForm.vue'

const props = defineProps<{
  personne: NoeudArbre
  mode: ModePanneau
  contexteAjout?: ContexteAjout | null
  mutationEnCours?: boolean
  erreurMutation?: string | null
}>()

const emit = defineEmits<{
  fermer: []
  'action-ajouter': [typeAction: 'parent' | 'enfant' | 'conjoint']
  'action-modifier': []
  'action-supprimer': []
  'personne-ajoutee': [form: CreerPersonneForm, typeLien: TypeLien]
  'personne-modifiee': [form: CreerPersonneForm]
  'retour-fiche': []
}>()

const { t } = useI18n()

/** Date partielle (jj/mm/aaaa) ; « Inconnue » du mock remplacé par sa traduction. */
const formaterDate = (d?: Parameters<typeof formaterDatePartielle>[0]) => {
  const texte = formaterDatePartielle(d)
  return texte === 'Inconnue' ? t('arbre.date_inconnue') : texte
}

// ─── Computed ────────────────────────────────────────────────────────

const nomComplet = computed(() => {
  return props.personne.prenoms
    ? `${props.personne.prenoms} ${props.personne.nom}`
    : props.personne.nom
})

const initiales = computed(() => {
  const premierPrenom = props.personne.prenoms?.split(' ')[0] ?? ''
  return `${premierPrenom.charAt(0)}${props.personne.nom.charAt(0)}`.toUpperCase()
})

const genreLabel = computed(() => {
  const labels: Record<string, string> = {
    masculin: 'arbre.genre.homme',
    feminin: 'arbre.genre.femme',
    autre: 'arbre.genre.autre',
    non_precise: 'arbre.genre.non_precise',
  }
  const cle = labels[props.personne.genre]
  return cle ? t(cle) : props.personne.genre
})

const fondInitiales = computed(() => {
  if (props.personne.genre === 'masculin') return 'bg-af-indigo/10 text-af-indigo'
  if (props.personne.genre === 'feminin') return 'bg-af-faux/10 text-af-faux'
  return 'bg-af-fond text-af-corps'
})

const nbLiensTotal = computed(() => {
  return props.personne.parents.length + props.personne.enfants.length + props.personne.conjoints.length
})

const titreMode = computed(() => {
  if (props.mode === 'ajout' && props.contexteAjout) {
    const labels: Record<string, string> = {
      parent: 'arbre.panneau.ajouter_parent_de',
      enfant: 'arbre.panneau.ajouter_enfant_de',
      conjoint: 'arbre.panneau.ajouter_conjoint_de',
    }
    return t(labels[props.contexteAjout.typeAction] ?? 'arbre.panneau.ajouter_parent_de', { nom: props.contexteAjout.personneSourceNom })
  }
  if (props.mode === 'modifier') return t('arbre.panneau.modifier_nom', { nom: nomComplet.value })
  return t('arbre.panneau.fiche_personne')
})

// ─── Formulaire ──────────────────────────────────────────────────────

const typeLienChoisi = ref<TypeLien>(props.contexteAjout?.typeLienSuggere ?? 'parent')

// Synchroniser quand le contexte change
watch(() => props.contexteAjout?.typeLienSuggere, (val) => {
  if (val) typeLienChoisi.value = val
})

// Données pré-remplies pour modification
const formModification = computed<CreerPersonneForm>(() => ({
  nom: props.personne.nom,
  prenoms: props.personne.prenoms,
  genre: props.personne.genre as any,
  naissance: props.personne.naissance,
  naissance_lieu: props.personne.naissance_lieu,
  deces: props.personne.deces,
  deces_lieu: props.personne.deces_lieu,
}))

// ─── Confirmation suppression ────────────────────────────────────────

const confirmationSuppression = ref(false)

const surSoumettreAjout = (form: CreerPersonneForm) => {
  emit('personne-ajoutee', form, typeLienChoisi.value)
}

const surSoumettreModification = (form: CreerPersonneForm) => {
  emit('personne-modifiee', form)
}

const surConfirmerSuppression = () => {
  confirmationSuppression.value = false
  emit('action-supprimer')
}
</script>

<template>
  <div
    class="
      absolute right-0 top-0 z-10 h-full w-80 border-s border-af-bordure bg-af-surface shadow-md
      max-md:bottom-0 max-md:left-0 max-md:right-0 max-md:top-auto max-md:h-auto max-md:max-h-[55vh]
      max-md:w-full max-md:rounded-t-lg max-md:border-s-0 max-md:border-t
      animate-slide-in overflow-hidden flex flex-col
    "
  >
    <!-- En-tête -->
    <div class="flex shrink-0 items-center justify-between border-b border-af-bordure p-4">
      <div class="flex items-center gap-2">
        <button
          v-if="mode !== 'fiche'"
          class="rounded-lg p-1.5 text-af-atone transition-colors hover:bg-af-fond hover:text-af-corps"
          @click="emit('retour-fiche')"
        >
          <font-awesome-icon :icon="['fas', 'arrow-left']" class="text-sm" />
        </button>
        <h3 class="text-sm font-semibold text-af-atone">{{ titreMode }}</h3>
      </div>
      <button
        class="rounded-lg p-1.5 text-af-atone transition-colors hover:bg-af-fond hover:text-af-corps"
        @click="emit('fermer')"
      >
        <svg class="h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
        </svg>
      </button>
    </div>

    <!-- Contenu scrollable -->
    <div class="flex-1 overflow-y-auto p-4">

      <!-- ═══ MODE FICHE ═══ -->
      <template v-if="mode === 'fiche'">
        <!-- Photo / initiales -->
        <div class="mb-4 flex items-center gap-3">
          <img
            v-if="personne.photo_url"
            :src="personne.photo_url"
            :alt="nomComplet"
            class="h-14 w-14 rounded-full object-cover"
          />
          <div
            v-else
            :class="['flex h-14 w-14 items-center justify-center rounded-full text-lg font-bold', fondInitiales]"
          >
            {{ initiales }}
          </div>
          <div>
            <p class="text-lg font-bold text-af-encre">{{ nomComplet }}</p>
            <p class="text-sm text-af-atone">{{ genreLabel }}</p>
          </div>
        </div>

        <!-- Dates -->
        <div class="mb-4 space-y-2">
          <div v-if="personne.naissance" class="flex items-start gap-2 text-sm">
            <span class="mt-0.5 text-af-atone">★</span>
            <div>
              <span class="text-af-corps">{{ formaterDate(personne.naissance) }}</span>
              <span v-if="personne.naissance_lieu" class="text-af-atone">, {{ personne.naissance_lieu }}</span>
            </div>
          </div>
          <div v-if="personne.deces" class="flex items-start gap-2 text-sm">
            <span class="mt-0.5 text-af-atone">✝</span>
            <div>
              <span class="text-af-corps">{{ formaterDate(personne.deces) }}</span>
              <span v-if="personne.deces_lieu" class="text-af-atone">, {{ personne.deces_lieu }}</span>
            </div>
          </div>
        </div>

        <!-- Stats liens -->
        <div class="mb-4 flex flex-wrap gap-2">
          <div v-if="personne.parents.length > 0" class="rounded-lg bg-af-fond px-3 py-1.5 text-xs text-af-corps">
            {{ t('arbre.panneau.nb_parents', personne.parents.length) }}
          </div>
          <div v-if="personne.enfants.length > 0" class="rounded-lg bg-af-fond px-3 py-1.5 text-xs text-af-corps">
            {{ t('arbre.panneau.nb_enfants', personne.enfants.length) }}
          </div>
          <div v-if="personne.conjoints.length > 0" class="rounded-lg bg-af-fond px-3 py-1.5 text-xs text-af-corps">
            {{ t('arbre.panneau.nb_conjoints', personne.conjoints.length) }}
          </div>
        </div>

        <!-- Documents du coffre familial rattachés à cette personne (migration 59). -->
        <CoffreDocumentsPersonne :personne-id="personne.personne_id" />

        <!-- Bouton détail -->
        <NuxtLink
          :to="`/arbre-genealogique/${personne.personne_id}`"
          class="mb-4 flex w-full items-center justify-center gap-2 rounded-lg bg-[var(--color-custom-chocolat)] px-4 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-[var(--color-custom-chocolat)]/90"
        >
          {{ t('arbre.panneau.voir_detail') }}
          <svg class="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
          </svg>
        </NuxtLink>

        <!-- Actions -->
        <div class="space-y-2 border-t border-af-bordure pt-4">
          <p class="mb-2 text-xs font-semibold uppercase tracking-wider text-af-atone">{{ t('arbre.panneau.actions') }}</p>
          <button
            class="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-af-corps transition-colors hover:bg-af-fond"
            @click="emit('action-ajouter', 'parent')"
          >
            <font-awesome-icon :icon="['fas', 'arrow-up']" class="w-4 text-af-atone" />
            {{ t('arbre.assistant.actions.parent') }}
          </button>
          <button
            class="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-af-corps transition-colors hover:bg-af-fond"
            @click="emit('action-ajouter', 'enfant')"
          >
            <font-awesome-icon :icon="['fas', 'arrow-down']" class="w-4 text-af-atone" />
            {{ t('arbre.assistant.actions.enfant') }}
          </button>
          <button
            class="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-af-corps transition-colors hover:bg-af-fond"
            @click="emit('action-ajouter', 'conjoint')"
          >
            <font-awesome-icon :icon="['fas', 'heart']" class="w-4 text-[var(--color-custom-chocolat)]" />
            {{ t('arbre.assistant.actions.conjoint') }}
          </button>
          <div class="my-2 border-t border-af-bordure" />
          <button
            class="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-af-corps transition-colors hover:bg-af-fond"
            @click="emit('action-modifier')"
          >
            <font-awesome-icon :icon="['fas', 'pen-to-square']" class="w-4 text-af-atone" />
            {{ t('commun.actions.modifier') }}
          </button>
          <button
            class="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm text-af-faux transition-colors hover:bg-af-faux/10"
            @click="confirmationSuppression = true"
          >
            <font-awesome-icon :icon="['fas', 'trash']" class="w-4" />
            {{ t('commun.actions.supprimer') }}
          </button>
        </div>

        <!-- Confirmation suppression -->
        <div
          v-if="confirmationSuppression"
          class="mt-4 rounded-lg border border-af-faux/30 bg-af-faux/10 p-4"
        >
          <p class="mb-2 text-sm font-semibold text-af-faux">{{ t('arbre.panneau.supprimer_question', { nom: nomComplet }) }}</p>
          <p class="mb-3 text-xs text-af-faux">
            {{ t('arbre.panneau.personne_retiree') }}
            <span v-if="nbLiensTotal > 0">{{ t('arbre.panneau.liens_supprimes', nbLiensTotal) }}</span>
          </p>
          <div class="flex gap-2">
            <button
              class="flex-1 rounded-lg bg-af-faux px-3 py-2 text-sm font-semibold text-white transition-colors hover:bg-af-faux"
              :disabled="mutationEnCours"
              @click="surConfirmerSuppression"
            >
              {{ mutationEnCours ? t('arbre.panneau.suppression') : t('commun.actions.confirmer') }}
            </button>
            <button
              class="flex-1 rounded-lg border border-af-bordure px-3 py-2 text-sm text-af-corps transition-colors hover:bg-af-fond"
              @click="confirmationSuppression = false"
            >
              {{ t('commun.actions.annuler') }}
            </button>
          </div>
        </div>
      </template>

      <!-- ═══ MODE AJOUT ═══ -->
      <template v-else-if="mode === 'ajout' && contexteAjout">
        <!-- Sélecteur type de lien -->
        <div class="mb-4">
          <label class="mb-1 block text-xs font-semibold text-af-atone">{{ t('arbre.lien_form.type_lien') }}</label>
          <select
            v-model="typeLienChoisi"
            class="w-full rounded-lg border border-af-bordure px-3 py-2 text-sm text-af-encre focus:outline-none focus:ring-2 focus:ring-[var(--color-custom-chocolat)]/50"
          >
            <option value="pere">{{ t('arbre.lien.pere') }}</option>
            <option value="mere">{{ t('arbre.lien.mere') }}</option>
            <option value="parent">{{ t('arbre.lien.parent_generique') }}</option>
            <option v-if="contexteAjout.typeAction === 'conjoint'" value="conjoint">{{ t('arbre.lien.conjoint') }}</option>
          </select>
        </div>

        <!-- Erreur mutation -->
        <div v-if="erreurMutation" class="mb-4 rounded-lg bg-af-faux/10 p-3 text-sm text-af-faux">
          {{ erreurMutation }}
        </div>

        <!-- Formulaire -->
        <PersonneForm
          :loading="mutationEnCours"
          @submit="surSoumettreAjout"
          @annuler="emit('retour-fiche')"
        />
      </template>

      <!-- ═══ MODE MODIFIER ═══ -->
      <template v-else-if="mode === 'modifier'">
        <!-- Erreur mutation -->
        <div v-if="erreurMutation" class="mb-4 rounded-lg bg-af-faux/10 p-3 text-sm text-af-faux">
          {{ erreurMutation }}
        </div>

        <!-- Formulaire pré-rempli -->
        <PersonneForm
          :loading="mutationEnCours"
          :model-value="formModification"
          :mode-edition="true"
          @submit="surSoumettreModification"
          @annuler="emit('retour-fiche')"
        />
      </template>
    </div>
  </div>
</template>

<style scoped>
.animate-slide-in {
  animation: slideIn 0.25s ease-out;
}

@keyframes slideIn {
  from {
    transform: translateX(100%);
    opacity: 0;
  }
  to {
    transform: translateX(0);
    opacity: 1;
  }
}

@media (max-width: 767px) {
  .animate-slide-in {
    animation: slideUp 0.25s ease-out;
  }

  @keyframes slideUp {
    from {
      transform: translateY(100%);
      opacity: 0;
    }
    to {
      transform: translateY(0);
      opacity: 1;
    }
  }
}
</style>
