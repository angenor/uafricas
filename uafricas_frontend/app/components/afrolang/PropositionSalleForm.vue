<template>
  <!-- Ni carte ni en-tête : la coque AfricansModale porte déjà le cadre, le
       titre et le sous-titre. Les redoubler donnait deux fois « Proposer une
       salle » à l'écran, l'un dans l'autre. -->
  <form id="form-proposition-salle" class="flex flex-col gap-5" @submit.prevent="soumettre">
    <p
      v-if="messageSucces"
      class="flex items-start gap-2 rounded-lg border border-af-vert/20 bg-af-vert/5 px-4 py-3 text-[14px]/[1.4] text-af-vert"
    >
      <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-0.5 shrink-0" />
      {{ messageSucces }}
    </p>

    <p
      v-if="messageErreur"
      class="flex items-start gap-2 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
    >
      <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="mt-0.5 shrink-0" />
      {{ messageErreur }}
    </p>

    <AfricansChamp
      v-model="form.titre"
      :libelle="$t('commun.general.titre')"
      :maxlength="350"
      :placeholder="$t('afrolang.proposition_form.titre_placeholder')"
      obligatoire
    />

    <div class="grid gap-5 md:grid-cols-2">
      <AfricansChamp
        v-model="form.langue_cible"
        :libelle="$t('afrolang.salle_infos.langue_cible')"
        :maxlength="100"
        :placeholder="$t('afrolang.proposition_form.langue_placeholder')"
        obligatoire
      />
      <AfricansChamp
        v-model="form.langue_code"
        :libelle="$t('afrolang.proposition_form.code_langue')"
        :maxlength="40"
        :placeholder="$t('afrolang.proposition_form.code_placeholder')"
        :aide="$t('commun.formulaire.facultatif')"
      />
    </div>

    <div class="flex flex-col gap-3">
      <AfricansChamp
        v-model="groupeSelection"
        :libelle="$t('afrolang.salle_infos.groupe_ethnique')"
        type="select"
        :aide="$t('afrolang.proposition_form.groupe_aide')"
        obligatoire
      >
        <option value="" disabled>{{ $t('afrolang.proposition_form.groupe_selectionner') }}</option>
        <option v-for="g in groupesDisponibles" :key="g.id" :value="g.id">
          {{ g.nom }}<span v-if="g.pays_nom"> · {{ g.pays_nom }}</span>
        </option>
        <option :value="AUTRE">{{ $t('afrolang.proposition_form.groupe_autre') }}</option>
      </AfricansChamp>

      <!-- Champ libre quand « Autre » est retenu -->
      <AfricansChamp
        v-if="groupeSelection === AUTRE"
        v-model="form.groupe_ethnique_libre"
        :libelle="$t('afrolang.proposition_form.groupe_libre')"
        :maxlength="250"
        :placeholder="$t('afrolang.proposition_form.groupe_libre_placeholder')"
        obligatoire
      />
    </div>

    <!-- Sélecteur de territoires : liste à cocher groupée par continent. Ce
         n'est pas un AfricansChamp — aucun de ses types ne rend une sélection
         multiple, et le champ de recherche filtre la liste, il ne la saisit
         pas. -->
    <div class="flex flex-col gap-2">
      <p class="text-[14px]/[1.4] text-af-atone italic">
        {{ $t('afrolang.filtres.territoire_origine') }} <span class="not-italic text-af-live">*</span>
      </p>

      <input
        v-model="rechercheTerritoire"
        type="text"
        class="h-11 w-full rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
        :placeholder="$t('afrolang.proposition_form.territoire_recherche')"
      >

      <div class="flex max-h-64 flex-col gap-4 overflow-y-auto rounded-md border border-af-bordure bg-af-fond p-3">
        <p v-if="!territoires.length" class="text-[14px]/[1.4] text-af-atone">
          {{ $t('afrolang.proposition_form.territoires_chargement') }}
        </p>
        <p v-else-if="!territoiresParContinent.length" class="text-[14px]/[1.4] text-af-atone">
          {{ $t('afrolang.proposition_form.territoires_aucun') }}
        </p>
        <fieldset v-for="bloc in territoiresParContinent" v-else :key="bloc.continent">
          <legend class="mb-2 text-[12px] font-bold text-af-atone uppercase">
            {{ bloc.continent }}
          </legend>
          <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
            <label
              v-for="p in bloc.territoires"
              :key="p.id"
              class="flex cursor-pointer items-center gap-2 text-[14px]/[1.4] text-af-corps transition hover:text-af-encre"
            >
              <input
                v-model="form.pays_origine_ids"
                type="checkbox"
                :value="p.id"
                class="size-4 rounded border-af-bordure accent-af-chocolat"
              >
              <span>{{ p.nomAffiche }}</span>
            </label>
          </div>
        </fieldset>
      </div>

      <p class="text-[12px]/[1.4] text-af-atone">
        {{ $t('afrolang.proposition_form.territoires_aide') }}
        {{ $t('afrolang.proposition_form.territoires_selectionnes', { n: form.pays_origine_ids.length }, form.pays_origine_ids.length) }}
      </p>
    </div>

    <AfricansChamp
      v-model="form.description"
      :libelle="$t('commun.general.description')"
      type="textarea"
      :lignes="3"
      :placeholder="$t('afrolang.proposition_form.description_placeholder')"
      obligatoire
    />

    <AfricansChamp
      v-model="form.justification"
      :libelle="$t('afrolang.proposition_form.justification')"
      type="textarea"
      :lignes="3"
      :placeholder="$t('afrolang.proposition_form.justification_placeholder')"
      obligatoire
    />

    <p class="text-[12px]/[1.4] text-af-atone">
      {{ $t('afrolang.proposition_form.examen') }}
    </p>
  </form>
