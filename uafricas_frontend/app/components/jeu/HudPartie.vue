<template>
  <!--
    Barre de jeu, en haut de l'écran de partie. Elle porte les repères qui
    restent visibles d'une épreuve à l'autre : quitter, où l'on en est, la
    série en cours, le score, le son. Rien ne s'y déplace : seul son contenu
    change.
  -->
  <header class="sticky top-0 z-30 border-b border-af-bordure bg-af-fond/95 backdrop-blur">
    <div class="mx-auto flex w-full max-w-3xl items-center gap-3 px-4 py-3 sm:gap-4">
      <button
        type="button"
        class="grid size-10 shrink-0 place-items-center rounded-full text-[20px] text-af-atone transition hover:bg-af-bordure/60 hover:text-af-encre"
        aria-label="Quitter la partie"
        @click="$emit('quitter')"
      >
        <font-awesome-icon icon="fa-solid fa-xmark" />
      </button>

      <!-- Une case par épreuve : verte, rouge, grise (sans réponse ou passée),
           chocolat pour l'épreuve en cours. -->
      <ol
        class="flex min-w-0 flex-1 gap-1"
        :aria-label="`Épreuve ${rang} sur ${sur}`"
      >
        <li
          v-for="n in sur"
          :key="n"
          class="h-2.5 flex-1 rounded-full transition-colors duration-300"
          :class="classeCase(n)"
        />
      </ol>

      <span
        class="flex shrink-0 items-center gap-1 text-[14px] font-bold tabular-nums"
        :class="serie >= 2 ? 'text-af-chocolat' : 'text-af-atone-2'"
        :title="`Série : ${serie} bonne${serie > 1 ? 's' : ''} réponse${serie > 1 ? 's' : ''} d'affilée`"
      >
        <font-awesome-icon icon="fa-solid fa-fire" />
        {{ serie }}
      </span>

      <span
        v-if="avecScore"
        class="hidden shrink-0 items-center gap-1 rounded-full bg-af-surface px-3 py-1 text-[14px] font-bold tabular-nums text-af-encre ring-1 ring-af-bordure sm:flex"
        title="Score de la partie"
      >
        <font-awesome-icon icon="fa-solid fa-star" class="text-af-orange" />
        {{ score }}
      </span>

      <button
        type="button"
        class="grid size-10 shrink-0 place-items-center rounded-full text-af-atone transition hover:bg-af-bordure/60 hover:text-af-encre"
        :aria-label="sonActif ? 'Couper le son' : 'Activer le son'"
        :aria-pressed="!sonActif"
        @click="$emit('basculer-son')"
      >
        <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
      </button>
    </div>
  </header>
</template>

<script setup lang="ts">
import type { IssueReponse } from '~/composables/useJeu'

const props = defineProps<{
  rang: number
  sur: number
  /** Issue de chaque épreuve déjà jouée, indexée par rang. */
  issues: Record<number, IssueReponse>
  serie: number
  score: number
  /** Faux à l'entraînement : il ne rapporte rien. */
  avecScore: boolean
  sonActif: boolean
}>()

defineEmits<{ 'quitter': [], 'basculer-son': [] }>()

const classeCase = (n: number) => {
  const issue = props.issues[n]
  if (issue === 'bonne') return 'bg-af-vert'
  if (issue === 'mauvaise') return 'bg-af-live'
  if (issue) return 'bg-af-atone-2'
  // Épreuve jouée avant un rechargement : son issue n'est pas connue ici.
  if (n < props.rang) return 'bg-af-atone-2'
  if (n === props.rang) return 'bg-af-chocolat'
  return 'bg-af-bordure'
}
</script>
