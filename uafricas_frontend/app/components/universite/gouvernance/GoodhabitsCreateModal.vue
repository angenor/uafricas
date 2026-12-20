<template>
  <AfricansModale
    :model-value="open"
    titre="Goodhabits"
    :sous-titre="t('universite.gouvernance.modale_goodhabits.sous_titre')"
    icone="fa-solid fa-thumbs-up"
    ton="vert"
    taille="large"
    @update:model-value="fermer()"
  >
    <AfricansEtapes :etapes="etapesAffichees" :courante="etapeCourante" class="mb-6" @aller="etapeCourante = $event" />

    <form id="form-habits" class="flex flex-col gap-5" @submit.prevent="soumettre">
      <p
        v-if="erreurMessage"
        class="flex items-center gap-2 rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreurMessage }}
      </p>

      <!-- ─── Étape 1 : la pratique ─── -->
      <template v-if="etapeCourante === 0">
        <AfricansChamp
          v-model="form.titre"
          :libelle="t('commun.general.titre')"
          :maxlength="350"
          :placeholder="t('universite.gouvernance.modale_goodhabits.titre_placeholder')"
          obligatoire
        />

        <div class="grid gap-5 md:grid-cols-2">
          <AfricansChamp v-model="form.categorie" :libelle="t('universite.gouvernance.modale_ideaforces.categorie')" type="select" obligatoire>
            <option v-for="c in CATEGORIES" :key="c.value" :value="c.value">{{ t(c.label) }}</option>
          </AfricansChamp>

          <fieldset>
            <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">
              {{ t('universite.gouvernance.goodhabits.impact') }}
            </legend>
            <div class="flex gap-2">
              <button
                v-for="n in IMPACTS"
                :key="n.value"
                type="button"
                class="flex-1 rounded-lg border-2 px-3 py-2.5 text-[12px] font-bold transition"
                :class="form.impact === n.value ? n.activeClass : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
                @click="form.impact = n.value"
              >
                <font-awesome-icon :icon="n.icon" class="me-1" />
                {{ t(n.label) }}
              </button>
            </div>
          </fieldset>
        </div>

        <AfricansChamp
          v-if="form.categorie === 'autre'"
          v-model="form.categorie_detail"
          :libelle="t('universite.gouvernance.modale_ideaforces.preciser_categorie')"
          :maxlength="200"
        />

        <AfricansChamp
          v-model="form.description_generale"
          :libelle="t('universite.gouvernance.modale_ideaforces.description_generale')"
          type="textarea"
          :lignes="3"
          :placeholder="t('universite.gouvernance.modale_goodhabits.description_placeholder')"
          obligatoire
        />
      </template>

      <!-- ─── Étape 2 : le détail ─── -->
      <template v-else-if="etapeCourante === 1">
        <!-- Modalités de reproductibilité (10 maximum) -->
        <div>
          <div class="mb-2 flex items-center justify-between gap-4">
            <span class="text-[14px]/[1.4] text-af-atone italic">
              {{ t('universite.gouvernance.modale_goodhabits.modalites') }} <span class="not-italic text-af-live">*</span>
              <span class="text-af-atone-2">{{ t('universite.gouvernance.modale_goodhabits.modalites_max') }}</span>
            </span>
            <button
              v-if="modalitesReproductibilite.length < 10"
              type="button"
              class="shrink-0 text-[12px] font-bold text-af-vert transition hover:opacity-70"
              @click="ajouterModalite"
            >
              <font-awesome-icon icon="fa-solid fa-plus" class="me-1" />
              {{ t('universite.gouvernance.modale_goodhabits.ajouter_modalite') }}
            </button>
          </div>
          <p class="mb-2 text-[12px] text-af-atone">
            {{ t('universite.gouvernance.modale_goodhabits.modalites_aide') }}
          </p>
          <p v-if="modalitesReproductibilite.length === 0" class="text-[12px] text-af-atone-2 italic">
            {{ t('universite.gouvernance.modale_goodhabits.aucune_modalite') }}
          </p>
          <div v-for="(_, idx) in modalitesReproductibilite" :key="idx" class="mb-2 flex items-center gap-2">
            <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-vert/10 text-[12px] font-bold text-af-vert">
              {{ idx + 1 }}
            </span>
            <input
              v-model="modalitesReproductibilite[idx]"
              type="text"
              maxlength="500"
              :placeholder="t('universite.gouvernance.modale_goodhabits.modalite_placeholder', { n: idx + 1 })"
              class="h-11 min-w-0 flex-1 rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
            >
            <button
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-md border border-af-bordure text-af-atone transition hover:border-af-live hover:text-af-live"
              :aria-label="t('universite.gouvernance.modale_goodhabits.retirer_modalite', { n: idx + 1 })"
              @click="retirerModalite(idx)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[12px]" />
            </button>
          </div>
        </div>

        <AfricansChamp
          v-model="form.preuves_temoignages"
          :libelle="t('universite.gouvernance.modale_goodhabits.temoignages')"
          type="textarea"
          :lignes="3"
          :placeholder="t('universite.gouvernance.modale_goodhabits.temoignages_placeholder')"
        />

        <AfricansChamp
          v-model="form.reproductibilite"
          :libelle="t('universite.gouvernance.modale_goodhabits.reproductibilite')"
          type="textarea"
          :lignes="3"
          :placeholder="t('universite.gouvernance.modale_goodhabits.reproductibilite_placeholder')"
        />

      </template>

      <!-- ─── Étape 3 : preuves et localisation ─── -->
      <template v-else-if="etapeCourante === 2">
        <div>
          <p class="mb-2 text-[14px]/[1.4] text-af-atone italic">{{ t('universite.gouvernance.modale_goodhabits.preuves') }}</p>
          <div class="flex flex-wrap items-center gap-3">
            <div
              v-for="(preuve, idx) in preuvesFichiers"
              :key="preuve.url"
              class="relative size-20 overflow-hidden rounded-lg border border-af-bordure bg-af-fond"
            >
              <img
                v-if="preuve.type === 'image'"
                :src="urlAbsolue(preuve.url)"
                alt=""
                class="size-full object-cover"
              >
              <a
                v-else
                :href="urlAbsolue(preuve.url)"
                target="_blank"
                rel="noopener noreferrer"
                class="flex size-full flex-col items-center justify-center gap-1 text-af-live transition hover:opacity-70"
              >
                <font-awesome-icon icon="fa-solid fa-file-pdf" class="text-2xl" />
                <span class="text-[10px] font-bold">PDF</span>
              </a>
              <button
                type="button"
                class="absolute top-0.5 right-0.5 grid size-5 place-items-center rounded-full bg-black/60 text-white transition hover:bg-black/80"
                :aria-label="t('universite.gouvernance.modale_goodhabits.retirer_preuve', { n: idx + 1 })"
                @click="retirerPhoto(idx)"
              >
                <font-awesome-icon icon="fa-solid fa-xmark" class="text-[10px]" />
              </button>
            </div>
            <label
              v-if="preuvesFichiers.length < 5"
              class="flex size-20 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border-2 border-dashed border-af-bordure text-[12px] text-af-atone-2 transition hover:border-af-chocolat hover:text-af-chocolat"
              :class="photoEnCours && 'cursor-not-allowed opacity-50'"
            >
              <font-awesome-icon
                :icon="photoEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paperclip'"
                :class="photoEnCours && 'animate-spin'"
              />
              <span>{{ t('commun.actions.ajouter') }}</span>
              <input
                type="file"
                accept="image/jpeg,image/png,image/webp,application/pdf"
                multiple
                class="sr-only"
                :disabled="photoEnCours"
                @change="onPhotosSelectionnees"
              >
            </label>
          </div>
          <p class="mt-1 text-[12px] text-af-atone-2">{{ t('universite.gouvernance.modale_goodhabits.preuves_aide') }}</p>
          <p v-if="erreurPhoto" class="mt-1 text-[12px] text-af-live">{{ erreurPhoto }}</p>
        </div>

        <div class="flex flex-col gap-4 rounded-lg bg-af-fond p-4">
          <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ t('universite.gouvernance.modale.localisation') }}</p>

          <AfricansChamp v-model="form.pays_id" :libelle="t('commun.general.territoire')" type="select" obligatoire>
            <option value="" disabled>{{ t('universite.gouvernance.modale.selectionner_territoire') }}</option>
            <option v-for="p in paysListe" :key="p.id" :value="p.id">{{ p.nom }}</option>
          </AfricansChamp>

          <div class="grid gap-4 md:grid-cols-2">
            <AfricansChamp v-model="form.region" :libelle="t('universite.gouvernance.modale.region')" :maxlength="250" :aide="t('commun.formulaire.facultatif')" />
            <AfricansChamp
              v-model="form.ville_quartier_zone"
              :libelle="t('universite.gouvernance.modale.ville')"
              :maxlength="350"
              :aide="t('commun.formulaire.facultatif')"
            />
          </div>
        </div>

        <div>
          <div class="mb-2 flex items-center justify-between gap-4">
            <span class="text-[14px]/[1.4] text-af-atone italic">{{ t('universite.gouvernance.modale.medias') }}</span>
            <button
              v-if="mediasUrls.length < 5"
              type="button"
              class="shrink-0 text-[12px] font-bold text-af-vert transition hover:opacity-70"
              @click="ajouterMedia"
            >
              <font-awesome-icon icon="fa-solid fa-plus" class="me-1" />
              {{ t('universite.gouvernance.modale.ajouter_url') }}
            </button>
          </div>
          <p v-if="mediasUrls.length === 0" class="text-[12px] text-af-atone-2 italic">
            {{ t('universite.gouvernance.modale_goodhabits.aucun_media') }}
          </p>
          <div v-for="(_, idx) in mediasUrls" :key="idx" class="mb-2 flex gap-2">
            <input
              v-model="mediasUrls[idx]"
              type="url"
              placeholder="https://…"
              class="h-11 min-w-0 flex-1 rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
            />
            <button
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-md border border-af-bordure text-af-atone transition hover:border-af-live hover:text-af-live"
              :aria-label="t('universite.gouvernance.modale.retirer_url', { n: idx + 1 })"
              @click="retirerMedia(idx)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[12px]" />
            </button>
          </div>
        </div>
      </template>

      <!-- ─── Étape 4 : vous et la publication ─── -->
      <template v-else>
        <label
          class="flex cursor-pointer items-center gap-3 rounded-lg border-2 p-3 transition"
          :class="form.publication_anonyme
            ? 'border-af-vert bg-af-vert/5 text-af-vert'
            : 'border-af-bordure text-af-corps hover:border-af-chocolat'"
        >
          <input v-model="form.publication_anonyme" type="checkbox" class="sr-only peer" />
          <span
            class="grid size-5 shrink-0 place-items-center rounded-md border-2 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-af-chocolat"
            :class="form.publication_anonyme ? 'border-af-vert bg-af-vert' : 'border-af-bordure'"
          >
            <font-awesome-icon v-if="form.publication_anonyme" icon="fa-solid fa-check" class="text-[12px] text-white" />
          </span>
          <span>
            <span class="block text-[14px]/[1.4] font-bold">{{ t('universite.gouvernance.modale_goodhabits.anonyme') }}</span>
            <span class="block text-[12px] opacity-75">{{ t('universite.gouvernance.modale_goodhabits.anonyme_aide') }}</span>
          </span>
        </label>

        <p class="flex items-start gap-2 rounded-lg border border-af-vert/20 bg-af-vert/5 px-4 py-3 text-[12px]/[1.6] text-af-corps">
          <font-awesome-icon icon="fa-solid fa-circle-info" class="mt-0.5 shrink-0 text-af-vert" />
          {{ t('universite.gouvernance.modale_goodhabits.publication') }}
        </p>
      </template>
    </form>

    <template #actions>
      <button
        type="button"
        class="me-auto text-base font-bold text-af-corps transition hover:opacity-70"
        @click="fermer"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        v-if="etapeCourante > 0"
        variante="secondaire"
        icone="fa-solid fa-arrow-left"
        @click="etapeCourante -= 1"
      >
        {{ t('commun.actions.precedent') }}
      </AfricansBouton>
      <AfricansBouton
        v-if="etapeCourante < ETAPES.length - 1"
        icone="fa-solid fa-arrow-right"
        @click="suivant"
      >
        {{ t('commun.actions.suivant') }}
      </AfricansBouton>
      <AfricansBouton
        v-else
        type="submit"
        form="form-habits"
        :desactive="enCours"
        :tourne="enCours"
        :icone="enCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
      >
        {{ enCours ? t('universite.gouvernance.modale.publication_en_cours') : t('commun.actions.publier') }}
      </AfricansBouton>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
