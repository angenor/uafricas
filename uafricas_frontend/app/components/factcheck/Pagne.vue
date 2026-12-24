<script setup lang="ts">
/** « Le pagne » : le tissu fermé pose la question, puis s'ouvre sur la réponse. */
import type { Choix, Sujet, Verite } from '~/composables/useAfrofactcheck'

const props = defineProps<{ sujet: Sujet, verite: Verite | null, juste?: boolean | null, rang: number, total: number, bloque: boolean, dernier: boolean }>()
defineEmits<{ choisir: [choix: Choix], suivant: [], preuve: [] }>()
const { image, credit } = useEcranFactcheck()
const avant = computed(() => image(props.sujet))
const apres = computed(() => props.verite ? image(props.sujet, props.verite) : null)
const tissu = computed(() => ({ backgroundImage: `url(${dessin(`pagne-kita-${props.rang % 3 + 1}`)})` }))
const animal = computed(() => props.juste === null ? 'emerveille' : props.juste ? 'bravo' : 'bizarre')
</script>

<template>
  <section class="relative grid min-h-[660px] overflow-hidden bg-af-bordure md:min-h-[720px]" :aria-label="$t('factcheck.jeux.pagne.nom')">
    <img v-if="apres" :src="apres.src" :alt="apres.alt" class="absolute inset-0 size-full object-cover">
    <span class="pan left-0" :class="{ ouvert: verite }" :style="tissu" aria-hidden="true"><i /></span>
    <span class="pan droit right-0" :class="{ ouvert: verite }" :style="tissu" aria-hidden="true"><i /></span>

    <div v-if="!verite" class="medaillon relative m-auto flex aspect-square w-[min(90vw,620px)] flex-col items-center overflow-hidden rounded-full bg-af-surface text-center">
      <div class="relative h-[32%] w-full shrink-0 overflow-hidden border-b-4 border-af-or md:h-[38%]">
        <img :src="avant.src" :alt="avant.alt" class="size-full object-cover">
        <span class="absolute bottom-1.5 left-1/2 -translate-x-1/2 rounded-lg bg-af-surface px-3 py-0.5 text-[14px] font-bold whitespace-nowrap md:text-[16px]">{{ $t('factcheck.jeu.question', { n: rang + 1, total }) }}</span>
      </div>
      <h2 class="mt-3 w-[84%] text-balance md:mt-5" :class="sujet.phrase.length > 90 ? 'text-[17px]/[1.2] md:text-[26px]/[1.2]' : 'text-[21px]/[1.2] md:text-[34px]/[1.15]'"><bdi>{{ sujet.phrase }}</bdi></h2>
      <p class="mt-2 text-[15px] font-bold text-af-chocolat md:mt-4 md:text-[19px]"><font-awesome-icon icon="fa-solid fa-arrow-down" class="me-2" />{{ $t('factcheck.jeu.touchez') }}</p>
      <FactcheckVraiFaux class="mt-2 max-w-[74%] md:mt-3" :bloque="bloque" @choisir="c => $emit('choisir', c)" />
    </div>
    <p v-if="!verite" class="relative mx-auto mb-3 w-fit max-w-[calc(100%-32px)] self-end rounded-lg bg-af-surface px-3 py-1 text-center text-[13px]/[1.35] text-af-atone">{{ credit(avant) }}. {{ $t('factcheck.jeu.motif') }}</p>

    <FactcheckCarteReponse v-else :credit="credit(apres!)" :verite="verite" :animal="animal" :annonce="$t(`factcheck.jeu.${juste === null ? 'nuance' : juste ? 'bien_vu' : 'eh_non'}`)" @preuve="$emit('preuve')">
      <FactcheckBouton ton="plein" @click="$emit('suivant')">{{ $t(dernier ? 'factcheck.jeu.mon_score' : 'factcheck.jeu.pagne_suivant') }}</FactcheckBouton>
    </FactcheckCarteReponse>
  </section>
</template>

<style scoped>
.pan { position: absolute; top: 0; bottom: 0; width: 50.2%; background-size: 360px; background-position: right top; transform-origin: left; transition: transform 1.1s cubic-bezier(.7, 0, .2, 1); }
.pan.droit { background-position: left top; transform-origin: right; }
.pan.ouvert { transform: scaleX(.24); }
/* Les plis du tissu, en aplats, visibles une fois le pagne tiré. */
.pan i { position: absolute; inset: 0; opacity: 0; transition: opacity 1s; background: repeating-linear-gradient(90deg, rgb(74 32 8 / .38) 0 34px, transparent 34px 90px); }
.pan.ouvert i { opacity: 1; }
.medaillon { margin-block: 44px; box-shadow: 0 0 0 8px var(--color-af-vert), 0 0 0 14px var(--color-af-or), 0 0 0 19px var(--color-af-chocolat); }
@media (min-width: 768px) { .medaillon { box-shadow: 0 0 0 14px var(--color-af-vert), 0 0 0 24px var(--color-af-or), 0 0 0 34px var(--color-af-chocolat); } }
@media (max-width: 767px) { .pan.ouvert { transform: scaleX(.12); } }
@media (prefers-reduced-motion: reduce) { .pan, .pan i { transition: none; } }
</style>
