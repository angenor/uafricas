<script setup lang="ts">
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

definePageMeta({ layout: false, middleware: 'auth' })

useHead({ title: 'Partie | Activités | AfricanS' })

const route = useRoute()
const id = computed(() => String(route.params.id))

const { obtenirPartie, suivante, repondre, declarerInjouable, creerPartie, listerModules } = useJeu()
const { lancerEtape } = useTourAfrique()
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

const termine = computed(() => partie.value != null && partie.value.etat !== 'en_cours')
/**
 * La partie était déjà finie à l'ouverture de la page (bilan rouvert depuis
 * l'historique, rechargement) : l'écran de fin s'affiche sans rejouer ses sons
 * ni ses animations.
 */
const dejaTermineeAuChargement = ref(false)

// ── Habillage d'une étape du Tour d'Afrique (feature 020, US3) ─────────────
// Le griot et les sons n'accompagnent QUE le cadre `etape` : le déroulé des
// autres cadres reste celui de la feature 013.
const estEtape = computed(() => partie.value?.cadre === 'etape')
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
  if (p && estEtape.value && p.rang > 1) phraseGriot.value = null
})

watch(correction, (c) => {
  if (!c || !estEtape.value) return
  if (c.issue === 'bonne') {
    serieBonnes.value++
    const serie = serieBonnes.value >= 3
    humeurGriot.value = serie ? 'serie' : 'bravo'
    phraseGriot.value = (serie ? `${serieBonnes.value} bonnes réponses d'affilée !` : 'Bravo, c\'est juste !')
    jouer(serie ? 'serie' : 'juste')
  }
  else if (c.issue === 'mauvaise' || c.issue === 'sans_reponse') {
    serieBonnes.value = 0
    humeurGriot.value = 'oups'
    phraseGriot.value = (c.issue === 'sans_reponse' ? 'Le temps a filé… La suivante sera la bonne.' : 'Pas cette fois. On continue !')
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
    correction.value = null
    choix.value = null
    presentation.value = res
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Impossible de charger l\'épreuve suivante.')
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
    erreur.value = messageErreurJeu(e, 'Votre réponse n\'a pas pu être enregistrée.')
  }
  finally {
    envoi.value = false
  }
}

const passerInjouable = async () => {
  if (!presentation.value || correction.value || envoi.value) return
  envoi.value = true
  try {
    correction.value = await declarerInjouable(id.value, presentation.value.rang)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e)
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
    else erreur.value = messageErreurJeu(e, 'La partie n\'a pas pu être lancée.')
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
  reinitialiserGriot()
  try {
    partie.value = await obtenirPartie(id.value)
    dejaTermineeAuChargement.value = partie.value != null && partie.value.etat !== 'en_cours'
    // Une série « Pose le pays » a sa propre page.
    if (partie.value?.cadre === 'pose') {
      await navigateTo('/activites/pose-le-pays', { replace: true })
      return
    }
    if (partie.value?.etat === 'en_cours') await avancer()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Cette partie est introuvable.')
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
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          ...(partie?.module && libelleModule ? [{ libelle: libelleModule, vers: `/activites/${partie.module}` }] : []),
          ...(partie?.cadre === 'etape' ? [{ libelle: 'Le Tour d\'Afrique', vers: '/activites/tour-afrique' }] : []),
          { libelle: 'Partie' },
        ]"
      />
    </template>

    <!-- `pb-24` : le dock de messagerie est ancré en bas de l'écran ; sans cette
         marge il recouvre « Épreuve suivante », dernier élément de la page. -->
    <div class="mx-auto flex w-full max-w-3xl flex-col gap-5 pb-24">
      <div v-if="chargement" class="h-72 animate-pulse rounded-[10px] bg-af-bordure" />

      <template v-else>
        <p
          v-if="erreur"
          class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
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
          <header class="flex flex-wrap items-center justify-between gap-3">
            <p class="text-[14px]/[1.4] font-bold text-af-encre">
              Épreuve {{ presentation.rang }} sur {{ presentation.sur }}
            </p>
            <div v-if="estEtape" class="flex items-center gap-2">
              <AfricansEtiquette ton="vert">
                Étape{{ partie?.pays_etape?.nom ? ` : ${partie.pays_etape.nom}` : '' }}
              </AfricansEtiquette>
              <button
                type="button"
                class="grid size-9 place-items-center rounded-full border border-af-bordure text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
                :aria-label="sonActif ? 'Couper le son' : 'Activer le son'"
                :aria-pressed="!sonActif"
                @click="basculerSon"
              >
                <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
              </button>
            </div>
            <AfricansEtiquette v-else-if="partie?.cadre === 'entrainement'">
              Entraînement, sans score
            </AfricansEtiquette>
            <AfricansEtiquette v-else-if="partie?.cadre === 'defi'" ton="vert">
              Défi
            </AfricansEtiquette>
          </header>

          <JeuLudiqueGriot v-if="estEtape" :humeur="humeurGriot" :phrase="phraseGriot" :taille="72" />

          <p v-if="repriseSignalee" class="text-[13px]/[1.4] text-af-atone">
            L'épreuve précédente est restée sans réponse : elle a été comptée ainsi.
          </p>

          <JeuMinuteur
            :expire-a="presentation.expire_a ?? presentation.maintenant"
            :maintenant="presentation.maintenant"
            :duree-s="partie?.temps_epreuve_s ?? 30"
            :arrete="correction != null"
            @expire="envoyer(null)"
          />

          <JeuCarteEpreuve
            :epreuve="presentation.epreuve"
            :choix="choix"
            :bonne-cle="correction?.bonne_cle ?? null"
            :verrouillee="envoi || correction != null"
            :solution="correction"
            :jouee="correction?.jouee ?? null"
            @choisir="envoyer"
            @repondre="envoyer"
            @injouable="passerInjouable"
          />

          <template v-if="correction">
            <JeuCorrection :correction="correction" />
            <div class="flex justify-end">
              <AfricansBouton
                :icone="derniere ? 'fa-solid fa-trophy' : 'fa-solid fa-chevron-right'"
                :desactive="envoi"
                @click="avancer"
              >
                {{ derniere ? 'Voir le bilan' : 'Épreuve suivante' }}
              </AfricansBouton>
            </div>
          </template>
        </template>
      </template>
    </div>
  </NuxtLayout>
</template>
