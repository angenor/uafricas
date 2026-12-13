<script setup lang="ts">
/**
 * NouvelleFichePaysModal (T051-T053) : Tailwind v4 pur, aucune classe daisyUI.
 *
 * US3 : proposer la création d'une fiche pays africain non encore référencée.
 * Gère les erreurs typées 401 / 409 (fiche existante) / 422 (hors périmètre)
 * / 429 (rate-limit). Affiche un message UX explicite sur conflit avec lien
 * vers la fiche existante.
 */
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR } from '~/constants/nomsPaysAfrique'

const props = defineProps<{ visible: boolean }>()
const emit = defineEmits<{
  (e: 'fermer'): void
  (e: 'succes', payload: { id: string, code_iso2: string }): void
}>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const { creerFichePays } = useOpportuniteAfrique()

const form = reactive({
  code_iso2: '',
  slogan: '',
  population: '' as string,
  superficie_km2: '' as string,
  biographie: '',
  contexte: '',
  monnaie: '',
  langue_officielle: '',
  langues_populaires: '',
  hymne_national: '',
  fuseau_horaire: '',
  image_couverture_url: '',
  image_drapeau_url: '',
  image_embleme_url: '',
  justification: '',
})

const chargement = ref(false)
const erreurGlobale = ref<string | null>(null)
const conflit = ref<{ fiche_pays_id?: string, message: string } | null>(null)
const horsPerimetre = ref(false)

// Trier alphabétiquement par nom dans la langue courante (la valeur envoyée reste le code ISO2)
const paysOrdonnes = computed(() => {
  return PAYS_AFRICAINS_ISO2
    .map(code => ({ code, nom: nomTerritoireLocalise(code, localeIntl.value, NOMS_PAYS_FR[code] ?? code.toUpperCase()) }))
    .sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value))
})

const reinitialiser = () => {
  Object.assign(form, {
    code_iso2: '', slogan: '', population: '', superficie_km2: '',
    biographie: '', contexte: '', monnaie: '', langue_officielle: '',
    langues_populaires: '', hymne_national: '', fuseau_horaire: '',
    image_couverture_url: '', image_drapeau_url: '', image_embleme_url: '',
    justification: '',
  })
  erreurGlobale.value = null
  conflit.value = null
  horsPerimetre.value = false
}

const fermer = () => {
  reinitialiser()
  emit('fermer')
}

