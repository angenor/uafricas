<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="t('sabbatique.proposer.titre_bandeau')"
        :sous-titre="form.type === 'hors_afrique'
          ? t('sabbatique.proposer.sous_titre_hors_afrique')
          : t('sabbatique.proposer.sous_titre_interafricain')"
        image="/images/alliance-afrique.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Sabbafrica', vers: '/echanges-sabbatiques' },
          { libelle: t('sabbatique.proposer.titre_bandeau') },
        ]"
      />
    </template>

    <div class="rounded-lg border border-af-bordure bg-af-surface p-6 md:p-8">
      <h1 class="text-[20px]/[1.4] font-bold text-af-encre">
        {{ t('sabbatique.proposer.titre') }}
      </h1>
      <p class="mt-1 text-[14px]/[1.4] text-af-atone">
        <i18n-t scope="global" keypath="sabbatique.proposer.champs_obligatoires" tag="span">
          <template #etoile><span class="text-af-live">*</span></template>
        </i18n-t>
      </p>

      <AfricansEtapes :etapes="ETAPES" :courante="etapeCourante" class="my-6" @aller="etapeCourante = $event" />

      <p
        v-if="erreur"
        class="mb-5 flex items-center gap-2 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- `v-show` et non `v-if` : l'éditeur de description est une instance
           EditorJS, et les deux champs de fichier gardent l'aperçu du fichier
           choisi. Les démonter à chaque changement d'étape détruirait l'un et
           viderait l'affichage des autres. -->
      <form class="flex flex-col gap-5" @submit.prevent="handleSubmit">
        <!-- ─── Étape 1 : le projet ─── -->
        <div v-show="etapeCourante === 0" class="flex flex-col gap-5">
          <fieldset>
            <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">
              {{ t('sabbatique.liste.type_programme') }} <span class="not-italic text-af-live">*</span>
            </legend>
            <div class="flex flex-col gap-3 sm:flex-row">
              <label v-for="type in TYPES_SELECTION" :key="type.value" class="flex-1 cursor-pointer">
                <input
                  type="radio"
                  name="type-programme"
                  :value="type.value"
                  :checked="form.type === type.value"
                  class="sr-only peer"
                  @change="changerType(type.value as TypeProgramme)"
                />
                <span
                  class="block rounded-lg border-2 px-4 py-3 text-center text-[14px]/[1.4] font-bold transition peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-af-chocolat"
                  :class="form.type === type.value
                    ? 'border-af-vert bg-af-vert/10 text-af-vert'
                    : 'border-af-bordure text-af-atone hover:border-af-chocolat'"
                >
                  <font-awesome-icon :icon="`fa-solid fa-${type.icon}`" class="me-2" />
                  {{ t(type.cle) }}
                </span>
              </label>
            </div>
          </fieldset>

          <AfricansChamp
            v-model="form.titre"
            :libelle="t('sabbatique.proposer.titre_projet')"
            :placeholder="t('sabbatique.proposer.titre_projet_placeholder')"
            obligatoire
          />

          <div class="flex flex-col gap-2">
            <p class="text-[14px]/[1.4] text-af-atone italic">
              {{ t('sabbatique.proposer.description_projet') }} <span class="not-italic text-af-live">*</span>
            </p>
            <CommonEditorJs
              id="sabbatique-description-editor"
              ref="editorRef"
              v-model="form.descriptionData"
              :placeholder="t('sabbatique.proposer.description_placeholder')"
              :tools="['header', 'list', 'paragraph', 'quote', 'delimiter', 'marker', 'underline']"
              min-height="200px"
            />
          </div>

          <AfricansChamp v-model="form.domaine" :libelle="t('sabbatique.detail.domaine_intervention')" type="select" obligatoire>
            <option value="" disabled>{{ t('sabbatique.proposer.choisir_domaine') }}</option>
            <option v-for="domaine in DOMAINES_FORM" :key="domaine.value" :value="domaine.value">
              {{ t(domaine.cle) }}
            </option>
          </AfricansChamp>

          <AfricansChamp
            v-if="form.domaine === 'autre'"
            v-model="form.domainePrecision"
            :libelle="t('sabbatique.proposer.preciser_domaine')"
            obligatoire
          />
        </div>

        <!-- ─── Étape 2 : lieu et calendrier ─── -->
        <div v-show="etapeCourante === 1" class="flex flex-col gap-5">
          <div class="grid gap-5 md:grid-cols-2">
            <AfricansChamp v-model="form.pays" :libelle="t('commun.general.territoire')" type="select" obligatoire>
              <option value="" disabled>{{ t('sabbatique.proposer.choisir_territoire') }}</option>
              <option v-for="pays in PAYS_FORM" :key="pays.value" :value="pays.value">
                {{ pays.label }}
              </option>
            </AfricansChamp>
            <AfricansChamp v-model="form.ville" :libelle="t('sabbatique.proposer.ville')" :placeholder="t('sabbatique.proposer.ville_placeholder')" />
          </div>

          <AfricansChamp
            v-model="form.duree"
            :libelle="t('sabbatique.proposer.duree_programme')"
            type="select"
            :aide="t('sabbatique.proposer.duree_aide')"
            obligatoire
          >
            <option value="" disabled>{{ t('sabbatique.proposer.choisir_duree') }}</option>
            <option v-for="duree in DUREES" :key="duree.value" :value="duree.value">
              {{ t(duree.cle) }}
            </option>
          </AfricansChamp>

          <!-- Champs natifs : `date` n'est pas un type d'AfricansChamp, qui ne
               rend que de la saisie libre. -->
          <div class="grid gap-5 md:grid-cols-2">
            <div class="flex flex-col gap-2">
              <label for="date-debut" class="text-[14px]/[1.4] text-af-atone italic">
                {{ t('sabbatique.proposer.date_debut') }} <span class="not-italic text-af-live">*</span>
              </label>
              <input
                id="date-debut"
                v-model="form.dateDebut"
                type="date"
                class="h-11 w-full rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] text-af-encre focus:border-af-chocolat focus:outline-none"
              />
            </div>
            <div class="flex flex-col gap-2">
              <label for="date-fin" class="text-[14px]/[1.4] text-af-atone italic">
                {{ t('sabbatique.proposer.date_fin') }} <span class="not-italic text-af-live">*</span>
              </label>
              <input
                id="date-fin"
                v-model="form.dateFin"
                type="date"
                class="h-11 w-full rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] text-af-encre focus:border-af-chocolat focus:outline-none"
              />
            </div>
          </div>
        </div>

        <!-- ─── Étape 3 : conditions et pièces jointes ─── -->
        <div v-show="etapeCourante === 2" class="flex flex-col gap-5">
          <fieldset>
            <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">{{ t('sabbatique.proposer.prise_en_charge') }}</legend>
            <div class="flex flex-wrap gap-4">
              <label
                v-for="prise in PRISES_EN_CHARGE"
                :key="prise.value"
                class="flex cursor-pointer items-center gap-2 text-[14px]/[1.4] text-af-corps"
              >
                <input
                  v-model="form.prisesEnCharge"
                  type="checkbox"
                  :value="prise.value"
                  class="size-4 rounded border-af-bordure accent-af-vert"
                />
                {{ t(prise.cle) }}
              </label>
            </div>
          </fieldset>

          <div class="flex flex-col gap-2 rounded-lg border border-af-vert/30 bg-af-vert/5 p-4">
            <label for="couverture" class="text-[14px]/[1.4] font-bold text-af-vert">
              {{ t('sabbatique.proposer.image_couverture') }}
            </label>
            <input
              id="couverture"
              type="file"
              accept="image/*"
              class="w-full text-[14px]/[1.4] text-af-corps file:me-4 file:rounded-md file:border-0 file:bg-af-vert file:px-4 file:py-2 file:text-[14px] file:font-bold file:text-white hover:file:opacity-90"
              @change="handleCouvertureChange"
            />
          </div>

          <div class="flex flex-col gap-2 rounded-lg border border-af-chocolat/30 bg-af-chocolat/5 p-4">
            <label for="document" class="text-[14px]/[1.4] font-bold text-af-chocolat">
              {{ t('sabbatique.proposer.document_projet') }}
            </label>
            <input
              id="document"
              type="file"
              accept=".pdf"
              class="w-full text-[14px]/[1.4] text-af-corps file:me-4 file:rounded-md file:border-0 file:bg-af-chocolat file:px-4 file:py-2 file:text-[14px] file:font-bold file:text-white hover:file:opacity-90"
              @change="handleDocumentChange"
            />
          </div>
        </div>

        <!-- ─── Étape 4 : l'organisation ─── -->
        <div v-show="etapeCourante === 3" class="flex flex-col gap-5">
          <fieldset>
            <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">
              {{ t('sabbatique.detail.type_organisation') }} <span class="not-italic text-af-live">*</span>
            </legend>
            <div class="grid gap-3 sm:grid-cols-3">
              <label v-for="org in TYPES_ORGANISATION" :key="org.value" class="cursor-pointer">
                <input
                  v-model="form.typeOrganisation"
                  type="radio"
                  name="type-organisation"
                  :value="org.value"
                  class="sr-only peer"
                />
                <span
                  class="block rounded-lg border-2 px-2 py-3 text-center text-[14px]/[1.4] font-bold transition peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-af-chocolat"
                  :class="form.typeOrganisation === org.value
                    ? 'border-af-vert bg-af-vert/10 text-af-vert'
                    : 'border-af-bordure text-af-atone hover:border-af-chocolat'"
                >
                  <font-awesome-icon :icon="`fa-solid fa-${org.icon}`" class="me-2" />
                  {{ t(org.cle) }}
                </span>
              </label>
            </div>
          </fieldset>

          <AfricansChamp
            v-model="form.statutLegal"
            :libelle="t('sabbatique.proposer.statut_legal')"
            :placeholder="t('sabbatique.proposer.statut_legal_placeholder')"
          />

          <div class="grid gap-5 md:grid-cols-2">
            <AfricansChamp
              v-model="form.organisateurNom"
              :libelle="t('sabbatique.proposer.nom_organisation')"
              :placeholder="t('sabbatique.proposer.nom_organisation_placeholder')"
            />
            <AfricansChamp
              v-model="form.organisateurEmail"
              :libelle="t('sabbatique.proposer.email_contact')"
              type="email"
              :placeholder="t('sabbatique.proposer.email_contact_placeholder')"
            />
          </div>
        </div>

        <!-- Navigation -->
        <div class="mt-3 flex flex-wrap items-center gap-4 border-t border-af-bordure pt-6">
          <AfricansBouton vers="/echanges-sabbatiques" variante="secondaire">
            {{ t('commun.actions.annuler') }}
          </AfricansBouton>

          <AfricansBouton
            v-if="etapeCourante > 0"
            variante="secondaire"
            icone="fa-solid fa-arrow-left"
            class="ms-auto"
            @click="etapeCourante -= 1"
          >
            {{ t('commun.actions.precedent') }}
          </AfricansBouton>

          <AfricansBouton
            v-if="etapeCourante < ETAPES.length - 1"
            icone="fa-solid fa-arrow-right"
            :class="etapeCourante === 0 && 'ms-auto'"
            @click="suivant"
          >
            {{ t('commun.actions.suivant') }}
          </AfricansBouton>
          <AfricansBouton
            v-else
            type="submit"
            variante="vert"
            :desactive="loading"
            :tourne="loading"
            :icone="loading ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
          >
            {{ loading ? t('sabbatique.proposer.soumission_en_cours') : t('sabbatique.proposer.soumettre') }}
          </AfricansBouton>
        </div>
      </form>
    </div>

    <AfricansModale
      :model-value="succes"
      :titre="t('sabbatique.proposer.succes_titre')"
      icone="fa-solid fa-circle-check"
      @update:model-value="fermerSucces"
    >
      <p class="text-[14px]/[1.6] text-af-corps">
        {{ t('sabbatique.proposer.succes_texte') }}
      </p>

      <template #actions>
        <button
          type="button"
          class="text-base font-bold text-af-corps transition hover:opacity-70"
          @click="fermerSucces"
        >
          {{ t('sabbatique.proposer.autre_projet') }}
        </button>
        <AfricansBouton
          :vers="dernierProgrammeId ? `/echanges-sabbatiques/${dernierProgrammeId}` : '/echanges-sabbatiques'"
          icone="fa-solid fa-arrow-right"
        >
          {{ dernierProgrammeId ? t('sabbatique.proposer.voir_projet') : t('sabbatique.proposer.voir_programmes') }}
        </AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>