import type { CreerBonnePratiquePayload, PaysPublic } from '~/composables/useGouvernance'
import type { TypePreuve } from '~/types/gouvernance'

/** Publier une bonne pratique. Les signalements n'existent plus (migration 72). */
const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{
  close: []
  created: [id: string]
}>()

const { t } = useI18n()
const { creerBonnePratique, getPays, uploaderPreuve } = useGouvernance()

const formulaireVide = () => ({
  titre: '',
  description_generale: '',
  categorie: 'autre' as CreerBonnePratiquePayload['categorie'],
  categorie_detail: undefined as string | undefined,
  impact: 'fort' as CreerBonnePratiquePayload['impact'],
  preuves_temoignages: undefined as string | undefined,
  reproductibilite: undefined as string | undefined,
  publication_anonyme: false,
  pays_id: '',
  region: undefined as string | undefined,
  ville_quartier_zone: undefined as string | undefined,
})
const form = reactive(formulaireVide())

const mediasUrls = ref<string[]>([])
const paysListe = ref<PaysPublic[]>([])
const enCours = ref(false)
const erreurMessage = ref<string | null>(null)

// Modalités pratiques de reproductibilité : une au moins, 10 au plus
const modalitesReproductibilite = ref<string[]>([''])

// Preuves : fichiers uploadés (images ou PDF), max 5
const preuvesFichiers = ref<{ url: string; type: TypePreuve }[]>([])
const photoEnCours = ref(false)
const erreurPhoto = ref<string | null>(null)

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const urlAbsolue = (url: string) => (url.startsWith('http') ? url : `${apiBase}${url}`)

