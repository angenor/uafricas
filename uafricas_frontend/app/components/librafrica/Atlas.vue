<script setup lang="ts">
/** L'atlas : une carte, à côté la liste des pays qui ont des titres, puis le pays choisi. */
import type { CarteLibrafrica, ComptesLibrafrica } from '~/composables/useLibrafrica'

const props = withDefaults(defineProps<{ comptes: ComptesLibrafrica, choix?: string, titres?: CarteLibrafrica[], total?: number }>(), { choix: '', titres: () => [], total: 0 })
const emit = defineEmits<{ pays: [code: string] }>()
const { t } = useI18n()
const { classement, nomPays, nommer, lienPays } = useLibrafrica()

const zoneDe = (code: string) => (code.toLowerCase() in AMERIQUES_LIBRAFRICA ? 'am' : code.toLowerCase() in AFRIQUE_LIBRAFRICA ? 'af' : 'eu')
const zone = ref<'af' | 'am'>(props.choix && zoneDe(props.choix) === 'am' ? 'am' : 'af')
watch(() => props.choix, (c) => { if (c && zoneDe(c) !== 'eu') zone.value = zoneDe(c) as 'af' | 'am' })
const europe = computed(() => !!props.choix && zoneDe(props.choix) === 'eu')

const liste = computed(() => Object.entries(props.comptes.pays)
  .filter(([c]) => zoneDe(c) === zone.value)
  .map(([code, n]) => ({ code, n, nom: nomPays(code) }))
  .sort((a, b) => b.n - a.n || a.nom.localeCompare(b.nom)))
const familles = computed(() => (classement.value?.familles ?? [])
  .filter(f => props.comptes.familles[f.cle])
  .map(f => ({ cle: f.cle, nom: nommer('familles', f.cle), n: props.comptes.familles[f.cle]!, fond: classement.value?.types.find(x => x.famille === f.cle)?.fond })))
const voyages = computed(() => (props.choix ? props.titres : [])
  .flatMap(c => (c.garde_a && c.garde_a !== 'Abidjan' ? [{ cle: c.ref, de: c.garde_a, pays: props.choix }] : [])))

// Le foyer suit : du pays touché vers « Tous les pays », et retour.
const tous = ref<HTMLButtonElement>()
let touche = false
function choisir(code: string) { touche = true; emit('pays', code) }
const titreListe = ref<HTMLElement>()
watch(() => props.choix, (c) => { if (touche) (c ? tous.value : titreListe.value)?.focus({ preventScroll: true }); touche = false }, { flush: 'post' })
</script>

<template>
  <div class="grid overflow-hidden rounded-lg bg-af-chocolat-fonce text-af-surface lg:min-h-[540px] lg:grid-cols-[270px_minmax(0,1fr)]">
    <div class="order-2 flex flex-col items-start px-[22px] pt-5 pb-6 lg:order-1 lg:pt-7 lg:pe-0 lg:ps-7">
      <template v-if="choix">
        <button ref="tous" type="button" class="mb-3 inline-flex min-h-11 items-center gap-2 font-semibold hover:underline" @click="choisir('')"><LibrafricaIcone nom="retour" class="size-5 rtl:-scale-x-100" />{{ t('librafrica.pays.tous') }}</button>
        <h2 class="mb-2 text-[29px] leading-tight !text-af-surface">{{ nomPays(choix) }}</h2>
        <p class="mb-[18px] text-[19px]">{{ t('librafrica.titres', { n: total }, total) }}</p>
        <ul v-if="familles.length" class="mb-[22px] w-full">
          <li v-for="f in familles" :key="f.cle" class="grid grid-cols-[20px_1fr_auto] items-center gap-3 border-t border-af-surface/25 py-[9px]"><i class="h-6 w-[18px] rounded-sm border-2 border-af-surface" :style="{ background: f.fond }" />{{ f.nom }}<b class="font-(family-name:--font-af-titre) text-[20px] font-normal text-af-or">{{ f.n }}</b></li>
        </ul>
        <NuxtLink :to="lienPays(choix)" class="inline-flex min-h-[46px] items-center rounded bg-af-or px-[18px] font-semibold text-af-encre hover:bg-af-sable">{{ t('librafrica.carte.decouvrir') }}</NuxtLink>
      </template>
      <template v-else>
        <div class="mb-6 grid w-full grid-cols-2 gap-1.5 lg:grid-cols-1" role="group" :aria-label="t('librafrica.carte.quelle')">
          <button v-for="z in (['af', 'am'] as const)" :key="z" type="button" class="flex min-h-11 items-center justify-between gap-3 rounded-lg bg-af-chocolat px-4 py-2 text-start font-(family-name:--font-af-titre) text-[18px] leading-tight hover:bg-af-chocolat/70 aria-pressed:bg-af-or aria-pressed:text-af-encre" :aria-pressed="zone === z" @click="zone = z">{{ t(`librafrica.carte.zone_${z}`) }}<b v-if="comptes.zones[z]" class="font-sans text-base font-semibold">{{ comptes.zones[z] }}</b></button>
        </div>
        <h2 ref="titreListe" tabindex="-1" class="mb-3 text-[29px] focus:outline-none leading-tight !text-af-surface">{{ t('librafrica.carte.touchez') }}</h2>
        <div v-if="liste.length" class="grid w-full">
          <button v-for="p in liste" :key="p.code" type="button" class="grid min-h-11 grid-cols-[32px_1fr_auto] items-center gap-3 rounded py-1 ps-2 pe-3 text-start font-semibold hover:bg-af-chocolat" @click="choisir(p.code)"><LibrafricaSilhouette :code="p.code" class="size-[30px]" />{{ p.nom }}<b class="font-(family-name:--font-af-titre) text-[20px] font-normal text-af-or">{{ p.n }}</b></button>
        </div>
        <p v-else>{{ t('librafrica.vide.rien_ici') }}</p>
      </template>
    </div>
    <div class="order-1 grid items-center lg:order-2">
      <LibrafricaSilhouette v-if="europe" :code="choix" class="mx-auto my-8 size-[260px] max-w-full text-af-or" />
      <LibrafricaCarte v-else :zone="zone" :cadre="choix ? '336 284 312 326' : '386 350 270 258'" :nombres="comptes.pays" :choix="choix" :voyages="voyages" bulles @pays="choisir" />
    </div>
  </div>
</template>
