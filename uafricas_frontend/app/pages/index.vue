<script setup lang="ts">
import type { CodiMoiPostAPI, CommentaireAPI } from '~/composables/useCodiMoi'
import type { AvisPublicResume } from '~/composables/useRetrouvAmis'
import type { AuteurAfricanitesAPI, DuelAPI } from '~/composables/useAfricanite'
import type { DefiAfricanite } from '~/utils/defisAfricanite'
import type { BrouillonCodimoi } from '~/components/codi-moi/PublierModale.vue'
import type { CarteFil, ChoixFil } from '~/composables/useFil'
import type { Publication } from '~/composables/usePublications'
import { RESUME_VIDE } from '~/utils/reactionsFil'
import { ENVIES_FIL, estEnvie, type EnvieFil } from '~/utils/filEnvies'

/**
 * Fil d'actualité, version 2 (note du 21/12/2026, étape 1).
 *
 * Le SERVEUR compose le fil (`GET /api/fil`) : il choisit les cartes, leur
 * ordre, la raison de chacune et les cartes ajoutées (jeux, applications,
 * partenaires, « à découvrir », bienvenue). La page ne trie plus rien : elle
 * monte les cartes, charge la suite à l'approche du bas, et garde l'envie,
 * l'application ou les mots choisis dans l'adresse (`?envie=`, `?application=`,
 * `?q=`), ce qui permet à la recherche du haut d'y mener.
 *
 * Règle de l'écran (partie 4) : à gauche, où aller (menu, « Mes envies ») ; au
 * centre, le fil ; à droite, aujourd'hui (« Filtrer le fil », puis « Aujourd'hui
 * pour vous » à l'étape 7).
 *
 * Sous le fil vient « À propos d'AfricanS » (`/#a-propos`).
 * `/publications` redirige ici : l'adresse a circulé en partages et en signets.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { initAuth, redirigerVersConnexion } = useAuth()

useHead({
  title: () => t('accueil.fil.titre_page'),
  meta: [{ name: 'description', content: () => t('accueil.decouvrir.meta_description') }],
})

// ── Le choix, tenu dans l'adresse ─────────────────────────────────────────

const lireTexte = (v: unknown) => (typeof v === 'string' && v.trim() ? v.trim() : null)

const choix = computed<ChoixFil>(() => ({
  envie: estEnvie(route.query.envie) ? route.query.envie : 'tout',
  application: lireTexte(route.query.application),
  q: lireTexte(route.query.q),
}))
const filtre = computed(() => choix.value.envie !== 'tout' || !!choix.value.application || !!choix.value.q)

/** Une seule façon de trier à la fois : envie, application ou mots. */
function choisir(c: Partial<ChoixFil>) {
  const query: Record<string, string> = {}
  if (c.envie && c.envie !== 'tout') query.envie = c.envie
  if (c.application) query.application = c.application
  if (c.q) query.q = c.q
  router.push({ path: '/', query })
  if (import.meta.client) window.scrollTo({ top: 0 })
}
const toutRevoir = () => choisir({})

const envieChoisie = computed(() => ENVIES_FIL.find(e => e.id === choix.value.envie)!)
const nomApplication = computed(() => {
  const id = choix.value.application
  if (!id) return ''
  if (id === 'activites') return t('accueil.filtrer.jeux')
  return t(`menu.apps.${id}.label`)
})

// ── Le fil ────────────────────────────────────────────────────────────────

const { lire } = useFil()
const cartes = ref<CarteFil[]>([])
const suivant = ref<string | null>(null)
const total = ref<number | null>(null)
const parApplication = ref<Record<string, number>>({})
// Vrai dès le départ : sinon le rendu serveur annonce un fil vide avant de charger.
const chargement = ref(true)
const chargementSuite = ref(false)
const erreur = ref<string | null>(null)
/** Un choix changé pendant un chargement : la réponse en retard est ignorée. */
let demande = 0