function ajouterModalite() {
  if (modalitesReproductibilite.value.length < 10) modalitesReproductibilite.value.push('')
}
function retirerModalite(idx: number) {
  modalitesReproductibilite.value.splice(idx, 1)
}

/** Modalités non vides, limitées à 10. */
const modalitesValides = computed(() =>
  modalitesReproductibilite.value.map(m => m.trim()).filter(m => m.length > 0).slice(0, 10),
)

async function onPhotosSelectionnees(evt: Event) {
  const input = evt.target as HTMLInputElement
  const fichiers = Array.from(input.files ?? [])
  if (!fichiers.length) return
  erreurPhoto.value = null
  photoEnCours.value = true
  try {
    for (const fichier of fichiers) {
      if (preuvesFichiers.value.length >= 5) break
      const { url, preuveType } = await uploaderPreuve(fichier)
      preuvesFichiers.value.push({ url, type: preuveType })
    }
  } catch (err) {
    erreurPhoto.value = err instanceof Error ? err.message : t('universite.gouvernance.modale.televersement_impossible')
  } finally {
    photoEnCours.value = false
    input.value = ''
  }
}

function retirerPhoto(idx: number) {
  preuvesFichiers.value.splice(idx, 1)
}

// `label` = CLÉ de traduction, traduite à l'affichage (idem `IMPACTS`, `ETAPES`).
const CATEGORIES = CATEGORIES_BONNE_PRATIQUE.map(value => ({ value, label: cleCategorieBonnePratique(value) }))