<script setup lang="ts">
import { reactive, ref, computed, onMounted } from 'vue'
import AOS from 'aos'
import {
  useSabbatiques,
  DOMAINES,
  DUREES,
  PAYS_AFRICAINS,
  PAYS_HORS_AFRIQUE,
  PRISES_EN_CHARGE,
  TYPES_ORGANISATION,
  type TypeProgramme,
} from '~/composables/useSabbatiques'
import { editorJsToHtml, type EditorJsData } from '~/composables/useEditorJs'

definePageMeta({ layout: false })

const { t } = useI18n()

const route = useRoute()
const { creerProgramme, erreur: sabbatiqueErreur } = useSabbatiques()

const typesValides: TypeProgramme[] = ['interafricain', 'hors_afrique']
const typeParam = route.query.type as string | undefined
const typeInitial = typesValides.includes(typeParam as TypeProgramme) ? (typeParam as TypeProgramme) : ''

useHead({
  title: () => t('sabbatique.proposer.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('sabbatique.proposer.meta_description')
    }
  ]
})

const TYPES_SELECTION = [
  { value: 'interafricain', cle: 'sabbatique.types_programme.interafricain', icon: 'earth-africa' },
  { value: 'hors_afrique', cle: 'sabbatique.types_programme.hors_afrique', icon: 'plane-arrival' }
]

