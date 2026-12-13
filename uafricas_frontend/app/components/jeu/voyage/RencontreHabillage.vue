<template>
  <!--
    Une rencontre du Tour d'Afrique en voyage (feature 025, US2) : l'habitant
    du rang de l'épreuve (1, 2, 3, 1, 2) pose la question dans sa bulle ; le
    fond est la photo du pays, FLOUTÉE et éclaircie pour que rien ne s'y lise
    (research R1). Une bonne réponse fait tendre un souvenir EMBALLÉ : son
    contenu n'est connu qu'au bilan de fin d'étape.

    L'épreuve elle-même (`CarteEpreuve`) se glisse dans le slot : moteur,
    horloge et correction restent ceux de toutes les parties.
  -->
  <!-- `relative z-10 isolate` : le fond fixe à -z-10 passe sous la question
       mais au-dessus du fond du gabarit. -->
  <div class="relative isolate z-10 flex flex-col gap-4">
    <!-- Fond : la photo du pays, illisible derrière la question. -->
    <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden" aria-hidden="true">
      <img
        v-if="fond"
        :src="fond"
        alt=""
        class="size-full object-cover"
        @error="masquer"
      >
      <div class="absolute inset-0 bg-af-fond/90" />
    </div>

    <div v-if="habitant" class="flex items-end gap-3">
      <span class="relative shrink-0">
        <img
          :key="habitant.rang"
          :src="habitant.illustration_url"
          :alt="habitant.alternative"
          class="size-20 rounded-full bg-af-surface object-contain p-1 shadow-md ring-2 ring-af-orange/40 motion-safe:animate-[griot-entree_0.35s_ease-out] sm:size-24"
        >
        <!-- Le souvenir emballé, tendu après une bonne réponse. -->
        <Transition
          enter-active-class="transition duration-500 ease-out motion-reduce:transition-none"
          enter-from-class="translate-y-3 scale-50 opacity-0"
        >
          <span
            v-if="cadeau"
            class="absolute -top-2 -right-3 grid size-11 place-items-center rounded-lg bg-af-or text-[20px] text-af-encre shadow-sm ring-2 ring-af-surface motion-safe:animate-[griot-entree_300ms_ease-out]"
            role="img"
            aria-label="Un souvenir emballé : il s'ouvrira à la fin de l'étape"
          ><font-awesome-icon icon="fa-solid fa-gift" /></span>
        </Transition>
      </span>
      <div class="relative mb-2 min-w-0 flex-1 rounded-lg rounded-bl-sm bg-af-surface px-4 py-3 shadow-md">
        <p class="text-[12px] font-bold tracking-[0.06em] text-af-chocolat uppercase">{{ habitant.nom }}</p>
        <p class="text-[18px]/[1.3] font-bold text-balance text-af-encre sm:text-[21px]/[1.3]">{{ enonce }}</p>
      </div>
    </div>

    <slot />
  </div>
</template>

<script setup lang="ts">
import type { DecorArriveeAPI } from '~/composables/useTourAfrique'

const props = defineProps<{
  decor: DecorArriveeAPI
  /** Rang de l'épreuve dans l'étape (1 à 5). */
  rang: number
  enonce: string
  /** Bonne réponse corrigée : l'habitant tend un souvenir emballé. */
  juste?: boolean
}>()

/** Les habitants se relaient : 1, 2, 3, 1, 2 (data-model). */
const habitant = computed(() => {
  const rangHabitant = ((Math.max(props.rang, 1) - 1) % 3) + 1
  return props.decor.habitants.find(h => h.rang === rangHabitant) ?? props.decor.habitants[0] ?? null
})
const fond = computed(() => props.decor.photo?.url ?? props.decor.drapeau_url)
const cadeau = computed(() => !!props.juste && props.decor.souvenirs_a_gagner > 0)
const masquer = (e: Event) => { (e.target as HTMLImageElement).style.visibility = 'hidden' }
</script>