</template>

<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import type {
  GroupeEthniqueResume,
  PropositionSalle,
  SoumettrePropositionPayload,
  TerritoireAPI,
} from '~/composables/useAfrolang'

interface GroupeOption {
  id: string
  nom: string
  pays_nom: string | null
}

const props = defineProps<{
  groupesDisponibles: GroupeOption[]
  territoires: TerritoireAPI[]
}>()

const emit = defineEmits<{
  (e: 'soumis', proposition: PropositionSalle): void
}>()

const { proposerSalle } = useAfrolang()
const { t } = useI18n()

/** Valeur sentinelle du sélecteur de groupe pour l'option « Autre ». */
const AUTRE = '__autre__'

const enCours = ref(false)
const messageErreur = ref<string | null>(null)
const messageSucces = ref<string | null>(null)

/** Sélection du groupe ethnique : '' (aucun), un UUID de groupe, ou AUTRE. */
const groupeSelection = ref<string>('')

const form = reactive({
  titre: '',
  description: '',
  justification: '',
  langue_cible: '',
  langue_code: '',
  groupe_ethnique_libre: '',
  pays_origine_ids: [] as string[],
})

// ── Territoires groupés par continent (Afrique en tête, ordre fourni par l'API) ──
const rechercheTerritoire = ref('')

// Nom de territoire affiché dans la langue courante (code ISO2 du référentiel).
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()

const territoiresParContinent = computed(() => {
  const filtre = rechercheTerritoire.value.trim().toLowerCase()
  const groupes = new Map<string, (TerritoireAPI & { nomAffiche: string })[]>()
  for (const territoire of props.territoires) {
    const nomAffiche = nomTerritoire(territoire.nom, territoire.code_iso2)
    if (filtre && !territoire.nom.toLowerCase().includes(filtre) && !nomAffiche.toLowerCase().includes(filtre)) continue
    const cle = territoire.continent || t('afrolang.proposition_form.continent_autres')
    if (!groupes.has(cle)) groupes.set(cle, [])
    groupes.get(cle)!.push({ ...territoire, nomAffiche })
  }
  return Array.from(groupes, ([continent, territoires]) => ({
    continent,
    territoires: territoires.sort((a, b) => a.nomAffiche.localeCompare(b.nomAffiche, localeTerritoires.value)),
  }))
})

const groupeValide = computed(() =>
  groupeSelection.value === AUTRE
    ? form.groupe_ethnique_libre.trim().length > 0
    : groupeSelection.value.length > 0,
)

const formulaireValide = computed(() =>
  form.titre.trim().length > 0
  && form.description.trim().length > 0
  && form.justification.trim().length > 0
  && form.langue_cible.trim().length > 0
  && groupeValide.value
  && form.pays_origine_ids.length > 0,
)

const reinitialiser = () => {
  form.titre = ''
  form.description = ''
  form.justification = ''
  form.langue_cible = ''
  form.langue_code = ''
  form.groupe_ethnique_libre = ''
  form.pays_origine_ids = []
  groupeSelection.value = ''
  rechercheTerritoire.value = ''
}

defineExpose({ enCours, formulaireValide })

const soumettre = async () => {
  messageErreur.value = null
  messageSucces.value = null
  if (!formulaireValide.value) return
  enCours.value = true
  try {
    const estAutre = groupeSelection.value === AUTRE
    const payload: SoumettrePropositionPayload = {
      titre: form.titre.trim(),
      description: form.description.trim(),
      justification: form.justification.trim(),
      langue_cible: form.langue_cible.trim(),
      langue_code: form.langue_code?.trim() || null,
      groupe_ethnique_id: estAutre ? null : groupeSelection.value,
      groupe_ethnique_libre: estAutre ? form.groupe_ethnique_libre.trim() : null,
      pays_origine_ids: [...form.pays_origine_ids],
    }
    const proposition = await proposerSalle(payload)
    if (proposition) {
      messageSucces.value = t('afrolang.proposition_form.succes')
      emit('soumis', proposition)
      reinitialiser()
    }
    else {
      messageErreur.value = t('afrolang.proposition_form.echec')
    }
  }
  finally {
    enCours.value = false
  }
}

// Évite "unused" lint sur GroupeEthniqueResume si Vue compile en strict
void ({} as GroupeEthniqueResume)
</script>
