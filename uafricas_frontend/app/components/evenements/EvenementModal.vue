<template>
  <AfricansModale
    :model-value="show"
    :titre="t('evenements.filtres.proposer')"
    :sous-titre="t('evenements.modal.etape_sur', { n: etape + 1, total: ETAPES.length, titre: t(ETAPES[etape]!.titre) })"
    icone="fa-solid fa-calendar-day"
    @update:model-value="!$event && emit('close')"
  >
    <div class="flex flex-col gap-5">
      <!-- Fil des étapes -->
      <nav class="flex gap-2" :aria-label="t('evenements.modal.etapes_aria')">
        <button
          v-for="(e, i) in ETAPES"
          :key="e.titre"
          type="button"
          class="flex min-w-0 flex-1 items-center gap-2 rounded-lg border px-3 py-2 text-start transition"
          :class="i === etape ? 'border-af-chocolat bg-af-chocolat/[0.07]' : 'border-af-bordure hover:border-af-chocolat'"
          :aria-current="i === etape ? 'step' : undefined"
          @click="allerA(i)"
        >
          <span
            class="grid size-6 shrink-0 place-items-center rounded-full text-[11px] font-bold"
            :class="i < etape ? 'bg-af-vert text-white' : i === etape ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-atone'"
          >
            <font-awesome-icon v-if="i < etape" icon="fa-solid fa-check" />
            <template v-else>{{ i + 1 }}</template>
          </span>
          <span class="min-w-0 truncate text-[12px]/[1.3] font-bold" :class="i === etape ? 'text-af-chocolat' : 'text-af-corps'">
            {{ t(e.titre) }}
          </span>
        </button>
      </nav>

      <!-- ─── 1. L'événement ───
           `v-show` et non `v-if` : l'éditeur de description est monté une
           seule fois. Le démonter à chaque changement d'étape le forcerait à
           se réinitialiser, et son contenu ne survit pas toujours à un
           remontage. -->
      <div v-show="etape === 0" class="flex flex-col gap-5">
        <ThemesChoixTheme v-model="form.thematique" :titre="form.titre" obligatoire @idee="form.titre = $event" />

        <AfricansChamp v-model="form.titre" :libelle="t('evenements.modal.titre_label')" :placeholder="t('evenements.modal.titre_placeholder')" />

        <div class="flex flex-col gap-2">
          <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.modal.description_label') }}</span>
          <CommonEditorJs
            v-if="show"
            id="evenement-description-editor"
            ref="editorRef"
            v-model="form.descriptionData"
            :placeholder="t('evenements.modal.description_placeholder')"
            :tools="['header', 'list', 'paragraph', 'quote', 'delimiter', 'marker', 'underline']"
            min-height="200px"
          />
        </div>

        <!-- L'astérisque de ce libellé était MENSONGER : `isFormValid` n'a
             jamais exigé de couverture. Le champ reste facultatif, il le dit. -->
        <label class="flex cursor-pointer flex-col items-center gap-2 rounded-lg border-2 border-dashed border-af-bordure p-4 text-center transition hover:border-af-chocolat">
          <font-awesome-icon icon="fa-solid fa-image" class="text-2xl text-af-chocolat" />
          <span class="text-[14px]/[1.4] font-bold">{{ t('evenements.modal.couverture') }}</span>
          <span class="w-full truncate text-[12px]/[1.4] text-af-atone">
            {{ form.couverture_file ? form.couverture_file.name : t('evenements.modal.facultative') }}
          </span>
          <input type="file" class="sr-only" accept="image/*" @change="handleFileChange" />
        </label>
      </div>

      <!-- ─── 2. Quand et où ─── -->
      <div v-show="etape === 1" class="flex flex-col gap-5">
        <div class="grid gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="form.type" :libelle="t('evenements.modal.type_label')" type="select">
            <option value="">{{ t('evenements.modal.choisir_type') }}</option>
            <option value="En ligne">{{ t('evenements.format.en_ligne') }}</option>
            <option value="En présentiel">{{ t('evenements.format.presentiel') }}</option>
            <option value="Hybride">{{ t('evenements.format.hybride') }}</option>
          </AfricansChamp>

          <AfricansChamp v-model="form.pays" :libelle="t('evenements.modal.territoire_label')" type="select">
            <option value="">{{ t('evenements.modal.choisir_territoire') }}</option>
            <option v-for="pays in paysAfricainsTries" :key="pays" :value="pays">{{ nomTerritoire(pays) }}</option>
          </AfricansChamp>
        </div>

        <AfricansChamp v-model="form.ville" :libelle="t('evenements.modal.ville_label')" :placeholder="t('evenements.modal.ville')" />

        <div class="grid gap-4 sm:grid-cols-2">
          <label class="flex flex-col gap-2">
            <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.modal.debut_label') }}</span>
            <input
              v-model="form.date_heure_debut"
              type="datetime-local"
              class="h-11 rounded-md border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:border-af-chocolat focus:outline-none"
            />
          </label>
          <label class="flex flex-col gap-2">
            <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.modal.fin_label') }}</span>
            <input
              v-model="form.date_heure_fin"
              type="datetime-local"
              class="h-11 rounded-md border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-none"
              :class="dateFinValide ? 'border-af-bordure focus:border-af-chocolat' : 'border-af-live'"
            />
          </label>
        </div>

        <!-- L'adresse précise concerne les événements physiques ; le lien,
             ceux en ligne. Un hybride veut les deux. -->
        <AfricansChamp
          v-if="afficheAdresse"
          v-model="form.adresse"
          :libelle="t('evenements.modal.adresse')"
          :placeholder="t('evenements.modal.adresse_placeholder')"
        />
        <!-- « Comment le suivre à distance ? » (fil v2, partie 10) : obligatoire ;
             le lien n'est demandé que pour une page, un réseau ou une visio. -->
        <fieldset class="flex flex-col gap-2">
          <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.suivi.question') }}</legend>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="s in SUIVIS_EVENEMENT"
              :key="s"
              type="button"
              class="min-h-10 rounded-full border px-4 text-[14px] font-semibold transition-colors duration-150"
              :class="form.suivi === s ? 'border-af-chocolat bg-af-chocolat/10 text-af-chocolat' : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat'"
              :aria-pressed="form.suivi === s"
              @click="form.suivi = s"
            >
              {{ t(`evenements.suivi.choix.${s}`) }}
            </button>
          </div>
        </fieldset>
        <AfricansChamp
          v-if="afficheLien"
          v-model="form.lien_en_ligne"
          :libelle="t('evenements.suivi.lien')"
          type="url"
          placeholder="https://…"
        />

        <label class="flex flex-col gap-2">
          <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.modal.nombre_places') }}</span>
          <input
            v-model.number="form.nombre_places"
            type="number"
            min="1"
            :placeholder="t('evenements.modal.places_placeholder')"
            class="h-11 rounded-md border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
          />
        </label>
      </div>

      <!-- ─── 3. L'organisateur ─── -->
      <div v-show="etape === 2" class="flex flex-col gap-5">
        <div class="flex flex-col gap-2">
          <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('evenements.modal.vous_publiez') }}</span>
          <div class="grid gap-3 sm:grid-cols-2">
            <label
              v-for="choix in ORGANISATEURS"
              :key="choix.valeur"
              class="flex cursor-pointer items-start gap-3 rounded-lg border p-4 transition"
              :class="form.type_organisateur === choix.valeur
                ? 'border-af-chocolat bg-af-chocolat/[0.07]'
                : 'border-af-bordure hover:border-af-chocolat'"
            >
              <input v-model="form.type_organisateur" type="radio" :value="choix.valeur" class="mt-1 accent-af-chocolat" />
              <span class="min-w-0">
                <span class="block text-[14px]/[1.4] font-bold text-af-encre">{{ t(choix.libelle) }}</span>
                <span class="block text-[12px]/[1.4] text-af-atone">{{ t(choix.aide) }}</span>
              </span>
            </label>
          </div>
        </div>

        <AfricansChamp
          v-if="form.type_organisateur === 'organisation'"
          v-model="form.contact_nom"
          :libelle="t('evenements.modal.nom_organisation_label')"
          :placeholder="t('evenements.modal.nom_organisation_placeholder')"
        />

        <div class="grid gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="form.contact_email" :libelle="t('evenements.modal.courriel_contact')" type="email" :placeholder="t('evenements.modal.courriel_placeholder')" />
          <AfricansChamp v-model="form.contact_telephone" :libelle="t('evenements.modal.telephone')" type="tel" placeholder="+225 07 00 00 00 00" />
        </div>

        <AfricansChamp v-model="form.contact_site_web" :libelle="t('evenements.modal.site_web')" type="url" :placeholder="t('evenements.modal.site_web_placeholder')" />
      </div>

      <p v-if="messageEtape" role="alert" class="flex items-start gap-2 text-[12px]/[1.4] text-af-live">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5 shrink-0" />
        {{ messageEtape }}
      </p>
    </div>

    <template #actions>
      <button
        v-if="etape === 0"
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70"
        @click="emit('close')"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton v-else variante="secondaire" icone="fa-solid fa-arrow-left" @click="precedent">
        {{ t('commun.actions.precedent') }}
      </AfricansBouton>

      <AfricansBouton v-if="etape < ETAPES.length - 1" icone="fa-solid fa-arrow-right" @click="suivant">
        {{ t('commun.actions.suivant') }}
      </AfricansBouton>
      <AfricansBouton v-else icone="fa-solid fa-paper-plane" @click="handleSubmit">
        {{ t('evenements.modal.soumettre') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useEvenements'
import { editorJsToHtml, type EditorJsData } from '~/composables/useEditorJs'
import { SUIVIS_EVENEMENT, lienHttpsValide, type SuiviEvenement } from '~/utils/suiviEvenement'

const props = defineProps<{
  show: boolean
  /** Thème déjà choisi sur la page des thèmes. */
  themeInitial?: string
}>()

const emit = defineEmits<{
  close: []
  submit: [data: {
    titre: string
    description: string
    type: string
    thematique: string
    pays: string
    ville: string
    date_heure_debut: string
    date_heure_fin: string
    adresse: string
    lien_en_ligne: string
    suivi: SuiviEvenement | ''
    nombre_places: number | null
    type_organisateur: 'personnel' | 'organisation'
    contact_nom: string
    contact_email: string
    contact_telephone: string
    contact_site_web: string
    couverture_file: File | null
  }]
}>()

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const paysAfricainsTries = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

const editorRef = ref<{ save: () => Promise<EditorJsData | null>; clear: () => Promise<void> } | null>(null)

const form = reactive({
  titre: '',
  descriptionData: undefined as EditorJsData | undefined,
  type: '',
  thematique: '',
  pays: '',
  ville: '',
  date_heure_debut: '',
  date_heure_fin: '',
  adresse: '',
  lien_en_ligne: '',
  suivi: '' as SuiviEvenement | '',
  nombre_places: null as number | null,
  type_organisateur: 'personnel' as 'personnel' | 'organisation',
  contact_nom: '',
  contact_email: '',
  contact_telephone: '',
  contact_site_web: '',
  couverture_file: null as File | null
})

watch(() => props.show, (ouvert) => {
  if (ouvert && props.themeInitial && !form.thematique) form.thematique = props.themeInitial
}, { immediate: true })

// L'adresse précise concerne les événements physiques ; le lien, ceux en ligne.
const afficheAdresse = computed(() => form.type === 'En présentiel' || form.type === 'Hybride')
const afficheLien = computed(() => form.suivi === 'page')

const hasDescription = computed(() => {
  return form.descriptionData && form.descriptionData.blocks && form.descriptionData.blocks.length > 0
})

// Au nom d'une organisation : le nom de l'organisation est requis.
const contactValide = computed(() =>
  form.type_organisateur !== 'organisation' || form.contact_nom.trim().length > 0
)

// Constat #16 : la fin doit être postérieure au début (fini les créneaux 13:04-13:04)
const dateFinValide = computed(() => {
  if (!form.date_heure_debut || !form.date_heure_fin) return true
  return new Date(form.date_heure_fin) > new Date(form.date_heure_debut)
})

const ETAPES = [
  { titre: 'evenements.modal.etapes.evenement', icone: 'fa-solid fa-calendar-day' },
  { titre: 'evenements.modal.etapes.quand_ou', icone: 'fa-solid fa-location-dot' },
  { titre: 'evenements.modal.etapes.organisateur', icone: 'fa-solid fa-user-tie' },
] as const

const ORGANISATEURS = [
  { valeur: 'personnel' as const, libelle: 'evenements.organisateur.personnel', aide: 'evenements.organisateur.personnel_aide' },
  { valeur: 'organisation' as const, libelle: 'evenements.organisateur.organisation', aide: 'evenements.organisateur.organisation_aide' },
]

const etape = ref(0)
const messageEtape = ref<string | null>(null)

/**
 * Ce qui manque à une étape, ÉNONCÉ. La validation d'ensemble existait déjà
 * (`isFormValid`) mais se contentait de griser le bouton d'envoi : on voyait
 * qu'on ne pouvait pas soumettre, jamais pourquoi, et les dix-sept champs
 * étaient sur un seul écran.
 */
const manqueEtape = (i: number): string | null => {
  if (i === 0) {
    if (!form.titre.trim()) return t('evenements.modal.erreurs.titre')
    if (!hasDescription.value) return t('evenements.modal.erreurs.description')
    if (!form.thematique) return t('evenements.modal.erreurs.thematique')
  }
  if (i === 1) {
    if (!form.type) return t('evenements.modal.erreurs.type')
    if (!form.pays) return t('evenements.modal.erreurs.territoire')
    if (!form.ville.trim()) return t('evenements.modal.erreurs.ville')
    if (!form.date_heure_debut) return t('evenements.modal.erreurs.date_debut')
    if (!form.date_heure_fin) return t('evenements.modal.erreurs.date_fin')
    if (!dateFinValide.value) return t('evenements.modal.erreurs.fin_apres_debut')
    if (!form.suivi) return t('evenements.suivi.erreurs.choisir')
    if (form.suivi === 'page' && !lienHttpsValide(form.lien_en_ligne)) return t('evenements.suivi.erreurs.lien')
  }
  if (i === 2) {
    if (!contactValide.value) return t('evenements.modal.erreurs.nom_organisation')
  }
  return null
}

const suivant = () => {
  const manque = manqueEtape(etape.value)
  if (manque) { messageEtape.value = manque; return }
  messageEtape.value = null
  etape.value += 1
}

const precedent = () => {
  messageEtape.value = null
  etape.value -= 1
}

const allerA = (i: number) => {
  // On ne saute en avant que par des étapes déjà complètes.
  if (i > etape.value) {
    for (let k = etape.value; k < i; k++) {
      const manque = manqueEtape(k)
      if (manque) { etape.value = k; messageEtape.value = manque; return }
    }
  }
  messageEtape.value = null
  etape.value = i
}

const isFormValid = computed(() => {
  return form.titre &&
    hasDescription.value &&
    form.type &&
    form.thematique &&
    form.pays &&
    form.ville &&
    form.date_heure_debut &&
    form.date_heure_fin &&
    dateFinValide.value &&
    contactValide.value
})

const handleFileChange = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files[0]) {
    form.couverture_file = target.files[0]
  }
}

