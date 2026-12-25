<script setup lang="ts">
/** Le bilan d'une partie : le score, le niveau, puis rejouer ou défier. */
import type { FinPartie } from '~/composables/useAfrofactcheck'

const props = defineProps<{ fin: FinPartie, notes: (boolean | null | undefined)[], connecte: boolean }>()
defineEmits<{ rejouer: [], garder: [] }>()
const { t } = useI18n()
const { aller } = useEcranFactcheck()
const url = useRuntimeConfig().public.siteUrl as string || 'https://www.africans-world.org'
const titre = computed(() => t(`factcheck.bilan.${props.fin.victoire ? 'victoire' : props.fin.niveau === 'connaisseur' ? 'presque' : 'essaye'}`))
const phrase = computed(() => props.fin.victoire
  ? t('factcheck.niveaux.griot.texte')
  : t('factcheck.bilan.encore', { n: props.fin.manque, seuil: props.fin.seuil }, props.fin.manque))
</script>

<template>
  <FactcheckFete :gagne="fin.victoire">
    <div class="trophee relative mx-auto mt-16 flex w-full max-w-[680px] flex-col items-center gap-3 rounded-lg border-[6px] border-af-chocolat bg-af-surface px-5 pt-24 pb-8 text-center" aria-live="polite">
      <span class="couronne absolute -top-[70px] grid size-[136px] place-items-center rounded-full bg-af-surface md:-top-[82px] md:size-40">
        <FilAnimal :nom="fin.victoire ? 'fierte' : 'bravo'" :taille="108" />
      </span>
      <h2 class="text-[42px]/[1.05] text-af-chocolat md:text-[72px]/[1.02]">{{ titre }}</h2>
      <p class="font-(family-name:--font-af-titre) text-[30px]/[1.1] md:text-[38px]/[1.1]">{{ $t('factcheck.bilan.score', { n: fin.bonnes, total: fin.comptees }) }}</p>
      <FactcheckGrains :notes="notes" />
      <p class="rounded-lg bg-af-sable-fonce px-4 py-1 text-[18px]">{{ $t('factcheck.bilan.votre_niveau') }} <strong>{{ $t(`factcheck.niveaux.${fin.niveau}.nom`) }}</strong></p>
      <p class="max-w-[46ch] text-[18px]/[1.45]">{{ phrase }}</p>
      <p v-if="notes.includes(null)" class="text-[15px] text-af-atone">{{ $t('factcheck.bilan.nuances') }}</p>
      <div class="mt-2 flex w-full flex-wrap justify-center gap-2.5">
        <FactcheckBouton ton="plein" class="max-sm:w-full" @click="$emit('rejouer')">{{ $t(fin.victoire ? 'factcheck.bilan.rejouer' : 'factcheck.bilan.revanche') }}</FactcheckBouton>
        <FactcheckBouton class="max-sm:w-full" @click="aller({ vue: 'duel', jeu: null, pays: null, theme: null, portee: null })">{{ $t('factcheck.bilan.defier') }}</FactcheckBouton>
        <FactcheckPartager class="max-sm:w-full" :libelle="$t('factcheck.bilan.partager')" :texte="$t('factcheck.bilan.message', { n: fin.bonnes, total: fin.comptees })" :url="`${url}${URL_FACTCHECK}`" />
      </div>
      <p v-if="!connecte" class="text-[16px]"><button type="button" class="min-h-11 font-bold text-af-chocolat underline" @click="$emit('garder')">{{ $t('factcheck.bilan.garder') }}</button></p>
    </div>
  </FactcheckFete>
</template>

<style scoped>
.couronne { box-shadow: 0 0 0 7px var(--color-af-vert), 0 0 0 13px var(--color-af-or), 0 0 0 18px var(--color-af-chocolat); }
@media (prefers-reduced-motion: no-preference) { .trophee { animation: surgit .5s ease-out; } }
@keyframes surgit { from { transform: translateY(24px); opacity: 0; } }
</style>