async function charger() {
  const n = ++demande
  chargement.value = true
  erreur.value = null
  try {
    const page = await lire(choix.value, null, 9)
    if (n !== demande) return
    cartes.value = page.cartes
    suivant.value = page.suivant
    total.value = page.total
    if (page.par_application) parApplication.value = page.par_application
  }
  catch (e: any) {
    if (n !== demande) return
    cartes.value = []
    suivant.value = null
    erreur.value = e?.data?.error || e?.message || t('accueil.fil.erreur_publications')
  }
  finally {
    if (n === demande) chargement.value = false
  }
}

/** La suite de la même composition : ce qui a déjà été vu ne bouge plus. */
async function suite(limite = 6) {
  if (!suivant.value || chargementSuite.value || chargement.value) return
  const n = demande
  chargementSuite.value = true
  try {
    const page = await lire(choix.value, suivant.value, limite)
    if (n !== demande) return
    const deja = new Set(cartes.value.map(c => c.cle))
    cartes.value.push(...page.cartes.filter(c => !deja.has(c.cle)))
    suivant.value = page.suivant
  }
  catch {
    // Le bouton « Voir la suite » reste là pour réessayer.
  }
  finally {
    chargementSuite.value = false
  }
}

// Chargement de la suite 500 px avant le bas (partie 6), bouton en secours.
const sentinelle = ref<HTMLElement | null>(null)
let observateur: IntersectionObserver | null = null
watch(sentinelle, (el) => {
  observateur?.disconnect()
  if (!el || typeof IntersectionObserver === 'undefined') return
  observateur = new IntersectionObserver(entrees => {
    if (entrees.some(e => e.isIntersecting)) suite()
  }, { rootMargin: '0px 0px 500px 0px' })
  observateur.observe(el)
})
onBeforeUnmount(() => observateur?.disconnect())

watch(choix, () => charger(), { deep: true })

// ── Africanités en tête de fil (spec 012) ─────────────────────────────────

const { listerAfricanites, marquerVue } = useAfricanite()
const africanites = ref<AuteurAfricanitesAPI[]>([])
const composeurAfricaniteOuvert = ref(false)
const defiDemande = ref<DefiAfricanite | null>(null)
const duelPhoto = ref<DuelAPI | null>(null)
const duelOuvert = ref(false)
const defiDuel = ref<DefiAfricanite | null>(null)
const encartDefi = ref<{ recharger: () => void } | null>(null)
const visionneuseOuverte = ref(false)
const auteurVise = ref<string | null>(null)

const chargerAfricanites = async () => {
  africanites.value = userStore.isAuthenticated ? await listerAfricanites() : []
}

/** Publier exige un compte : `POST /africanites` répondrait 401 après la saisie. */
const ouvrirAfricanite = (defi: DefiAfricanite | null = null, duel: DuelAPI | null = null) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  defiDemande.value = defi
  duelPhoto.value = duel
  composeurAfricaniteOuvert.value = true
}

/** « Lancer un duel avec un ami », depuis la fenêtre ou l'encart du défi. */
const ouvrirDuel = (defi: DefiAfricanite | null) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  composeurAfricaniteOuvert.value = false
  defiDuel.value = defi
  duelOuvert.value = true
}

const apresAfricanite = async (message: string) => {
  notifier(message)
  await chargerAfricanites()
  encartDefi.value?.recharger()
}

/** Le défi du jour (rangée sur téléphone) : la fenêtre s'ouvre sur ses deux tuiles. */
const ouvrirDefiDuJour = () => ouvrirAfricanite()

const retirerStatut = (id: string) => {
  for (const g of africanites.value) g.africanites = g.africanites.filter(a => a.id !== id)
  africanites.value = africanites.value.filter(g => g.africanites.length)
}

const ouvrirVisionneuse = (auteurId: string) => {
  auteurVise.value = auteurId
  visionneuseOuverte.value = true
}

