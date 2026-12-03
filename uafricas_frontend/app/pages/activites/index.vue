<script setup lang="ts">
import type { TableauJoueurAPI } from '~/composables/useLigue'
import type { CarteJeuAPI } from '~/composables/useJeuFil'
/**
 * Hub des activités ludiques (feature 013).
 *
 * Accessible sans connexion : on y découvre les modules ouverts au jeu. Les
 * blocs défis, duels et classement s'y ajoutent avec leurs paliers.
 *
 * Tailwind v4 pur : aucune classe daisyUI (Principe VI).
 */
import { messageErreurJeu, type DefiAPI, type DefisCourantsAPI, type ModuleJeuAPI } from '~/composables/useJeu'
import type { ClassementMembresAPI, SaisonAPI } from '~/composables/useChampionship'

definePageMeta({ layout: false })

useHead({ title: 'Activités | AfricanS' })

const { listerModules, defisCourants, jouerDefi } = useJeu()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

/** Mini-jeux de carte (feature 021), sous « Pose le pays » et le Tour. */
const MINI_JEUX_CARTE = [
  { vers: '/activites/pose-le-pays', icone: 'fa-solid fa-shapes', titre: 'Silhouette', texte: 'Reconnaissez un pays à sa seule forme (indice de « Pose le pays »).' },
  { vers: '/activites/pays-mystere', icone: 'fa-solid fa-magnifying-glass-location', titre: 'Pays mystère', texte: 'Chaud ou froid ? Devinez le pays caché en six essais.' },
  { vers: '/activites/puzzle', icone: 'fa-solid fa-puzzle-piece', titre: 'Puzzle de la carte', texte: 'Reconstituez la carte d\'une région, pièce par pièce.' },
]
const { monTableau } = useLigue()
const { chargerCartes } = useJeuFil()
const { chargerApercu: chargerApercuTour } = useTourAfrique()
/** Compteurs du Tour d'Afrique (feature 020), pour l'aperçu de la tuile. */
const compteursTour = ref<{ reussis: number, etoiles: number, total: number } | null>(null)
/**
 * « En ce moment » (feature 017, US6) : les affrontements en cours, repris des
 * cartes du fil — une bataille, un match de tournoi, une joute au plus.
 */
const enCeMoment = ref<CarteJeuAPI[]>([])
/** Concours ouverts : l'encart du rail disparaît s'il n'y en a aucun. */
const nombreConcours = ref(0)
/** Ligue de la semaine et série du joueur connecté (feature 017). */
const tableauJoueur = ref<TableauJoueurAPI | null>(null)

const modules = ref<ModuleJeuAPI[]>([])
const decouverte = ref(false)
const chargement = ref(true)
const erreur = ref('')

// Aperçu du Championship : les premiers de la saison en cours. Un bloc de la
// page, chargé à part : son échec ne masque rien d'autre.
const { saisons: chargerSaisons, classementMembres } = useChampionship()
const saisonCourante = ref<SaisonAPI | null>(null)
const apercu = ref<ClassementMembresAPI | null>(null)

const chargerApercu = async () => {
  try {
    saisonCourante.value = (await chargerSaisons())?.courante ?? null
    if (saisonCourante.value) apercu.value = await classementMembres({ taille: 5 })
  }
  catch {
    apercu.value = null
  }
}

// Duels : ce qui attend le membre, et le bouton pour défier un ami.
const { listerDuels, signal: signalDuel } = useDuels()
const duelsEnAttente = ref<{ aRepondre: number, aJouer: number } | null>(null)
const proposition = ref(false)
const messageDuel = ref('')

const chargerDuels = async () => {
  if (!userStore.isAuthenticated) return
  try {
    const d = await listerDuels()
    duelsEnAttente.value = d ? { aRepondre: d.a_repondre.length, aJouer: d.a_jouer.length } : null
  }
  catch {
    duelsEnAttente.value = null
  }
}

