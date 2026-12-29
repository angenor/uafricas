<script setup lang="ts">
import { messageErreurLexique } from '~/composables/useLexique'
import { LIMITES_MODERATION, suggestionEnCours, type MembreTrouve, type SuggestionModerateur } from '~/composables/useModerationAfrolang'
import type { DonneesCarte, LangueCarte, SalleCarte } from './donnees'
import BoutonRetour from './BoutonRetour.vue'
import ChoixMembre from './ChoixMembre.vue'

/**
 * Se proposer, ou proposer un membre, pour modérer une à cinq salles. Pendant la
 * saisie, toucher une langue sur la carte ajoute ou retire sa salle (`basculer`).
 */
const props = defineProps<{
  donnees: DonneesCarte
  salles: Map<string, SalleCarte>
  miennes: SuggestionModerateur[]
  /** Langue d'où l'on vient : sa salle est choisie d'avance. */
  depart: LangueCarte | null
  connecte: boolean
}>()
const emit = defineEmits<{ fermer: [], envoye: [], connexion: [] }>()

const { t, locale } = useI18n()
const { proposer } = useModerationAfrolang()

const formulaire = useTemplateRef<HTMLElement>('formulaire')
const qui = ref<'moi' | 'autre'>('moi')
const autre = computed(() => qui.value === 'autre')
const membre = ref<MembreTrouve | null>(null)
const recherche = ref('')
const pourquoi = ref('')
/** Écrites en français : c'est l'équipe qui les lit. */
const MOMENTS = [['semaine', 'En semaine'], ['soir', 'Le soir'], ['weekend', 'Le week-end']] as const
const moments = ref<string[]>([])
const enCours = ref(false)
const faute = ref<{ champ: 'membre' | 'salle' | 'raison' | 'envoi', texte: string } | null>(null)
const fait = ref<{ nom: string, salles: string } | null>(null)

const dejaProposees = computed(() => new Set(props.miennes.filter(suggestionEnCours).map(s => s.salle_id)))
const codes = ref<string[]>(props.depart && props.salles.has(props.depart.code) ? [props.depart.code] : [])
const choisies = computed(() => codes.value.map(c => props.donnees.parCode.get(c)!))
const complet = computed(() => codes.value.length >= LIMITES_MODERATION.salles)
const proposable = (l: LangueCarte) => {
  const salle = props.salles.get(l.code)
  return !!salle && !codes.value.includes(l.code) && !dejaProposees.value.has(salle.id)
}

/** Les salles qui répondent à la recherche ; sans recherche, les plus proches de la dernière choisie. */
const suggestions = computed(() => {
  if (complet.value) return []
  const q = recherche.value.trim().normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const libres = props.donnees.langues.filter(proposable)
  if (q) {
    return libres.filter(l => l.nomCle.startsWith(q) || l.cle.includes(` ${q}`))
      .sort((a, b) => a.nom.localeCompare(b.nom)).slice(0, 6)
  }
  const derniere = choisies.value.at(-1)
  if (!derniere) return []
  const loin = (l: LangueCarte) => (l.x - derniere.x) ** 2 + (l.y - derniere.y) ** 2
  return libres.filter(l => l.diaspora === derniere.diaspora).sort((a, b) => loin(a) - loin(b)).slice(0, 3)
})

const enListe = (noms: string[]) => new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(noms)
const question = computed(() =>
  choisies.value.length > 1
    ? t('afrolang.moderer.question_salles')
    : choisies.value[0]
      ? t('afrolang.moderer.question_salle', { nom: choisies.value[0].nom })
      : t('afrolang.moderer.question'))

function signaler(champ: NonNullable<typeof faute.value>['champ'], texte: string, cible?: string) {
  faute.value = { champ, texte }
  nextTick(() => formulaire.value?.querySelector<HTMLElement>(cible ?? '.ac-faute')?.focus())
}
watch([qui, membre, recherche, pourquoi], () => { faute.value = null })

function basculer(code: string) {
  if (fait.value || !props.connecte) return
  const l = props.donnees.parCode.get(code)
  if (!l) return
  faute.value = null
  if (codes.value.includes(code)) codes.value = codes.value.filter(c => c !== code)
  else if (!props.salles.has(code)) signaler('salle', t('afrolang.moderer.sans_salle', { nom: l.nom }))
  else if (!proposable(l)) signaler('salle', t('afrolang.moderer.deja', { nom: l.nom }))
  else if (complet.value) signaler('salle', t('afrolang.moderer.max', { max: LIMITES_MODERATION.salles }))
  else {
    codes.value = [...codes.value, code]
    recherche.value = ''
  }
}
function ajouter(code: string) {
  basculer(code)
  nextTick(() => document.getElementById('ac-salle')?.focus({ preventScroll: true }))
}

async function envoyer() {
  if (enCours.value) return
  if (autre.value && !membre.value) return signaler('membre', t('afrolang.moderer.faute_membre'), '#ac-membre')
  if (!codes.value.length) return signaler('salle', t('afrolang.moderer.faute_salle'), '#ac-salle')
  if (pourquoi.value.trim().length < LIMITES_MODERATION.motivationMin) return signaler('raison', t('afrolang.moderer.faute_raison'), '#ac-raison')
  enCours.value = true
  faute.value = null
  try {
    await proposer({
      candidat_id: autre.value ? membre.value!.id : undefined,
      salles: codes.value.map(c => props.salles.get(c)!.id),
      motivation: pourquoi.value,
      disponibilite: autre.value ? undefined : moments.value.join(', '),
    })
    fait.value = {
      nom: autre.value ? `${membre.value!.prenom} ${membre.value!.nom}` : '',
      salles: enListe(choisies.value.map(l => l.nom)),
    }
    emit('envoye')
  }
  catch (e: unknown) {
    signaler('envoi', messageErreurLexique(e) ?? t('commun.etats.erreur_generique'))
  }
  finally {
    enCours.value = false
  }
}