// Constantes sans l'option "Tous" pour le formulaire, + option "Autre" à préciser
const DOMAINES_FORM = [
  ...DOMAINES.filter(d => d.value !== ''),
  { value: 'autre', label: 'Autre', cle: 'sabbatique.domaines.autre' },
]

// Liste des territoires selon le type de programme :
// - interafricain → uniquement les pays d'Afrique
// - hors_afrique  → uniquement les pays hors d'Afrique
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const PAYS_FORM = computed(() =>
  (form.type === 'hors_afrique' ? PAYS_HORS_AFRIQUE : PAYS_AFRICAINS)
    .filter(p => p.value !== '')
    // Libellé localisé et trié ; la valeur envoyée reste le nom fr.
    .map(p => ({ value: p.value, label: nomTerritoire(p.value) }))
    .sort((a, b) => a.label.localeCompare(b.label, localeTerritoires.value))
)

const editorRef = ref<{ save: () => Promise<EditorJsData | null>; clear: () => Promise<void> } | null>(null)

const form = reactive({
  type: typeInitial as string,
  typeOrganisation: '' as string,
  statutLegal: '',
  titre: '',
  descriptionData: undefined as EditorJsData | undefined,
  domaine: '' as string,
  domainePrecision: '',
  pays: '' as string,
  ville: '',
  duree: '' as string,
  dateDebut: '',
  dateFin: '',
  prisesEnCharge: [] as string[],
  couvertureFile: null as File | null,
  documentFile: null as File | null,
  organisateurNom: '',
  organisateurEmail: ''
})

