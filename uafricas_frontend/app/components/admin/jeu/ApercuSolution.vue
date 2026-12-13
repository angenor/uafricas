<script setup lang="ts">
/**
 * La réponse attendue d'une épreuve, quel que soit son type (feature 014) :
 * de quoi trancher en revue sans ouvrir l'épreuve.
 */
import { LIBELLES_TYPE_REPONSE, type ElementOrdre, type PaireSaisie } from '~/composables/useAdminJeu'
import type { TypeReponse } from '~/composables/useJeu'

defineProps<{
  typeReponse: TypeReponse
  propositions: string[]
  bonneReponse: number | null
  paysNom?: string | null
  elements?: ElementOrdre[] | null
  paires?: PaireSaisie[] | null
  /** choix_multiples : les clés des bonnes propositions (migration 60). */
  solution?: number[] | null
  /** pays_multiples : pays à cocher, puis pays tolérés. */
  paysRequis?: string[] | null
  paysToleres?: string[] | null
}>()
</script>

<template>
  <div class="mt-2">
    <span v-if="typeReponse !== 'choix'" class="badge badge-outline badge-sm mb-2">{{ LIBELLES_TYPE_REPONSE[typeReponse] }}</span>

    <ul v-if="typeReponse === 'choix'" class="flex flex-wrap gap-2">
      <li
        v-for="(proposition, index) in propositions"
        :key="index"
        class="badge"
        :class="index + 1 === bonneReponse ? 'badge-success' : 'badge-ghost'"
      >
        {{ proposition }}
      </li>
    </ul>

    <ul v-else-if="typeReponse === 'choix_multiples'" class="flex flex-wrap gap-2">
      <li
        v-for="(proposition, index) in propositions"
        :key="index"
        class="badge"
        :class="solution?.includes(index + 1) ? 'badge-success' : 'badge-ghost'"
      >
        {{ proposition }}
      </li>
    </ul>

    <div v-else-if="typeReponse === 'pays_multiples'" class="flex flex-col gap-1 text-sm">
      <p>À cocher : <span v-for="p in paysRequis ?? []" :key="p" class="badge badge-success mr-1">{{ p }}</span></p>
      <p v-if="paysToleres?.length">
        Tolérés : <span v-for="p in paysToleres" :key="p" class="badge badge-ghost mr-1">{{ p }}</span>
      </p>
    </div>

    <p v-else-if="typeReponse === 'carte'" class="text-sm">
      Pays attendu : <span class="badge badge-success">{{ paysNom ?? '—' }}</span>
    </p>

    <ol v-else-if="typeReponse === 'ordre' && elements" class="list-inside list-decimal text-sm">
      <li v-for="(e, i) in elements" :key="i">
        {{ e.texte }}<span v-if="e.valeur" class="text-base-content/60"> — {{ e.valeur }}</span>
      </li>
    </ol>

    <ul v-else-if="typeReponse === 'paires' && paires" class="text-sm">
      <li v-for="(p, i) in paires" :key="i">{{ p.gauche }} <span class="text-base-content/50">→</span> {{ p.droite }}</li>
    </ul>
  </div>
</template>
