<script setup lang="ts">
import RencontreHabillage from '~/components/jeu/voyage/RencontreHabillage.vue'
import type { DecorArriveeAPI } from '~/composables/useTourAfrique'
/**
 * L'écran de jeu, commun aux cadres libre, entraînement, défi et duel différé
 * (feature 013). Seuls changent la composition de la série et ce que le
 * résultat rapporte : le déroulé est le même.
 *
 *   suivante → épreuve + minuteur → répondre → correction → suivante → … → bilan
 *
 * Trois points tenus par le serveur, que cette page ne fait que refléter :
 *  - la bonne réponse n'arrive qu'avec la correction ;
 *  - le temps court depuis l'instant où le serveur a délivré l'épreuve ;
 *  - demander la suivante sans avoir répondu ENREGISTRE l'absence de réponse.
 *    Recharger la page ne permet donc pas de revoir une question : on reprend à
 *    la suivante.
 */
import {
  estRefusEntrainement,
  messageErreurJeu,
  type CorrectionAPI,
  type PartieAPI,
  type PresentationAPI,
  type ReponseJoueur,
} from '~/composables/useJeu'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'
import type { IssueReponse } from '~/composables/useJeu'

definePageMeta({ layout: false, middleware: 'auth' })

const { t } = useI18n()
useHead({ title: () => t('jeu.titre_page', { titre: t('jeu.partie.partie') }) })

const route = useRoute()
const id = computed(() => String(route.params.id))

const { obtenirPartie, suivante, repondre, acheterIndice, declarerInjouable, creerPartie, listerModules } = useJeu()
const { lancerEtape, decor: chargerDecor } = useTourAfrique()
/**
 * Décor du pays d'une étape du Tour (feature 025) : un habitant pose chaque
 * épreuve sur la photo floutée du pays. Ni souvenir ni langue : ils viennent
 * avec le bilan. Un décor qui ne charge pas laisse l'écran ordinaire.
 */
const decorEtape = ref<DecorArriveeAPI | null>(null)
const { sonActif, basculerSon, jouer } = useSonsJeu()

const partie = ref<PartieAPI | null>(null)
const presentation = ref<PresentationAPI | null>(null)
const correction = ref<CorrectionAPI | null>(null)
const choix = ref<number | null>(null)
const chargement = ref(true)
const envoi = ref(false)
const erreur = ref('')
/** L'épreuve précédente a été comptée sans réponse (rechargement, abandon). */
const repriseSignalee = ref(false)

// ── Écran de partie plein écran ────────────────────────────────────────────
/** Choix multiple : proposition touchée, pas encore validée. */
const selection = ref<number | null>(null)
/** La carte d'épreuve : valide elle-même les réponses carte, ordre et paires. */
const carte = ref<{ valider: () => void, pret: boolean } | null>(null)
/** Issue de chaque épreuve jouée pendant cette visite, par rang. */
const issues = ref<Record<number, IssueReponse>>({})
/** Score de la partie, tenu à jour à chaque correction. */
const scorePartie = ref(0)
const quitterOuvert = ref(false)

const enJeu = computed(() => !termine.value && presentation.value?.epreuve != null)
const pret = computed(() => carte.value?.pret ?? false)
const libelleCadre = computed(() => {
  switch (partie.value?.cadre) {
    case 'entrainement': return 'Entraînement, sans score'
    case 'defi': return 'Défi'
    case 'duel': return 'Duel'
    case 'etape': return partie.value?.pays_etape?.nom ? `Étape : ${partie.value.pays_etape.nom}` : 'Étape du Tour'
    default: return libelleModule.value
  }
})
/** Où mène la croix : la page d'où l'on vient le plus probablement. */
const destinationSortie = computed(() => {
  if (estEtape.value) return partie.value?.pays_etape?.iso ? `/activites/tour-afrique?arrivee=${partie.value.pays_etape.iso.toLowerCase()}` : '/activites/tour-afrique'
  if (partie.value?.module) return `/activites/${partie.value.module}`
  return '/activites'
})

const termine = computed(() => partie.value != null && partie.value.etat !== 'en_cours')
/**
 * La partie était déjà finie à l'ouverture de la page (bilan rouvert depuis
 * l'historique, rechargement) : l'écran de fin s'affiche sans rejouer ses sons
 * ni ses animations.
 */
const dejaTermineeAuChargement = ref(false)

