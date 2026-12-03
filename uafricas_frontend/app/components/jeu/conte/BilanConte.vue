<script setup lang="ts">
/**
 * La fin d'une lecture (FR-017 à FR-020) : étoiles, gain, suites devinées,
 * puis ce qui reste du conte — la morale, le proverbe qui porte la même
 * leçon, la formule de clôture du conteur, les variantes et les crédits.
 */
import type { BilanConteAPI } from '~/composables/useContes'

const props = defineProps<{ bilan: BilanConteAPI }>()
defineEmits<{ veillee: [], relire: [] }>()

const phrase = computed(() => {
  if (props.bilan.etoiles === 3) return 'Tu as tout retenu : la veillée peut compter sur toi.'
  if (props.bilan.etoiles >= 1) return 'Beau conte ! Relis-le pour trouver ce qui t\'a échappé.'
  return 'Ce conte a encore des choses à te dire. On le relit ?'
})
</script>

<template>
  <section class="mx-auto flex w-full max-w-3xl flex-col gap-6 py-4" aria-labelledby="bilan-titre">
    <div class="flex flex-col items-center gap-3 text-center">
      <JeuLudiqueGriot humeur="fin" :phrase="phrase" :taille="80" />
      <h1 id="bilan-titre" class="text-[28px]/[1.15] text-af-encre">{{ bilan.titre }}</h1>
      <p class="flex items-center gap-1 text-[28px] text-af-chocolat" :aria-label="`${bilan.etoiles} étoile${bilan.etoiles > 1 ? 's' : ''} sur 3`">
        <font-awesome-icon v-for="k in 3" :key="k" :icon="k <= bilan.etoiles ? 'fa-solid fa-star' : 'fa-regular fa-star'" />
      </p>
      <dl class="flex flex-wrap justify-center gap-x-6 gap-y-1 text-[14px] text-af-corps tabular-nums">
        <div><dt class="inline">Réponses et détails : </dt><dd class="inline font-semibold text-af-encre">{{ bilan.bonnes }} / {{ bilan.comptees }}</dd></div>
        <div v-if="bilan.paris_faits > 0"><dt class="inline">Suites devinées : </dt><dd class="inline font-semibold text-af-encre">{{ bilan.paris_justes }} / {{ bilan.paris_faits }}</dd></div>
        <div><dt class="inline">Gain : </dt><dd class="inline font-semibold text-af-encre">+{{ bilan.gain.total }}</dd></div>
      </dl>
      <p v-if="bilan.gain.total === 0 && !bilan.premiere_completion" class="text-[13px] text-af-atone">
        Rien de nouveau cette fois : seules les étoiles jamais obtenues rapportent.
      </p>
    </div>

    <div v-if="bilan.morale" class="rounded-lg border border-af-bordure bg-af-surface p-5">
      <p class="text-[12px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">La morale</p>
      <p class="mt-1 text-[18px]/[1.5] text-af-encre">{{ bilan.morale }}</p>
      <p v-if="bilan.proverbe" class="mt-3 text-[15px]/[1.5] text-af-corps">
        Le proverbe le dit aussi<template v-if="bilan.proverbe.peuple"> ({{ bilan.proverbe.peuple }})</template> :
        « {{ bilan.proverbe.contenu }} »
      </p>
    </div>

    <blockquote v-if="bilan.formule_cloture" class="border-l-2 border-af-chocolat pl-4 text-[16px]/[1.5] text-af-corps italic">
      <p v-if="bilan.formule_cloture_langue" lang="und">{{ bilan.formule_cloture_langue }}</p>
      <p>{{ bilan.formule_cloture }}</p>
    </blockquote>

    <JeuConteVariantesConte v-if="bilan.variantes.length" :pays="bilan.pays" :variantes="bilan.variantes" />

    <JeuConteCreditsConte :credits="bilan.credits" />

    <div class="flex flex-wrap justify-center gap-3">
      <AfricansBouton vers="/activites/contes" icone="fa-solid fa-book-open">Revenir aux contes</AfricansBouton>
      <AfricansBouton variante="secondaire" icone="fa-solid fa-fire" @click="$emit('veillee')">Réécouter en veillée</AfricansBouton>
    </div>
  </section>
</template>
