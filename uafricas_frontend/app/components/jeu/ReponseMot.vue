<template>
  <div class="flex flex-col gap-4">
    <!-- Les cases du mot. Avant la correction : toucher une case remplie rend sa
         lettre à la réserve (sauf une lettre révélée par indice, verrouillée).
         Après : chaque case dit si sa lettre était la bonne. -->
    <ol
      class="flex flex-wrap justify-center gap-1.5 sm:gap-2"
      role="list"
      :aria-label="`Le mot, ${cases.length} lettres`"
    >
      <li v-for="(cle, i) in cases" :key="i">
        <button
          type="button"
          class="grid h-11 w-9 place-items-center border-b-2 font-af-titre text-[22px] leading-none uppercase transition-colors duration-150 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat sm:h-12 sm:w-10 sm:text-[24px]"
          :class="classesCase(i)"
          :disabled="verrouillee || cle == null || verrouillees.has(i)"
          :aria-label="libelleCase(i)"
          @click="retirer(i)"
        >
          {{ cle != null ? lettre(cle) : '' }}
        </button>
      </li>
    </ol>

    <!-- Après une réponse fausse ou absente : le mot, en clair. -->
    <p v-if="corrige && !juste" class="text-center text-[15px] text-af-corps">
      Le mot : <span class="font-af-titre text-[20px] text-af-encre">{{ solution?.mot }}</span>
    </p>

    <!-- La réserve, dans l'ordre servi (le même pour tous les joueurs). -->
    <ul
      v-if="!corrige"
      class="mx-auto grid w-full max-w-md grid-cols-6 gap-1.5 sm:gap-2"
      role="list"
      aria-label="Réserve de lettres"
    >
      <li v-for="t in reserve" :key="t.cle">
        <button
          type="button"
          class="grid h-11 w-full place-items-center rounded-sm border font-af-titre text-[20px] leading-none transition-colors duration-150 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          :class="disponible(t.cle)
            ? 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'
            : 'border-dashed border-af-bordure bg-transparent'"
          :disabled="verrouillee || !disponible(t.cle)"
          :aria-label="disponible(t.cle) ? `Lettre ${t.texte}` : 'Lettre déjà placée'"
          @click="placer(t.cle)"
        >
          {{ disponible(t.cle) ? t.texte : '' }}
        </button>
      </li>
    </ul>

    <!-- Indices : jamais en duel, un coût affiché avant l'achat. -->
    <div
      v-if="!corrige && indices?.disponibles"
      class="flex flex-wrap items-center justify-center gap-2 text-[14px]"
    >
      <button
        type="button"
        class="inline-flex items-center gap-2 rounded border border-af-encre px-3 py-1.5 text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5 disabled:border-af-bordure disabled:text-af-atone-2"
        :disabled="verrouillee || achat != null || lettresRestantes <= 0"
        @click="demander('lettre')"
      >
        <font-awesome-icon icon="fa-solid fa-lightbulb" />
        Une lettre
        <span class="tabular-nums text-af-atone">−{{ indices.cout_lettre_pct }} %</span>
      </button>
      <button
        type="button"
        class="inline-flex items-center gap-2 rounded border border-af-encre px-3 py-1.5 text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5 disabled:border-af-bordure disabled:text-af-atone-2"
        :disabled="verrouillee || achat != null || indices.intrus.length > 0"
        @click="demander('intrus')"
      >
        <font-awesome-icon icon="fa-solid fa-eraser" />
        Retirer les intrus
        <span class="tabular-nums text-af-atone">−{{ indices.cout_intrus_pct }} %</span>
      </button>
      <span v-if="indices.cout_pct > 0" class="w-full text-center text-[13px] text-af-atone tabular-nums">
        Indices pris : −{{ indices.cout_pct }} %<template v-if="indices.score_possible != null">,
          cette épreuve rapporte encore {{ indices.score_possible }} point{{ indices.score_possible > 1 ? 's' : '' }}</template>
      </span>
    </div>

    <p class="sr-only" aria-live="polite">{{ annonce }}</p>

    <button
      v-if="!sansBouton && !corrige"
      type="button"
      class="mx-auto rounded bg-af-chocolat px-6 py-2.5 font-semibold text-af-surface disabled:opacity-50"
      :disabled="verrouillee || !pret"
      @click="valider"
    >
      Valider
    </button>
  </div>
</template>

<script setup lang="ts">
import type { EtatIndicesAPI, PropositionServieAPI, ReponseJoueur, SolutionAPI } from '~/composables/useJeu'

/**
 * Épreuve « Quatre regards, un mot » (feature 026) : composer le mot avec les
 * lettres de la réserve. La réponse envoyée est une suite de CLÉS de la
 * réserve, jamais un texte : le serveur recompose le mot et le juge.
 *
 * Clavier : une lettre la place (première tuile libre portant cette lettre),
 * Retour arrière rend la dernière ; Entrée est portée par la page.
 */
const props = defineProps<{
  /** La réserve : une lettre par élément, dans l'ordre servi. */
  reserve: PropositionServieAPI[]
  nbLettres: number
  indices?: EtatIndicesAPI | null
  verrouillee?: boolean
  sansBouton?: boolean
  solution?: SolutionAPI | null
  jouee?: ReponseJoueur | null
}>()