const soumettre = async () => {
  erreurGlobale.value = null
  conflit.value = null
  horsPerimetre.value = false

  if (!form.code_iso2) {
    erreurGlobale.value = t('opportunite.nouvelle_fiche.erreur_territoire')
    return
  }
  if (form.biographie && form.biographie.length > 5000) {
    erreurGlobale.value = t('opportunite.nouvelle_fiche.erreur_biographie')
    return
  }

  chargement.value = true
  try {
    const payload = {
      code_iso2: form.code_iso2.toLowerCase(),
      slogan: form.slogan.trim() || undefined,
      population: form.population ? Number(form.population) : undefined,
      superficie_km2: form.superficie_km2 ? Number(form.superficie_km2) : undefined,
      biographie: form.biographie.trim() || undefined,
      contexte: form.contexte.trim() || undefined,
      monnaie: form.monnaie.trim() || undefined,
      langue_officielle: form.langue_officielle.trim() || undefined,
      langues_populaires: form.langues_populaires.trim() || undefined,
      hymne_national: form.hymne_national.trim() || undefined,
      fuseau_horaire: form.fuseau_horaire.trim() || undefined,
      image_couverture_url: form.image_couverture_url.trim() || undefined,
      image_drapeau_url: form.image_drapeau_url.trim() || undefined,
      image_embleme_url: form.image_embleme_url.trim() || undefined,
      justification: form.justification.trim() || undefined,
    }
    const result = await creerFichePays(payload)
    if (result) {
      emit('succes', { id: result.id, code_iso2: payload.code_iso2 })
      fermer()
    }
  }
  catch (e: any) {
    const status = e?.response?.status ?? e?.statusCode
    const message = e?.data?.error || e?.message || t('opportunite.nouvelle_fiche.erreur_inconnue')
    if (status === 409) {
      conflit.value = { fiche_pays_id: e?.data?.fiche_pays_id, message }
    }
    else if (status === 422) {
      horsPerimetre.value = true
    }
    else {
      erreurGlobale.value = message
    }
  }
  finally {
    chargement.value = false
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="props.visible"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
      @click.self="fermer"
    >
      <div class="bg-af-surface rounded-lg shadow-md w-full max-w-2xl max-h-[90vh] overflow-y-auto">
        <!-- En-tête -->
        <div class="flex items-center justify-between p-5 border-b border-af-bordure">
          <h2 class="text-xl font-bold text-af-encre">
            {{ t('opportunite.nouvelle_fiche.titre') }}
          </h2>
          <button
            type="button"
            :aria-label="t('commun.actions.fermer')"
            class="text-af-atone hover:text-af-corps transition-colors"
            @click="fermer"
          >
            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        <!-- Messages d'erreur UX -->
        <div v-if="conflit" class="m-5 p-4 bg-af-or/15 border border-af-or/40 rounded-lg text-sm text-af-chocolat">
          <p class="font-semibold mb-1">{{ t('opportunite.nouvelle_fiche.existe_deja') }}</p>
          <p class="mb-2">{{ conflit.message }}</p>
          <NuxtLink
            v-if="conflit.fiche_pays_id"
            :to="`/opportunite-afrique/${conflit.fiche_pays_id}`"
            class="inline-block mt-1 text-custom-chocolat font-medium underline"
          >
            {{ t('opportunite.nouvelle_fiche.voir_existante') }} &rarr;
          </NuxtLink>
          <p class="mt-2 text-xs text-af-chocolat">
            {{ t('opportunite.nouvelle_fiche.proposez_modification') }}
          </p>
        </div>

        <div v-if="horsPerimetre" class="m-5 p-4 bg-af-faux/10 border border-af-faux/30 rounded-lg text-sm text-af-faux">
          <p class="font-semibold mb-1">{{ t('opportunite.nouvelle_fiche.hors_perimetre') }}</p>
          <p>{{ t('opportunite.nouvelle_fiche.hors_perimetre_texte') }}</p>
        </div>

        <div v-if="erreurGlobale" class="m-5 p-3 bg-af-faux/10 border border-af-faux/30 rounded text-sm text-af-faux">
          {{ erreurGlobale }}
        </div>

        <!-- Formulaire -->
        <form @submit.prevent="soumettre">
          <div class="p-5 space-y-4">
            <!-- Pays -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">
                {{ t('commun.general.territoire') }} <span class="text-af-faux">*</span>
              </label>
              <select
                v-model="form.code_iso2"
                required
                class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
              >
                <option value="">{{ t('opportunite.nouvelle_fiche.selectionnez_territoire') }}</option>
                <option
                  v-for="p in paysOrdonnes"
                  :key="p.code"
                  :value="p.code"
                >
                  {{ p.nom }}
                </option>
              </select>
            </div>

            <!-- Slogan -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.slogan') }}</label>
              <input
                v-model="form.slogan"
                type="text"
                maxlength="300"
                class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
              />
            </div>

            <!-- Population / Superficie -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.population') }}</label>
                <input
                  v-model="form.population"
                  type="number"
                  min="0"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.nouvelle_fiche.superficie_km2') }}</label>
                <input
                  v-model="form.superficie_km2"
                  type="number"
                  min="0"
                  step="0.01"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
            </div>

            <!-- Monnaie / Fuseau -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.monnaie') }}</label>
                <input
                  v-model="form.monnaie"
                  type="text"
                  maxlength="50"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.fuseau_horaire') }}</label>
                <input
                  v-model="form.fuseau_horaire"
                  type="text"
                  maxlength="50"
                  placeholder="UTC+1"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
            </div>

            <!-- Langues -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.langue_officielle') }}</label>
                <input
                  v-model="form.langue_officielle"
                  type="text"
                  maxlength="100"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.langues_populaires') }}</label>
                <input
                  v-model="form.langues_populaires"
                  type="text"
                  maxlength="200"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
            </div>

            <!-- Biographie -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.biographie') }}</label>
              <textarea
                v-model="form.biographie"
                rows="4"
                maxlength="5000"
                class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
              />
              <p class="mt-1 text-xs text-af-atone">{{ form.biographie.length }} / 5000</p>
            </div>

            <!-- Contexte -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.sections.contexte') }}</label>
              <textarea
                v-model="form.contexte"
                rows="3"
                maxlength="3000"
                class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
              />
            </div>

            <!-- Images -->
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.nouvelle_fiche.url_drapeau') }}</label>
                <input
                  v-model="form.image_drapeau_url"
                  type="url"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.nouvelle_fiche.url_couverture') }}</label>
                <input
                  v-model="form.image_couverture_url"
                  type="url"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
              <div>
                <label class="block text-sm font-medium text-af-corps mb-1">{{ t('opportunite.nouvelle_fiche.url_embleme') }}</label>
                <input
                  v-model="form.image_embleme_url"
                  type="url"
                  class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
                />
              </div>
            </div>

            <!-- Justification -->
            <div>
              <label class="block text-sm font-medium text-af-corps mb-1">
                {{ t('opportunite.nouvelle_fiche.justification') }}
              </label>
              <textarea
                v-model="form.justification"
                rows="2"
                maxlength="1000"
                :placeholder="t('opportunite.nouvelle_fiche.justification_placeholder')"
                class="w-full px-3 py-2 border border-af-bordure rounded-md focus:outline-none focus:ring-2 focus:ring-custom-green"
              />
            </div>
          </div>

          <!-- Pied de modal -->
          <div class="flex items-center justify-end gap-2 p-5 border-t border-af-bordure bg-af-fond">
            <button
              type="button"
              class="px-4 py-2 text-sm font-medium text-af-corps bg-af-surface border border-af-bordure rounded-md hover:bg-af-fond"
              :disabled="chargement"
              @click="fermer"
            >
              {{ t('commun.actions.annuler') }}
            </button>
            <button
              type="submit"
              class="px-4 py-2 text-sm font-medium text-white bg-custom-green rounded-md hover:bg-custom-green/90 disabled:opacity-50 disabled:cursor-not-allowed"
              :disabled="chargement || !form.code_iso2"
            >
              {{ chargement ? t('commun.etats.envoi') : t('opportunite.nouvelle_fiche.soumettre') }}
            </button>
          </div>
        </form>
      </div>
    </div>
  </Teleport>
</template>