const IMPACTS = [
  { value: 'faible' as const, label: 'universite.gouvernance.niveaux.impact.faible', icon: 'fa-solid fa-seedling', activeClass: 'border-af-vert/50 bg-af-vert/5 text-af-vert' },
  { value: 'fort' as const, label: 'universite.gouvernance.niveaux.impact.fort', icon: 'fa-solid fa-leaf', activeClass: 'border-af-vert bg-af-vert/10 text-af-vert' },
  { value: 'exemplaire' as const, label: 'universite.gouvernance.niveaux.impact.exemplaire', icon: 'fa-solid fa-star', activeClass: 'border-af-vert bg-af-vert text-white' },
]

const ETAPES = [
  { titre: 'universite.gouvernance.modale_goodhabits.etapes.pratique' },
  { titre: 'universite.gouvernance.modale_goodhabits.etapes.detail' },
  { titre: 'universite.gouvernance.modale_goodhabits.etapes.preuves' },
  { titre: 'universite.gouvernance.modale_goodhabits.etapes.publication' },
] as const
const etapesAffichees = computed(() => ETAPES.map(e => ({ titre: t(e.titre) })))
const etapeCourante = ref(0)

/**
 * Ce qui manque à une étape, ou null. C'est la SOURCE UNIQUE de validation,
 * partagée par le passage à l'étape suivante et par l'envoi : un second jeu
 * de règles pour le bouton divergerait au premier champ obligatoire ajouté.
 */