/** L'anneau est corrigé localement : recharger ferait sauter la visionneuse. */
const surVue = async (africaniteId: string) => {
  await marquerVue(africaniteId)
  for (const groupe of africanites.value) {
    const a = groupe.africanites.find(x => x.id === africaniteId)
    if (!a) continue
    a.vue = true
    groupe.a_du_nouveau = groupe.africanites.some(x => !x.vue)
    break
  }
}

// ── Toast ─────────────────────────────────────────────────────────────────

const showToast = ref(false)
const toastMessage = ref('')
const notifier = (message: string) => {
  toastMessage.value = message
  showToast.value = true
  setTimeout(() => { showToast.value = false }, 2500)
}

const copierLien = (chemin: string) => {
  if (import.meta.client && navigator.clipboard) navigator.clipboard.writeText(`${window.location.origin}${chemin}`)
  notifier(t('accueil.fil.lien_copie'))
}

// ── Publier (Codimoi, en attendant l'étape 3) ─────────────────────────────

const { erreur: erreurCodimoi, creerPost, reagir, listerCommentaires, creerCommentaire } = useCodiMoi()
const publierOuvert = ref(false)
const brouillon = ref('')
const publicationEnCours = ref(false)

/** Un visiteur peut lire le fil, pas y publier : la saisie serait perdue sur un 401. */
const ouvrirComposeur = (texte = '') => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  brouillon.value = texte
  publierOuvert.value = true
}

const publierDepuisLeFil = async (donnees: BrouillonCodimoi & { hashtags: string[] }) => {
  publicationEnCours.value = true
  const nouveau = await creerPost({
    type: donnees.categorie,
    contenu: donnees.contenu,
    explication: donnees.explication || undefined,
    nom_auteur_originel: donnees.nomAuteur || undefined,
    pays: donnees.pays || undefined,
    groupe_ethnique: donnees.groupeEthnique || undefined,
    couleur_fond: donnees.couleurFond || undefined,
    hashtags: donnees.hashtags.length ? donnees.hashtags : undefined,
  })
  publicationEnCours.value = false
  // La modale ne se referme que si la publication a abouti.
  if (!nouveau) return notifier(erreurCodimoi.value || t('accueil.fil.erreur_creation'))
  publierOuvert.value = false
  brouillon.value = ''
  notifier(t('accueil.fil.publication_creee'))
  await charger()
}

// ── Publication libre (étape 3) ───────────────────────────────────────────

const publicationOuverte = ref(false)
const fichiersDepart = ref<File[]>([])

/** Un visiteur peut lire le fil, pas y publier : il se connecte d'abord. */
const ouvrirPublication = (fichiers: File[]) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  fichiersDepart.value = fichiers
  publicationOuverte.value = true
}

/** La publication paraît en tête du fil de son auteur, sans recharger. */
const apresPublication = (p: Publication) => {
  fichiersDepart.value = []
  cartes.value.unshift({
    cle: `publication:${p.id}`,
    genre: 'publication',
    sorte: 'message',
    application: 'africans',
    cible: { type: 'publication', id: p.id },
    sobre: null,
    reactions: RESUME_VIDE,
    donnee: p,
  })
  const video = p.medias.find(m => m.sorte === 'video')
  notifier(
    p.etat === 'relecture' ? t('accueil.publier.relecture')
      : video && video.sorte === 'video' && !video.prete ? t('accueil.publier.conversion')
        : t('accueil.publier.parue'),
  )
}

const retirerCarte = (cle: string) => {
  cartes.value = cartes.value.filter(c => c.cle !== cle)
}

// ── Cartes Codimoi : réagir, ouvrir, partager ─────────────────────────────

const selectedPost = ref<CodiMoiPostAPI | null>(null)
const selectedPostCommentaires = ref<CommentaireAPI[]>([])
const chargementCommentaires = ref(false)

const carteCodimoi = (id: string) => cartes.value.find(c => c.genre === 'codimoi' && c.donnee?.id === id)

const mettreAJourPostCodimoi = (post: CodiMoiPostAPI) => {
  const carte = carteCodimoi(post.id)
  if (carte) carte.donnee = post
  if (selectedPost.value?.id === post.id) selectedPost.value = post
}

