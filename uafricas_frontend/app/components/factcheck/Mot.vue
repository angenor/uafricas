<script setup lang="ts">
/** « Le mot qui ment » : la phrase en morceaux de papier, un seul est faux. */
import type { Sujet, Verite } from '~/composables/useAfrofactcheck'

const props = defineProps<{ sujet: Sujet, morceaux: string[], verite: Verite | null, rates: number[], rang: number, total: number, bloque: boolean, dernier: boolean }>()
defineEmits<{ toucher: [mot: number], suivant: [], preuve: [] }>()
const { image, credit } = useEcranFactcheck()
const img = computed(() => image(props.sujet, props.verite))
const PENCHES = [-1.4, 1, -0.6, 1.6, -1.1, 0.7]
const penche = (i: number) => ({ transform: `rotate(${PENCHES[i % PENCHES.length]}deg)` })
const longue = computed(() => props.morceaux.join(' ').length > 46)
</script>

<template>
  <section class="relative grid min-h-[620px] overflow-hidden bg-af-bordure md:min-h-[720px]" :aria-label="$t('factcheck.jeux.mot.nom')">
    <img :key="img.src" :src="img.src" :alt="img.alt" class="absolute inset-0 size-full object-cover">
    <div class="relative mx-auto flex w-full max-w-[1240px] flex-col justify-center gap-4 px-4 py-8">
      <div class="flex flex-wrap items-center gap-2">
        <h2 class="w-fit rounded-lg px-4 py-2 text-[21px]/[1.25] md:text-[30px]/[1.25]" :class="verite ? 'bg-af-vert text-af-surface' : 'bg-af-or'" aria-live="polite">
          {{ $t(verite ? 'factcheck.jeu.reparee' : rates.length ? 'factcheck.jeu.mot_vrai' : 'factcheck.jeu.un_mot_faux') }}
        </h2>
        <span class="rounded-lg bg-af-surface px-3 py-1 text-[15px] font-bold">{{ $t('factcheck.jeu.question', { n: rang + 1, total }) }}</span>
      </div>
      <div dir="auto" class="flex flex-wrap items-center gap-x-3 gap-y-2 md:gap-x-5">
        <template v-for="(m, i) in morceaux" :key="i">
          <button
            type="button" :disabled="bloque || !!verite || rates.includes(i)" class="papier font-(family-name:--font-af-titre) transition-colors duration-150 focus-visible:underline"
            :class="[longue ? 'text-[26px]/[1.1] md:text-[54px]/[1.1]' : 'text-[34px]/[1.1] md:text-[78px]/[1.1]', verite?.mot?.faux === i ? 'bg-af-surface text-af-tampon line-through decoration-4' : rates.includes(i) ? 'bg-af-bordure text-af-corps' : 'bg-af-surface text-af-encre enabled:hover:bg-af-sable-fonce']"
            :style="penche(i)" @click="$emit('toucher', i)"
          >{{ m }}</button>
          <span v-if="verite?.mot?.faux === i" class="papier bg-af-vert font-(family-name:--font-af-titre) text-af-surface" :class="longue ? 'text-[26px]/[1.1] md:text-[54px]/[1.1]' : 'text-[34px]/[1.1] md:text-[78px]/[1.1]'" :style="penche(i + 3)">{{ verite.mot.juste }}</span>
        </template>
      </div>
    </div>
    <FactcheckCarteReponse v-if="verite" :credit="credit(img)" :verite="{ ...verite, verdict: null }" @preuve="$emit('preuve')">
      <FactcheckBouton ton="plein" @click="$emit('suivant')">{{ $t(dernier ? 'factcheck.jeu.mon_score' : 'factcheck.jeu.phrase_suivante') }}</FactcheckBouton>
    </FactcheckCarteReponse>
    <p v-else class="relative mx-4 mb-4 w-fit self-end justify-self-end rounded-lg bg-af-surface px-3 py-1 text-[14px]/[1.35]">{{ credit(img) }}</p>
  </section>
</template>

<style scoped>
.papier { padding: .12em .28em .16em; clip-path: polygon(0 5%, 34% 0, 71% 4%, 100% 0, 99.2% 96%, 62% 100%, 28% 96%, .8% 100%); min-height: 44px; overflow-wrap: anywhere; }
</style>