// ── Griot et sons ──────────────────────────────────────────────────────────
// Introduits pour les étapes du Tour d'Afrique (feature 020), ils accompagnent
// désormais toutes les parties : l'univers se retrouve d'un mode à l'autre.
const estEtape = computed(() => partie.value?.cadre === 'etape')
watch(
  () => (estEtape.value ? partie.value?.pays_etape?.iso : null),
  async (iso) => {
    if (!iso || decorEtape.value?.iso === iso.toLowerCase()) return
    decorEtape.value = await chargerDecor(iso).catch(() => null)
  },
  { immediate: true },
)
const humeurGriot = ref<HumeurGriot>('accueil')
const phraseGriot = ref<string | null>(null)
/** Bonnes réponses d'affilée, pour l'humeur « série ». */
const serieBonnes = ref(0)

const reinitialiserGriot = () => {
  humeurGriot.value = 'accueil'
  phraseGriot.value = 'En route ! Répondez juste pour gagner vos étoiles sur ce pays.'
  serieBonnes.value = 0
}

// Nouvelle épreuve : la bulle de la correction précédente se tait, l'humeur reste.
watch(presentation, (p) => {
  if (p && p.rang > 1) phraseGriot.value = null
})

watch(correction, (c) => {
  if (!c) return
  issues.value[c.rang] = c.issue
  scorePartie.value += c.score_gagne
  if (c.issue === 'bonne') {
    serieBonnes.value++
    const serie = serieBonnes.value >= 3
    humeurGriot.value = serie ? 'serie' : 'bravo'
    phraseGriot.value = serie ? `${serieBonnes.value} bonnes réponses d'affilée !` : 'Bravo, c\'est juste !'
    jouer(serie ? 'serie' : 'juste')
  }
  else if (c.issue === 'mauvaise' || c.issue === 'sans_reponse') {
    serieBonnes.value = 0
    humeurGriot.value = 'oups'
    phraseGriot.value = c.issue === 'sans_reponse' ? 'Le temps a filé… La suivante sera la bonne.' : 'Pas cette fois. On continue !'
    jouer('faux')
  }
})

// Le fil d'Ariane affiche le LIBELLÉ du module, la partie n'en porte que le code.
// Chargé à part et sans attente : un échec laisse simplement le code affiché.
const libellesModules = ref<Record<string, string>>({})
const libelleModule = computed(() => {
  const code = partie.value?.module
  return code ? (libellesModules.value[code] ?? code) : null
})
const derniere = computed(
  () => presentation.value != null && presentation.value.rang >= presentation.value.sur,
)

const chargerBilan = async () => {
  partie.value = await obtenirPartie(id.value)
  presentation.value = null
  correction.value = null
}

/** Demande l'épreuve suivante ; bascule sur le bilan s'il n'y en a plus. */
const avancer = async () => {
  erreur.value = ''
  envoi.value = true
  try {
    const res = await suivante(id.value)
    if (!res || res.terminee) {
      await chargerBilan()
      return
    }
    repriseSignalee.value = res.precedente != null
    if (res.precedente) issues.value[res.precedente.rang] = res.precedente.issue
    correction.value = null
    choix.value = null
    selection.value = null
    presentation.value = res
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.partie.echec_suivante'))
  }
  finally {
    envoi.value = false
  }
}

/**
 * Envoie la réponse : une clé pour le choix multiple, une réponse complète pour
 * la carte, l'ordre et les paires. `null` : le temps s'est écoulé.
 */
const envoyer = async (reponse: ReponseJoueur | number | null) => {
  if (!presentation.value || correction.value || envoi.value) return
  erreur.value = ''
  envoi.value = true
  choix.value = typeof reponse === 'number' ? reponse : null
  try {
    correction.value = await repondre(id.value, presentation.value.rang, reponse)
  }
  catch (e) {
    choix.value = null
    erreur.value = messageErreurJeu(e, t('jeu.partie.echec_reponse'))
  }
  finally {
    envoi.value = false
  }
}

/** « Valider » : la sélection du choix multiple, ou la réponse en cours des autres types. */
const valider = () => {
  if (!presentation.value?.epreuve || correction.value || envoi.value) return
  if (presentation.value.epreuve.type_reponse === 'choix') {
    if (selection.value != null) envoyer(selection.value)
  }
  else {
    carte.value?.valider()
  }
}

/**
 * Quatre regards (feature 026) : achète un indice pour l'épreuve affichée. Le
 * serveur renvoie l'état complet des indices, qui remplace celui de l'épreuve.
 */
const demanderIndice = async (nature: 'lettre' | 'intrus') => {
  const p = presentation.value
  if (!p?.epreuve || correction.value) return
  try {
    const etat = await acheterIndice(id.value, p.rang, nature)
    if (etat && presentation.value?.epreuve) presentation.value.epreuve.indices = etat
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Cet indice n\'a pas pu être pris.')
    // Relâche le bouton : l'état d'avant revient tel quel.
    if (presentation.value?.epreuve?.indices) {
      presentation.value.epreuve.indices = { ...presentation.value.epreuve.indices }
    }
  }
}

