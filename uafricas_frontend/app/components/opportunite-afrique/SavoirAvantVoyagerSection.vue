<script setup lang="ts">
import { useOpportuniteAfrique } from '~/composables/useOpportuniteAfrique'
import type {
  SavoirPratiqueAPI,
  CategorieSavoir,
  SectionAfripulse,
  TypeObjetContribution,
  FichePaysDetailAPI,
} from '~/composables/useOpportuniteAfrique'

interface Props {
  ficheId: string
  estAuthentifie: boolean
  /** Fiche territoire : fournit les valeurs du bloc « infos pratiques » */
  fiche?: FichePaysDetailAPI | null
}

const props = defineProps<Props>()

// Section rétractable : repliée par défaut
const replie = ref(true)

type OpenContributionPayload = {
  type_objet_contribution: TypeObjetContribution
  section_afripulse: SectionAfripulse
  type_contribution: 'ajout' | 'edition' | 'suppression'
  target_id?: string
  donnees_actuelles?: Record<string, unknown>
  libelle?: string
}

/** Demande de contribution sur un champ scalaire ciblé de la fiche (infos pratiques) */
type ChampVoyagePayload = {
  section: string
  label: string
  valeurActuelle?: string
}

const emit = defineEmits<{
  (e: 'open-contribution', payload: OpenContributionPayload): void
  (e: 'open-champ-voyage', payload: ChampVoyagePayload): void
  (e: 'require-login'): void
}>()

const { t } = useI18n()

/** Champs « infos pratiques » du bloc : chaque clé est une colonne fiche_pays (`cle` : clé i18n du libellé) */
const champsVoyage = [
  { section: 'voyage_langue_internationale', cle: 'opportunite.sections.voyage_langue_internationale' },
  { section: 'voyage_langue_locale', cle: 'opportunite.sections.voyage_langue_locale' },
  { section: 'voyage_infos_visa', cle: 'opportunite.sections.voyage_infos_visa' },
  { section: 'voyage_infos_sanitaires', cle: 'opportunite.sections.voyage_infos_sanitaires' },
  { section: 'voyage_meteo', cle: 'opportunite.sections.voyage_meteo' },
  { section: 'voyage_prises_electriques', cle: 'opportunite.sections.voyage_prises_electriques' },
  { section: 'voyage_contacts_tourisme', cle: 'opportunite.sections.voyage_contacts_tourisme' },
  { section: 'voyage_recommandations_securite', cle: 'opportunite.voyage.recommandations_liens' },
] as const

const infosVoyage = computed(() =>
  champsVoyage.map(c => ({
    section: c.section,
    label: t(c.cle),
    valeur: (props.fiche?.[c.section as keyof FichePaysDetailAPI] as string | null | undefined) ?? null,
  })),
)

const ouvrirChampVoyage = (section: string, label: string, valeur: string | null) => {
  if (!props.estAuthentifie) {
    emit('require-login')
    return
  }
  emit('open-champ-voyage', { section, label, valeurActuelle: valeur ?? undefined })
}

const { listerSavoirsPratiques } = useOpportuniteAfrique()

const savoirs = ref<SavoirPratiqueAPI[]>([])
const chargement = ref(true)
const categorieOuverte = ref<CategorieSavoir | null>(null)

// `cle` : clé i18n, traduite à l'affichage.
const categories: { value: CategorieSavoir, cle: string }[] = [
  { value: 'langue_argot', cle: 'opportunite.savoirs.langue_argot' },
  { value: 'coutumes', cle: 'opportunite.savoirs.coutumes' },
  { value: 'etiquette', cle: 'opportunite.savoirs.etiquette' },
  { value: 'securite', cle: 'opportunite.savoirs.securite' },
  { value: 'sante', cle: 'opportunite.savoirs.sante' },
  { value: 'transports', cle: 'opportunite.savoirs.transports' },
  { value: 'autre', cle: 'opportunite.savoirs.autre' },
]

const savoirsParCategorie = computed(() => {
  const groupes: Record<string, SavoirPratiqueAPI[]> = {}
  for (const s of savoirs.value) {
    if (!groupes[s.categorie]) groupes[s.categorie] = []
    groupes[s.categorie]!.push(s)
  }
  return groupes
})

onMounted(async () => {
  chargement.value = true
  savoirs.value = await listerSavoirsPratiques(props.ficheId)
  chargement.value = false
})

const basculerCategorie = (cat: CategorieSavoir) => {
  categorieOuverte.value = categorieOuverte.value === cat ? null : cat
}

const { redirigerVersConnexion } = useAuth()

const ouvrirContribution = (
  type_contribution: 'ajout' | 'edition' | 'suppression',
  savoir?: SavoirPratiqueAPI,
) => {
  if (!props.estAuthentifie) {
    redirigerVersConnexion()
    return
  }
  emit('open-contribution', {
    type_objet_contribution: 'savoir_pratique',
    section_afripulse: 'savoir_avant_voyager',
    type_contribution,
    target_id: savoir?.id,
    donnees_actuelles: savoir
      ? {
          titre: savoir.titre,
          categorie: savoir.categorie,
          explication: savoir.explication,
          exemple: savoir.exemple,
        }
      : undefined,
    libelle: savoir?.titre,
  })
}