function manqueEtape(i: number): string | null {
  switch (i) {
    case 0:
      if (form.titre.trim().length < 5) return t('universite.gouvernance.modale_ideaforces.erreurs.titre')
      if (!form.categorie) return t('universite.gouvernance.modale_ideaforces.erreurs.categorie')
      if (form.description_generale.trim().length < 10) {
        return t('universite.gouvernance.modale_ideaforces.erreurs.description')
      }
      return null
    case 1:
      return modalitesValides.value.length > 0
        ? null
        : t('universite.gouvernance.modale_goodhabits.erreurs.modalite')
    case 2:
      return form.pays_id ? null : t('universite.gouvernance.modale.erreurs.territoire')
    default:
      return null
  }
}

function suivant() {
  const manque = manqueEtape(etapeCourante.value)
  if (manque) {
    erreurMessage.value = manque
    return
  }
  erreurMessage.value = null
  etapeCourante.value = Math.min(etapeCourante.value + 1, ETAPES.length - 1)
}

/** L'envoi ramène à l'étape fautive : un message invisible est un message perdu. */
function premiereEtapeIncomplete(): number | null {
  for (let i = 0; i < ETAPES.length; i++) if (manqueEtape(i)) return i
  return null
}

function ajouterMedia() {
  if (mediasUrls.value.length < 5) mediasUrls.value.push('')
}

function retirerMedia(idx: number) {
  mediasUrls.value.splice(idx, 1)
}

function reinitialiser() {
  etapeCourante.value = 0
  Object.assign(form, formulaireVide())
  mediasUrls.value = []
  modalitesReproductibilite.value = ['']
  preuvesFichiers.value = []
  erreurPhoto.value = null
  erreurMessage.value = null
}

function fermer() {
  if (enCours.value) return
  emit('close')
}

async function soumettre() {
  if (enCours.value) return
  const fautive = premiereEtapeIncomplete()
  if (fautive !== null) {
    erreurMessage.value = manqueEtape(fautive)
    etapeCourante.value = fautive
    return
  }
  enCours.value = true
  erreurMessage.value = null
  try {
    const urls = mediasUrls.value.map(u => u.trim()).filter(Boolean)
    const payload: CreerBonnePratiquePayload = {
      titre: form.titre.trim(),
      description_generale: form.description_generale.trim(),
      modalites: modalitesValides.value.join('\n'),
      categorie: form.categorie,
      categorie_detail: form.categorie === 'autre' ? form.categorie_detail?.trim() || undefined : undefined,
      impact: form.impact,
      preuves_temoignages: form.preuves_temoignages?.trim() || undefined,
      reproductibilite: form.reproductibilite?.trim() || undefined,
      publication_anonyme: form.publication_anonyme,
      pays_id: form.pays_id,
      region: form.region?.trim() || undefined,
      ville_quartier_zone: form.ville_quartier_zone?.trim() || undefined,
      medias_urls: urls.length ? urls : undefined,
      preuves_photos: preuvesFichiers.value.length ? preuvesFichiers.value.map(p => p.url) : undefined,
    }

    const id = await creerBonnePratique(payload)
    emit('created', id)
    reinitialiser()
  } catch (err) {
    erreurMessage.value = err instanceof Error ? err.message : t('universite.gouvernance.modale.erreur_publication')
  } finally {
    enCours.value = false
  }
}

watch(() => props.open, async (v) => {
  if (!v) {
    reinitialiser()
    return
  }
  if (paysListe.value.length === 0) {
    try {
      paysListe.value = await getPays()
    } catch (err) {
      erreurMessage.value = err instanceof Error ? err.message : t('universite.gouvernance.modale.erreur_territoires')
    }
  }
})
</script>

