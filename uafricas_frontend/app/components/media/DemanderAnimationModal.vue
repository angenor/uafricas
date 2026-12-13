<script setup lang="ts">
/**
 * Demande d'animation d'un programme sur une chaîne ou une station
 * (US6, FR-045).
 *
 * Cette demande n'est pas anodine : une acceptation fait du demandeur un
 * **co-détenteur du support**, avec pouvoir sur ses contenus et sa grille.
 * L'avertissement est affiché en évidence, jamais replié.
 *
 * `target_id` est obligatoire : le CHECK `ck_prop_media_cible_requise` refuse
 * en SQL toute proposition de ce type sans support visé.
 */
import {
  useMediaProposition,
  type DonneesProposition,
} from '~/composables/useMediaProposition'

const props = defineProps<{
  isOpen: boolean
  /** Nature du support visé : sert uniquement à formuler les libellés. */
  typeSupport: 'chaine_tv' | 'station_radio'
  /** Identifiant du support destinataire (obligatoire côté serveur). */
  supportId: string
  /** Nom lisible du support, affiché à l'utilisateur. */
  nomSupport: string
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'soumis', proposition: unknown): void
}>()

const { soumettre, chargement, erreur: erreurApi } = useMediaProposition()
const userStore = useUserStore()

const nomProgramme = ref('')
const presentation = ref('')
const experience = ref('')
const justification = ref('')
const erreur = ref('')
const succes = ref(false)
const { t } = useI18n()

const libelleSupport = computed(() =>
  props.typeSupport === 'chaine_tv' ? t('media.demander_animation.cette_chaine') : t('media.demander_animation.cette_station'),
)

/** Les quatre champs sont obligatoires : la décision engage la gestion du support. */
const formulaireComplet = computed(() =>
  !!nomProgramme.value.trim()
  && !!presentation.value.trim()
  && !!experience.value.trim()
  && !!justification.value.trim(),
)

const reinitialiser = () => {
  nomProgramme.value = ''
  presentation.value = ''
  experience.value = ''
  justification.value = ''
  erreur.value = ''
  succes.value = false
}

watch(() => props.isOpen, (ouvert) => { if (ouvert) reinitialiser() })

const fermer = () => {
  if (chargement.value) return
  emit('close')
}

const soumettreFormulaire = async () => {
  if (!formulaireComplet.value) {
    erreur.value = t('media.demander_animation.requis')
    return
  }
  erreur.value = ''

  const donnees: DonneesProposition = {
    nom: nomProgramme.value.trim(),
    description: presentation.value.trim(),
    info_animateur: experience.value.trim(),
  }

  const res = await soumettre({
    type_objet: 'animation_programme',
    target_id: props.supportId,
    justification: justification.value.trim(),
    donnees,
  })

  if (res) {
    succes.value = true
    emit('soumis', res)
  }
  else {
    // Le message du serveur est repris tel quel : il porte les motifs métier.
    erreur.value = erreurApi.value || t('media.commentaires.erreur_envoi')
  }
}
</script>

<template>
  <AfricansModale
    :model-value="isOpen"
    :titre="t('media.demander_animation.titre')"
    :sous-titre="t('media.demander_animation.sous_titre', { nom: nomSupport })"
    icone="fa-solid fa-microphone"
    @update:model-value="fermer()"
  >
    <!-- Confirmation -->
    <div v-if="succes" class="flex flex-col items-center gap-3 py-6 text-center">
      <span class="grid size-14 place-items-center rounded-full bg-af-vert/10">
        <font-awesome-icon icon="fa-solid fa-microphone" class="text-2xl text-af-vert" />
      </span>
      <p class="text-base font-bold text-af-encre">{{ t('media.demander_animation.succes') }}</p>
      <p class="max-w-sm text-[14px]/[1.6] text-af-corps">
        <i18n-t keypath="media.proposition_support.succes_texte" scope="global">
          <template #attente><span class="font-bold">{{ t('media.proposition_support.en_attente_decision') }}</span></template>
          <template #nom>{{ nomSupport }}</template>
          <template #lien><NuxtLink to="/mon-compte/propositions-medias" class="font-bold text-af-chocolat underline">{{ t('media.proposition_support.vos_propositions') }}</NuxtLink></template>
        </i18n-t>
      </p>
    </div>

    <!-- Invitation à se connecter -->
    <div v-else-if="!userStore.accessToken" class="flex flex-col items-center gap-3 py-8 text-center">
      <font-awesome-icon icon="fa-solid fa-lock" class="text-3xl text-af-atone-2" />
      <p class="text-[14px]/[1.4] text-af-corps">{{ t('media.demander_animation.compte_requis') }}</p>
      <AfricansBouton vers="/login" variante="secondaire">{{ t('commun.actions.se_connecter') }}</AfricansBouton>
    </div>

    <form v-else id="form-animation-media" class="flex flex-col gap-5" @submit.prevent="soumettreFormulaire">
      <!-- FR-045 : conséquence majeure d'une acceptation, jamais repliée. -->
      <div class="flex gap-3 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3.5 text-[14px]/[1.6] text-af-encre">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="mt-0.5 shrink-0 text-af-live" />
        <div>
          <p class="font-bold">{{ t('media.demander_animation.avertissement_titre') }}</p>
          <i18n-t keypath="media.demander_animation.avertissement" tag="p" scope="global" class="mt-1">
            <template #codetenteur><span class="font-bold">{{ t('media.demander_animation.codetenteur', { nom: nomSupport }) }}</span></template>
            <template #support>{{ libelleSupport }}</template>
          </i18n-t>
        </div>
      </div>

      <AfricansChamp
        v-model="nomProgramme"
        :libelle="t('media.demander_animation.champ_nom')"
        :maxlength="350"
        :placeholder="t('media.demander_animation.champ_nom_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="presentation"
        :libelle="t('media.demander_animation.champ_presentation')"
        type="textarea"
        :lignes="5"
        :placeholder="t('media.demander_animation.champ_presentation_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="experience"
        :libelle="t('media.demander_animation.champ_experience')"
        type="textarea"
        :lignes="4"
        :placeholder="t('media.demander_animation.champ_experience_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="justification"
        :libelle="t('media.demander_animation.champ_justification')"
        type="textarea"
        :lignes="3"
        :placeholder="t('media.demander_animation.champ_justification_placeholder')"
        obligatoire
      />

      <p v-if="erreur" class="rounded-lg border border-af-live/20 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live">
        {{ erreur }}
      </p>
    </form>

    <template v-if="!succes && userStore.accessToken" #actions>
      <button
        type="button"
        class="text-base font-bold text-af-corps transition hover:opacity-70 disabled:opacity-50"
        :disabled="chargement"
        @click="fermer"
      >
        {{ t('commun.actions.annuler') }}
      </button>
      <AfricansBouton
        type="submit"
        form="form-animation-media"
        :desactive="chargement || !formulaireComplet"
        :tourne="chargement"
        :icone="chargement ? 'fa-solid fa-spinner' : 'fa-solid fa-microphone'"
      >
        {{ t('media.demander_animation.envoyer') }}

      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