const selectionner = (cle: number) => {
  if (!correction.value && !envoi.value) selection.value = cle
}

/**
 * Clavier : 1 à 4 (ou A à D) choisissent, Entrée valide puis enchaîne,
 * Échap propose de quitter. Entrée est intercepté même sur un bouton qui a le
 * focus : sans cela, elle « recliquerait » la proposition au lieu de valider.
 */
const surTouche = (e: KeyboardEvent) => {
  if (!enJeu.value || quitterOuvert.value) return
  const cible = e.target
  if (cible instanceof Element && cible.closest('input, textarea, select, [contenteditable="true"], [role="dialog"]')) return
  if (e.metaKey || e.ctrlKey || e.altKey) return

  if (e.key === 'Enter') {
    e.preventDefault()
    if (correction.value) avancer()
    else valider()
    return
  }
  if (e.key === 'Escape') {
    quitterOuvert.value = true
    return
  }
  const epreuve = presentation.value?.epreuve
  if (!epreuve || epreuve.type_reponse !== 'choix' || correction.value) return
  const touche = e.key.toLowerCase()
  const index = '123456'.indexOf(touche) >= 0 ? '123456'.indexOf(touche) : 'abcdef'.indexOf(touche)
  const proposition = index >= 0 ? epreuve.propositions[index] : undefined
  if (proposition) {
    e.preventDefault()
    selectionner(proposition.cle)
  }
}
onMounted(() => window.addEventListener('keydown', surTouche))
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))

const quitter = async () => {
  quitterOuvert.value = false
  await navigateTo(destinationSortie.value)
}

const passerInjouable = async () => {
  if (!presentation.value || correction.value || envoi.value) return
  envoi.value = true
  try {
    correction.value = await declarerInjouable(id.value, presentation.value.rang)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('commun.etats.erreur_generique'))
  }
  finally {
    envoi.value = false
  }
}

const rejouer = async () => {
  const module = partie.value?.module
  if (!module) return
  try {
    const nouvelle = await creerPartie(module)
    if (nouvelle) await navigateTo(`/activites/partie/${nouvelle.id}`)
  }
  catch (e) {
    // Plus d'épreuve neuve : c'est la page du module qui annonce l'entraînement.
    if (estRefusEntrainement(e)) await navigateTo(`/activites/${module}`)
    else erreur.value = messageErreurJeu(e, t('jeu.module_page.echec_lancement'))
  }
}

