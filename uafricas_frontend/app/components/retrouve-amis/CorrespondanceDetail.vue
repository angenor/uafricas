<script setup lang="ts">
import { MOTIFS_SIGNALEMENT, type MotifSignalement, type CoordonneesChoix, type EtatCorrespondance } from '~/composables/useRetrouvAmis'

interface ResumeAnonyme {
  initiales: string
  ville?: string
  periode?: string
  criteres_communs: string[]
}

interface CorrespondanceDetailProps {
  id: string
  avis_id: string
  score: number
  details_score: Record<string, number | string>
  etat: EtatCorrespondance
  type_cible: string
  mon_role: string
  resume_anonymise: ResumeAnonyme
  coordonnees_partagees?: Record<string, any> | null
  message_reponse?: string
  type_reponse_publique?: string
  created_at: string
  expire_at?: string
}

const props = defineProps<{
  correspondance: CorrespondanceDetailProps
}>()

const emit = defineEmits<{
  accepter: [id: string, coordonnees: CoordonneesChoix]
  refuser: [id: string]
  signaler: [avisId: string, motif: MotifSignalement, description: string]
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

// Etat du formulaire d'acceptation
const afficherAcceptation = ref(false)
const coordonnees = reactive<CoordonneesChoix>({
  email: true,
  telephone: false,
  messagerie: false,
})

// Etat du formulaire de signalement
const afficherSignalement = ref(false)
const motifSignalement = ref<MotifSignalement>('contenu_abusif')
const descriptionSignalement = ref('')

// Labels des criteres de score (clés de traduction)
const labelsCriteres: Record<string, string> = {
  nom: 'amis.criteres.nom',
  ecole: 'amis.criteres.ecole',
  ville: 'amis.criteres.ville',
  pays: 'commun.general.territoire',
  periode: 'amis.criteres.periode',
  source: 'amis.criteres.source',
  type_reponse: 'amis.criteres.type_reponse',
  type_relation: 'amis.criteres.relation',
  localite: 'amis.criteres.localite',
  localite_rencontre: 'amis.criteres.localite',
  ecole_rencontre: 'amis.criteres.ecole',
  ville_rencontre: 'amis.criteres.ville',
  description: 'commun.general.description',
  description_physique: 'amis.criteres.physique',
  surnom: 'amis.criteres.surnom',
  genre: 'amis.criteres.genre',
  genre_recherche: 'amis.criteres.genre',
  comment_connu: 'amis.criteres.comment_connu',
  prenom: 'amis.criteres.prenom',
  nom_recherche: 'amis.criteres.nom_recherche',
}

/** Convertit une cle snake_case en label lisible */
const labelCritere = (cle: string): string => {
  if (labelsCriteres[cle]) return t(labelsCriteres[cle])
  return cle.replace(/_/g, ' ').replace(/^\w/, c => c.toUpperCase())
}

/** Labels lisibles pour les valeurs textuelles du score */
const labelsValeurs: Record<string, string> = {
  reponse_publique: 'amis.criteres.v_reponse_publique',
  je_suis_cette_personne: 'amis.reponse.types.je_suis_label',
  je_la_connais: 'amis.reponse.types.je_la_connais_label',
  jai_des_informations: 'amis.reponse.types.informations_label',
  avis: 'amis.criteres.v_avis',
  profil: 'amis.criteres.v_profil',
}

/** Convertit une valeur snake_case en label lisible */
const labelValeur = (val: string | number): string => {
  if (typeof val === 'number') return `${val}%`
  if (labelsValeurs[val]) return t(labelsValeurs[val])
  return val.replace(/_/g, ' ').replace(/^\w/, c => c.toUpperCase())
}

// Couleur du score individuel
const couleurBarre = (valeur: number): string => {
  if (valeur >= 80) return 'bg-af-vert/50'
  if (valeur >= 60) return 'bg-af-chocolat/50'
  if (valeur >= 40) return 'bg-af-chocolat/50'
  return 'bg-af-live'
}

// Classes CSS pour les etats
const etatClasses = computed(() => {
  const classes: Record<string, string> = {
    en_attente: 'bg-af-chocolat/10 text-af-chocolat border-af-chocolat/20',
    acceptee_a: 'bg-af-chocolat/10 text-af-chocolat border-af-chocolat/20',
    acceptee_b: 'bg-af-chocolat/10 text-af-chocolat border-af-chocolat/20',
    mutuelle: 'bg-af-vert/10 text-af-vert border-af-vert/30',
    declinee: 'bg-af-live/10 text-af-live border-af-live/30',
    archivee: 'bg-af-fond text-af-atone border-af-bordure',
  }
  return classes[props.correspondance.etat] || 'bg-af-fond text-af-atone border-af-bordure'
})

const etatLabel = computed(() => {
  const labels: Record<string, string> = {
    en_attente: 'amis.etats_correspondance.en_attente',
    acceptee_a: 'amis.etats_correspondance.acceptee_a',
    acceptee_b: 'amis.detail.acceptee_autre_partie',
    mutuelle: 'amis.detail.contact_mutuel',
    declinee: 'amis.etats_correspondance.declinee',
    archivee: 'amis.etats_correspondance.archivee',
  }
  const cle = labels[props.correspondance.etat]
  return cle ? t(cle) : props.correspondance.etat
})

// Timeline des etats (`label` = clé de traduction)
const etatsTimeline: { etat: EtatCorrespondance; label: string }[] = [
  { etat: 'en_attente', label: 'amis.detail.etape_creation' },
  { etat: 'acceptee_a', label: 'amis.detail.etape_acceptation_a' },
  { etat: 'acceptee_b', label: 'amis.detail.etape_acceptation_b' },
  { etat: 'mutuelle', label: 'amis.detail.contact_mutuel' },
]

const indexEtatActuel = computed(() => {
  if (props.correspondance.etat === 'declinee' || props.correspondance.etat === 'archivee') return -1
  return etatsTimeline.findIndex(e => e.etat === props.correspondance.etat)
})

// Peut-on agir sur cette correspondance ?
const peutAgir = computed(() => {
  const etat = props.correspondance.etat
  return etat === 'en_attente'
    || (etat === 'acceptee_a' && props.correspondance.mon_role !== 'auteur')
    || (etat === 'acceptee_b' && props.correspondance.mon_role === 'auteur')
})

// Au moins une coordonnee selectionnee
const coordonneesValides = computed(() => {
  return coordonnees.email || coordonnees.telephone || coordonnees.messagerie
})

// Actions
const onAccepter = () => {
  if (!coordonneesValides.value) return
  emit('accepter', props.correspondance.id, { ...coordonnees })
  afficherAcceptation.value = false
}

const onRefuser = () => {
  emit('refuser', props.correspondance.id)
}

const onSignaler = () => {
  emit('signaler', props.correspondance.avis_id, motifSignalement.value, descriptionSignalement.value)
  afficherSignalement.value = false
  descriptionSignalement.value = ''
}

// Le message de reponse est ecrit par la cible (le repondeur).
// L'auteur de l'avis le recoit ; la cible l'a envoye.
const estMessageRecu = computed(() => props.correspondance.mon_role === 'auteur')

// Jours restants avant expiration (negatif si deja expiree)
const joursAvantExpiration = computed<number | null>(() => {
  if (!props.correspondance.expire_at) return null
  const diffMs = new Date(props.correspondance.expire_at).getTime() - Date.now()
  return Math.ceil(diffMs / 86_400_000)
})

const estExpiree = computed(() => joursAvantExpiration.value !== null && joursAvantExpiration.value <= 0)
</script>

<template>
  <div class="bg-white rounded-2xl shadow-md border border-af-bordure overflow-hidden">
    <!-- En-tete -->
    <div class="bg-linear-to-r from-af-chocolat/5 to-af-chocolat/5 p-6 border-b border-af-bordure">
      <div class="flex flex-wrap items-center gap-4">
        <!-- Initiales -->
        <div class="w-16 h-16 rounded-full bg-af-chocolat text-white font-bold flex items-center justify-center text-xl shadow-sm shrink-0">
          {{ correspondance.resume_anonymise.initiales }}
        </div>
        <div class="flex-1 min-w-0">
          <div class="flex flex-wrap items-center gap-2 mb-1">
            <RetrouveAmisScoreBadge :score="correspondance.score" taille="lg" />
            <span
              class="text-xs px-3 py-1 rounded-full font-medium border"
              :class="etatClasses"
            >
              {{ etatLabel }}
            </span>
            <span
              class="text-xs px-2 py-0.5 rounded-full font-medium"
              :class="correspondance.type_cible === 'avis'
                ? 'bg-af-chocolat/5 text-af-chocolat'
                : 'bg-af-vert/10 text-af-vert'"
            >
              {{ correspondance.type_cible === 'avis' ? t('amis.detail.via_avis') : t('amis.detail.via_profil') }}
            </span>
            <span
              class="text-xs px-2 py-0.5 rounded-full font-medium"
              :class="correspondance.mon_role === 'auteur'
                ? 'bg-af-chocolat/10 text-af-chocolat'
                : 'bg-af-fond text-af-corps'"
            >
              {{ correspondance.mon_role === 'auteur' ? t('amis.detail.vous_auteur') : t('amis.detail.vous_cible') }}
            </span>
          </div>
          <p class="text-sm text-af-atone">
            {{ t('amis.detail.creee_le', { date: formaterDate(correspondance.created_at) }) }}
          </p>
        </div>
      </div>
    </div>

    <div class="p-6 space-y-8">
      <!-- Detail du score -->
      <section>
        <h3 class="text-lg font-semibold text-af-encre mb-4">
          <font-awesome-icon :icon="['fas', 'chart-bar']" class="mr-2 text-af-chocolat" />
          {{ t('amis.detail.detail_score') }}
        </h3>
        <div class="space-y-3">
          <div
            v-for="(valeur, critere) in correspondance.details_score"
            :key="critere"
            class="flex items-center gap-4"
          >
            <span class="text-sm text-af-corps w-28 shrink-0">
              {{ labelCritere(critere as string) }}
            </span>
            <!-- Valeur numerique : barre de progression -->
            <template v-if="typeof valeur === 'number'">
              <div class="flex-1 h-3 bg-af-fond rounded-full overflow-hidden">
                <div
                  class="h-full rounded-full transition-all duration-500"
                  :class="couleurBarre(valeur)"
                  :style="{ width: `${valeur}%` }"
                />
              </div>
              <span class="text-sm font-medium text-af-corps w-12 text-right">{{ valeur }}%</span>
            </template>
            <!-- Valeur textuelle : badge lisible -->
            <template v-else>
              <span class="text-sm font-medium text-af-corps px-3 py-1 bg-af-fond rounded-full">
                {{ labelValeur(valeur) }}
              </span>
            </template>
          </div>
        </div>
      </section>

      <!-- Message de reponse publique (recu par l'auteur, envoye par la cible) -->
      <section v-if="correspondance.message_reponse">
        <h3 class="text-lg font-semibold text-af-encre mb-4">
          <font-awesome-icon :icon="['fas', estMessageRecu ? 'comment-dots' : 'paper-plane']" class="mr-2 text-af-chocolat" />
          {{ estMessageRecu ? t('amis.detail.message_recu') : t('amis.detail.message_envoye') }}
        </h3>
        <div
          class="border rounded-lg p-5"
          :class="estMessageRecu ? 'bg-af-chocolat/5 border-af-chocolat/20' : 'bg-af-vert/5 border-af-vert/30'"
        >
          <div v-if="correspondance.type_reponse_publique" class="mb-3">
            <span
              class="text-xs px-3 py-1 rounded-full font-medium"
              :class="estMessageRecu ? 'bg-af-chocolat/10 text-af-chocolat' : 'bg-af-vert/10 text-af-vert'"
            >
              {{ labelValeur(correspondance.type_reponse_publique) }}
            </span>
          </div>
          <p class="text-af-corps leading-relaxed whitespace-pre-line">{{ correspondance.message_reponse }}</p>
        </div>
      </section>

      <!-- Timeline -->
      <section>
        <h3 class="text-lg font-semibold text-af-encre mb-4">
          <font-awesome-icon :icon="['fas', 'timeline']" class="mr-2 text-af-chocolat" />
          {{ t('amis.detail.progression') }}
        </h3>
        <div v-if="correspondance.etat === 'declinee' || correspondance.etat === 'archivee'" class="flex items-center gap-3 p-4 rounded-lg bg-af-fond border border-af-bordure">
          <font-awesome-icon
            :icon="['fas', correspondance.etat === 'declinee' ? 'xmark-circle' : 'archive']"
            class="text-lg"
            :class="correspondance.etat === 'declinee' ? 'text-af-live' : 'text-af-atone-2'"
          />
          <span class="text-sm text-af-corps">
            {{ correspondance.etat === 'declinee' ? t('amis.detail.a_ete_declinee') : t('amis.detail.a_ete_archivee') }}
          </span>
        </div>
        <div v-else class="flex items-center gap-0">
          <template v-for="(etape, idx) in etatsTimeline" :key="etape.etat">
            <!-- Point -->
            <div class="flex flex-col items-center">
              <div
                class="w-8 h-8 rounded-full flex items-center justify-center text-xs font-bold border-2 transition-colors"
                :class="idx <= indexEtatActuel
                  ? 'bg-af-chocolat border-af-chocolat text-white'
                  : 'bg-white border-af-bordure text-af-atone-2'"
              >
                <font-awesome-icon
                  v-if="idx <= indexEtatActuel"
                  :icon="['fas', 'check']"
                  class="text-xs"
                />
                <span v-else>{{ idx + 1 }}</span>
              </div>
              <span
                class="text-xs mt-2 text-center max-w-20"
                :class="idx <= indexEtatActuel ? 'text-af-chocolat font-medium' : 'text-af-atone-2'"
              >
                {{ t(etape.label) }}
              </span>
            </div>
            <!-- Ligne entre les points -->
            <div
              v-if="idx < etatsTimeline.length - 1"
              class="flex-1 h-0.5 mb-6 mx-1"
              :class="idx < indexEtatActuel ? 'bg-af-chocolat' : 'bg-af-bordure'"
            />
          </template>
        </div>
      </section>

      <!-- Resume anonymise -->
      <section v-if="correspondance.resume_anonymise.ville || correspondance.resume_anonymise.periode || correspondance.resume_anonymise.criteres_communs?.length">
        <h3 class="text-lg font-semibold text-af-encre mb-4">
          <font-awesome-icon :icon="['fas', 'user-secret']" class="mr-2 text-af-chocolat" />
          {{ t('amis.detail.resume_anonymise') }}
        </h3>
        <div class="bg-af-fond rounded-lg p-4 space-y-2">
          <p v-if="correspondance.resume_anonymise.ville" class="text-sm text-af-corps">
            <font-awesome-icon :icon="['fas', 'location-dot']" class="w-4 mr-2 text-af-vert" />
            {{ correspondance.resume_anonymise.ville }}
          </p>
          <p v-if="correspondance.resume_anonymise.periode" class="text-sm text-af-corps">
            <font-awesome-icon :icon="['fas', 'calendar']" class="w-4 mr-2 text-af-chocolat" />
            {{ correspondance.resume_anonymise.periode }}
          </p>
          <div v-if="correspondance.resume_anonymise.criteres_communs?.length" class="flex flex-wrap gap-2 mt-2">
            <span
              v-for="c in correspondance.resume_anonymise.criteres_communs"
              :key="c"
              class="text-xs px-2.5 py-1 rounded-full bg-af-vert/10 text-af-vert font-medium"
            >
              {{ c }}
            </span>
          </div>
        </div>
      </section>

      <!-- Coordonnees partagees (etat mutuelle) -->
      <section v-if="correspondance.etat === 'mutuelle' && correspondance.coordonnees_partagees">
        <h3 class="text-lg font-semibold text-af-vert mb-4">
          <font-awesome-icon :icon="['fas', 'address-book']" class="mr-2" />
          {{ t('amis.detail.coordonnees_partagees') }}
        </h3>
        <div class="bg-af-vert/5 border border-af-vert/30 rounded-lg p-5 space-y-3">
          <a
            v-if="correspondance.coordonnees_partagees.email"
            :href="`mailto:${correspondance.coordonnees_partagees.email}`"
            class="flex items-center gap-3 group"
          >
            <font-awesome-icon :icon="['fas', 'envelope']" class="text-af-vert w-5" />
            <span class="text-sm text-af-encre group-hover:text-af-vert group-hover:underline">{{ correspondance.coordonnees_partagees.email }}</span>
          </a>
          <a
            v-if="correspondance.coordonnees_partagees.telephone"
            :href="`tel:${correspondance.coordonnees_partagees.telephone}`"
            class="flex items-center gap-3 group"
          >
            <font-awesome-icon :icon="['fas', 'phone']" class="text-af-vert w-5" />
            <span class="text-sm text-af-encre group-hover:text-af-vert group-hover:underline">{{ correspondance.coordonnees_partagees.telephone }}</span>
          </a>
          <NuxtLink
            v-if="correspondance.coordonnees_partagees.messagerie && correspondance.coordonnees_partagees.messagerie_utilisateur_id"
            :to="`/profil/${correspondance.coordonnees_partagees.messagerie_utilisateur_id}`"
            class="flex items-center gap-3 group"
          >
            <font-awesome-icon :icon="['fas', 'comment-dots']" class="text-af-vert w-5" />
            <span class="text-sm text-af-encre group-hover:text-af-vert group-hover:underline">{{ t('amis.detail.contacter_messagerie') }}</span>
          </NuxtLink>
        </div>
      </section>

      <!-- Actions : Accepter / Refuser -->
      <section v-if="peutAgir" class="border-t border-af-bordure pt-6">
        <div v-if="!afficherAcceptation" class="flex items-center gap-4">
          <button
            class="px-6 py-2.5 bg-af-vert text-white font-medium rounded-lg hover:bg-af-vert transition-colors cursor-pointer"
            @click="afficherAcceptation = true"
          >
            <font-awesome-icon :icon="['fas', 'handshake']" class="mr-2" />
            {{ t('amis.detail.accepter') }}
          </button>
          <button
            class="px-6 py-2.5 bg-white text-af-live font-medium rounded-lg border border-af-live/30 hover:bg-af-live/5 transition-colors cursor-pointer"
            @click="onRefuser"
          >
            <font-awesome-icon :icon="['fas', 'xmark']" class="mr-2" />
            {{ t('amis.detail.refuser') }}
          </button>
        </div>

        <!-- Formulaire d'acceptation inline -->
        <div v-else class="bg-af-vert/5 border border-af-vert/30 rounded-lg p-5">
          <h4 class="text-sm font-semibold text-af-vert mb-3">
            {{ t('amis.detail.choisir_coordonnees') }}
          </h4>
          <div class="space-y-2 mb-4">
            <label class="flex items-center gap-3 cursor-pointer">
              <input
                v-model="coordonnees.email"
                type="checkbox"
                class="w-4 h-4 accent-af-vert"
              />
              <font-awesome-icon :icon="['fas', 'envelope']" class="text-af-vert w-4" />
              <span class="text-sm text-af-corps">{{ t('amis.detail.email') }}</span>
            </label>
            <label class="flex items-center gap-3 cursor-pointer">
              <input
                v-model="coordonnees.telephone"
                type="checkbox"
                class="w-4 h-4 accent-af-vert"
              />
              <font-awesome-icon :icon="['fas', 'phone']" class="text-af-vert w-4" />
              <span class="text-sm text-af-corps">{{ t('amis.detail.telephone') }}</span>
            </label>
            <label class="flex items-center gap-3 cursor-pointer">
              <input
                v-model="coordonnees.messagerie"
                type="checkbox"
                class="w-4 h-4 accent-af-vert"
              />
              <font-awesome-icon :icon="['fas', 'comment-dots']" class="text-af-vert w-4" />
              <span class="text-sm text-af-corps">{{ t('amis.detail.messagerie') }}</span>
            </label>
          </div>
          <p v-if="!coordonneesValides" class="text-xs text-af-live mb-3">
            {{ t('amis.detail.au_moins_une') }}
          </p>
          <div class="flex items-center gap-3">
            <button
              class="px-5 py-2 bg-af-vert text-white text-sm font-medium rounded-lg hover:bg-af-vert transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              :disabled="!coordonneesValides"
              @click="onAccepter"
            >
              {{ t('amis.detail.confirmer_acceptation') }}
            </button>
            <button
              class="px-5 py-2 text-sm text-af-corps hover:text-af-encre transition-colors cursor-pointer"
              @click="afficherAcceptation = false"
            >
              {{ t('commun.actions.annuler') }}
            </button>
          </div>
        </div>
      </section>

      <!-- Expiration -->
      <div
        v-if="correspondance.expire_at"
        class="flex items-center text-sm"
        :class="estExpiree ? 'text-af-live' : 'text-af-atone-2'"
      >
        <font-awesome-icon :icon="['fas', 'clock']" class="w-4 mr-2" />
        <span v-if="estExpiree">{{ t('amis.detail.expiree_le', { date: formaterDate(correspondance.expire_at) }) }}</span>
        <span v-else>
          {{ t('amis.correspondance_carte.expire_le', { date: formaterDate(correspondance.expire_at) }) }}
          <span class="text-af-atone-2">{{ t('amis.detail.dans_jours', joursAvantExpiration ?? 0) }}</span>
        </span>
      </div>

      <!-- Signalement -->
      <section class="border-t border-af-bordure pt-4">
        <button
          v-if="!afficherSignalement"
          class="text-xs text-af-atone-2 hover:text-af-live transition-colors cursor-pointer"
          @click="afficherSignalement = true"
        >
          <font-awesome-icon :icon="['fas', 'flag']" class="mr-1" />
          {{ t('amis.retrait.signaler') }}
        </button>

        <div v-else class="bg-af-live/5 border border-af-live/30 rounded-lg p-5 mt-2">
          <h4 class="text-sm font-semibold text-af-live mb-3">{{ t('amis.retrait.signaler') }}</h4>
          <div class="space-y-3">
            <select
              v-model="motifSignalement"
              class="w-full px-3 py-2 bg-white border border-af-live/30 rounded-lg text-sm text-af-corps focus:outline-none focus:ring-2 focus:ring-af-live focus:border-af-live"
            >
              <option v-for="m in MOTIFS_SIGNALEMENT" :key="m.value" :value="m.value">
                {{ t(m.label) }}
              </option>
            </select>
            <textarea
              v-model="descriptionSignalement"
              rows="3"
              :placeholder="t('amis.detail.description_optionnelle')"
              class="w-full px-3 py-2 bg-white border border-af-live/30 rounded-lg text-sm text-af-corps resize-none focus:outline-none focus:ring-2 focus:ring-af-live focus:border-af-live"
            />
            <div class="flex items-center gap-3">
              <button
                class="px-4 py-2 bg-af-live text-white text-sm font-medium rounded-lg hover:opacity-90 transition-colors cursor-pointer"
                @click="onSignaler"
              >
                {{ t('amis.retrait.envoyer_signalement') }}
              </button>
              <button
                class="px-4 py-2 text-sm text-af-corps hover:text-af-encre transition-colors cursor-pointer"
                @click="afficherSignalement = false"
              >
                {{ t('commun.actions.annuler') }}
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
