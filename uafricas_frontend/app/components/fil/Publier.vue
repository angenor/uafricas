<template>
  <!-- « Qu'avez-vous à partager ? » puis la rangée des gestes, comme dans la
       maquette : sur ordinateur, des tuiles qui défilent (flèche) suivies de
       « Plus », qui déplie toute la liste ; sur téléphone, quatre tuiles
       entières (Photo, Lieu, Vendre ou acheter, Plus). Une publication libre
       s'écrit ici ; les autres gestes ouvrent le formulaire de leur application. -->
  <section class="rounded-lg bg-af-surface px-3 pt-3 pb-3.5 md:px-[18px] md:pt-4">
    <div class="flex items-center gap-3">
      <label class="relative shrink-0 cursor-pointer rounded-full focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-af-indigo" :title="t('accueil.publier.photo')">
        <AfricansAvatar :nom="nom" :src="photo" :taille="52" />
        <span class="absolute -end-0.5 -bottom-0.5 grid size-[22px] place-items-center rounded-full border-2 border-af-surface bg-af-encre text-af-surface" aria-hidden="true">
          <svg viewBox="0 0 24 24" class="size-3 fill-none stroke-current" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8h3l1.5-2h7L17 8h3v11H4z" /><circle cx="12" cy="13" r="3.2" /></svg>
        </span>
        <span class="sr-only">{{ t('accueil.publier.photo') }} {{ t('accueil.publier.photo_detail') }}</span>
        <input type="file" accept="image/jpeg,image/png,image/webp,video/*" multiple class="sr-only" @change="choisir">
      </label>
      <button
        type="button"
        class="min-h-[54px] flex-1 rounded-lg bg-af-fond px-3.5 text-start text-[16px]/[1.4] text-af-atone transition-colors duration-150 hover:bg-af-sable md:px-[18px]"
        @click="emit('ecrire', [])"
      >
        {{ t('accueil.publier.case') }}
      </button>
    </div>

    <div
      role="group"
      :aria-label="t('accueil.publier.actions_label')"
      class="mt-2.5 grid grid-cols-4 gap-1.5 md:flex md:items-center md:gap-2"
      :class="tout && 'md:flex-wrap'"
    >
      <button
        v-if="debut === false && !tout"
        type="button"
        class="hidden size-[34px] shrink-0 place-items-center rounded-full bg-af-sable-fonce text-af-chocolat hover:bg-af-chocolat hover:text-af-surface md:grid"
        :aria-label="t('accueil.publier.precedents')"
        @click="defiler(-1)"
      >
        <svg viewBox="0 0 24 24" class="size-[18px] fill-none stroke-current" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
      </button>

      <div
        ref="bande"
        class="contents md:flex md:min-w-0 md:flex-1 md:gap-2 md:[scrollbar-width:none] md:[&::-webkit-scrollbar]:hidden"
        :class="tout ? 'md:basis-full md:flex-wrap' : 'md:snap-x md:snap-proximity md:overflow-x-auto'"
        @scroll.passive="mesurer"
      >
        <!-- Photo ou vidéo : la seule tuile pleine. -->
        <label :class="[TUILE, 'cursor-pointer border-af-chocolat bg-af-chocolat text-af-surface hover:border-af-chocolat-fonce hover:bg-af-chocolat-fonce focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-af-indigo']">
          <span :class="[ROND, 'bg-af-surface/20']" aria-hidden="true">
            <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8h3l1.5-2h7L17 8h3v11H4z" /><circle cx="12" cy="13" r="3.2" /></svg>
          </span>
          <b class="font-semibold">{{ t('accueil.publier.photo') }}<span class="ms-1 hidden text-[12px] font-normal text-af-sable md:inline">{{ t('accueil.publier.photo_detail') }}</span></b>
          <input type="file" accept="image/jpeg,image/png,image/webp,video/*" multiple class="sr-only" @change="choisir">
        </label>

        <component
          :is="g.formulaire || g.evenement ? 'button' : NuxtLink"
          v-for="(g, i) in GESTES"
          :key="g.cle"
          v-bind="g.formulaire || g.evenement ? { type: 'button' } : { to: g.vers }"
          :class="[TUILE, 'border-af-bordure bg-af-surface text-af-encre hover:border-af-encre', !tout && i >= 2 ? 'hidden md:inline-flex' : '']"
          @click="g.formulaire ? ouvrirSiConnecte(g.formulaire) : g.evenement && emit(g.evenement)"
        >
          <span :class="ROND" :style="{ background: TEINTES[(i + 1) % TEINTES.length] }" aria-hidden="true"><FilIcone :nom="g.icone" class="size-[22px]" /></span>
          <b class="font-semibold">
            <span class="md:hidden">{{ t(g.long) }}</span>
            <span class="hidden md:inline">{{ t(g.court) }}</span>
            <span v-if="g.detail" class="ms-1 hidden text-[12px] font-normal text-af-atone md:inline">{{ t(g.detail) }}</span>
          </b>
        </component>
      </div>

      <button
        v-if="fin === false && !tout"
        type="button"
        class="hidden size-[34px] shrink-0 place-items-center rounded-full bg-af-chocolat text-af-surface hover:bg-af-chocolat-fonce md:grid"
        :aria-label="t('accueil.publier.suivants')"
        @click="defiler(1)"
      >
        <svg viewBox="0 0 24 24" class="size-[18px] fill-none stroke-current" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
      </button>

      <button
        type="button"
        :aria-expanded="tout"
        :class="[TUILE, 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat', tout ? 'border-af-chocolat md:ms-auto' : '']"
        @click="basculer"
      >
        <span :class="[ROND, 'bg-[#DFE0EE] text-af-indigo']" aria-hidden="true">
          <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path v-if="tout" d="M19 12H5M11 6l-6 6 6 6" /><path v-else d="M12 5v14M5 12h14" /></svg>
        </span>
        <b class="font-semibold">{{ tout ? t('accueil.publier.moins') : t('accueil.publier.plus') }}</b>
      </button>
    </div>
  </section>