// Basculer entre les deux pages « interafricain » / « hors_afrique »
// en mettant à jour l'URL, et réinitialiser le territoire (les listes diffèrent)
const changerType = (nouveauType: TypeProgramme) => {
  if (form.type === nouveauType) return
  form.type = nouveauType
  form.pays = ''
  navigateTo({ path: '/echanges-sabbatiques/proposer', query: { type: nouveauType } })
}

const loading = ref(false)
const succes = ref(false)
const erreur = ref<string | null>(null)
const dernierProgrammeId = ref<string | null>(null)

const hasDescription = computed(() => {
  return form.descriptionData && form.descriptionData.blocks && form.descriptionData.blocks.length > 0
})

const ETAPES = computed(() => [
  { titre: t('sabbatique.proposer.etapes.projet') },
  { titre: t('sabbatique.proposer.etapes.lieu') },
  { titre: t('sabbatique.proposer.etapes.conditions') },
  { titre: t('sabbatique.proposer.etapes.organisation') },
])
const etapeCourante = ref(0)

/**
 * Ce qui manque à une étape, ou null. C'est la SOURCE de la validation :
 * `isFormValid` en est la conjonction, et l'envoi ramène à l'étape fautive.
 * Un second jeu de règles pour le bouton divergerait au premier champ ajouté.
 */
