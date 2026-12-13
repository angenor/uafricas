<template>
  <AfricansModale
    :model-value="open"
    :titre="estBonne ? 'Goodhabits' : 'Badhabits'"
    :sous-titre="estBonne
      ? t('universite.gouvernance.modale_badhabits.sous_titre_bonne')
      : t('universite.gouvernance.modale_badhabits.sous_titre_mauvaise')"
    :icone="estBonne ? 'fa-solid fa-thumbs-up' : 'fa-solid fa-triangle-exclamation'"
    :ton="estBonne ? 'vert' : 'chocolat'"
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
        <!-- La bascule reste à l'étape 1 : changer de nature en cours de
             route redéfinirait les champs obligatoires des étapes suivantes. -->
        <div class="grid grid-cols-2 gap-2 rounded-lg bg-af-fond p-1">
          <button
            type="button"
            class="flex items-center justify-center gap-2 rounded-lg py-2.5 text-[14px]/[1.4] font-bold transition"
            :class="!estBonne ? 'bg-af-surface text-af-chocolat shadow-sm' : 'text-af-atone hover:text-af-corps'"
            @click="changerMode('mauvaise')"
          >
            <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="text-[12px]" />
            Badhabits
          </button>
          <button
            type="button"
            class="flex items-center justify-center gap-2 rounded-lg py-2.5 text-[14px]/[1.4] font-bold transition"
            :class="estBonne ? 'bg-af-surface text-af-vert shadow-sm' : 'text-af-atone hover:text-af-corps'"
            @click="changerMode('bonne')"
          >
            <font-awesome-icon icon="fa-solid fa-thumbs-up" class="text-[12px]" />
            Goodhabits
          </button>
        </div>

        <AfricansChamp
          v-model="form.titre"
          :libelle="t('commun.general.titre')"
          :maxlength="350"
          :placeholder="estBonne
            ? t('universite.gouvernance.modale_badhabits.titre_placeholder_bonne')
            : t('universite.gouvernance.modale_badhabits.titre_placeholder_mauvaise')"
          obligatoire
        />

        <div class="grid gap-5 md:grid-cols-2">
          <AfricansChamp v-model="form.categorie_probleme" :libelle="t('universite.gouvernance.modale_ideaforces.categorie')" type="select" obligatoire>
            <option v-for="c in categoriesActives" :key="c.value" :value="c.value">{{ t(c.label) }}</option>
          </AfricansChamp>

          <fieldset>
            <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">
              {{ estBonne ? t('universite.gouvernance.badhabits.impact') : t('universite.gouvernance.badhabits.gravite') }}
            </legend>
            <div class="flex gap-2">
              <button
                v-for="n in niveauxActifs"
                :key="n.value"
                type="button"
                class="flex-1 rounded-lg border-2 px-3 py-2.5 text-[12px] font-bold transition"
                :class="niveauCourant === n.value ? n.activeClass : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
                @click="changerNiveau(n.value)"
              >
                <font-awesome-icon :icon="n.icon" class="me-1" />
                {{ t(n.label) }}
              </button>
            </div>
          </fieldset>
        </div>

        <AfricansChamp
          v-if="form.categorie_probleme === 'autre'"
          v-model="form.categorie_probleme_detail"
          :libelle="t('universite.gouvernance.modale_ideaforces.preciser_categorie')"
          :maxlength="200"
        />

        <AfricansChamp
          v-model="form.description_generale"
          :libelle="t('universite.gouvernance.modale_ideaforces.description_generale')"
          type="textarea"
          :lignes="3"
          :placeholder="estBonne
            ? t('universite.gouvernance.modale_badhabits.description_placeholder_bonne')
            : t('universite.gouvernance.modale_badhabits.description_placeholder_mauvaise')"
          obligatoire
        />
      </template>

      <!-- ─── Étape 2 : le détail ─── -->
      <template v-else-if="etapeCourante === 1">
        <!-- Mauvaise pratique : détails en texte libre -->
        <AfricansChamp
          v-if="!estBonne"
          v-model="form.details_problematique"
          :libelle="t('universite.gouvernance.modale_badhabits.details')"
          type="textarea"
          :lignes="5"
          :placeholder="t('universite.gouvernance.modale_badhabits.details_placeholder')"
          obligatoire
        />

        <!-- Bonne pratique : modalités de reproductibilité (10 maximum) -->
        <div v-else>
          <div class="mb-2 flex items-center justify-between gap-4">
            <span class="text-[14px]/[1.4] text-af-atone italic">
              {{ t('universite.gouvernance.modale_badhabits.modalites') }} <span class="not-italic text-af-live">*</span>
              <span class="text-af-atone-2">{{ t('universite.gouvernance.modale_badhabits.modalites_max') }}</span>
            </span>
            <button
              v-if="modalitesReproductibilite.length < 10"
              type="button"
              class="shrink-0 text-[12px] font-bold text-af-vert transition hover:opacity-70"
              @click="ajouterModalite"
            >
              <font-awesome-icon icon="fa-solid fa-plus" class="me-1" />
              {{ t('universite.gouvernance.modale_badhabits.ajouter_modalite') }}
            </button>
          </div>
          <p class="mb-2 text-[12px] text-af-atone">
            {{ t('universite.gouvernance.modale_badhabits.modalites_aide') }}
          </p>
          <p v-if="modalitesReproductibilite.length === 0" class="text-[12px] text-af-atone-2 italic">
            {{ t('universite.gouvernance.modale_badhabits.aucune_modalite') }}
          </p>
          <div v-for="(_, idx) in modalitesReproductibilite" :key="idx" class="mb-2 flex items-center gap-2">
            <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-vert/10 text-[12px] font-bold text-af-vert">
              {{ idx + 1 }}
            </span>
            <input
              v-model="modalitesReproductibilite[idx]"
              type="text"
              maxlength="500"
              :placeholder="t('universite.gouvernance.modale_badhabits.modalite_placeholder', { n: idx + 1 })"
              class="h-11 min-w-0 flex-1 rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
            >
            <button
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-md border border-af-bordure text-af-atone transition hover:border-af-live hover:text-af-live"
              :aria-label="t('universite.gouvernance.modale_badhabits.retirer_modalite', { n: idx + 1 })"
              @click="retirerModalite(idx)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[12px]" />
            </button>
          </div>
        </div>

        <AfricansChamp
          v-model="form.preuves_temoignages"
          :libelle="estBonne ? t('universite.gouvernance.modale_badhabits.temoignages_preuves') : t('universite.gouvernance.modale_badhabits.temoignages')"
          type="textarea"
          :lignes="3"
          :placeholder="estBonne
            ? t('universite.gouvernance.modale_badhabits.temoignages_placeholder_bonne')
            : t('universite.gouvernance.modale_badhabits.temoignages_placeholder_mauvaise')"
        />

        <AfricansChamp
          v-if="estBonne"
          v-model="form.solutions_proposees"
          :libelle="t('universite.gouvernance.modale_badhabits.reproductibilite')"
          type="textarea"
          :lignes="3"
          :placeholder="t('universite.gouvernance.modale_badhabits.reproductibilite_placeholder')"
        />

        <!-- Mauvaise pratique : solutions proposées (10 maximum) -->
        <div v-if="!estBonne">
          <div class="mb-2 flex items-center justify-between gap-4">
            <span class="text-[14px]/[1.4] text-af-atone italic">
              {{ t('universite.gouvernance.modale_badhabits.solutions') }} <span class="text-af-atone-2">{{ t('universite.gouvernance.modale_badhabits.solutions_max') }}</span>
            </span>
            <button
              v-if="solutions.length < 10"
              type="button"
              class="shrink-0 text-[12px] font-bold text-af-chocolat transition hover:opacity-70"
              @click="ajouterSolution"
            >
              <font-awesome-icon icon="fa-solid fa-plus" class="me-1" />
              {{ t('universite.gouvernance.modale_badhabits.ajouter_solution') }}
            </button>
          </div>
          <p v-if="solutions.length === 0" class="text-[12px] text-af-atone-2 italic">
            {{ t('universite.gouvernance.modale_badhabits.aucune_solution') }}
          </p>
          <div v-for="(_, idx) in solutions" :key="idx" class="mb-2 flex items-center gap-2">
            <span class="grid size-7 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-[12px] font-bold text-af-chocolat">
              {{ idx + 1 }}
            </span>
            <input
              v-model="solutions[idx]"
              type="text"
              maxlength="500"
              :placeholder="t('universite.gouvernance.modale_badhabits.solution_placeholder', { n: idx + 1 })"
              class="h-11 min-w-0 flex-1 rounded-md border border-af-bordure bg-af-surface px-4 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
            >
            <button
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-md border border-af-bordure text-af-atone transition hover:border-af-live hover:text-af-live"
              :aria-label="t('universite.gouvernance.modale_badhabits.retirer_solution', { n: idx + 1 })"
              @click="retirerSolution(idx)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[12px]" />
            </button>
          </div>
        </div>
      </template>

      <!-- ─── Étape 3 : preuves et localisation ─── -->
      <template v-else-if="etapeCourante === 2">
        <div>
          <p class="mb-2 text-[14px]/[1.4] text-af-atone italic">{{ t('universite.gouvernance.modale_badhabits.preuves') }}</p>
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
                :aria-label="t('universite.gouvernance.modale_badhabits.retirer_preuve', { n: idx + 1 })"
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
          <p class="mt-1 text-[12px] text-af-atone-2">{{ t('universite.gouvernance.modale_badhabits.preuves_aide') }}</p>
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
              class="shrink-0 text-[12px] font-bold transition hover:opacity-70"
              :class="estBonne ? 'text-af-vert' : 'text-af-chocolat'"
              @click="ajouterMedia"
            >
              <font-awesome-icon icon="fa-solid fa-plus" class="me-1" />
              {{ t('universite.gouvernance.modale.ajouter_url') }}
            </button>
          </div>
          <p v-if="mediasUrls.length === 0" class="text-[12px] text-af-atone-2 italic">
            {{ t('universite.gouvernance.modale_badhabits.aucun_media') }}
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
        <!-- Mauvaise pratique : identité réelle, jamais anonyme -->
        <div
          v-if="!estBonne"
          class="flex flex-col gap-3 rounded-lg border border-af-live/30 bg-af-live/5 p-4"
        >
          <p class="flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-live">
            <font-awesome-icon icon="fa-solid fa-id-card" />
            {{ t('universite.gouvernance.modale_badhabits.identite') }} <span>*</span>
          </p>
          <p class="text-[12px]/[1.6] text-af-corps">
            {{ t('universite.gouvernance.modale_badhabits.identite_aide') }}
          </p>
          <div class="grid gap-3 md:grid-cols-2">
            <AfricansChamp v-model="form.identite_nom" :libelle="t('universite.gouvernance.modale_badhabits.nom')" :maxlength="150" obligatoire />
            <AfricansChamp v-model="form.identite_prenom" :libelle="t('universite.gouvernance.modale_badhabits.prenom')" :maxlength="150" obligatoire />
            <AfricansChamp v-model="form.identite_courriel" :libelle="t('universite.gouvernance.modale_badhabits.courriel')" type="email" :maxlength="255" obligatoire />
            <AfricansChamp v-model="form.identite_contact" :libelle="t('universite.gouvernance.modale_badhabits.telephone')" :maxlength="50" obligatoire />
          </div>
        </div>

        <label
          v-if="estBonne"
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
            <span class="block text-[14px]/[1.4] font-bold">{{ t('universite.gouvernance.modale_badhabits.anonyme') }}</span>
            <span class="block text-[12px] opacity-75">{{ t('universite.gouvernance.modale_badhabits.anonyme_aide') }}</span>
          </span>
        </label>

        <p
          class="flex items-start gap-2 rounded-lg border px-4 py-3 text-[12px]/[1.6]"
          :class="estBonne
            ? 'border-af-vert/20 bg-af-vert/5 text-af-corps'
            : 'border-af-chocolat/20 bg-af-chocolat/5 text-af-corps'"
        >
          <font-awesome-icon
            icon="fa-solid fa-circle-info"
            class="mt-0.5 shrink-0"
            :class="estBonne ? 'text-af-vert' : 'text-af-chocolat'"
          />
          {{ estBonne
            ? t('universite.gouvernance.modale_badhabits.publication_bonne')
            : t('universite.gouvernance.modale_badhabits.publication_mauvaise') }}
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
import type { CreerBadHabitPayload, PaysPublic, TypePratique } from '~/composables/useGouvernance'
import type { TypePreuve } from '~/types/gouvernance'

