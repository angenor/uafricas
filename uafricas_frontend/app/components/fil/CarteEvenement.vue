<template>
  <!-- Événement d'Africalive à venir ou en cours (décision de l'étape 1 :
       nouvelle source du fil, carte simple). Le geste « J'y serai » viendra
       avec l'étape des réponses. -->
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-label="evenement.titre">
    <header class="flex items-center gap-3 px-5 pt-4 pb-3">
      <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-calendar-days" class="size-4" aria-hidden="true" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[15px]/[1.3] font-semibold text-af-encre">{{ libelleFormat(evenement.type) || t('accueil.cartes.evenement.titre') }}</p>
        <p class="truncate text-[12px]/[1.3] text-af-atone">
          Africalive<template v-if="lieu"> · {{ lieu }}</template>
        </p>
      </div>
      <span v-if="evenement.statut === 'en_cours'" class="shrink-0 rounded-sm bg-af-live px-2 py-0.5 text-[12px] font-bold text-af-surface">
        {{ t('commun.etats.en_direct') }}
      </span>
    </header>

    <NuxtLink :to="`/evenements/${evenement.id}`" class="group block">
      <img
        v-if="evenement.couverture_url"
        :src="evenement.couverture_url"
        alt=""
        loading="lazy"
        class="aspect-[16/9] w-full border-y border-af-bordure object-cover"
      >
      <div class="flex flex-col gap-2 px-5 pt-3 pb-4">
        <h3 class="text-[19px]/[1.3] text-af-encre group-hover:underline">{{ evenement.titre }}</h3>
        <p class="flex items-center gap-2 text-[14px]/[1.4] text-af-corps">
          <font-awesome-icon icon="fa-regular fa-clock" class="size-3.5 text-af-atone" aria-hidden="true" />
          <span class="tabular-nums">{{ quand }}</span>
        </p>
        <p v-if="evenement.description" class="line-clamp-2 text-[15px]/[1.5] text-af-corps">{{ evenement.description }}</p>
        <span class="mt-1 inline-flex items-center gap-2 text-[14px] font-semibold text-af-chocolat">
          {{ t('accueil.cartes.evenement.voir') }}
          <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3 rtl:-scale-x-100" aria-hidden="true" />
        </span>
      </div>
    </NuxtLink>
    <footer v-if="reactionsFil" class="flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-af-bordure px-4 py-3">
      <FilReactionsCarte />
    </footer>
  </article>
</template>

<script setup lang="ts">
import { useLibellesEvenement } from '~/composables/useEvenements'
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'

const reactionsFil = inject(CLE_REACTIONS_FIL, null)

const props = defineProps<{
  evenement: {
    id: string
    titre: string
    description?: string | null
    type?: string | null
    pays?: string | null
    ville?: string | null
    date_heure_debut: string
    couverture_url?: string | null
    statut: string
  }
}>()

const { t } = useI18n()
const { libelleFormat } = useLibellesEvenement()
const { formaterDate } = useFormatLocale()
const nomTerritoire = useNomTerritoire()

const lieu = computed(() =>
  [props.evenement.ville, props.evenement.pays ? nomTerritoire(props.evenement.pays) : null].filter(Boolean).join(', '))
const quand = computed(() =>
  formaterDate(props.evenement.date_heure_debut, { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' }))
</script>