const lienCodimoi = (id: string) => copierLien(`/codi-moi/${id}`)

async function surCodimoi(action: 'like' | 'dislike' | 'ouvrir' | 'partager', post: CodiMoiPostAPI) {
  if (action === 'partager') return lienCodimoi(post.id)
  if (action === 'ouvrir') {
    selectedPost.value = post
    chargementCommentaires.value = true
    selectedPostCommentaires.value = []
    const resultat = await listerCommentaires(post.id)
    if (resultat) selectedPostCommentaires.value = resultat.commentaires
    chargementCommentaires.value = false
    return
  }
  const misAJour = await reagir(post.id, action)
  if (misAJour) mettreAJourPostCodimoi(misAJour)
}

const fermerPostCodimoi = () => {
  selectedPost.value = null
  selectedPostCommentaires.value = []
}

const reagirModalCodimoi = async (type: 'like' | 'dislike') => {
  if (!selectedPost.value) return
  const misAJour = await reagir(selectedPost.value.id, type)
  if (misAJour) mettreAJourPostCodimoi(misAJour)
}

const commenterModalCodimoi = async (contenu: string) => {
  const post = selectedPost.value
  if (!post) return
  const commentaire = await creerCommentaire(post.id, contenu)
  if (!commentaire) return notifier(erreurCodimoi.value || t('accueil.fil.erreur_commentaire'))
  selectedPostCommentaires.value.unshift(commentaire)
  post.nombre_commentaires++
  const carte = carteCodimoi(post.id)
  if (carte && carte.donnee !== post) carte.donnee.nombre_commentaires++
}

// ── Avis de recherche : partage compté par le serveur ─────────────────────

const { incrementerPartage } = useRetrouvAmis()
const partagerAvis = async (avis: AvisPublicResume) => {
  if (import.meta.client && navigator.clipboard) {
    navigator.clipboard.writeText(`${window.location.origin}/retrouve-amis/public/${avis.slug}`)
  }
  notifier(t('accueil.fil.lien_avis_copie'))
  const res = await incrementerPartage(avis.slug)
  const carte = res && cartes.value.find(c => c.genre === 'avis_recherche' && c.donnee?.id === avis.id)
  if (carte) carte.donnee = { ...carte.donnee, compteur_partages: res!.compteur_partages }
}

// ── Ancres ────────────────────────────────────────────────────────────────

// `/#a-propos` : la section est sous un fil qui se charge après coup.
const ancreAPropos = useAncreTardive('a-propos')
const ANCRE_A_PROPOS = '#a-propos'
const DELAI_ANCRE = 5000

watch(() => route.hash, (hash) => {
  if (hash !== ANCRE_A_PROPOS) return ancreAPropos.relacher()
  ancreAPropos.caler()
  if (!chargement.value) ancreAPropos.relacherDans(DELAI_ANCRE)
})

/** Retour de connexion sur une carte de jeu (`#carte-jeu-…`) : on charge jusqu'à elle. */
async function rejoindreCarteJeu() {
  if (!route.hash.startsWith('#carte-jeu-')) return
  const cible = route.hash.slice(1)
  for (let essai = 0; essai < 6; essai++) {
    await nextTick()
    const el = document.getElementById(cible)
    if (el) return el.scrollIntoView({ block: 'center' })
    if (!suivant.value) return
    await suite(9)
  }
}

