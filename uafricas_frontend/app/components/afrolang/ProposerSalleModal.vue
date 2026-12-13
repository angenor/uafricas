<script setup lang="ts">
// Modale « Proposer une salle » + suivi de mes propositions.
// Feature 001-admin-salles-publiques, US1, refactor en modale (UX choix).
import type {
  PropositionSalle,
  StatutProposition,
  TerritoireAPI,
} from '~/composables/useAfrolang'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const { listerGroupesEthniques, listerMesPropositions, listerTerritoires } = useAfrolang()

interface GroupeOption {
  id: string
  nom: string
  pays_nom: string | null
}

const onglet = ref<'proposer' | 'mes-propositions'>('proposer')
const groupesDisponibles = ref<GroupeOption[]>([])
const territoiresDisponibles = ref<TerritoireAPI[]>([])
const propositions = ref<PropositionSalle[]>([])
const chargementListe = ref(false)
const filtreStatut = ref<StatutProposition | ''>('')
const page = ref(1)
const taille = 12
const total = ref(0)
const totalPages = computed(() => Math.max(1, Math.ceil(total.value / taille)))

const chargerGroupes = async () => {
  const liste = await listerGroupesEthniques({ par_page: 100 })
  if (!liste) return
  groupesDisponibles.value = liste.groupes
    .filter(g => !g.salle_active)
    .map((g): GroupeOption => ({
      id: g.id,
      nom: g.nom,
      pays_nom: g.pays_nom ?? null,
    }))
}

const chargerTerritoires = async () => {
  territoiresDisponibles.value = await listerTerritoires()
}

const rechargerListe = async () => {
  chargementListe.value = true
  try {
    const reponse = await listerMesPropositions({
      statut: filtreStatut.value || undefined,
      page: page.value,
      taille,
    })
    if (reponse) {
      propositions.value = reponse.items
      total.value = reponse.total
    }
  }
  finally {
    chargementListe.value = false
  }
}

const aller = (n: number) => {
  if (n < 1 || n > totalPages.value) return
  page.value = n
  rechargerListe()
}

const ajouterProposition = (_p: PropositionSalle) => {
  page.value = 1
  filtreStatut.value = ''
  onglet.value = 'mes-propositions'
  rechargerListe()
}

const mettreAJourProposition = (p: PropositionSalle) => {
  const idx = propositions.value.findIndex(x => x.id === p.id)
  if (idx >= 0) propositions.value[idx] = p
}

let dejaCharge = false
const chargerSiBesoin = async () => {
  if (dejaCharge) return
  dejaCharge = true
  await Promise.all([chargerGroupes(), chargerTerritoires(), rechargerListe()])
}

watch(() => props.open, (val) => {
  if (val) chargerSiBesoin()
})

const fermer = () => emit('close')

/**
 * L'état d'envoi appartient au formulaire, le bouton à la coque : le premier
 * l'expose, la seconde le lit. Le lien passe par l'attribut `form` du bouton,
 * pas par un émetteur — c'est la soumission NATIVE qui déclenche la validation
 * du navigateur sur les champs `required`.
 */
const formulaireRef = ref<{ enCours: boolean, formulaireValide: boolean } | null>(null)
const envoiEnCours = computed(() => formulaireRef.value?.enCours ?? false)
const formulaireValide = computed(() => formulaireRef.value?.formulaireValide ?? false)

onMounted(() => {
  if (props.open) chargerSiBesoin()
})
</script>