interface Props {
  open: boolean
  typePratiqueInitial?: TypePratique
}

const props = withDefaults(defineProps<Props>(), {
  typePratiqueInitial: 'mauvaise',
})
const emit = defineEmits<{
  close: []
  created: [id: string]
}>()

const { t } = useI18n()
const { creerBadHabit, getPays, uploaderPreuve } = useGouvernance()
const userStore = useUserStore()

const form = reactive<CreerBadHabitPayload>({
  type_pratique: props.typePratiqueInitial,
  titre: '',
  description_generale: '',
  details_problematique: '',
  categorie_probleme: 'autre',
  categorie_probleme_detail: undefined,
  gravite: props.typePratiqueInitial === 'mauvaise' ? 'faible' : undefined,
  impact: props.typePratiqueInitial === 'bonne' ? 'fort' : undefined,
  preuves_temoignages: undefined,
  solutions_proposees: undefined,
  reproductibilite: undefined,
  publication_anonyme: false,
  pays_id: '',
  region: undefined,
  ville_quartier_zone: undefined,
  identite_nom: undefined,
  identite_prenom: undefined,
  identite_courriel: undefined,
  identite_contact: undefined,
})

const mediasUrls = ref<string[]>([])
const paysListe = ref<PaysPublic[]>([])
const enCours = ref(false)
const erreurMessage = ref<string | null>(null)

