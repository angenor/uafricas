<script setup lang="ts">
import type { TableauJoueurAPI } from '~/composables/useLigue'
import type { CarteJeuAPI } from '~/composables/useJeuFil'
import type { VisiteListeAPI } from '~/composables/useVisites'
import type { ConteListeAPI } from '~/composables/useContes'
import { urlConte } from '~/composables/useContes'
/**
 * Hub des activités ludiques (feature 013).
 *
 * Accessible sans connexion : on y découvre les modules ouverts au jeu. Les
 * blocs défis, duels et classement s'y ajoutent avec leurs paliers.
 *
 * Tailwind v4 pur : aucune classe daisyUI (Principe VI).
 */
import { messageErreurJeu, useJeu, type DefiAPI, type DefisCourantsAPI, type ModuleJeuAPI } from '~/composables/useJeu'
import type { ClassementMembresAPI, SaisonAPI } from '~/composables/useChampionship'
import type { DuelAPI } from '~/composables/useDuels'

definePageMeta({ layout: false })

const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const suffixeRang = useSuffixeRang()
useHead({ title: () => t('jeu.hub.titre_page') })

const { listerModules, defisCourants, jouerDefi } = useJeu()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

/** Mini-jeux de carte (feature 021), sous « Pose le pays » et le Tour. */
const MINI_JEUX_CARTE = [
  { vers: '/activites/pose-le-pays', icone: 'fa-solid fa-shapes', titre: 'Silhouette', texte: 'Reconnaissez un pays à sa seule forme (indice de « Pose le pays »).', ton: 'vert' as const },
  { vers: '/activites/pays-mystere', icone: 'fa-solid fa-magnifying-glass-location', titre: 'Pays mystère', texte: 'Chaud ou froid ? Devinez le pays caché en six essais.', ton: 'orange' as const },
  { vers: '/activites/puzzle', icone: 'fa-solid fa-puzzle-piece', titre: 'Puzzle de la carte', texte: 'Reconstituez la carte d\'une région, pièce par pièce.', ton: 'encre' as const },
]
/** Une couleur de médaille par module. */
const TONS_MODULES: Record<string, 'chocolat' | 'vert' | 'orange' | 'encre'> = {
  afrolang: 'vert',
  codimoi: 'chocolat',
  afripulse: 'orange',
  factcheck: 'encre',
  regards: 'chocolat',
  decouvertes: 'encre',
  cuisine: 'orange',
}
/** Une phrase par module de quiz, pour la tuile. */
const DESCRIPTIONS_MODULES: Record<string, string> = {
  afrolang: 'Les langues d\'Afrique : mots, salutations, écritures.',
  codimoi: 'Proverbes et citations du continent.',
  afripulse: 'Pays, capitales, sites, cultures et économies.',
  factcheck: 'Vrai ou faux ? Démêlez les idées reçues sur l\'Afrique.',
  regards: 'Quatre photos, un mot à trouver.',
  decouvertes: 'L\'atelier des inventeurs africains.',
  cuisine: 'Faire le marché, comprendre un plat.',
}
const { monTableau } = useLigue()
const { chargerCartes } = useJeuFil()
const { chargerApercu: chargerApercuTour } = useTourAfrique()
/** Compteurs du Tour d'Afrique (feature 020), pour l'aperçu de la tuile. */
const compteursTour = ref<{ reussis: number, etoiles: number, total: number } | null>(null)

// Visites guidées (feature 023) : un aperçu des trois premières.
const { lister: listerVisites } = useVisites()
const visitesApercu = ref<VisiteListeAPI[]>([])
const nombreVisites = ref(0)
// Contes du terroir (feature 027) : le nombre de contes et une couverture.
const { lister: listerContes } = useContes()
const contesApercu = ref<ConteListeAPI[]>([])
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
/** Le duel le plus urgent, pour la carte « VS » : on vous défie, puis à vous, puis à lui. */
const duelVedette = ref<{ duel: DuelAPI, groupe: 'a_repondre' | 'a_jouer' | 'en_attente' } | null>(null)
const totalDuels = ref(0)
const victoires = ref(0)
const proposition = ref(false)
const messageDuel = ref('')