/** « Rejouer l'étape » : une nouvelle partie sur le même pays. */
const rejouerEtape = async () => {
  const paysId = partie.value?.etape?.pays_id
  if (!paysId) return
  erreur.value = ''
  try {
    const nouvelle = await lancerEtape(paysId)
    if (nouvelle) await navigateTo(`/activites/partie/${nouvelle.id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'L\'étape n\'a pas pu être relancée.')
  }
}

const initialiser = async () => {
  chargement.value = true
  erreur.value = ''
  partie.value = null
  presentation.value = null
  correction.value = null
  selection.value = null
  issues.value = {}
  reinitialiserGriot()
  try {
    partie.value = await obtenirPartie(id.value)
    scorePartie.value = partie.value?.score_gagne ?? 0
    dejaTermineeAuChargement.value = partie.value != null && partie.value.etat !== 'en_cours'
    // Une série « Pose le pays » a sa propre page.
    if (partie.value?.cadre === 'pose') {
      await navigateTo('/activites/pose-le-pays', { replace: true })
      return
    }
    if (partie.value?.etat === 'en_cours') await avancer()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.partie.introuvable'))
  }
  finally {
    chargement.value = false
  }
}

onMounted(() => {
  initialiser()
  listerModules()
    .then((modules) => {
      libellesModules.value = Object.fromEntries(modules.map(m => [m.code, m.libelle]))
    })
    .catch(() => {})
})
// « Rejouer » mène à la même page avec un autre identifiant : le composant est
// réutilisé, il faut le réinitialiser à la main.
watch(id, initialiser)
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <JeuHudPartie
      v-if="enJeu && presentation"
      :rang="presentation.rang"
      :sur="presentation.sur"
      :issues="issues"
      :serie="serieBonnes"
      :score="scorePartie"
      :avec-score="partie?.cadre !== 'entrainement'"
      :son-actif="sonActif"
      @quitter="quitterOuvert = true"
      @basculer-son="basculerSon"
    />
    <header v-else class="border-b border-af-bordure bg-af-fond">
      <div class="mx-auto flex w-full max-w-3xl items-center gap-3 px-4 py-3">
        <NuxtLink
          :to="destinationSortie"
          class="inline-flex items-center gap-2 rounded-full px-3 py-2 text-[14px] font-bold text-af-corps transition hover:bg-af-bordure/60 hover:text-af-encre"
        >
          <font-awesome-icon icon="fa-solid fa-arrow-left" />
          {{ estEtape ? 'Le Tour d\'Afrique' : (libelleModule ?? t('jeu.activites')) }}
        </NuxtLink>
      </div>
    </header>

    <!-- Marge basse = hauteur de la zone d'action fixe, plus haute quand la
         feuille de correction est ouverte : rien ne passe dessous. -->
    <main
      class="mx-auto flex w-full max-w-3xl flex-1 flex-col gap-4 px-4 pt-5"
      :class="enJeu ? (correction ? 'pb-[22rem]' : 'pb-32') : 'pb-16'"
    >
      <div v-if="chargement" class="flex flex-col gap-4" aria-busy="true">
        <div class="aspect-[16/10] animate-pulse rounded-lg bg-af-bordure" />
        <div class="h-7 w-3/4 animate-pulse rounded bg-af-bordure" />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-16 animate-pulse rounded-lg bg-af-bordure" />
        </div>
      </div>

      <template v-else>
        <p
          v-if="erreur"
          class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
          role="alert"
        >
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
          {{ erreur }}
        </p>

        <JeuBilanPartie
          v-if="partie && termine"
          :partie="partie"
          :celebrer="!dejaTermineeAuChargement"
          @rejouer="rejouer"
          @rejouer-etape="rejouerEtape"
        />

        <template v-else-if="presentation?.epreuve">
          <p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[13px] font-bold tracking-[0.06em] text-af-atone uppercase">
            <span>{{ t('jeu.partie.epreuve_sur', { rang: presentation.rang, sur: presentation.sur }) }}</span>
            <span v-if="libelleCadre" class="text-af-chocolat">{{ libelleCadre }}</span>
          </p>

          <p v-if="repriseSignalee" class="text-[13px]/[1.4] text-af-atone">
            {{ t('jeu.partie.reprise') }}
          </p>

          <!-- Étape du Tour (feature 025) : un habitant du pays pose l'épreuve. -->
          <component
            :is="decorEtape ? RencontreHabillage : 'div'"
            v-bind="decorEtape ? { decor: decorEtape, rang: presentation.rang, enonce: presentation.epreuve.enonce, juste: correction?.issue === 'bonne' } : {}"
            class="flex flex-col gap-4"
          >
            <JeuCarteEpreuve
              ref="carte"
              immersif
              :sans-enonce="!!decorEtape"
              :epreuve="presentation.epreuve"
              :selection="selection"
              :choix="choix"
              :bonne-cle="correction?.bonne_cle ?? null"
              :verrouillee="envoi || correction != null"
              :solution="correction"
              :jouee="correction?.jouee ?? null"
              @selectionner="selectionner"
              @repondre="envoyer"
              @injouable="passerInjouable"
              @indice="demanderIndice"
            >
              <template #minuteur>
                <JeuMinuteur
                  :key="presentation.rang"
                  :variante="presentation.epreuve.media_type || presentation.epreuve.type_reponse === 'mot' ? 'anneau' : 'barre'"
                  :expire-a="presentation.expire_a ?? presentation.maintenant"
                  :maintenant="presentation.maintenant"
                  :duree-s="partie?.temps_epreuve_s ?? 30"
                  :arrete="correction != null"
                  @expire="envoyer(null)"
                />
              </template>
            </JeuCarteEpreuve>
          </component>
        </template>
      </template>
    </main>

    <JeuBarreAction
      v-if="enJeu"
      :correction="correction"
      :pret="pret"
      :envoi="envoi"
      :derniere="derniere"
      :humeur="humeurGriot"
      :phrase="phraseGriot"
      :raccourcis="presentation?.epreuve?.type_reponse === 'choix'"
      @valider="valider"
      @continuer="avancer"
    />

    <AfricansModale v-model="quitterOuvert" titre="Quitter la partie ?" ton="chocolat" icone="fa-solid fa-door-open">
      <p class="text-[15px]/[1.5] text-af-corps">
        Vous pourrez la reprendre plus tard depuis vos activités. L'épreuve affichée sera alors comptée sans réponse.
      </p>
      <div class="mt-6 flex flex-wrap justify-end gap-3">
        <AfricansBouton variante="secondaire" @click="quitterOuvert = false">Continuer à jouer</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-xmark" @click="quitter">Quitter</AfricansBouton>
      </div>
    </AfricansModale>
    <JeuAstuceGriot v-if="enJeu && presentation" cle="partie" texte="Choisissez une réponse, puis touchez « Valider »." />
  </NuxtLayout>
</template>