// Solutions proposées (mauvaise pratique), liste de 10 propositions max
const solutions = ref<string[]>([])

// Modalités pratiques de reproductibilité (bonne pratique), liste de 10 modalités max
const modalitesReproductibilite = ref<string[]>([])

// Preuves (Goodhabits & Badhabits) : fichiers uploadés (images ou PDF), max 5
const preuvesFichiers = ref<{ url: string; type: TypePreuve }[]>([])
const photoEnCours = ref(false)
const erreurPhoto = ref<string | null>(null)

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const urlAbsolue = (url: string) => (url.startsWith('http') ? url : `${apiBase}${url}`)

const estBonne = computed(() => form.type_pratique === 'bonne')

/** Préremplit l'identité réelle depuis le compte connecté (signalement non anonyme). */
function prefillIdentite() {
  const u = userStore.user
  if (!u) return
  if (!form.identite_nom) form.identite_nom = u.nom
  if (!form.identite_prenom) form.identite_prenom = u.prenom
  if (!form.identite_courriel) form.identite_courriel = u.email
}

function ajouterSolution() {
  if (solutions.value.length < 10) solutions.value.push('')
}
function retirerSolution(idx: number) {
  solutions.value.splice(idx, 1)
}

function ajouterModalite() {
  if (modalitesReproductibilite.value.length < 10) modalitesReproductibilite.value.push('')
}
function retirerModalite(idx: number) {
  modalitesReproductibilite.value.splice(idx, 1)
}

