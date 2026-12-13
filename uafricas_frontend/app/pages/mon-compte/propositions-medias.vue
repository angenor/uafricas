<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('media.nav.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('media.page_propositions.fil') }]"
      />
    </template>

    <div class="flex flex-col gap-6">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">{{ t('media.page_propositions.titre') }}</h1>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('media.page_propositions.sous_titre') }}</p>
      </header>
      <!-- Filtre -->
      <div class="flex flex-wrap gap-2 mb-6">
        <button
          type="button"
          class="rounded-full border px-4 py-1.5 text-sm font-medium transition-colors cursor-pointer"
          :class="filtreStatut === ''
            ? 'bg-af-chocolat text-white border-af-chocolat'
            : 'bg-af-surface text-af-corps border-af-bordure hover:bg-af-fond'"
          @click="filtreStatut = ''"
        >
          {{ t('commun.general.toutes') }}
        </button>
        <button
          v-for="(libelle, statut) in LIBELLES_STATUT"
          :key="statut"
          type="button"
          class="rounded-full border px-4 py-1.5 text-sm font-medium transition-colors cursor-pointer"
          :class="filtreStatut === statut
            ? 'bg-af-chocolat text-white border-af-chocolat'
            : 'bg-af-surface text-af-corps border-af-bordure hover:bg-af-fond'"
          @click="filtreStatut = statut"
        >
          {{ lib('statut_proposition', statut) || libelle }}
        </button>
      </div>

      <div v-if="chargement" class="flex justify-center py-16">
        <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-af-chocolat"></div>
      </div>

      <div v-else-if="propositions.length === 0" class="text-center py-16">
        <font-awesome-icon :icon="['fas', 'inbox']" class="w-12 h-12 text-af-atone-2 mb-4" />
        <p class="text-af-corps mb-1">{{ t('media.page_propositions.vide') }}</p>
        <p class="text-sm text-af-atone-2">
          {{ t('media.page_propositions.vide_conseil') }}
        </p>
      </div>

      <ul v-else class="space-y-4">
        <li
          v-for="proposition in propositions"
          :key="proposition.id"
          class="bg-af-surface rounded-lg shadow-sm border border-af-bordure p-5"
        >
          <div class="flex items-start justify-between gap-4 flex-wrap mb-2">
            <div class="min-w-0">
              <h2 class="font-semibold text-af-encre">
                {{ proposition.donnees.nom || lib('type_objet', proposition.type_objet) }}
              </h2>
              <p class="text-xs text-af-atone-2 mt-0.5">
                {{ lib('type_objet', proposition.type_objet) }} ·
                {{ t('media.page_propositions.proposee_le', { date: dateFormatee(proposition.created_at) }) }}
              </p>
            </div>
            <span
              class="shrink-0 rounded-full px-3 py-1 text-xs font-bold uppercase tracking-wide"
              :class="STYLES_STATUT[proposition.statut]"
            >
              {{ lib('statut_proposition', proposition.statut) }}
            </span>
          </div>

          <p v-if="proposition.donnees.description" class="text-sm text-af-corps line-clamp-2 mb-3">
            {{ proposition.donnees.description }}
          </p>

          <!-- Le motif du refus est l'information la plus utile de cet écran. -->
          <div
            v-if="proposition.statut === 'rejetee' && proposition.commentaire_decision"
            class="rounded-lg bg-af-live/5 border border-af-live/30 px-4 py-3 text-sm text-af-live mb-3"
          >
            <span class="font-semibold">{{ t('media.page_propositions.motif_refus') }}</span>
            {{ proposition.commentaire_decision }}
          </div>

          <div
            v-else-if="proposition.statut === 'validee'"
            class="rounded-lg bg-af-vert/5 border border-af-vert/30 px-4 py-3 text-sm text-af-vert mb-3"
          >
            {{ t('media.page_propositions.publiee') }}
            <span v-if="proposition.commentaire_decision">
              {{ t('media.page_propositions.commentaire_admin', { commentaire: proposition.commentaire_decision }) }}
            </span>
          </div>

          <!-- Le retrait n'a de sens que tant que rien n'a été tranché. -->
          <button
            v-if="proposition.statut === 'en_attente'"
            type="button"
            class="text-sm text-af-live hover:underline cursor-pointer"
            @click="retirerProposition(proposition)"
          >
            {{ t('media.page_propositions.retirer') }}
          </button>
        </li>
      </ul>
    </div>

    <template #rail>
      <ComptePanneauNavigation />
    </template>
  </NuxtLayout>
</template>

<style scoped>
.line-clamp-2 {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>

<script setup lang="ts">
/**
 * Suivi de ses propositions de médias (FR-034).
 *
 * Comble le trou fonctionnel de vidafrica, qui n'offre aucun suivi : un
 * contributeur doit pouvoir savoir où en est sa soumission, et lire le motif
 * d'un refus.
 */
import {
  useMediaProposition,
  LIBELLES_STATUT,
  type PropositionMediaAPI,
  type StatutProposition,
} from '~/composables/useMediaProposition'

definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const lib = useLibelleMedia()
const { formaterDate } = useFormatLocale()

useHead({ title: () => t('media.page_propositions.meta_titre') })

const { mesPropositions, retirer, chargement } = useMediaProposition()

const propositions = ref<PropositionMediaAPI[]>([])
const filtreStatut = ref<StatutProposition | ''>('')
const total = ref(0)

const STYLES_STATUT: Record<StatutProposition, string> = {
  en_attente: 'bg-af-chocolat/10 text-af-chocolat',
  validee: 'bg-af-vert/10 text-af-vert',
  rejetee: 'bg-af-live/10 text-af-live',
  retiree: 'bg-af-fond text-af-corps',
}

const charger = async () => {
  const res = await mesPropositions({
    statut: filtreStatut.value || undefined,
    par_page: 50,
  })
  propositions.value = res?.propositions ?? []
  total.value = res?.total ?? 0
}

watch(filtreStatut, charger)
onMounted(charger)

const retirerProposition = async (proposition: PropositionMediaAPI) => {
  const maj = await retirer(proposition.id)
  if (maj) {
    const i = propositions.value.findIndex(p => p.id === proposition.id)
    if (i !== -1) propositions.value[i] = maj
  }
}

const dateFormatee = (iso: string) =>
  formaterDate(iso, { day: 'numeric', month: 'long', year: 'numeric' })


</script>