<template>
  <AfricansModale
    :model-value="open"
    :titre="$t('afrolang.proposer.titre')"
    :sous-titre="$t('afrolang.proposer.sous_titre')"
    icone="fa-solid fa-lightbulb"
    taille="large"
    @update:model-value="fermer()"
  >
    <!-- Onglets -->
    <div class="-mt-2 mb-6 flex border-b border-af-bordure">
      <button
        type="button"
        class="flex items-center gap-2 border-b-2 px-4 py-3 text-base font-bold transition"
        :class="onglet === 'proposer'
          ? 'border-af-chocolat text-af-chocolat'
          : 'border-transparent text-af-atone hover:text-af-corps'"
        @click="onglet = 'proposer'"
      >
        <font-awesome-icon icon="fa-solid fa-lightbulb" />
        {{ $t('afrolang.proposer.onglet_soumettre') }}
      </button>
      <button
        type="button"
        class="flex items-center gap-2 border-b-2 px-4 py-3 text-base font-bold transition"
        :class="onglet === 'mes-propositions'
          ? 'border-af-chocolat text-af-chocolat'
          : 'border-transparent text-af-atone hover:text-af-corps'"
        @click="onglet = 'mes-propositions'; rechargerListe()"
      >
        <font-awesome-icon icon="fa-solid fa-list" />
        {{ $t('afrolang.proposer.onglet_mes_propositions') }}
        <span
          v-if="total > 0"
          class="grid h-[18px] min-w-[18px] place-items-center rounded-full bg-af-fond px-1 text-[10px] text-af-corps"
        >
          {{ total }}
        </span>
      </button>
    </div>

    <div class="max-h-[60vh] overflow-y-auto">
      <section v-if="onglet === 'proposer'">
        <AfrolangPropositionSalleForm
          ref="formulaireRef"
          :groupes-disponibles="groupesDisponibles"
          :territoires="territoiresDisponibles"
          @soumis="ajouterProposition"
        />
      </section>

      <section v-else>
        <header class="mb-4 flex items-center justify-between gap-4">
          <h3 class="text-base font-bold text-af-encre">{{ $t('afrolang.proposer.suivi') }}</h3>
          <select
            v-model="filtreStatut"
            class="h-10 rounded-md border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] text-af-corps focus:border-af-chocolat focus:outline-none"
            @change="aller(1)"
          >
            <option value="">{{ $t('afrolang.proposer.statuts.tous') }}</option>
            <option value="en_attente">{{ $t('commun.etats.en_attente') }}</option>
            <option value="validee">{{ $t('afrolang.proposer.statuts.validees') }}</option>
            <option value="rejetee">{{ $t('afrolang.proposer.statuts.rejetees') }}</option>
            <option value="retiree">{{ $t('afrolang.proposer.statuts.retirees') }}</option>
          </select>
        </header>

        <div v-if="chargementListe" class="flex items-center gap-2 text-[14px]/[1.4] text-af-atone">
          <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin" />
          {{ $t('commun.etats.chargement') }}
        </div>
        <div
          v-else-if="!propositions.length"
          class="rounded-lg border border-dashed border-af-bordure bg-af-fond px-6 py-10 text-center"
        >
          <font-awesome-icon icon="fa-solid fa-inbox" class="mb-3 text-3xl text-af-atone-2" />
          <p class="text-[14px]/[1.4] text-af-corps">{{ $t('afrolang.proposer.aucune') }}</p>
        </div>
        <div v-else class="grid gap-3">
          <AfrolangPropositionSalleCard
            v-for="p in propositions"
            :key="p.id"
            :proposition="p"
            @retiree="mettreAJourProposition"
          />
        </div>

        <div v-if="totalPages > 1" class="mt-6 flex items-center justify-center gap-3 text-[14px]/[1.4]">
          <button
            type="button"
            :disabled="page <= 1"
            class="grid size-9 place-items-center rounded-md border border-af-bordure bg-af-surface text-af-corps transition hover:border-af-chocolat disabled:opacity-40"
            @click="aller(page - 1)"
          >
            <font-awesome-icon icon="fa-solid fa-chevron-left" />
          </button>
          <span class="text-af-corps">{{ $t('commun.compteurs.page_sur', { page, total: totalPages }) }}</span>
          <button
            type="button"
            :disabled="page >= totalPages"
            class="grid size-9 place-items-center rounded-md border border-af-bordure bg-af-surface text-af-corps transition hover:border-af-chocolat disabled:opacity-40"
            @click="aller(page + 1)"
          >
            <font-awesome-icon icon="fa-solid fa-chevron-right" />
          </button>
        </div>
      </section>
    </div>

    <!-- Actions du seul onglet « Soumettre » : « Mes propositions » est une
         liste, elle n'a rien à valider. -->
    <template v-if="onglet === 'proposer'" #actions>
      <button
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70"
        @click="fermer"
      >
        {{ $t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        type="submit"
        form="form-proposition-salle"
        :desactive="envoiEnCours || !formulaireValide"
        :tourne="envoiEnCours"
        :icone="envoiEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
      >
        {{ envoiEnCours ? $t('commun.etats.envoi') : $t('afrolang.proposer.soumettre') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