/** Modalités non vides (bonne pratique), limitées à 10. */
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

// `label` = CLÉ de traduction, traduite à l'affichage (idem `gravites`, `impacts`, `ETAPES`).
const categoriesMauvaise = [
  { value: 'corruption' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.corruption' },
  { value: 'service_public_defaillant' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.service_public_defaillant' },
  { value: 'infrastructure_degradee' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.infrastructure_degradee' },
  { value: 'acces_services_limite' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.acces_services_limite' },
  { value: 'insalubrite' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.insalubrite' },
  { value: 'probleme_securite' as const, label: 'universite.gouvernance.modale_badhabits.categories_mauvaise.probleme_securite' },
  { value: 'autre' as const, label: 'universite.gouvernance.modale_ideaforces.categories.autre' },
]

const categoriesBonne = [
  { value: 'civisme' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.civisme' },
  { value: 'service_public_exemplaire' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.service_public_exemplaire' },
  { value: 'solidarite' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.solidarite' },
  { value: 'innovation_sociale' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.innovation_sociale' },
  { value: 'initiative_citoyenne' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.initiative_citoyenne' },
  { value: 'leadership_exemplaire' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.leadership_exemplaire' },
  { value: 'transparence' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.transparence' },
  { value: 'environnement' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.environnement' },
  { value: 'education' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.education' },
  { value: 'sante' as const, label: 'universite.gouvernance.modale_badhabits.categories_bonne.sante' },
  { value: 'autre' as const, label: 'universite.gouvernance.modale_ideaforces.categories.autre' },
]

const gravites = [
  { value: 'faible' as const, label: 'universite.gouvernance.modale_ideaforces.urgences.faible', icon: 'fa-solid fa-circle-info', activeClass: 'border-af-atone bg-af-fond text-af-corps' },
  { value: 'elevee' as const, label: 'universite.gouvernance.modale_ideaforces.urgences.elevee', icon: 'fa-solid fa-triangle-exclamation', activeClass: 'border-af-chocolat bg-af-chocolat/10 text-af-chocolat' },
  { value: 'critique' as const, label: 'universite.gouvernance.niveaux.gravite.critique', icon: 'fa-solid fa-skull', activeClass: 'border-af-live bg-af-live/10 text-af-live' },
]

const impacts = [
  { value: 'faible' as const, label: 'universite.gouvernance.niveaux.impact.faible', icon: 'fa-solid fa-seedling', activeClass: 'border-af-vert/50 bg-af-vert/5 text-af-vert' },
  { value: 'fort' as const, label: 'universite.gouvernance.niveaux.impact.fort', icon: 'fa-solid fa-leaf', activeClass: 'border-af-vert bg-af-vert/10 text-af-vert' },
  { value: 'exemplaire' as const, label: 'universite.gouvernance.niveaux.impact.exemplaire', icon: 'fa-solid fa-star', activeClass: 'border-af-vert bg-af-vert text-white' },
]

const categoriesActives = computed(() => estBonne.value ? categoriesBonne : categoriesMauvaise)
const niveauxActifs = computed(() => estBonne.value ? impacts : gravites)
const niveauCourant = computed(() => estBonne.value ? form.impact : form.gravite)

function changerNiveau(valeur: string) {
  if (estBonne.value) {
    form.impact = valeur as 'faible' | 'fort' | 'exemplaire'
  } else {
    form.gravite = valeur as 'faible' | 'elevee' | 'critique'
  }
}

function changerMode(mode: TypePratique) {
  if (form.type_pratique === mode) return
  form.type_pratique = mode
  form.categorie_probleme = 'autre'
  if (mode === 'bonne') {
    form.gravite = undefined
    form.impact = 'fort'
    // Amorcer une première modalité de reproductibilité si la liste est vide
    if (modalitesReproductibilite.value.length === 0) modalitesReproductibilite.value = ['']
  } else {
    form.impact = undefined
    form.gravite = 'faible'
    // Signalement : jamais anonyme, identité réelle préremplie
    form.publication_anonyme = false
    prefillIdentite()
  }
}

const courrielValide = (c?: string) => !!c && c.includes('@') && c.includes('.')

const ETAPES = [
  { titre: 'universite.gouvernance.modale_badhabits.etapes.pratique' },
  { titre: 'universite.gouvernance.modale_badhabits.etapes.detail' },
  { titre: 'universite.gouvernance.modale_badhabits.etapes.preuves' },
  { titre: 'universite.gouvernance.modale_badhabits.etapes.publication' },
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
      if (!form.categorie_probleme) return t('universite.gouvernance.modale_ideaforces.erreurs.categorie')
      if (form.description_generale.trim().length < 10) {
        return t('universite.gouvernance.modale_ideaforces.erreurs.description')
      }
      return null
    case 1:
      if (estBonne.value) {
        return modalitesValides.value.length > 0
          ? null
          : t('universite.gouvernance.modale_badhabits.erreurs.modalite')
      }
      return form.details_problematique.trim().length >= 10
        ? null
        : t('universite.gouvernance.modale_badhabits.erreurs.details')
    case 2:
      return form.pays_id ? null : t('universite.gouvernance.modale.erreurs.territoire')
    case 3:
      // Une bonne pratique peut être anonyme ; un signalement, jamais.
      if (estBonne.value) return null
      if (!form.identite_nom?.trim() || !form.identite_prenom?.trim()) {
        return t('universite.gouvernance.modale_badhabits.erreurs.identite')
      }
      if (!courrielValide(form.identite_courriel?.trim())) return t('universite.gouvernance.modale_badhabits.erreurs.courriel')
      if (!form.identite_contact?.trim()) return t('universite.gouvernance.modale_badhabits.erreurs.telephone')
      return null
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
  form.type_pratique = props.typePratiqueInitial
  form.titre = ''
  form.description_generale = ''
  form.details_problematique = ''
  form.categorie_probleme = 'autre'
  form.categorie_probleme_detail = undefined
  form.gravite = props.typePratiqueInitial === 'mauvaise' ? 'faible' : undefined
  form.impact = props.typePratiqueInitial === 'bonne' ? 'fort' : undefined
  form.preuves_temoignages = undefined
  form.solutions_proposees = undefined
  form.reproductibilite = undefined
  form.publication_anonyme = false
  form.pays_id = ''
  form.region = undefined
  form.ville_quartier_zone = undefined
  form.identite_nom = undefined
  form.identite_prenom = undefined
  form.identite_courriel = undefined
  form.identite_contact = undefined
  mediasUrls.value = []
  solutions.value = []
  modalitesReproductibilite.value = props.typePratiqueInitial === 'bonne' ? [''] : []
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
    // Bonne pratique : les modalités (liste) sont enregistrées dans `details_problematique`
    const details = estBonne.value
      ? modalitesValides.value.join('\n')
      : form.details_problematique.trim()

    const payload: CreerBadHabitPayload = {
      type_pratique: form.type_pratique,
      titre: form.titre.trim(),
      description_generale: form.description_generale.trim(),
      details_problematique: details,
      categorie_probleme: form.categorie_probleme,
      publication_anonyme: form.publication_anonyme,
      pays_id: form.pays_id,
    }
    if (estBonne.value) {
      if (form.impact) payload.impact = form.impact
      if (form.solutions_proposees?.trim()) payload.reproductibilite = form.solutions_proposees.trim()
    } else {
      // Mauvaise pratique : jamais anonyme + identité réelle obligatoire
      payload.publication_anonyme = false
      payload.identite_nom = form.identite_nom?.trim()
      payload.identite_prenom = form.identite_prenom?.trim()
      payload.identite_courriel = form.identite_courriel?.trim()
      payload.identite_contact = form.identite_contact?.trim()
      if (form.gravite) payload.gravite = form.gravite
      const sols = solutions.value.map(s => s.trim()).filter(s => s.length > 0).slice(0, 10)
      if (sols.length > 0) payload.solutions_propositions = sols
    }
    // Preuves (images ou PDF) : partagées Goodhabits / Badhabits
    if (preuvesFichiers.value.length > 0) {
      payload.preuves_photos = preuvesFichiers.value.map(p => p.url).slice(0, 5)
    }
    if (form.categorie_probleme === 'autre' && form.categorie_probleme_detail?.trim()) {
      payload.categorie_probleme_detail = form.categorie_probleme_detail.trim()
    }
    if (form.preuves_temoignages?.trim()) payload.preuves_temoignages = form.preuves_temoignages.trim()
    if (form.region?.trim()) payload.region = form.region.trim()
    if (form.ville_quartier_zone?.trim()) payload.ville_quartier_zone = form.ville_quartier_zone.trim()

    const urlsValides = mediasUrls.value.map(u => u.trim()).filter(u => u.length > 0)
    if (urlsValides.length > 0) payload.medias_urls = urlsValides

    const id = await creerBadHabit(payload)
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
  if (!estBonne.value) prefillIdentite()
  else if (modalitesReproductibilite.value.length === 0) modalitesReproductibilite.value = ['']
  if (paysListe.value.length === 0) {
    try {
      paysListe.value = await getPays()
    } catch (err) {
      erreurMessage.value = err instanceof Error ? err.message : t('universite.gouvernance.modale.erreur_territoires')
    }
  }
})

watch(() => props.typePratiqueInitial, (v) => {
  if (!props.open) form.type_pratique = v
})
</script>