const handleSubmit = async () => {
  // Toutes les étapes sont revérifiées : atteindre la dernière ne doit pas
  // suffire à envoyer un dossier incomplet, et la modale ramène sur l'étape
  // fautive au lieu de simplement griser le bouton.
  for (let i = 0; i < ETAPES.length; i++) {
    const manque = manqueEtape(i)
    if (manque) { etape.value = i; messageEtape.value = manque; return }
  }
  if (!isFormValid.value) return
  messageEtape.value = null

  // Sauvegarder l'éditeur pour obtenir les données finales
  let descriptionHtml = ''
  if (editorRef.value) {
    const savedData = await editorRef.value.save()
    if (savedData) {
      descriptionHtml = editorJsToHtml(savedData)
    }
  } else if (form.descriptionData) {
    descriptionHtml = editorJsToHtml(form.descriptionData)
  }

  emit('submit', {
    titre: form.titre,
    description: descriptionHtml,
    type: form.type,
    thematique: form.thematique,
    pays: form.pays,
    ville: form.ville,
    date_heure_debut: form.date_heure_debut,
    date_heure_fin: form.date_heure_fin,
    adresse: afficheAdresse.value ? form.adresse : '',
    lien_en_ligne: afficheLien.value ? form.lien_en_ligne.trim() : '',
    suivi: form.suivi,
    nombre_places: form.nombre_places,
    type_organisateur: form.type_organisateur,
    contact_nom: form.type_organisateur === 'organisation' ? form.contact_nom : '',
    contact_email: form.contact_email,
    contact_telephone: form.contact_telephone,
    contact_site_web: form.contact_site_web,
    couverture_file: form.couverture_file
  })

  // Reset form
  form.titre = ''
  form.descriptionData = undefined
  form.type = ''
  form.thematique = ''
  form.pays = ''
  form.ville = ''
  form.date_heure_debut = ''
  form.date_heure_fin = ''
  form.adresse = ''
  form.lien_en_ligne = ''
  form.suivi = ''
  form.nombre_places = null
  form.type_organisateur = 'personnel'
  form.contact_nom = ''
  form.contact_email = ''
  form.contact_telephone = ''
  form.contact_site_web = ''
  form.couverture_file = null
  etape.value = 0
  messageEtape.value = null
  if (editorRef.value) {
    await editorRef.value.clear()
  }
}
</script>