const defier = () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  proposition.value = true
}

watch(signalDuel, chargerDuels)

const defis = ref<DefisCourantsAPI | null>(null)
const defiEnLancement = ref(false)
const erreurDefi = ref('')

const chargerDefis = async () => {
  // Les défis sont un bloc de la page, pas la page : leur échec ne doit pas
  // masquer les modules.
  try {
    defis.value = await defisCourants()
  }
  catch {
    defis.value = null
  }
}

/**
 * Ouvre la participation au défi, ou reprend celle qui existe : le serveur
 * renvoie toujours LA partie du membre sur ce défi, jamais une seconde.
 */
const relever = async (defi: DefiAPI) => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  erreurDefi.value = ''
  defiEnLancement.value = true
  try {
    const res = await jouerDefi(defi.id)
    if (res) await navigateTo(`/activites/partie/${res.partie_id}`)
  }
  catch (e) {
    erreurDefi.value = messageErreurJeu(e, 'Le défi n\'a pas pu être lancé.')
    await chargerDefis()
  }
  finally {
    defiEnLancement.value = false
  }
}

onMounted(async () => {
  if (userStore.accessToken) {
    // L'aperçu n'écrit rien : le départ du Tour se fixe à sa première ouverture.
    chargerApercuTour().then((c) => { compteursTour.value = c ?? null }).catch(() => { compteursTour.value = null })
  }
  monTableau().then((t) => { tableauJoueur.value = t }).catch(() => { tableauJoueur.value = null })
  chargerCartes().then((cartes) => {
    // Le direct d'abord (feature 018) : c'est ce qui se joue maintenant.
    const types = ['journee_pays', 'fresque', 'direct', 'grand_quiz', 'match_tournoi', 'bataille', 'joute'] as const
    enCeMoment.value = types
      .map(t => cartes.find(c => c.type === t))
      .filter((c): c is CarteJeuAPI => !!c)
  }).catch(() => { enCeMoment.value = [] })
  chargerDefis()
  chargerApercu()
  chargerDuels()
  try {
    modules.value = await listerModules()
  }
  catch {
    erreur.value = 'Impossible de charger les activités pour le moment.'
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        titre="Activités"
        sous-titre="Jouez, apprenez, faites gagner votre pays"
        aide="C'est quoi les Activités ?"
        @aide="decouverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités' }]" />
    </template>

    <!-- Rail (feature 017, US6) : ma ligue, ma série, le griot, les concours -->
    <template #rail>
      <template v-if="tableauJoueur">
        <JeuLigueResume :tableau="tableauJoueur" />
        <JeuSerieResume :serie="tableauJoueur.serie" />
      </template>
      <section v-else class="flex flex-col gap-2 rounded-[10px] border border-af-bordure bg-af-surface p-4">
        <h2 class="text-[15px]/[1.4] font-bold text-af-encre">Ligues et séries</h2>
        <p class="text-[13px]/[1.5] text-af-corps">
          Connectez-vous pour rejoindre une ligue de joueurs de votre niveau et suivre votre série de jours joués.
        </p>
        <AfricansBouton variante="secondaire" @click="redirigerVersConnexion">Se connecter</AfricansBouton>
      </section>
      <section v-if="tableauJoueur?.griot" class="flex flex-col gap-2 rounded-[10px] border border-af-bordure bg-af-surface p-4">
        <h2 class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-feather" class="text-af-chocolat" />
          Griot de la semaine
        </h2>
        <p class="text-[14px]/[1.5] text-af-encre">« {{ tableauJoueur.griot.replique }} »</p>
        <p class="text-[12px]/[1.4] text-af-atone">{{ tableauJoueur.griot.auteur }} · {{ tableauJoueur.griot.joute }}</p>
      </section>
      <section v-show="nombreConcours > 0" class="flex flex-col gap-2 rounded-[10px] border border-af-bordure bg-af-surface p-4">
        <h2 class="flex items-center justify-between gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          Concours en cours
          <NuxtLink to="/activites/concours" class="text-[12px] font-semibold text-af-chocolat hover:underline">Tous</NuxtLink>
        </h2>
        <JeuConcoursEnCours compact @charge="n => { nombreConcours = n }" />
      </section>
    </template>

    <div class="flex flex-col gap-8">
      <!-- En ce moment : les affrontements en cours (feature 017, US6) -->
      <section v-if="enCeMoment.length" class="flex flex-col gap-4">
        <h2 class="flex items-center gap-2 text-[20px]/[1.4] font-bold text-af-encre">
          <span class="size-2.5 animate-pulse rounded-full bg-af-live" aria-hidden="true" />
          En ce moment
        </h2>
        <div class="grid gap-4 xl:grid-cols-2">
          <template v-for="carte in enCeMoment" :key="carte.id">
            <JeuFilCarteJourneeFil v-if="carte.type === 'journee_pays'" :carte="carte" />
            <JeuFilCarteFresqueFil v-else-if="carte.type === 'fresque'" :carte="carte" />
            <JeuFilCarteDirectFil v-else-if="carte.type === 'direct'" :carte="carte" />
            <JeuFilCarteGrandQuizFil v-else-if="carte.type === 'grand_quiz'" :carte="carte" />
            <JeuFilCarteMatchTournoiFil v-else-if="carte.type === 'match_tournoi'" :carte="carte" />
            <JeuFilCarteBatailleFil v-else-if="carte.type === 'bataille'" :carte="carte" />
            <JeuFilCarteJouteFil v-else-if="carte.type === 'joute'" :carte="carte" />
          </template>
        </div>
      </section>

      <!-- Jeux de carte (feature 020) : Pose le pays et le Tour d'Afrique -->
      <section class="flex flex-col gap-4">
        <h2 class="text-[20px]/[1.4] font-bold text-af-encre">Jeux de carte</h2>
        <div class="grid gap-4 sm:grid-cols-2">
          <NuxtLink
            to="/activites/pose-le-pays"
            class="group flex items-start gap-4 rounded-[14px] border-2 border-af-chocolat/30 bg-gradient-to-br from-af-chocolat/10 to-af-surface p-5 transition hover:border-af-chocolat"
          >
            <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-chocolat text-[20px] text-white motion-safe:transition motion-safe:group-hover:scale-110">
              <font-awesome-icon icon="fa-solid fa-location-dot" />
            </span>
            <span>
              <span class="block text-[18px]/[1.3] font-bold text-af-encre">Pose le pays</span>
              <span class="mt-1 block text-[14px]/[1.5] text-af-corps">Situez les pays d'Afrique sur la carte, par leur nom, leur capitale ou leur drapeau.</span>
            </span>
          </NuxtLink>
          <NuxtLink
            to="/activites/tour-afrique"
            class="group flex items-start gap-4 rounded-[14px] border-2 border-af-vert/30 bg-gradient-to-br from-af-vert/10 to-af-surface p-5 transition hover:border-af-vert"
          >
            <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-vert text-[20px] text-white motion-safe:transition motion-safe:group-hover:scale-110">
              <font-awesome-icon icon="fa-solid fa-route" />
            </span>
            <span>
              <span class="block text-[18px]/[1.3] font-bold text-af-encre">Le Tour d'Afrique</span>
              <span class="mt-1 block text-[14px]/[1.5] text-af-corps">Traversez le continent pays par pays, gagnez vos étoiles.</span>
              <span v-if="compteursTour" class="mt-2 flex flex-wrap items-center gap-x-3 text-[13px]/[1.4] font-semibold text-af-vert">
                <span>{{ compteursTour.reussis }} pays visité{{ compteursTour.reussis > 1 ? 's' : '' }} sur {{ compteursTour.total || 55 }}</span>
                <span class="inline-flex items-center gap-1">
                  <font-awesome-icon icon="fa-solid fa-star" class="text-amber-400" />
                  {{ compteursTour.etoiles }} étoile{{ compteursTour.etoiles > 1 ? 's' : '' }}
                </span>
              </span>
            </span>
          </NuxtLink>
        </div>
        <!-- Mini-jeux de carte (feature 021) -->
        <div class="grid gap-3 sm:grid-cols-3">
          <NuxtLink
            v-for="jeu in MINI_JEUX_CARTE"
            :key="jeu.vers"
            :to="jeu.vers"
            class="group flex items-start gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-4 transition hover:border-af-chocolat"
          >
            <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat motion-safe:transition motion-safe:group-hover:scale-110">
              <font-awesome-icon :icon="jeu.icone" />
            </span>
            <span>
              <span class="block text-[16px]/[1.3] font-bold text-af-encre">{{ jeu.titre }}</span>
              <span class="mt-0.5 block text-[13px]/[1.45] text-af-corps">{{ jeu.texte }}</span>
            </span>
          </NuxtLink>
        </div>
      </section>

      <!-- Batailles, joutes et duels -->
      <section class="flex flex-col gap-4">
        <h2 class="text-[20px]/[1.4] font-bold text-af-encre">Batailles et joutes</h2>
        <div class="grid gap-4 sm:grid-cols-2">
          <NuxtLink to="/activites/batailles" class="flex items-start gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat">
            <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
              <font-awesome-icon icon="fa-solid fa-fire" />
            </span>
            <span>
              <span class="block text-[17px]/[1.4] font-bold text-af-encre">Qui l'emporte ?</span>
              <span class="block text-[14px]/[1.5] text-af-corps">Deux photos, un vote : la gagnante reste et affronte la suivante.</span>
            </span>
          </NuxtLink>
          <NuxtLink to="/activites/joutes" class="flex items-start gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat">
            <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-vert/10 text-af-vert">
              <font-awesome-icon icon="fa-solid fa-feather" />
            </span>
            <span>
              <span class="block text-[17px]/[1.4] font-bold text-af-encre">Bataille des alliances</span>
              <span class="block text-[14px]/[1.5] text-af-corps">Joutes amicales entre peuples liés par une alliance à plaisanterie.</span>
            </span>
          </NuxtLink>
        </div>
      </section>

      <!-- Défis : la même série pour tous, un jour ou une semaine -->
      <section v-if="defis && (defis.jour || defis.semaine)">
        <header class="flex flex-wrap items-baseline justify-between gap-3">
          <h2 class="text-[20px]/[1.4] font-bold text-af-encre">Les défis</h2>
          <p
            v-if="defis.serie_jours > 0"
            class="inline-flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-chocolat"
          >
            <font-awesome-icon icon="fa-solid fa-fire" />
            {{ defis.serie_jours }} jour{{ defis.serie_jours > 1 ? 's' : '' }} de suite
          </p>
        </header>

        <p v-if="erreurDefi" class="mt-3 text-[14px]/[1.4] text-af-live" role="alert">{{ erreurDefi }}</p>

        <div class="mt-5 grid gap-4 sm:grid-cols-2">
          <JeuCarteDefi
            v-if="defis.jour"
            :defi="defis.jour"
            :maintenant="defis.maintenant"
            :occupe="defiEnLancement"
            @jouer="relever"
          />
          <JeuCarteDefi
            v-if="defis.semaine"
            :defi="defis.semaine"
            :maintenant="defis.maintenant"
            :occupe="defiEnLancement"
            @jouer="relever"
          />
        </div>
      </section>

      <!-- Duels entre amis -->
      <section class="flex flex-wrap items-center gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-5">
        <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
          <font-awesome-icon icon="fa-solid fa-hand-fist" />
        </span>
        <div class="min-w-0 flex-1">
          <h2 class="text-[17px]/[1.4] font-bold text-af-encre">Duels entre amis</h2>
          <p class="text-[14px]/[1.5] text-af-corps">
            <template v-if="duelsEnAttente && (duelsEnAttente.aRepondre + duelsEnAttente.aJouer) > 0">
              <strong class="text-af-chocolat">
                {{ duelsEnAttente.aRepondre + duelsEnAttente.aJouer }} duel{{ duelsEnAttente.aRepondre + duelsEnAttente.aJouer > 1 ? 's' : '' }}
              </strong>
              vous attend{{ duelsEnAttente.aRepondre + duelsEnAttente.aJouer > 1 ? 'ent' : '' }}.
            </template>
            <template v-else>La même série, chacun quand il veut : le meilleur l'emporte.</template>
          </p>
          <p v-if="messageDuel" class="mt-1 text-[14px]/[1.5] text-af-vert">{{ messageDuel }}</p>
        </div>
        <AfricansBouton v-if="userStore.isAuthenticated" variante="secondaire" vers="/activites/duels">Mes duels</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-hand-fist" @click="defier">Défier un ami</AfricansBouton>
      </section>

      <!-- Championship : aperçu de la saison en cours -->
      <section v-if="saisonCourante">
        <header class="flex flex-wrap items-baseline justify-between gap-3">
          <h2 class="text-[20px]/[1.4] font-bold text-af-encre">
            Championship <span class="font-normal text-af-atone">· {{ saisonCourante.nom }}</span>
          </h2>
          <NuxtLink
            to="/activites/championship"
            class="text-[14px]/[1.4] font-bold text-af-chocolat underline-offset-2 hover:underline"
          >
            Tout le classement
          </NuxtLink>
        </header>
        <div class="mt-5 rounded-[10px] border border-af-bordure bg-af-surface">
          <JeuTableauClassement :lignes="apercu?.elements ?? []" :moi-id="userStore.user?.id ?? null">
            <template #vide>
              Personne n'a encore de score cette saison. Soyez le premier.
            </template>
          </JeuTableauClassement>
          <p
            v-if="apercu?.moi && !apercu.elements.some(l => l.utilisateur_id === userStore.user?.id)"
            class="border-t border-af-bordure px-5 py-3 text-[14px]/[1.5] text-af-corps"
          >
            Vous êtes <strong class="text-af-chocolat">{{ apercu.moi.rang }}<sup>e</sup></strong>
            avec {{ apercu.moi.score }} de score.
          </p>
        </div>
      </section>

      <section>
        <header>
          <h2 class="text-[20px]/[1.4] font-bold text-af-encre">Choisissez un module</h2>
          <p class="mt-1 text-[14px]/[1.5] text-af-corps">
            Une partie, c'est une série d'épreuves en temps limité. Chaque bonne réponse rapporte du
            score de jeu.
          </p>
        </header>

        <div v-if="chargement" class="mt-5 grid gap-4 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-[90px] animate-pulse rounded-[10px] bg-af-bordure" />
        </div>

        <p
          v-else-if="erreur"
          class="mt-5 flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        >
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
          {{ erreur }}
        </p>

        <p
          v-else-if="modules.length === 0"
          class="mt-5 rounded-[10px] border border-af-bordure bg-af-surface p-8 text-center text-[14px]/[1.5] text-af-corps"
        >
          Les activités ouvrent bientôt.
        </p>

        <div v-else class="mt-5 grid gap-4 sm:grid-cols-2">
          <JeuCarteModule v-for="module in modules" :key="module.code" :module="module" />
        </div>
      </section>
    </div>

    <JeuDecouverteModale v-model="decouverte" />

    <JeuProposerDuelModal
      v-model="proposition"
      @propose="d => { messageDuel = d.sera_compte ? 'Défi envoyé.' : 'Défi envoyé, en duel amical (plafond du jour atteint).'; chargerDuels() }"
    />
  </NuxtLayout>
</template>
