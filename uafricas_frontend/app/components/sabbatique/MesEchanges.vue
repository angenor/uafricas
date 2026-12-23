<template>
  <div class="space-y-4">
    <!-- Chargement -->
    <div v-if="chargement" class="flex justify-center py-8">
      <font-awesome-icon icon="fa-solid fa-spinner" class="text-2xl text-af-chocolat animate-spin" />
    </div>

    <!-- Aucun programme soumis -->
    <div v-else-if="!mesProgrammes.length" class="text-center py-10">
      <font-awesome-icon icon="fa-solid fa-paper-plane" class="text-4xl text-af-atone-2 mb-3" />
      <p class="text-af-atone text-sm mb-4">
        {{ t('sabbatique.mes_echanges.vide') }}
      </p>
      <NuxtLink
        to="/afrodiapertise/publier/conges"
        class="inline-flex items-center gap-2 px-5 py-2.5 text-sm bg-af-vert text-white font-medium rounded-lg hover:bg-af-vert/90 transition-all"
      >
        <font-awesome-icon icon="fa-solid fa-plus" />
        {{ t('sabbatique.mes_echanges.proposer') }}
      </NuxtLink>
    </div>

    <!-- Liste des programmes soumis -->
    <div
      v-for="prog in mesProgrammes"
      :key="prog.id"
      class="border border-af-bordure rounded-lg overflow-hidden"
    >
      <!-- En-tête programme -->
      <div class="p-4 flex flex-wrap items-start justify-between gap-3">
        <div class="min-w-0">
          <NuxtLink
            :to="`/afrodiapertise/besoin/${prog.id}`"
            class="font-semibold text-af-encre hover:text-af-vert transition-colors"
          >
            {{ prog.titre }}
          </NuxtLink>
          <div class="flex flex-wrap items-center gap-2 mt-1 text-xs">
            <span class="px-2 py-0.5 rounded-full" :class="statutClasses(prog.statut)">
              {{ statutLabel(prog.statut) }}
            </span>
            <span v-if="prog.type_organisation_label" class="text-af-atone">
              {{ prog.type_organisation_label }}
            </span>
            <span class="text-af-atone-2">·</span>
            <span class="text-af-corps">
              {{ t('sabbatique.mes_echanges.nb_candidatures', prog.nombre_candidatures) }}
            </span>
          </div>
          <p v-if="prog.candidat_retenu" class="text-sm text-af-vert mt-1 flex items-center gap-1">
            <font-awesome-icon icon="fa-solid fa-award" />
            {{ t('sabbatique.detail.candidat_retenu') }}
            {{ prog.candidat_retenu.prenom ? `${prog.candidat_retenu.prenom} ` : '' }}{{ prog.candidat_retenu.nom }}
          </p>
        </div>
        <button
          type="button"
          class="shrink-0 px-3 py-1.5 rounded-md text-sm font-medium transition-colors"
          :class="programmeOuvert === prog.id
            ? 'bg-af-bordure text-af-corps hover:bg-af-bordure'
            : 'bg-af-chocolat text-white hover:bg-af-chocolat/90'"
          @click="basculerCandidatures(prog.id)"
        >
          <font-awesome-icon :icon="programmeOuvert === prog.id ? 'fa-solid fa-chevron-up' : 'fa-solid fa-users'" class="me-1" />
          {{ programmeOuvert === prog.id ? t('commun.actions.masquer') : t('sabbatique.mes_echanges.gerer') }}
        </button>
      </div>

      <!-- Candidatures (déplié) -->
      <div v-if="programmeOuvert === prog.id" class="border-t border-af-bordure bg-af-fond p-4">
        <div v-if="chargementCandidatures" class="flex justify-center py-6">
          <font-awesome-icon icon="fa-solid fa-spinner" class="text-xl text-af-chocolat animate-spin" />
        </div>

        <p v-else-if="!candidatures.length" class="text-af-atone text-sm text-center py-6">
          {{ t('sabbatique.candidatures.aucune') }}
        </p>

        <div
          v-for="c in candidatures"
          v-else
          :key="c.id"
          class="bg-af-surface border rounded-lg p-3 mb-2"
          :class="c.est_retenu ? 'border-af-vert' : 'border-af-bordure'"
        >
          <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
              <p class="font-semibold text-af-encre text-sm">
                {{ c.nom_etat_civil || `${c.candidat.prenom || ''} ${c.candidat.nom}`.trim() }}
              </p>
              <p class="text-xs text-af-corps">{{ c.fonction_actuelle }}</p>
              <p class="text-xs text-af-atone-2">{{ c.lieu_residence }}</p>
              <a
                v-if="c.candidat.email"
                :href="`mailto:${c.candidat.email}`"
                class="inline-flex items-center gap-1 text-xs text-af-chocolat hover:underline mt-0.5"
              >
                <font-awesome-icon icon="fa-solid fa-envelope" />
                {{ c.candidat.email }}
              </a>
              <div class="flex flex-wrap gap-2 mt-1.5 text-xs">
                <span v-if="c.statut_emploi_label" class="px-2 py-0.5 bg-af-fond rounded-full text-af-corps">
                  {{ c.statut_emploi_label }}
                </span>
                <span
                  class="px-2 py-0.5 rounded-full"
                  :class="c.repond_profil ? 'bg-af-vert/10 text-af-vert' : 'bg-af-chocolat/10 text-af-chocolat'"
                >
                  {{ c.repond_profil ? t('sabbatique.candidatures.repond_profil') : t('sabbatique.candidatures.profil_partiel') }}
                </span>
              </div>
              <div class="flex flex-wrap gap-3 mt-1.5 text-sm">
                <a v-if="c.cv_url" :href="c.cv_url" target="_blank" class="text-af-vert hover:underline">
                  <font-awesome-icon icon="fa-solid fa-file-pdf" class="me-1" />{{ t('sabbatique.candidatures.cv') }}
                </a>
                <a v-if="c.lien_expertise" :href="c.lien_expertise" target="_blank" class="text-af-vert hover:underline">
                  <font-awesome-icon icon="fa-solid fa-link" class="me-1" />{{ t('sabbatique.candidatures.compte_expertise') }}
                </a>
              </div>
              <p v-if="c.lettre_motivation" class="text-xs text-af-corps mt-1.5 italic">
                « {{ c.lettre_motivation }} »
              </p>
            </div>
            <div class="shrink-0">
              <span v-if="c.est_retenu" class="inline-flex items-center gap-1 text-af-vert font-medium text-sm">
                <font-awesome-icon icon="fa-solid fa-award" /> {{ t('sabbatique.candidatures.retenu') }}
              </span>
              <button
                v-else
                class="bg-af-vert text-white px-3 py-1.5 rounded-md text-sm hover:bg-af-vert/90 transition-colors disabled:opacity-50"
                :disabled="selectionEnCours"
                @click="retenir(prog.id, c.id)"
              >
                {{ t('sabbatique.candidatures.retenir') }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import {
  useSabbatiques,
  type SabbatiqueAPI,
  type CandidatureAPI,
} from '~/composables/useSabbatiques'

const { t } = useI18n()
const { listerMesProgrammes, listerCandidatures, selectionnerCandidat } = useSabbatiques()

const mesProgrammes = ref<SabbatiqueAPI[]>([])
const chargement = ref(true)
const programmeOuvert = ref<string | null>(null)
const candidatures = ref<CandidatureAPI[]>([])
const chargementCandidatures = ref(false)
const selectionEnCours = ref(false)

const statutLabel = (statut: string): string => {
  const labels: Record<string, string> = {
    ouvert: 'sabbatique.statuts.ouvert',
    en_cours: 'sabbatique.statuts.en_cours',
    termine: 'sabbatique.statuts.termine',
    en_attente: 'commun.etats.en_attente',
    annule: 'sabbatique.statuts.annule',
    suspendu: 'commun.etats.suspendu',
  }
  return labels[statut] ? t(labels[statut]) : statut
}

const statutClasses = (statut: string): string => {
  const classes: Record<string, string> = {
    ouvert: 'bg-af-vert/10 text-af-vert',
    en_cours: 'bg-af-chocolat/10 text-af-chocolat',
    termine: 'bg-af-fond text-af-corps',
    en_attente: 'bg-af-chocolat/10 text-af-chocolat',
    annule: 'bg-af-live/10 text-af-live',
    suspendu: 'bg-af-chocolat/10 text-af-chocolat',
  }
  return classes[statut] || 'bg-af-fond text-af-corps'
}

const chargerMesProgrammes = async () => {
  chargement.value = true
  const liste = await listerMesProgrammes()
  mesProgrammes.value = liste || []
  chargement.value = false
}

const basculerCandidatures = async (programmeId: string) => {
  if (programmeOuvert.value === programmeId) {
    programmeOuvert.value = null
    return
  }
  programmeOuvert.value = programmeId
  chargementCandidatures.value = true
  candidatures.value = (await listerCandidatures(programmeId)) || []
  chargementCandidatures.value = false
}

const retenir = async (programmeId: string, candidatureId: string) => {
  selectionEnCours.value = true
  const ok = await selectionnerCandidat(programmeId, candidatureId)
  selectionEnCours.value = false
  if (ok) {
    candidatures.value = (await listerCandidatures(programmeId)) || []
    await chargerMesProgrammes()
    programmeOuvert.value = programmeId
  }
}

onMounted(chargerMesProgrammes)
</script>
