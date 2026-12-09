<script setup lang="ts">
/**
 * Proposition d'une idée de contenu à une chaîne ou une station (US6, FR-044).
 *
 * Une idée n'est **pas** un contenu : elle est adressée à l'équipe du support
 * visé, qui reste seule juge de la retenir. Même retenue, elle ne crée aucune
 * émission automatiquement : le formulaire le dit, pour ne pas laisser croire
 * à une publication.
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
const { t } = useI18n()

const titre = ref('')
const description = ref('')
const justification = ref('')
const erreur = ref('')
const succes = ref(false)

const libelleSupport = computed(() =>
  props.typeSupport === 'chaine_tv' ? t('media.proposer_idee.la_chaine') : t('media.proposer_idee.la_station'),
)

/** Le bouton d'envoi n'est actif qu'avec les trois champs obligatoires remplis. */
const formulaireComplet = computed(() =>
  !!titre.value.trim() && !!description.value.trim() && !!justification.value.trim(),
)

const reinitialiser = () => {
  titre.value = ''
  description.value = ''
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
    erreur.value = t('media.proposer_idee.requis')
    return
  }
  erreur.value = ''

  const donnees: DonneesProposition = {
    nom: titre.value.trim(),
    description: description.value.trim(),
  }

  const res = await soumettre({
    type_objet: 'idee_contenu',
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
    :titre="t('media.proposer_idee.titre')"
    :sous-titre="t('media.proposer_idee.sous_titre', { nom: nomSupport })"
    icone="fa-solid fa-lightbulb"
    @update:model-value="fermer()"
  >
    <!-- Confirmation -->
    <div v-if="succes" class="flex flex-col items-center gap-3 py-6 text-center">
      <span class="grid size-14 place-items-center rounded-full bg-af-vert/10">
        <font-awesome-icon icon="fa-solid fa-lightbulb" class="text-2xl text-af-vert" />
      </span>
      <p class="text-base font-bold text-af-encre">{{ t('media.proposer_idee.succes') }}</p>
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
      <p class="text-[14px]/[1.4] text-af-corps">{{ t('media.proposer_idee.compte_requis') }}</p>
      <AfricansBouton vers="/login" variante="secondaire">{{ t('commun.actions.se_connecter') }}</AfricansBouton>
    </div>

    <form v-else id="form-idee-media" class="flex flex-col gap-5" @submit.prevent="soumettreFormulaire">
      <!-- Ce que fait, et ne fait pas, une idée retenue. -->
      <p class="flex gap-3 rounded-lg border border-af-chocolat/20 bg-af-chocolat/5 px-4 py-3 text-[14px]/[1.6] text-af-corps">
        <font-awesome-icon icon="fa-solid fa-circle-info" class="mt-1 shrink-0 text-af-chocolat" />
        <i18n-t keypath="media.proposer_idee.info" tag="span" scope="global">
          <template #nom><span class="font-bold">{{ nomSupport }}</span></template>
          <template #support>{{ libelleSupport }}</template>
        </i18n-t>
      </p>

      <AfricansChamp
        v-model="titre"
        :libelle="t('media.proposer_idee.champ_titre')"
        :maxlength="350"
        :placeholder="t('media.proposer_idee.champ_titre_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="description"
        :libelle="t('media.proposer_idee.champ_description')"
        type="textarea"
        :lignes="5"
        :placeholder="t('media.proposer_idee.champ_description_placeholder')"
        obligatoire
      />

      <AfricansChamp
        v-model="justification"
        :libelle="t('media.proposer_idee.champ_justification')"
        type="textarea"
        :lignes="3"
        :placeholder="t('media.proposer_idee.champ_justification_placeholder')"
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
        form="form-idee-media"
        :desactive="chargement || !formulaireComplet"
        :tourne="chargement"
        :icone="chargement ? 'fa-solid fa-spinner' : 'fa-solid fa-lightbulb'"
      >
        {{ t('media.proposer_idee.envoyer') }}

      </AfricansBouton>
    </template>
  </AfricansModale>
</template>