const chargerDuels = async () => {
  if (!userStore.isAuthenticated) return
  try {
    const d = await listerDuels()
    duelsEnAttente.value = d ? { aRepondre: d.a_repondre.length, aJouer: d.a_jouer.length } : null
    const groupes = ['a_repondre', 'a_jouer', 'en_attente'] as const
    const g = d ? groupes.find(k => d[k].length > 0) : undefined
    duelVedette.value = d && g ? { duel: d[g][0]!, groupe: g } : null
    totalDuels.value = d ? d.a_repondre.length + d.a_jouer.length + d.en_attente.length : 0
    victoires.value = d ? d.termines.filter(x => x.vainqueur_id === userStore.user?.id).length : 0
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
    erreurDefi.value = messageErreurJeu(e, t('jeu.resultats_defi.echec_lancement'))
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
  listerVisites().then((l) => {
    visitesApercu.value = l?.visites.slice(0, 3) ?? []
    nombreVisites.value = l?.visites.length ?? 0
  }).catch(() => { visitesApercu.value = [] })
  listerContes().then((l) => { contesApercu.value = l?.contes ?? [] }).catch(() => { contesApercu.value = [] })
  chargerDefis()
  chargerApercu()
  chargerDuels()
  try {
    modules.value = await listerModules()
  }
  catch {
    erreur.value = t('jeu.hub.echec_chargement')
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <JeuBanniereActivites
        :tableau="tableauJoueur"
        :serie-defis="defis?.serie_jours"
        :tour="compteursTour"
        @aide="decouverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('jeu.activites') }]" />
    </template>

    <!-- Rail : ce qui fait revenir (ligue, série, classement), puis la vie de
         la communauté (griot de la semaine, concours). -->
    <template #rail>
      <template v-if="tableauJoueur">
        <JeuLigueResume :tableau="tableauJoueur" />
        <JeuSerieResume :serie="tableauJoueur.serie" />
      </template>
      <section v-else class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
        <h2 class="text-[15px]/[1.4] font-bold text-af-encre">Ligues et séries</h2>
        <p class="text-[13px]/[1.5] text-af-corps">
          Connectez-vous pour rejoindre une ligue de joueurs de votre niveau et suivre votre série de jours joués.
        </p>
        <AfricansBouton variante="secondaire" @click="redirigerVersConnexion">Se connecter</AfricansBouton>
      </section>

      <!-- Championship : le podium et ma place, le classement complet à part. -->
      <section v-if="saisonCourante" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
        <h2 class="flex items-center justify-between gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <span class="flex items-center gap-2">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-chocolat" />
            Championship
          </span>
          <NuxtLink to="/activites/championship" class="text-[12px] font-semibold text-af-chocolat hover:underline">Classement</NuxtLink>
        </h2>
        <p class="-mt-2 text-[12px] text-af-atone">{{ saisonCourante.nom }}</p>
        <ol v-if="apercu?.elements.length" class="flex flex-col gap-1.5" role="list">
          <li
            v-for="l in apercu.elements.slice(0, 3)"
            :key="l.utilisateur_id"
            class="flex items-center gap-2.5 text-[13px]"
            :class="l.utilisateur_id === userStore.user?.id ? 'font-bold text-af-chocolat' : 'text-af-encre'"
          >
            <span class="w-4 text-right font-bold tabular-nums text-af-atone">{{ l.rang }}</span>
            <span class="min-w-0 flex-1 truncate">{{ l.prenom }} {{ l.nom }}</span>
            <span class="tabular-nums">{{ formaterNombre(l.score) }}</span>
          </li>
        </ol>
        <p v-else class="text-[13px] text-af-corps">{{ t('jeu.hub.personne_saison') }}</p>
        <p v-if="apercu?.moi && !apercu.elements.slice(0, 3).some(l => l.utilisateur_id === userStore.user?.id)" class="border-t border-af-bordure pt-2 text-[13px] text-af-corps">
          <i18n-t scope="global" keypath="jeu.hub.vous_etes" tag="span">
            <template #rang><strong class="text-af-chocolat">{{ apercu.moi.rang }}<sup>{{ suffixeRang(apercu.moi.rang) }}</sup></strong></template>
            <template #score>{{ formaterNombre(apercu.moi.score) }}</template>
          </i18n-t>
        </p>
      </section>

      <section v-if="tableauJoueur?.griot" class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
        <h2 class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-feather" class="text-af-chocolat" />
          Griot de la semaine
        </h2>
        <p class="text-[14px]/[1.5] text-af-encre">« {{ tableauJoueur.griot.replique }} »</p>
        <p class="text-[12px]/[1.4] text-af-atone">{{ tableauJoueur.griot.auteur }} · {{ tableauJoueur.griot.joute }}</p>
      </section>
      <section v-show="nombreConcours > 0" class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
        <h2 class="flex items-center justify-between gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          Concours en cours
          <NuxtLink to="/activites/concours" class="text-[12px] font-semibold text-af-chocolat hover:underline">Tous</NuxtLink>
        </h2>
        <JeuConcoursEnCours compact @charge="n => { nombreConcours = n }" />
      </section>
    </template>

    <div class="flex flex-col gap-10 pb-12">
      <!-- 1. Aujourd'hui : ce qui se joue une fois par jour ou par semaine. -->
      <section class="flex flex-col gap-4" aria-labelledby="titre-aujourdhui">
        <div class="flex flex-wrap items-baseline justify-between gap-3">
          <h2 id="titre-aujourdhui" class="text-[20px]/[1.3] font-bold text-af-encre">Aujourd'hui</h2>
        </div>
        <p v-if="erreurDefi" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreurDefi }}</p>
        <div class="grid gap-5 md:grid-cols-2">
          <JeuCarteDefi v-if="defis?.jour" :defi="defis.jour" :maintenant="defis.maintenant" :occupe="defiEnLancement" :serie="defis.serie_jours" @jouer="relever" />
          <JeuCarteDefi v-if="defis?.semaine" :defi="defis.semaine" :maintenant="defis.maintenant" :occupe="defiEnLancement" @jouer="relever" />
        </div>
        <!-- La semaine de flammes : ce qu'on perd si on ne joue pas. -->
        <div v-if="defis?.jour && userStore.isAuthenticated" class="rounded-lg border border-af-bordure bg-af-surface p-4">
          <JeuSemaineSerie
            :serie="defis.serie_jours"
            :fait-aujourdhui="!!defis.jour.ma_partie && defis.jour.ma_partie.etat !== 'en_cours'"
            :maintenant="defis.maintenant"
          />
        </div>
        <p v-if="messageDuel" class="text-[13.5px]/[1.45] font-semibold text-af-vert">{{ messageDuel }}</p>
        <!-- Client seulement : la carte lit le membre connecté, inconnu du rendu serveur. -->
        <ClientOnly>
          <JeuCarteDuelVs
            :duel="duelVedette?.duel ?? null"
            :groupe="duelVedette?.groupe ?? null"
            :moi="{ nom: userStore.user ? `${userStore.user.prenom} ${userStore.user.nom}` : 'Vous', photo: urlMedia(userStore.user?.photo_url) ?? null }"
            :total="totalDuels"
            :victoires="victoires"
            @ouvrir="d => navigateTo(`/activites/duels/${d.id}`)"
            @defier="defier"
          />
        </ClientOnly>
      </section>

      <!-- 2. En ce moment : une rangée de cartes de MÊME forme, bornée à la
           colonne ; elle défile quand elles ne tiennent pas toutes. -->
      <section v-if="enCeMoment.length" class="flex flex-col gap-4" aria-labelledby="titre-en-ce-moment">
        <h2 id="titre-en-ce-moment" class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
          <span class="size-2.5 rounded-full bg-af-live" aria-hidden="true" />
          En ce moment
          <span class="text-[14px] font-normal text-af-atone">· {{ enCeMoment.length }}</span>
        </h2>
        <ul class="-mx-1 grid snap-x snap-mandatory auto-cols-[minmax(240px,1fr)] grid-flow-col gap-4 overflow-x-auto px-1 pt-1 pb-3" role="list">
          <li v-for="carte in enCeMoment" :key="carte.id" class="snap-start">
            <JeuCarteEnCeMoment :carte="carte" />
          </li>
        </ul>
      </section>

      <!-- 3. Les jeux, par famille, tous sur la même tuile, deux par ligne :
           la colonne centrale (entre navigation et rail) ne loge pas plus. -->
      <section class="flex flex-col gap-4" aria-labelledby="titre-explorer">
        <div>
          <h2 id="titre-explorer" class="text-[20px]/[1.3] font-bold text-af-encre">Explorer l'Afrique</h2>
          <p class="text-[14px]/[1.5] text-af-atone">De site en site, de pays en pays, la carte comme terrain de jeu.</p>
        </div>
        <div class="grid gap-4 sm:grid-cols-2">
          <JeuTuileActivite
            vers="/activites/visites"
            icone="fa-solid fa-compass"
            titre="Visites guidées"
            texte="Le griot vous fait visiter un site, arrêt par arrêt : retrouvez les détails, répondez à ses questions."
            :meta="nombreVisites > 0 ? `${nombreVisites} visite${nombreVisites > 1 ? 's' : ''} · en 360° ou en photo` : 'En 360° ou en photo'"
            :image="visitesApercu[0] ? urlMedia(visitesApercu[0].vignette_url) : null"
            badge="Nouveau"
            forme="affiche"
            cta="Visiter"
            vedette
          />
          <JeuTuileActivite
            vers="/activites/tour-afrique"
            icone="fa-solid fa-route"
            titre="Le Tour d'Afrique"
            texte="Traversez le continent pays par pays, gagnez vos étoiles."
            image="/medias-jeu/sites/mg-allee-baobabs.jpg"
            forme="affiche"
            :progression="compteursTour ? compteursTour.reussis / (compteursTour.total || 55) : null"
            :cta="compteursTour?.reussis ? 'Continuer' : 'Partir'"
          >
            <template v-if="compteursTour" #meta>
              {{ compteursTour.reussis }} pays sur {{ compteursTour.total || 55 }} ·
              <font-awesome-icon icon="fa-solid fa-star" class="text-af-or" /> {{ compteursTour.etoiles }}
            </template>
          </JeuTuileActivite>
          <JeuTuileActivite
            vers="/activites/pose-le-pays"
            icone="fa-solid fa-location-dot"
            titre="Pose le pays"
            texte="Situez les pays par leur nom, leur capitale, leur drapeau ou leur silhouette."
            ton="vert"
          />
          <JeuTuileActivite
            v-for="jeu in MINI_JEUX_CARTE.filter(j => j.titre !== 'Silhouette')"
            :key="jeu.vers"
            :vers="jeu.vers"
            :icone="jeu.icone"
            :titre="jeu.titre"
            :texte="jeu.texte"
            :ton="jeu.ton"
          />
        </div>
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-veillee">
        <div>
          <h2 id="titre-veillee" class="text-[20px]/[1.3] font-bold text-af-encre">La veillée</h2>
          <p class="text-[14px]/[1.5] text-af-atone">Les contes des peuples d'Afrique, racontés avec leur source.</p>
        </div>
        <div class="grid gap-4 sm:grid-cols-2">
          <JeuTuileActivite
            vers="/activites/contes"
            icone="fa-solid fa-book-open"
            titre="Contes du terroir"
            texte="Écoutez un conte scène par scène, pariez sur la suite, cherchez les détails, répondez au griot."
            :meta="contesApercu.length > 0 ? `${contesApercu.length} conte${contesApercu.length > 1 ? 's' : ''} · sans compte pour écouter` : 'Sans compte pour écouter'"
            :image="contesApercu[0] ? urlConte(contesApercu[0].vignette_url) : null"
            badge="Nouveau"
            forme="affiche"
            cta="Écouter"
          />
        </div>
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-quiz">
        <div>
          <h2 id="titre-quiz" class="text-[20px]/[1.3] font-bold text-af-encre">Quiz par thème</h2>
          <p class="text-[14px]/[1.5] text-af-atone">Dix épreuves en temps limité : chaque bonne réponse rapporte du score de jeu.</p>
        </div>
        <div v-if="chargement" class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <div v-for="n in 4" :key="n" class="h-56 animate-pulse rounded-lg bg-af-bordure" />
        </div>
        <p
          v-else-if="erreur"
          class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        >
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
          {{ erreur }}
        </p>
        <p v-else-if="modules.length === 0" class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center text-[14px]/[1.5] text-af-corps">
          {{ t('jeu.hub.bientot') }}
        </p>
        <div v-else class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <JeuTuileActivite
            v-for="m in modules"
            :key="m.code"
            :vers="m.disponible ? `/activites/${m.code}` : m.route"
            :icone="`fa-solid fa-${m.icone || 'gamepad'}`"
            :titre="m.libelle"
            :texte="DESCRIPTIONS_MODULES[m.code] ?? 'Une série d\'épreuves sur ce thème.'"
            :meta="m.disponible ? `${m.epreuves_jouables} épreuve${m.epreuves_jouables > 1 ? 's' : ''}` : 'En préparation : contribuez pour l\'ouvrir'"
            :attenue="!m.disponible"
            forme="medaille"
            :ton="m.disponible ? TONS_MODULES[m.code] ?? 'chocolat' : 'atone'"
          />
        </div>
      </section>

      <section class="flex flex-col gap-4" aria-labelledby="titre-affronter">
        <div>
          <h2 id="titre-affronter" class="text-[20px]/[1.3] font-bold text-af-encre">Affronter les autres</h2>
          <p class="text-[14px]/[1.5] text-af-atone">Votes, joutes et concours de la communauté.</p>
        </div>
        <div class="grid gap-4 sm:grid-cols-2">
          <JeuTuileActivite vers="/activites/batailles" icone="fa-solid fa-fire" titre="Qui l'emporte ?" texte="Deux photos, un vote : la gagnante reste et affronte la suivante." cta="Voter" ton="orange" />
          <JeuTuileActivite vers="/activites/joutes" icone="fa-solid fa-feather" titre="Bataille des alliances" texte="Joutes amicales entre peuples liés par une alliance à plaisanterie." cta="Répliquer" ton="vert" />
          <JeuTuileActivite vers="/activites/concours" icone="fa-solid fa-camera" titre="Concours" texte="Déposez une photo ou une vidéo, votez à l'aveugle, montez sur le podium." cta="Participer" />
          <JeuTuileActivite
            vers="/activites/championship"
            icone="fa-solid fa-trophy"
            titre="Championship"
            texte="Chaque bonne réponse fait monter votre pays au classement de la saison."
            :meta="saisonCourante ? saisonCourante.nom : undefined"
            cta="Classement"
            ton="encre"
          />
        </div>
      </section>
    </div>

    <JeuDecouverteModale v-model="decouverte" />

    <JeuProposerDuelModal
      v-model="proposition"
      @propose="d => { messageDuel = d.sera_compte ? t('jeu.mes_duels.envoye') : t('jeu.hub.envoye_amical'); chargerDuels() }"
    />
  </NuxtLayout>
</template>
