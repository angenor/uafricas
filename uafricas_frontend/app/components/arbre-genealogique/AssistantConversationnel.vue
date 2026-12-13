<script setup lang="ts">
import { ref, reactive, watch, computed, nextTick, onMounted } from 'vue'
import { useAssistantArbre } from '~/composables/useAssistantArbre'
import type { CreerPersonneForm, Genre } from '~/mocks/arbre-genealogique'

const props = defineProps<{
  /** Personne ciblée par un clic dans l'arbre (incrémenter `seq` à chaque clic). */
  cible?: { rattId: string; label: string; genre: Genre; seq: number } | null
}>()

const emit = defineEmits<{
  fermer: []
  'arbre-modifie': []
}>()

const {
  messages,
  promptActif,
  promptSeq,
  enCours,
  erreur,
  termine,
  phaseLabel,
  demarrer,
  reinitialiser,
  soumettrePersonne,
  passer,
  repondre,
  demarrerContexte,
  choisirAction,
} = useAssistantArbre({ onArbreModifie: () => emit('arbre-modifie') })
const { t } = useI18n()

// Clic sur une personne de l'arbre ⇒ interaction contextuelle dans le chat.
watch(() => props.cible?.seq, (seq) => {
  if (seq != null && props.cible) {
    demarrerContexte({ rattId: props.cible.rattId, label: props.cible.label, genre: props.cible.genre })
  }
})

// ─── Formulaire de saisie (réinitialisé à chaque nouvelle question) ─────────

const formulaire = reactive<{
  nom: string
  prenoms: string
  genre: Genre | ''
  annee: string
  lieu: string
  est_decede: boolean
}>({
  nom: '',
  prenoms: '',
  genre: '',
  annee: '',
  lieu: '',
  est_decede: false,
})

const erreurChamp = ref('')

const reinitialiserFormulaire = () => {
  formulaire.nom = ''
  formulaire.prenoms = ''
  formulaire.genre = promptActif.value?.type === 'saisie' ? (promptActif.value.genrePreset ?? '') : ''
  formulaire.annee = ''
  formulaire.lieu = ''
  formulaire.est_decede = false
  erreurChamp.value = ''
}

// Chaque nouveau prompt (promptSeq) ⇒ on remet le formulaire à zéro.
watch(promptSeq, () => {
  reinitialiserFormulaire()
  defilerEnBas()
})

const options_genre = computed<{ valeur: Genre; label: string }[]>(() => [
  { valeur: 'masculin', label: t('arbre.genre.homme') },
  { valeur: 'feminin', label: t('arbre.genre.femme') },
  { valeur: 'autre', label: t('arbre.genre.autre') },
])

const anneeMax = new Date().getFullYear()

const valider = () => {
  if (!promptActif.value || promptActif.value.type !== 'saisie') return
  erreurChamp.value = ''

  if (!formulaire.nom.trim()) {
    erreurChamp.value = t('arbre.formulaire.nom_obligatoire')
    return
  }
  if (formulaire.annee) {
    const a = parseInt(formulaire.annee)
    if (isNaN(a) || a < 1 || a > anneeMax) {
      erreurChamp.value = t('arbre.formulaire.annee_invalide')
      return
    }
  }

  const annee = formulaire.annee ? parseInt(formulaire.annee) : undefined
  const form: CreerPersonneForm = {
    nom: formulaire.nom.trim(),
    prenoms: formulaire.prenoms.trim() || undefined,
    genre: (formulaire.genre as Genre) || undefined,
    naissance: annee ? { annee } : undefined,
    naissance_lieu: formulaire.lieu.trim() || undefined,
    est_decede: formulaire.est_decede,
  }
  soumettrePersonne(form)
}

// ─── Défilement automatique vers le bas ────────────────────────────────────

const zoneMessages = ref<HTMLElement | null>(null)
const defilerEnBas = () => {
  nextTick(() => {
    if (zoneMessages.value) {
      zoneMessages.value.scrollTo({ top: zoneMessages.value.scrollHeight, behavior: 'smooth' })
    }
  })
}
watch(() => messages.value.length, defilerEnBas)

// ─── Confirmation de réinitialisation ───────────────────────────────────────

const confirmerReset = ref(false)
const relancer = () => {
  confirmerReset.value = false
  reinitialiser()
  demarrer()
}