defineExpose({ basculer })
</script>

<template>
  <div>
    <div class="ac-haut"><BoutonRetour @click="emit('fermer')">{{ depart?.nom ?? t('afrolang.carte.toutes') }}</BoutonRetour></div>

    <template v-if="fait">
      <h2>{{ fait.nom ? t('afrolang.moderer.merci_autre', { nom: fait.nom }) : t('afrolang.moderer.merci_moi') }}</h2>
      <p class="ac-ou">{{ fait.salles }}</p>
      <ol class="ac-suite">
        <li v-if="fait.nom">{{ t('afrolang.moderer.suite_accord', { nom: fait.nom }) }}</li>
        <li>{{ t('afrolang.moderer.suite_equipe') }}</li>
        <li>{{ t(fait.nom ? 'afrolang.moderer.suite_reponse_autre' : 'afrolang.moderer.suite_reponse_moi') }}</li>
      </ol>
      <button type="button" class="ac-plein" @click="emit('fermer')">{{ t(depart ? 'afrolang.moderer.revenir_langue' : 'afrolang.moderer.revenir_carte') }}</button>
    </template>

    <template v-else>
      <h2>{{ question }}</h2>
      <p class="ac-ou">{{ t('afrolang.moderer.intro') }}</p>

      <template v-if="!connecte">
        <p class="ac-ou">{{ t('afrolang.moderer.connexion') }}</p>
        <button type="button" class="ac-plein" @click="emit('connexion')">{{ t('commun.actions.se_connecter') }}</button>
      </template>

      <form v-else ref="formulaire" class="ac-mod" novalidate @submit.prevent="envoyer">
        <fieldset>
          <legend>{{ t('afrolang.moderer.je_propose') }}</legend>
          <div class="ac-deux">
            <label><input v-model="qui" type="radio" name="ac-qui" value="moi">{{ t('afrolang.moderer.moi') }}</label>
            <label><input v-model="qui" type="radio" name="ac-qui" value="autre">{{ t('afrolang.moderer.un_autre') }}</label>
          </div>
        </fieldset>

        <template v-if="autre">
          <label class="ac-legende" for="ac-membre">{{ t('afrolang.moderer.membre') }}</label>
          <ChoixMembre id="ac-membre" v-model="membre" />
          <p class="ac-aide">{{ t('afrolang.moderer.membre_aide') }}</p>
          <p v-if="faute?.champ === 'membre'" class="ac-faute" role="alert">{{ faute.texte }}</p>
        </template>

        <label class="ac-legende" for="ac-salle">{{ t(choisies.length > 1 ? 'afrolang.moderer.les_salles' : 'afrolang.moderer.la_salle') }}</label>
        <p v-if="choisies.length" class="ac-jetons">
          <button v-for="l in choisies" :key="l.code" type="button" class="ac-jeton ac-prise" :aria-label="t('afrolang.moderer.retirer_salle', { nom: l.nom })" @click="ajouter(l.code)">
            {{ l.nom }}
            <svg width="12" height="12" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M2 2l10 10M12 2L2 12" /></svg>
          </button>
        </p>
        <input
          v-if="!complet"
          id="ac-salle"
          v-model="recherche"
          type="text"
          autocomplete="off"
          :placeholder="t(choisies.length ? 'afrolang.moderer.ajouter_autre' : 'afrolang.carte.chercher')"
          @keydown.enter.prevent="recherche.trim() && suggestions[0] && ajouter(suggestions[0].code)"
        >
        <p v-if="complet" class="ac-aide">{{ t('afrolang.moderer.max', { max: LIMITES_MODERATION.salles }) }}</p>
        <p v-else-if="suggestions.length" class="ac-jetons ac-propos">
          <button v-for="l in suggestions" :key="l.code" type="button" class="ac-jeton" :aria-label="t('afrolang.moderer.ajouter_salle', { nom: l.nom })" @click="ajouter(l.code)">+ {{ l.nom }}</button>
        </p>
        <p v-else-if="recherche.trim()" class="ac-aide">{{ t('afrolang.moderer.aucune_salle') }}</p>
        <p v-if="faute?.champ === 'salle'" class="ac-faute" role="alert">{{ faute.texte }}</p>

        <label class="ac-legende" for="ac-raison">{{ t(autre ? 'afrolang.moderer.pourquoi_autre' : 'afrolang.moderer.pourquoi_moi') }}</label>
        <textarea id="ac-raison" v-model="pourquoi" rows="3" :maxlength="LIMITES_MODERATION.motivation" :placeholder="t(autre ? 'afrolang.moderer.exemple_autre' : 'afrolang.moderer.exemple_moi')" />
        <p v-if="faute?.champ === 'raison'" class="ac-faute" role="alert">{{ faute.texte }}</p>

        <fieldset v-if="!autre">
          <legend>{{ t('afrolang.moderer.quand') }}</legend>
          <div class="ac-jetons">
            <label v-for="[cle, valeur] in MOMENTS" :key="cle" class="ac-jeton"><input v-model="moments" type="checkbox" :value="valeur">{{ t(`afrolang.moderer.quand_${cle}`) }}</label>
          </div>
        </fieldset>

        <p v-if="faute?.champ === 'envoi'" class="ac-faute" role="alert" tabindex="-1">{{ faute.texte }}</p>
        <button class="ac-plein" :disabled="enCours">{{ enCours ? t('commun.etats.envoi') : t('afrolang.moderer.envoyer') }}</button>
      </form>
    </template>
  </div>
</template>