const emit = defineEmits<{
  repondre: [reponse: ReponseJoueur]
  indice: [nature: 'lettre' | 'intrus']
}>()

const vide = (): (number | null)[] => Array.from({ length: props.nbLettres }, () => null)
const places = ref<(number | null)[]>(vide())
const annonce = ref('')
const achat = ref<'lettre' | 'intrus' | null>(null)

const lettre = (cle: number) => props.reserve.find(t => t.cle === cle)?.texte ?? ''
const normaliser = (m: string) => m.normalize('NFD').toUpperCase().replace(/[^A-Z]/g, '')

const corrige = computed(() => props.solution?.mot != null)
const attendu = computed(() => normaliser(props.solution?.mot ?? ''))
const cases = computed(() => (corrige.value ? (props.jouee?.lettres ?? vide()) : places.value))
const juste = computed(() => corrige.value && cases.value.map(c => (c != null ? lettre(c) : '')).join('') === attendu.value)

// Indices : cases verrouillées et intrus retirés.
const verrouillees = computed(() => new Set((props.indices?.lettres ?? []).map(l => l.position - 1)))
const intrus = computed(() => new Set(props.indices?.intrus ?? []))
const lettresRestantes = computed(() =>
  Math.min(2, props.nbLettres - 1) - (props.indices?.lettres.length ?? 0))

const utilisees = computed(() => new Set(places.value.filter((c): c is number => c != null)))
const disponible = (cle: number) => !utilisees.value.has(cle) && !intrus.value.has(cle)

// Nouvelle épreuve : on repart de cases vides.
watch(() => props.reserve.map(t => t.cle).join(','), () => { places.value = vide() })

// Un indice arrive : la lettre révélée prend sa case (et quitte celle où le
// joueur l'avait peut-être mise) ; un intrus placé retourne à la réserve.
watch(() => props.indices, (etat) => {
  achat.value = null
  if (!etat) return
  const p = [...places.value]
  for (const { position, cle } of etat.lettres) {
    const ailleurs = p.indexOf(cle)
    if (ailleurs >= 0) p[ailleurs] = null
    p[position - 1] = cle
  }
  for (let i = 0; i < p.length; i++) {
    if (p[i] != null && etat.intrus.includes(p[i]!)) p[i] = null
  }
  places.value = p
}, { deep: true, immediate: true })

const placer = (cle: number) => {
  if (props.verrouillee || !disponible(cle)) return
  const i = places.value.findIndex((c, k) => c == null && !verrouillees.value.has(k))
  if (i < 0) return
  const p = [...places.value]
  p[i] = cle
  places.value = p
  annonce.value = `${lettre(cle)} en case ${i + 1}`
}

const retirer = (i: number) => {
  if (props.verrouillee || verrouillees.value.has(i) || places.value[i] == null) return
  const p = [...places.value]
  annonce.value = `${lettre(p[i]!)} retirée de la case ${i + 1}`
  p[i] = null
  places.value = p
}

const demander = (nature: 'lettre' | 'intrus') => {
  if (props.verrouillee || achat.value) return
  achat.value = nature
  emit('indice', nature)
}

const pret = computed(() => places.value.length > 0 && places.value.every(c => c != null))

const valider = () => {
  if (!props.verrouillee && pret.value) emit('repondre', { lettres: places.value as number[] })
}

defineExpose({ valider, pret })

const surTouche = (e: KeyboardEvent) => {
  if (props.verrouillee || corrige.value || e.metaKey || e.ctrlKey || e.altKey) return
  const cible = e.target
  if (cible instanceof Element && cible.closest('input, textarea, select, [contenteditable="true"], [role="dialog"]')) return
  if (e.key === 'Backspace') {
    const i = places.value.findLastIndex((c, k) => c != null && !verrouillees.value.has(k))
    if (i >= 0) {
      e.preventDefault()
      retirer(i)
    }
    return
  }
  if (e.key.length !== 1) return
  const l = normaliser(e.key)
  const tuile = props.reserve.find(t => t.texte === l && disponible(t.cle))
  if (tuile) {
    e.preventDefault()
    placer(tuile.cle)
  }
}
onMounted(() => window.addEventListener('keydown', surTouche))
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))

const classesCase = (i: number) => {
  const cle = cases.value[i]
  if (corrige.value) {
    const bonne = cle != null && lettre(cle) === attendu.value[i]
    return bonne ? 'border-af-vert text-af-vert' : 'border-af-faux text-af-faux'
  }
  if (verrouillees.value.has(i)) return 'border-af-chocolat bg-af-chocolat/10 text-af-chocolat'
  return cle != null ? 'border-af-encre text-af-encre' : 'border-af-atone-2 text-af-encre'
}

const libelleCase = (i: number) => {
  const cle = cases.value[i]
  if (cle == null) return `Case ${i + 1}, vide`
  if (verrouillees.value.has(i)) return `Case ${i + 1} : ${lettre(cle)}, donnée par un indice`
  return `Case ${i + 1} : ${lettre(cle)}, toucher pour la retirer`
}
</script>