const proposerSavoir = () => {
  ouvrirContribution('ajout')
}
</script>

<template>
  <AfricansAccordeon
    :titre="t('opportunite.voyage.titre')"
    icone="fa-solid fa-plane"
    :model-value="!replie"
    @update:model-value="replie = !$event"
  >
      <div v-show="!replie">
      <div class="mb-4 flex justify-end">
        <AfricansBoutonIcone :libelle="t('opportunite.voyage.proposer_savoir')" icone="fa-solid fa-plus" @click="proposerSavoir" />
      </div>

      <!-- Bloc « Infos pratiques » : champs structurés contribuables par tous -->
      <div class="bg-af-surface rounded-lg shadow-sm p-5 mb-6">
        <h3 class="text-[17px]/[1.4] font-bold text-af-encre mb-1">{{ t('opportunite.voyage.infos_pratiques') }}</h3>
        <p class="text-sm text-af-atone mb-5">
          {{ t('opportunite.voyage.infos_pratiques_texte') }}
        </p>
        <div class="grid grid-cols-1 md:grid-cols-2 gap-x-6 gap-y-5">
          <div
            v-for="info in infosVoyage"
            :key="info.section"
            class="border-b border-af-bordure pb-4"
          >
            <div class="flex items-start justify-between gap-3">
              <h4 class="text-sm font-medium text-af-atone">{{ info.label }}</h4>
              <button
                type="button"
                class="shrink-0 inline-flex items-center gap-1 text-[12px]/[1.4] font-bold text-af-corps transition hover:text-af-chocolat"
                @click="ouvrirChampVoyage(info.section, info.label, info.valeur)"
              >
                <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                </svg>
                {{ info.valeur ? t('commun.actions.modifier') : t('opportunite.voyage.contribuer') }}
              </button>
            </div>
            <p v-if="info.valeur" class="mt-1 text-sm text-af-encre leading-relaxed whitespace-pre-line">
              {{ info.valeur }}
            </p>
            <p v-else class="mt-1 text-sm italic text-af-atone">
              {{ t('opportunite.voyage.non_renseigne') }}
            </p>
          </div>
        </div>
      </div>

      <div v-if="chargement" class="space-y-3">
        <div v-for="n in 4" :key="n" class="bg-af-surface rounded-lg h-16 animate-pulse" />
      </div>

      <div
        v-else-if="savoirs.length === 0"
        class="rounded-lg border border-af-bordure bg-af-surface py-12 text-center"
      >
        <p class="text-[14px]/[1.4] text-af-corps">{{ t('opportunite.voyage.aucun_savoir') }}</p>
      </div>

      <div v-else class="space-y-3">
        <div
          v-for="cat in categories"
          :key="cat.value"
          class="bg-af-surface rounded-lg overflow-hidden shadow-sm"
        >
          <button
            v-if="savoirsParCategorie[cat.value] && savoirsParCategorie[cat.value]!.length > 0"
            type="button"
            class="w-full flex items-center justify-between px-5 py-4 text-start hover:bg-af-fond transition-colors"
            @click="basculerCategorie(cat.value)"
          >
            <span class="text-[17px]/[1.4] font-bold text-af-encre">
              {{ t(cat.cle) }}
              <span class="ms-2 text-sm font-normal text-af-atone">
                ({{ savoirsParCategorie[cat.value]!.length }})
              </span>
            </span>
            <svg
              class="w-5 h-5 text-af-atone transition-transform"
              :class="{ 'rotate-180': categorieOuverte === cat.value }"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
            </svg>
          </button>

          <div
            v-if="categorieOuverte === cat.value && savoirsParCategorie[cat.value]"
            class="border-t border-af-bordure divide-y divide-af-bordure"
          >
            <article
              v-for="s in savoirsParCategorie[cat.value]"
              :key="s.id"
              class="px-5 py-4"
            >
              <h3 class="mb-2 text-[14px]/[1.4] font-bold text-af-encre">{{ s.titre }}</h3>
              <p class="mb-2 text-[14px]/[1.4] text-af-corps">{{ s.explication }}</p>
              <p v-if="s.exemple" class="border-s-2 border-af-bordure ps-3 text-[14px]/[1.4] text-af-corps italic">
                {{ s.exemple }}
              </p>
              <div class="flex items-center gap-3 mt-3">
                <button
                  type="button"
                  class="inline-flex items-center gap-1 text-[12px]/[1.4] font-bold text-af-corps transition hover:text-af-chocolat"
                  @click="ouvrirContribution('edition', s)"
                >
                  <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                  </svg>
                  {{ t('commun.actions.modifier') }}
                </button>
                <button
                  type="button"
                  class="inline-flex items-center gap-1 text-[12px]/[1.4] font-bold text-af-corps transition hover:text-af-live"
                  @click="ouvrirContribution('suppression', s)"
                >
                  <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                  </svg>
                  {{ t('commun.actions.supprimer') }}
                </button>
              </div>
            </article>
          </div>
        </div>
      </div>
      </div>
  </AfricansAccordeon>
</template>
