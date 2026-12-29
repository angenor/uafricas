<script setup lang="ts">
import { suggestionEnCours, type SuggestionModerateur } from '~/composables/useModerationAfrolang'
import BoutonRetour from './BoutonRetour.vue'

/** Les propositions que j'ai faites et celles qui me concernent, réponses attendues en tête. */
defineProps<{
  /** `null` : pas encore lues. */
  miennes: SuggestionModerateur[] | null
  connecte: boolean
  enCours: boolean
}>()
const emit = defineEmits<{
  fermer: []
  connexion: []
  repondre: [suggestion: SuggestionModerateur, accepte: boolean]
  retirer: [suggestion: SuggestionModerateur]
}>()

const { t } = useI18n()
const ETATS: Record<SuggestionModerateur['etat'], string> = {
  accord: 'etat_accord', en_attente: 'etat_examen', acceptee: 'etat_retenue', refusee: 'etat_refusee', declinee: 'etat_declinee',
}
const attendMaReponse = (s: SuggestionModerateur) => s.etat === 'accord' && s.pour_moi
</script>

<template>
  <div>
    <div class="ac-haut"><BoutonRetour @click="emit('fermer')">{{ t('afrolang.carte.toutes') }}</BoutonRetour></div>
    <h2>{{ t('afrolang.moderer.mes_propositions') }}</h2>

    <template v-if="!connecte">
      <p class="ac-ou">{{ t('afrolang.moderer.connexion') }}</p>
      <button type="button" class="ac-plein" @click="emit('connexion')">{{ t('commun.actions.se_connecter') }}</button>
    </template>
    <p v-else-if="!miennes" class="ac-ou" role="status">{{ t('commun.etats.chargement') }}</p>
    <p v-else-if="!miennes.length" class="ac-ou">{{ t('afrolang.moderer.vide') }}</p>

    <ul v-else class="ac-propositions">
      <li v-for="s in miennes" :key="s.id">
        <h3>{{ s.salle_titre }}</h3>
        <p v-if="!s.par_moi">{{ t('afrolang.moderer.invite', { auteur: s.auteur_nom ?? t('afrolang.moderer.un_membre') }) }}</p>
        <p v-else-if="!s.pour_moi">{{ t('afrolang.moderer.tu_as_propose', { nom: s.candidat_nom }) }}</p>
        <p class="ac-citation">{{ s.motivation }}</p>
        <div v-if="attendMaReponse(s)" class="ac-reponses">
          <button type="button" class="ac-plein" :disabled="enCours" @click="emit('repondre', s, true)">{{ t('afrolang.moderer.accepter') }}</button>
          <button type="button" class="ac-lien" :disabled="enCours" @click="emit('repondre', s, false)">{{ t('afrolang.moderer.decliner') }}</button>
        </div>
        <template v-else>
          <p class="ac-verdict" :class="s.etat">{{ t(`afrolang.moderer.${ETATS[s.etat]}`, { nom: s.candidat_nom }) }}</p>
          <p v-if="s.motif_refus">{{ t('afrolang.lexique.motif', { motif: s.motif_refus }) }}</p>
          <button v-if="suggestionEnCours(s)" type="button" class="ac-texte" :disabled="enCours" @click="emit('retirer', s)">{{ t('afrolang.moderer.retirer') }}</button>
        </template>
      </li>
    </ul>
  </div>
</template>