const estSaisie = computed(() => promptActif.value?.type === 'saisie')
const estQuestion = computed(() => promptActif.value?.type === 'question')
const estMenu = computed(() => promptActif.value?.type === 'menu')
const estIdle = computed(() => promptActif.value === null && !enCours.value)

onMounted(() => {
  // Si on est ouvert par un clic sur une personne, on démarre l'interaction
  // contextuelle ; sinon on lance la construction guidée.
  if (props.cible?.seq != null) {
    demarrerContexte({ rattId: props.cible.rattId, label: props.cible.label, genre: props.cible.genre })
  } else {
    demarrer()
  }
})
</script>

<template>
  <aside
    class="
      flex w-full shrink-0 flex-col border-s border-af-bordure bg-af-fond
      md:w-[24rem]
      max-md:fixed max-md:inset-0 max-md:z-40 max-md:w-full max-md:border-s-0
    "
  >
    <!-- En-tête -->
    <header class="flex shrink-0 items-center justify-between border-b border-af-bordure bg-af-surface px-4 py-3">
      <div class="flex items-center gap-3">
        <div class="flex h-10 w-10 items-center justify-center rounded-full bg-[var(--color-custom-green)]/15">
          <font-awesome-icon :icon="['fas', 'seedling']" class="text-[var(--color-custom-green)]" />
        </div>
        <div>
          <p class="text-sm font-bold text-af-encre">{{ t('arbre.assistant.titre') }}</p>
          <p class="text-xs text-af-atone">{{ phaseLabel }}</p>
        </div>
      </div>
      <div class="flex items-center gap-1">
        <button
          class="flex h-8 w-8 items-center justify-center rounded-full text-af-atone transition-colors hover:bg-af-fond hover:text-af-corps"
          :title="t('arbre.assistant.recommencer')"
          @click="confirmerReset = true"
        >
          <font-awesome-icon :icon="['fas', 'rotate-left']" class="text-sm" />
        </button>
        <button
          class="flex h-8 w-8 items-center justify-center rounded-full text-af-atone transition-colors hover:bg-af-fond hover:text-af-corps"
          :title="t('commun.actions.fermer')"
          @click="emit('fermer')"
        >
          <font-awesome-icon :icon="['fas', 'xmark']" />
        </button>
      </div>
    </header>

    <!-- Confirmation reset -->
    <div v-if="confirmerReset" class="border-b border-af-or/40 bg-af-or/15 px-4 py-3">
      <p class="mb-2 text-sm text-af-chocolat">{{ t('arbre.assistant.confirmer_recommencer') }}</p>
      <div class="flex gap-2">
        <button
          class="rounded-lg bg-af-chocolat px-3 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-af-chocolat"
          @click="relancer"
        >
          {{ t('arbre.assistant.recommencer') }}
        </button>
        <button
          class="rounded-lg border border-af-bordure px-3 py-1.5 text-xs text-af-corps transition-colors hover:bg-af-surface"
          @click="confirmerReset = false"
        >
          {{ t('commun.actions.annuler') }}
        </button>
      </div>
    </div>

    <!-- Fil de discussion -->
    <div ref="zoneMessages" class="flex-1 overflow-y-auto px-4 py-4">
      <TransitionGroup tag="div" name="msg" class="space-y-3">
        <div
          v-for="msg in messages"
          :key="msg.id"
          class="flex"
          :class="msg.role === 'user' ? 'justify-end' : 'justify-start'"
        >
          <!-- Bot -->
          <div v-if="msg.role === 'bot'" class="flex max-w-[85%] items-start gap-2">
            <div class="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-[var(--color-custom-green)]/15">
              <font-awesome-icon :icon="['fas', msg.icone || 'comment-dots']" class="text-xs text-[var(--color-custom-green)]" />
            </div>
            <div class="rounded-lg rounded-ss-sm bg-af-surface px-3 py-2 text-sm leading-relaxed text-af-corps shadow-sm">
              {{ msg.texte }}
            </div>
          </div>
          <!-- Utilisateur -->
          <div
            v-else
            class="max-w-[85%] rounded-lg rounded-se-sm bg-[var(--color-custom-chocolat)] px-3 py-2 text-sm text-white shadow-sm"
          >
            {{ msg.texte }}
          </div>
        </div>

        <!-- Indicateur de traitement -->
        <div v-if="enCours" key="__typing" class="flex items-center gap-2 ps-9 text-xs text-af-atone">
          <font-awesome-icon :icon="['fas', 'spinner']" class="animate-spin" />
          {{ t('commun.etats.enregistrement') }}
        </div>
      </TransitionGroup>
    </div>

    <!-- Zone d'interaction -->
    <footer class="shrink-0 border-t border-af-bordure bg-af-surface px-4 py-3">
      <!-- Erreur -->
      <div v-if="erreur" class="mb-2 rounded-lg bg-af-faux/10 px-3 py-2 text-xs text-af-faux">
        {{ erreur }}
      </div>

      <Transition name="prompt" mode="out-in">
      <div :key="promptSeq">
      <!-- SAISIE : mini-formulaire personne -->
      <form v-if="estSaisie" class="space-y-2.5" @submit.prevent="valider">
        <div class="grid grid-cols-2 gap-2">
          <input
            v-model="formulaire.prenoms"
            type="text"
            :placeholder="t('arbre.formulaire.prenoms')"
            class="rounded-lg border border-af-bordure px-3 py-2 text-sm text-af-encre placeholder-af-atone-2 outline-none focus:ring-2 focus:ring-[var(--color-custom-chocolat)]/40"
          />
          <input
            v-model="formulaire.nom"
            type="text"
            :placeholder="t('arbre.formulaire.nom_requis')"
            class="rounded-lg border px-3 py-2 text-sm text-af-encre placeholder-af-atone-2 outline-none focus:ring-2 focus:ring-[var(--color-custom-chocolat)]/40"
            :class="erreurChamp && !formulaire.nom.trim() ? 'border-af-faux' : 'border-af-bordure'"
          />
        </div>

        <div class="flex gap-1.5">
          <button
            v-for="opt in options_genre"
            :key="opt.valeur"
            type="button"
            class="flex-1 rounded-lg border px-2 py-1.5 text-xs transition-all"
            :class="formulaire.genre === opt.valeur
              ? 'border-[var(--color-custom-chocolat)] bg-[var(--color-custom-chocolat)]/10 font-semibold text-[var(--color-custom-chocolat)]'
              : 'border-af-bordure text-af-corps hover:border-[var(--color-custom-chocolat)]/60'"
            @click="formulaire.genre = opt.valeur"
          >
            {{ opt.label }}
          </button>
        </div>

        <div class="grid grid-cols-2 gap-2">
          <input
            v-model="formulaire.annee"
            type="number"
            :placeholder="t('arbre.formulaire.annee_naiss_courte')"
            min="1"
            :max="anneeMax"
            class="rounded-lg border border-af-bordure px-3 py-2 text-sm text-af-encre placeholder-af-atone-2 outline-none focus:ring-2 focus:ring-[var(--color-custom-chocolat)]/40"
          />
          <input
            v-model="formulaire.lieu"
            type="text"
            :placeholder="t('arbre.formulaire.lieu_naiss_courte')"
            class="rounded-lg border border-af-bordure px-3 py-2 text-sm text-af-encre placeholder-af-atone-2 outline-none focus:ring-2 focus:ring-[var(--color-custom-chocolat)]/40"
          />
        </div>

        <label class="flex items-center gap-2 text-xs text-af-atone">
          <input v-model="formulaire.est_decede" type="checkbox" class="rounded border-af-bordure text-[var(--color-custom-chocolat)] focus:ring-[var(--color-custom-chocolat)]/40" />
          {{ t('arbre.formulaire.personne_decedee') }}
        </label>

        <p v-if="erreurChamp" class="text-xs text-af-faux">{{ erreurChamp }}</p>

        <div class="flex items-center gap-2 pt-1">
          <button
            type="submit"
            :disabled="enCours"
            class="flex flex-1 items-center justify-center gap-2 rounded-lg bg-[var(--color-custom-green)] px-4 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <font-awesome-icon v-if="enCours" :icon="['fas', 'spinner']" class="animate-spin" />
            <font-awesome-icon v-else :icon="['fas', 'paper-plane']" class="text-xs" />
            {{ t('commun.actions.ajouter') }}
          </button>
          <button
            v-if="promptActif && promptActif.type === 'saisie' && promptActif.permetPasser"
            type="button"
            :disabled="enCours"
            class="rounded-lg border border-af-bordure px-3 py-2.5 text-xs text-af-atone transition-colors hover:bg-af-fond disabled:opacity-50"
            @click="passer"
          >
            {{ t('arbre.assistant.je_ne_sais_pas') }}
          </button>
        </div>
      </form>

      <!-- QUESTION : Oui / Non -->
      <div v-else-if="estQuestion && promptActif && promptActif.type === 'question'" class="flex gap-2">
        <button
          class="flex flex-1 items-center justify-center gap-2 rounded-lg bg-[var(--color-custom-green)] px-4 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90"
          @click="repondre(true)"
        >
          <font-awesome-icon :icon="['fas', 'check']" class="text-xs" />
          {{ promptActif.ouiLabel }}
        </button>
        <button
          class="flex flex-1 items-center justify-center gap-2 rounded-lg border border-af-bordure px-4 py-2.5 text-sm font-semibold text-af-corps transition-colors hover:bg-af-fond"
          @click="repondre(false)"
        >
          <font-awesome-icon :icon="['fas', 'xmark']" class="text-xs" />
          {{ promptActif.nonLabel }}
        </button>
      </div>

      <!-- MENU contextuel (clic sur une personne) -->
      <div v-else-if="estMenu && promptActif && promptActif.type === 'menu'" class="grid grid-cols-2 gap-2">
        <button
          v-for="opt in promptActif.options"
          :key="opt.valeur"
          class="flex items-center justify-center gap-2 rounded-lg border px-3 py-2.5 text-sm font-semibold transition-all"
          :class="opt.valeur === 'fin'
            ? 'border-af-bordure text-af-atone hover:bg-af-fond'
            : 'border-[var(--color-custom-chocolat)]/40 text-[var(--color-custom-chocolat)] hover:bg-[var(--color-custom-chocolat)]/10'"
          @click="choisirAction(opt.valeur)"
        >
          <font-awesome-icon :icon="['fas', opt.icone]" class="text-xs" />
          {{ opt.label }}
        </button>
      </div>

      <!-- IDLE : invite à cliquer sur l'arbre -->
      <div v-else-if="estIdle" class="text-center text-xs text-af-atone">
        <font-awesome-icon :icon="['fas', 'hand-pointer']" class="me-1" />
        {{ t('arbre.assistant.invite_clic') }}
      </div>

      <!-- FIN -->
      <div v-else-if="termine" class="flex gap-2">
        <button
          class="flex flex-1 items-center justify-center gap-2 rounded-lg bg-[var(--color-custom-chocolat)] px-4 py-2.5 text-sm font-semibold text-white transition-opacity hover:opacity-90"
          @click="emit('fermer')"
        >
          <font-awesome-icon :icon="['fas', 'tree']" class="text-xs" />
          {{ t('arbre.assistant.voir_mon_arbre') }}
        </button>
        <button
          class="rounded-lg border border-af-bordure px-3 py-2.5 text-xs text-af-atone transition-colors hover:bg-af-fond"
          @click="confirmerReset = true"
        >
          {{ t('arbre.assistant.recommencer') }}
        </button>
      </div>
      </div>
      </Transition>
    </footer>
  </aside>
</template>

<style scoped>
/* Apparition des bulles de message (fade + glissement) */
.msg-enter-from {
  opacity: 0;
  transform: translateY(10px) scale(0.97);
}
.msg-enter-active {
  transition: opacity 0.35s ease, transform 0.4s cubic-bezier(0.22, 1, 0.36, 1);
}
.msg-leave-active {
  transition: opacity 0.2s ease;
}
.msg-leave-to {
  opacity: 0;
}
.msg-move {
  transition: transform 0.35s cubic-bezier(0.22, 1, 0.36, 1);
}

/* Swap animé de la zone d'interaction (à chaque nouvelle question) */
.prompt-enter-from {
  opacity: 0;
  transform: translateY(8px);
}
.prompt-enter-active {
  transition: opacity 0.28s ease, transform 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}
.prompt-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
.prompt-leave-active {
  transition: opacity 0.15s ease, transform 0.15s ease;
}

@media (prefers-reduced-motion: reduce) {
  .msg-enter-active,
  .msg-leave-active,
  .msg-move,
  .prompt-enter-active,
  .prompt-leave-active {
    transition: none;
  }
}
</style>
