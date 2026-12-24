<script setup lang="ts">
/** « Les perles » : la photo dans la silhouette de l'Afrique, dix perles autour. */
import type { Choix, Sujet, Verite } from '~/composables/useAfrofactcheck'

const props = defineProps<{ sujets: Sujet[], rang: number, notes: (boolean | null | undefined)[], verite: Verite | null, bloque: boolean, dernier: boolean }>()
defineEmits<{ choisir: [choix: Choix], perle: [rang: number], suivant: [], preuve: [] }>()
const { image, credit } = useEcranFactcheck()
const sujet = computed(() => props.sujets[props.rang]!)
const img = computed(() => image(sujet.value, props.verite))
const jouees = computed(() => props.notes.filter(n => n !== undefined).length)
const place = (i: number) => {
  const a = (i * 360 / props.sujets.length - 60) * Math.PI / 180
  return { left: `${(50 + 41.5 * Math.cos(a)).toFixed(2)}%`, top: `${(50 + 41.5 * Math.sin(a)).toFixed(2)}%` }
}
</script>

<template>
  <section class="bg-af-sable-fonce" :aria-label="$t('factcheck.jeux.perles.nom')">
    <div class="mx-auto grid w-full max-w-[1240px] items-center gap-8 px-4 py-8 md:min-h-[720px] lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] lg:gap-14">
      <div class="max-lg:order-2">
        <p class="text-[17px] font-bold text-af-chocolat">{{ $t('factcheck.jeu.perles_jouees', { n: jouees, total: sujets.length }, jouees) }}</p>
        <h2 class="mt-2 text-[28px]/[1.18] text-balance md:text-[42px]/[1.15]"><bdi>{{ sujet.phrase }}</bdi></h2>
        <template v-if="!verite">
          <p class="mt-5 mb-3 text-[18px] font-bold text-af-chocolat"><font-awesome-icon icon="fa-solid fa-arrow-down" class="me-2" />{{ $t('factcheck.jeu.touchez') }}</p>
          <FactcheckVraiFaux :bloque="bloque" @choisir="c => $emit('choisir', c)" />
          <p class="mt-4 text-[16px]">{{ $t('factcheck.jeu.autre_perle') }}</p>
        </template>
        <div v-else class="mt-4" aria-live="polite">
          <FactcheckTampon :verdict="verite.verdict" />
          <p class="mt-3 text-[19px]/[1.45]"><strong><bdi>{{ verite.reponse }}</bdi></strong> <bdi>{{ verite.detail }}</bdi></p>
          <div class="mt-4 flex flex-wrap gap-2.5">
            <FactcheckBouton ton="plein" @click="$emit('suivant')">{{ $t(dernier ? 'factcheck.jeu.mon_score' : 'factcheck.jeu.perle_suivante') }}</FactcheckBouton>
            <FactcheckBouton @click="$emit('preuve')">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
          </div>
        </div>
        <p class="mt-4 text-[14px]/[1.35] text-af-corps">{{ credit(img) }}</p>
      </div>
      <div class="relative mx-auto aspect-square w-full max-w-[440px] lg:max-w-[650px]" role="group" :aria-label="$t('factcheck.jeu.choisir_perle')">
        <span class="absolute inset-[13%] rounded-full bg-af-or" aria-hidden="true" />
        <span class="absolute inset-[23%]"><img :src="img.src" :alt="img.alt" class="afrique size-full object-cover"></span>
        <button
          v-for="(s, i) in sujets" :key="s.id" type="button" :aria-label="$t('factcheck.jeu.perle', { n: i + 1, phrase: s.phrase })" :aria-pressed="i === rang"
          class="absolute aspect-square w-[15.5%] min-w-11 -translate-1/2 overflow-hidden rounded-full border-4 bg-af-chocolat transition-colors duration-150 hover:border-af-orange focus-visible:outline-3 focus-visible:outline-af-encre"
          :class="i === rang ? 'z-1 border-af-chocolat outline-3 outline-af-surface' : 'border-af-surface'" :style="place(i)" @click="$emit('perle', i)"
        >
          <img :src="image(s).src" alt="" class="size-full object-cover" :class="notes[i] !== undefined ? 'opacity-40' : ''">
          <font-awesome-icon v-if="notes[i] !== undefined" :icon="`fa-solid ${notes[i] === null ? 'fa-equals' : notes[i] ? 'fa-check' : 'fa-xmark'}`" class="absolute inset-0 m-auto text-[26px] text-af-surface" />
        </button>
        <p class="absolute bottom-0 left-1/2 max-w-[46%] -translate-x-1/2 rounded-lg bg-af-surface px-3 py-1 text-center text-[13px]/[1.3] font-bold lg:bottom-[19%] lg:text-[15px]">{{ img.lieu }}</p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.afrique { clip-path: polygon(2.3% 20.2%,0.8% 23.0%,0.6% 24.5%,1.1% 24.8%,1.3% 24.6%,2.1% 25.5%,2.1% 25.7%,2.0% 26.0%,1.8% 25.8%,1.5% 26.2%,2.1% 27.2%,2.3% 29.0%,1.4% 31.5%,0.0% 32.9%,0.6% 33.2%,1.3% 34.4%,1.0% 34.7%,1.1% 35.9%,2.2% 37.0%,2.2% 37.3%,2.6% 37.3%,1.8% 37.8%,2.5% 37.9%,3.0% 37.3%,5.7% 39.4%,6.2% 40.2%,6.2% 41.2%,6.8% 42.1%,6.6% 42.4%,8.5% 43.0%,12.1% 45.6%,14.3% 46.5%,17.0% 45.6%,19.7% 45.3%,22.6% 45.9%,27.9% 44.1%,30.7% 43.8%,32.4% 44.0%,33.3% 45.0%,33.7% 46.0%,34.5% 46.5%,36.0% 46.6%,36.2% 46.2%,37.8% 46.1%,39.3% 47.1%,39.8% 48.0%,39.5% 49.6%,38.9% 50.6%,39.3% 51.0%,38.9% 51.2%,38.9% 52.4%,38.1% 52.8%,39.4% 55.1%,42.5% 57.8%,43.0% 59.6%,43.7% 59.8%,43.3% 60.0%,44.8% 62.9%,44.3% 63.8%,45.5% 66.3%,45.3% 67.7%,43.6% 69.4%,42.5% 72.6%,42.6% 75.7%,46.4% 81.8%,46.5% 84.3%,47.2% 87.3%,47.7% 88.8%,49.7% 91.2%,51.8% 95.2%,52.0% 96.3%,51.3% 96.8%,52.1% 98.2%,52.1% 99.1%,52.4% 99.3%,52.7% 98.9%,52.7% 99.3%,53.4% 99.4%,53.4% 99.7%,54.6% 100.0%,55.3% 99.5%,57.1% 99.4%,58.2% 98.8%,61.1% 99.1%,62.6% 98.8%,63.0% 98.4%,64.1% 98.3%,66.0% 97.3%,69.0% 94.6%,71.0% 91.8%,72.5% 90.5%,73.2% 88.1%,73.3% 86.9%,72.9% 86.9%,73.1% 86.5%,76.2% 85.1%,76.9% 84.4%,77.1% 81.6%,75.9% 79.1%,76.0% 78.4%,78.3% 77.0%,79.5% 75.6%,83.2% 73.9%,84.6% 71.7%,89.9% 73.2%,89.1% 74.8%,89.7% 78.3%,88.4% 80.2%,88.1% 81.7%,89.2% 85.4%,91.0% 86.2%,93.3% 85.6%,94.0% 85.0%,97.1% 76.1%,97.3% 74.6%,97.5% 74.2%,97.8% 74.6%,98.1% 74.0%,97.8% 73.8%,97.6% 72.4%,98.2% 73.1%,98.7% 72.2%,98.0% 69.0%,97.4% 68.1%,96.6% 67.7%,95.9% 68.3%,96.0% 69.3%,95.2% 69.2%,95.4% 69.7%,94.7% 69.9%,94.4% 71.2%,92.5% 72.5%,89.9% 73.2%,84.6% 71.7%,84.3% 70.7%,84.1% 65.9%,81.1% 67.0%,80.2% 66.9%,82.3% 66.5%,84.1% 65.5%,83.1% 64.7%,82.4% 62.8%,82.4% 61.7%,82.8% 61.0%,81.7% 59.8%,82.3% 58.2%,82.9% 57.9%,83.9% 55.5%,85.9% 54.3%,88.6% 51.5%,92.3% 49.1%,95.1% 46.5%,99.2% 40.1%,99.3% 39.0%,100.0% 38.8%,99.7% 38.4%,99.8% 36.8%,98.9% 36.5%,96.9% 37.4%,94.1% 37.6%,92.8% 38.1%,91.8% 38.0%,89.8% 38.5%,87.8% 36.9%,88.5% 36.3%,88.0% 35.4%,85.2% 33.0%,83.7% 32.3%,83.3% 31.9%,84.2% 31.7%,83.6% 31.0%,83.2% 31.1%,83.3% 31.8%,82.9% 31.8%,81.5% 28.3%,79.9% 27.3%,79.6% 24.2%,79.0% 22.7%,77.3% 21.5%,77.1% 20.4%,77.5% 20.1%,76.6% 19.3%,74.8% 16.3%,74.3% 14.5%,73.3% 13.5%,73.0% 12.9%,73.0% 12.6%,73.8% 13.9%,75.2% 14.9%,76.2% 12.2%,75.1% 9.4%,72.6% 9.7%,71.6% 9.0%,70.4% 8.9%,67.6% 10.1%,64.3% 9.1%,62.1% 9.0%,61.5% 8.4%,59.2% 8.0%,59.0% 7.4%,56.8% 7.0%,54.5% 8.1%,54.2% 8.8%,54.4% 10.0%,53.8% 10.8%,53.0% 10.9%,51.4% 10.0%,48.4% 9.3%,47.6% 7.8%,44.8% 7.0%,43.4% 7.1%,42.0% 6.4%,41.4% 5.4%,40.6% 5.7%,40.3% 5.1%,41.8% 3.5%,40.9% 2.0%,41.8% 0.9%,41.5% 0.4%,40.7% 0.8%,40.4% 0.2%,39.7% 0.0%,36.9% 0.9%,34.8% 0.5%,33.2% 1.2%,32.4% 0.8%,31.0% 0.8%,27.3% 1.4%,22.7% 3.6%,21.5% 3.3%,21.2% 2.9%,20.6% 3.2%,18.9% 3.2%,17.8% 2.1%,16.9% 2.4%,15.5% 5.2%,13.2% 6.3%,12.0% 7.4%,11.2% 9.2%,11.4% 11.1%,10.7% 12.2%,8.8% 13.7%,6.7% 14.3%,5.7% 16.1%,4.4% 16.8%,3.7% 19.0%,2.3% 20.2%); }
</style>