</template>

<script setup lang="ts">
import { useFormulaireFil, type SorteFormulaire } from '~/utils/formulairesFil'
import { NuxtLink } from '#components'
import type { NomIconeFil } from '~/utils/iconesFil'

interface Geste {
  cle: string
  icone: NomIconeFil
  long: string
  court: string
  detail?: string
  vers?: string
  evenement?: 'proverbe'
  /** Formulaire du fil (maquette) : une question à la fois, sans quitter le fil. */
  formulaire?: SorteFormulaire
}

/**
 * Les gestes de la maquette (PENDENTIFS, ordre « court » : Lieu et Vendre ou
 * acheter d'abord, la recette à la fin), avec leurs dessins (SORTES). Le
 * conte et la question à un aîné n'ont pas de formulaire membre : absents.
 */
const GESTES: Geste[] = [
  { cle: 'lieu', icone: 'decouvrir', long: 'accueil.publier.envois.lieu', court: 'accueil.publier.envois.lieu', detail: 'accueil.publier.lieu_detail', vers: '/afripulse/contribuer' },
  { cle: 'annonce', icone: 'nid', long: 'accueil.publier.envois.annonce', court: 'accueil.publier.envois.annonce', vers: '/marche-africain/annonces?publier=1' },
  { cle: 'proverbe', icone: 'bulles', long: 'accueil.publier.envois.proverbe', court: 'accueil.publier.court.proverbe', formulaire: 'proverbe' },
  { cle: 'mot', icone: 'ecouter', long: 'accueil.publier.envois.mot', court: 'accueil.publier.court.mot', formulaire: 'mot' },
  { cle: 'idee', icone: 'apprendre', long: 'accueil.publier.envois.idee', court: 'accueil.publier.court.idee', formulaire: 'idee' },
  { cle: 'verite', icone: 'loupe', long: 'accueil.publier.envois.verite', court: 'accueil.publier.court.verite', formulaire: 'verite' },
  { cle: 'evenement', icone: 'rencontrer', long: 'accueil.publier.envois.evenement', court: 'accueil.publier.court.evenement', vers: '/evenements/liste?proposer=1' },
  { cle: 'pratique', icone: 'alliances', long: 'accueil.publier.envois.pratique', court: 'accueil.publier.court.pratique', formulaire: 'pratique' },
  { cle: 'initiative', icone: 'atelier', long: 'accueil.publier.envois.initiative', court: 'accueil.publier.court.initiative', vers: '/africantives?publier=1' },
  { cle: 'recette', icone: 'nid', long: 'accueil.publier.envois.recette', court: 'accueil.publier.court.recette', vers: '/afripulse/contribuer' },
]

/** Teintes des ronds, dans l'ordre de la maquette (la photo, pleine, est la première tuile). */
const TEINTES = ['#F3E1D3', '#F8EBCB', '#DDEBDA', '#DFE0EE', '#FBE3D5']
const TUILE = 'flex min-h-[72px] min-w-0 flex-col items-center justify-start gap-1 rounded-lg border px-1 py-2 text-center text-[13px]/[1.15] transition-colors duration-150 md:inline-flex md:min-h-11 md:shrink-0 md:snap-start md:flex-row md:gap-2 md:py-0 md:ps-1.5 md:pe-4 md:text-start md:text-[14px]/[1.2]'
const ROND = 'mt-1 grid size-[34px] shrink-0 place-items-center rounded-full md:mt-0 md:size-8'

const emit = defineEmits<{ ecrire: [fichiers: File[]], proverbe: [] }>()

const { t } = useI18n()
const userStore = useUserStore()
const { ouvrirFormulaire } = useFormulaireFil()
const { redirigerVersConnexion } = useAuth()
/** Un visiteur se connecte d'abord, puis revient au fil. */
const ouvrirSiConnecte = (s: SorteFormulaire) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  ouvrirFormulaire(s)
}
const tout = ref(false)
const bande = ref<HTMLElement | null>(null)
/** Bords de la bande qui défile (null tant qu'on n'a pas mesuré : aucune flèche au rendu serveur). */
const debut = ref<boolean | null>(null)
const fin = ref<boolean | null>(null)

const nom = computed(() => userStore.fullName || userStore.displayName || t('accueil.publier.vous'))
const photo = computed(() => userStore.user?.photo_url ?? null)

function mesurer() {
  const b = bande.value
  if (!b || getComputedStyle(b).display === 'contents') { debut.value = null; fin.value = null; return }
  debut.value = b.scrollLeft <= 2
  fin.value = b.scrollLeft + b.clientWidth >= b.scrollWidth - 2
}

function defiler(sens: 1 | -1) {
  const b = bande.value
  if (!b) return
  const reduit = matchMedia('(prefers-reduced-motion: reduce)').matches
  b.scrollBy({ left: sens * b.clientWidth * 0.8, behavior: reduit ? 'auto' : 'smooth' })
}

function basculer() {
  tout.value = !tout.value
  nextTick(mesurer)
}

let observateur: ResizeObserver | null = null
onMounted(() => {
  mesurer()
  if (bande.value) {
    observateur = new ResizeObserver(mesurer)
    observateur.observe(bande.value)
  }
})
onBeforeUnmount(() => observateur?.disconnect())

function choisir(e: Event) {
  const champ = e.target as HTMLInputElement
  const fichiers = [...(champ.files ?? [])]
  champ.value = ''
  if (fichiers.length) emit('ecrire', fichiers)
}
</script>