function manqueEtape(i: number): string | null {
  switch (i) {
    case 0:
      if (!form.type) return t('sabbatique.proposer.erreurs.type')
      if (!form.titre.trim()) return t('sabbatique.proposer.erreurs.titre')
      if (!hasDescription.value) return t('sabbatique.proposer.erreurs.description')
      if (!form.domaine) return t('sabbatique.proposer.erreurs.domaine')
      if (form.domaine === 'autre' && !form.domainePrecision.trim()) {
        return t('sabbatique.proposer.erreurs.domaine_autre')
      }
      return null
    case 1:
      if (!form.pays) return t('sabbatique.proposer.erreurs.territoire')
      if (!form.duree) return t('sabbatique.proposer.erreurs.duree')
      if (!form.dateDebut || !form.dateFin) return t('sabbatique.proposer.erreurs.dates')
      return null
    case 2:
      // Pièces jointes et prises en charge : toutes facultatives.
      return null
    case 3:
      return form.typeOrganisation ? null : t('sabbatique.proposer.erreurs.type_organisation')
    default:
      return null
  }
}

const isFormValid = computed(() => ETAPES.value.every((_, i) => manqueEtape(i) === null))

function suivant() {
  const manque = manqueEtape(etapeCourante.value)
  if (manque) {
    erreur.value = manque
    return
  }
  erreur.value = null
  etapeCourante.value = Math.min(etapeCourante.value + 1, ETAPES.value.length - 1)
}

const handleCouvertureChange = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files[0]) {
    form.couvertureFile = target.files[0]
  }
}

const handleDocumentChange = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files[0]) {
    form.documentFile = target.files[0]
  }
}

const resetForm = async () => {
  etapeCourante.value = 0
  form.type = ''
  form.typeOrganisation = ''
  form.statutLegal = ''
  form.titre = ''
  form.descriptionData = undefined
  form.domaine = ''
  form.domainePrecision = ''
  form.pays = ''
  form.ville = ''
  form.duree = ''
  form.dateDebut = ''
  form.dateFin = ''
  form.prisesEnCharge = []
  form.couvertureFile = null
  form.documentFile = null
  form.organisateurNom = ''
  form.organisateurEmail = ''
  if (editorRef.value) {
    await editorRef.value.clear()
  }
}

const handleSubmit = async () => {
  // L'envoi ramène à l'étape fautive : un message rendu sur une étape
  // invisible est un message perdu.
  for (let i = 0; i < ETAPES.value.length; i++) {
    const manque = manqueEtape(i)
    if (manque) {
      erreur.value = manque
      etapeCourante.value = i
      return
    }
  }

  loading.value = true
  erreur.value = null
  succes.value = false

  try {
    let descriptionHtml = ''
    if (editorRef.value) {
      const savedData = await editorRef.value.save()
      if (savedData) {
        descriptionHtml = editorJsToHtml(savedData)
      }
    } else if (form.descriptionData) {
      descriptionHtml = editorJsToHtml(form.descriptionData)
    }

    const result = await creerProgramme(
      {
        type: form.type,
        typeOrganisation: form.typeOrganisation,
        statutLegal: form.statutLegal.trim() || undefined,
        titre: form.titre,
        description: descriptionHtml,
        domaine: form.domaine,
        domainePrecision: form.domaine === 'autre' ? form.domainePrecision.trim() : undefined,
        pays: form.pays,
        ville: form.ville || undefined,
        duree: form.duree,
        dateDebut: form.dateDebut,
        dateFin: form.dateFin,
        prisesEnCharge: form.prisesEnCharge,
        organisateurNom: form.organisateurNom || undefined,
        organisateurEmail: form.organisateurEmail || undefined,
      },
      form.couvertureFile,
      form.documentFile,
    )

    if (result) {
      dernierProgrammeId.value = result.id
      succes.value = true
      await resetForm()
      window.scrollTo({ top: 0, behavior: 'smooth' })
    } else {
      erreur.value = sabbatiqueErreur.value || t('sabbatique.proposer.erreurs.soumission')
    }
  } catch (e: any) {
    erreur.value = e?.message || t('sabbatique.proposer.erreurs.soumission')
  } finally {
    loading.value = false
  }
}

const fermerSucces = () => {
  succes.value = false
}

onMounted(() => {
  AOS.init({
    duration: 800,
    easing: 'ease-out-cubic',
    once: true
  })
})
</script>