onMounted(async () => {
  if (route.hash === ANCRE_A_PROPOS) ancreAPropos.caler()
  // Le jeton n'existe qu'en mémoire du navigateur : le fil se compose après la
  // reprise de session, sans quoi un membre recevrait d'abord le fil d'un visiteur.
  await initAuth()
  await charger()
  ancreAPropos.relacherDans(DELAI_ANCRE)
  await rejoindreCarteJeu()
  await chargerAfricanites()
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #sous-nav>
      <FilMesEnvies :model-value="choix.envie" :total="total" @update:model-value="(e: EnvieFil) => choisir({ envie: e })" />
    </template>

    <div class="flex flex-col gap-6">
      <!-- Toujours rendue, même pour un visiteur : le cercle « + » est une entrée en soi. -->
      <AfricansRangeeAfricanites :groupes="africanites" @publier="ouvrirAfricanite()" @defi="ouvrirDefiDuJour" @ouvrir="ouvrirVisionneuse" />

      <FilPublier @ecrire="ouvrirPublication" @proverbe="ouvrirComposeur()" />

      <!-- Téléphone et tablette : les envies en pastilles, au nom seul. -->
      <FilMesEnvies
        class="lg:hidden"
        variante="pastilles"
        :model-value="choix.envie"
        @update:model-value="(e: EnvieFil) => choisir({ envie: e })"
      />

      <!-- Ce qui trie le fil, et comment revenir à tout. -->
      <div class="flex flex-col gap-1" aria-live="polite">
        <p v-if="choix.application" class="text-[15px]/[1.4] text-af-corps">
          {{ t('accueil.tri.seulement', { nom: nomApplication }) }}
          <button type="button" class="ms-2 font-semibold text-af-chocolat underline underline-offset-[3px]" @click="toutRevoir">{{ t('accueil.tri.revenir') }}</button>
        </p>
        <p v-else-if="choix.q" class="text-[15px]/[1.4] text-af-corps">
          {{ t('accueil.tri.mots', { n: total ?? 0, mots: choix.q }, total ?? 0) }}
          <button type="button" class="ms-2 font-semibold text-af-chocolat underline underline-offset-[3px]" @click="toutRevoir">{{ t('accueil.tri.revenir') }}</button>
        </p>
        <template v-else>
          <p v-if="choix.envie !== 'tout'" class="text-[14px]/[1.4] text-af-atone">
            <i18n-t scope="global" keypath="accueil.tri.envie" :plural="total ?? 0" tag="span">
              <template #envie><strong class="font-semibold text-af-encre">{{ t(envieChoisie.cle) }}</strong></template>
              <template #n>{{ total ?? 0 }}</template>
            </i18n-t>
            <button type="button" class="ms-2 font-semibold text-af-chocolat underline underline-offset-[3px]" @click="toutRevoir">{{ t('accueil.fin.tout_revoir') }}</button>
          </p>
          <!-- La phrase de l'envie, soulignée des cinq couleurs du continent. -->
          <h2 class="w-fit text-[20px]/[1.3] text-af-encre">
            {{ t(envieChoisie.phrase) }}
            <span class="mt-1.5 grid h-1 grid-cols-5" aria-hidden="true">
              <span class="bg-af-chocolat" /><span class="bg-af-or" /><span class="bg-af-orange" /><span class="bg-af-vert" /><span class="bg-af-indigo" />
            </span>
          </h2>
        </template>
      </div>

      <!-- Chargement : squelettes à l'anatomie d'une carte du fil. -->
      <div v-if="chargement" class="flex flex-col gap-6" :aria-label="t('commun.etats.chargement')">
        <div v-for="n in 3" :key="n" class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
          <div class="flex items-center gap-3 p-4">
            <div class="size-11 animate-pulse rounded-full bg-af-bordure" />
            <div class="flex-1 space-y-2">
              <div class="h-3 w-1/3 animate-pulse rounded bg-af-bordure" />
              <div class="h-3 w-1/4 animate-pulse rounded bg-af-bordure" />
            </div>
          </div>
          <div class="aspect-[16/10] w-full animate-pulse bg-af-bordure" />
          <div class="h-10" />
        </div>
      </div>

      <div v-else-if="erreur" class="rounded-lg border border-af-live/30 bg-af-surface p-6" role="alert">
        <p class="flex items-center gap-3 text-[16px]/[1.4] font-bold">
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="text-af-live" />
          {{ t('accueil.fil.erreur_titre') }}
        </p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreur }}</p>
        <AfricansBouton class="mt-5" variante="secondaire" icone="fa-solid fa-rotate-right" @click="charger">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <template v-else>
        <!-- Une application choisie sans carte : sa présentation. -->
        <FilCarteApplication
          v-if="!cartes.length && choix.application && choix.application !== 'activites'"
          :application="choix.application"
        />

        <div v-if="cartes.length" class="flex flex-col gap-6">
          <FilCarteDuFil
            v-for="carte in cartes"
            :key="carte.cle"
            :carte="carte"
            @codimoi="surCodimoi"
            @avis="partagerAvis"
            @copier="copierLien"
            @retiree="retirerCarte"
            @message="notifier"
          />
        </div>

        <template v-if="suivant">
          <div ref="sentinelle" aria-hidden="true" />
          <button
            type="button"
            class="self-center rounded border border-af-encre px-5 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-200 ease-out hover:bg-af-surface disabled:opacity-60"
            :disabled="chargementSuite"
            @click="suite(8)"
          >
            {{ chargementSuite ? t('commun.etats.chargement') : t('accueil.fin.voir_suite') }}
          </button>
        </template>
        <FilFinDuFil v-else :vide="!cartes.length" :filtre="filtre" @revoir="toutRevoir" @publier="ouvrirComposeur()" />
      </template>

      <AccueilAPropos class="mt-8" />
    </div>

    <template #rail>
      <FilAujourdhuiPourVous
        ref="encartDefi"
        :envie="choix.envie"
        @relever="(d: DefiAfricanite) => ouvrirAfricanite(d)"
        @photo="(d: DuelAPI) => ouvrirAfricanite(null, d)"
        @duel="ouvrirDuel"
        @message="notifier"
        @proverbe="ouvrirComposeur()"
      />
      <FilFiltrerLeFil
        :model-value="choix.application"
        :par-application="parApplication"
        @update:model-value="(a: string | null) => choisir({ application: a })"
      />
    </template>

    <AfricansComposeurAfricanite
      v-model="composeurAfricaniteOuvert"
      :defi-demande="defiDemande"
      :duel="duelPhoto"
      @publiee="apresAfricanite"
      @duel="ouvrirDuel"
    />
    <FilFenetreDuel v-model="duelOuvert" :defi="defiDuel" @lance="(m: string) => { notifier(m); encartDefi?.recharger() }" />
    <FilFenetrePublier v-model="publicationOuverte" :fichiers="fichiersDepart" @publiee="apresPublication" />

    <AfricansVisionneuseAfricanite
      v-model="visionneuseOuverte"
      :groupes="africanites"
      :auteur-initial="auteurVise"
      @vue="surVue"
      @retire="retirerStatut"
      @message="notifier"
    />

    <CodiMoiPublierModale
      v-model="publierOuvert"
      :en-cours="publicationEnCours"
      :contenu-initial="brouillon"
      @publier="publierDepuisLeFil"
    />

    <CodiMoiPostModal
      :post="selectedPost"
      :commentaires="selectedPostCommentaires"
      :chargement-commentaires="chargementCommentaires"
      @close="fermerPostCodimoi"
      @like="reagirModalCodimoi('like')"
      @dislike="reagirModalCodimoi('dislike')"
      @share="selectedPost && lienCodimoi(selectedPost.id)"
      @commenter="commenterModalCodimoi"
    />

    <Transition name="af-surgir">
      <div
        v-if="showToast"
        class="fixed end-6 bottom-6 z-100 rounded-lg border border-af-vert bg-af-surface px-5 py-4 shadow-md font-af"
        role="status"
      >
        <p class="flex items-center gap-3 text-[14px]/[1.4]">
          <font-awesome-icon icon="fa-solid fa-circle-check" class="text-af-vert" />
          {{ toastMessage }}
        </p>
      </div>
    </Transition>
  </NuxtLayout>
</template>

<style scoped>
.af-surgir-enter-active,
.af-surgir-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}
.af-surgir-enter-from,
.af-surgir-leave-to {
  opacity: 0;
  transform: translateY(12px);
}
</style>
