<script setup lang="ts">
/**
 * Un conte du terroir (feature 027), dans le gabarit plein écran du jeu.
 *
 *   présentation ─┬─ veillée (tout le monde, sans compte) : on écoute
 *                 └─ lecture (membre) : scène → narration → pari → détails
 *                    → scène suivante → … → quiz (partie ordinaire) → bilan
 *
 * Le serveur tient tout : la vraie suite d'un pari n'arrive qu'après le
 * choix, la position d'un détail qu'après sa trouvaille, et le conte ne
 * change jamais selon les paris. La page affiche ce qu'il renvoie.
 */
import type { CorrectionAPI, PresentationAPI, ReponseJoueur, IssueReponse } from '~/composables/useJeu'
import type {
  BilanConteAPI, EtatLectureAPI, PageVeilleeAPI, PersonnageAPI, RevelationPariAPI, SceneAPI,
} from '~/composables/useContes'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'
import { messageErreurJeu } from '~/composables/useJeu'
import { urlConte } from '~/composables/useContes'
import { useUserStore } from '~/stores/user'

definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug))
const userStore = useUserStore()
const contes = useContes()
const { suivante, repondre, declarerInjouable } = useJeu()
const { sonActif, basculerSon, jouer } = useSonsJeu()

const { data: conte, error: erreurPresentation } = await useAsyncData(
  () => `conte-${slug.value}`,
  () => contes.presentation(slug.value),
)

useHead(() => ({ title: conte.value ? `${conte.value.titre} | Contes du terroir | AfricanS` : 'Conte du terroir | AfricanS' }))
// Chemin brut : `useApercuSocial` le rend absolu sans lire la configuration
// dans un getter (ce que fait `urlConte`, fatal au rendu serveur).
useApercuSocial(() => ({
  titre: conte.value?.titre ?? 'Conte du terroir',
  description: conte.value?.accroche ?? 'Un conte africain raconté à la veillée, sur AfricanS.',
  image: conte.value?.couverture_url,
  type: 'article',
}))

const relirePresentation = async () => {
  try {
    const p = await contes.presentation(slug.value)
    if (p) conte.value = p
  }
  catch {
    // La présentation rendue côté serveur reste affichée.
  }
}

// ── État ───────────────────────────────────────────────────────────────────
type Mode = 'presentation' | 'veillee' | 'lecture' | 'quiz' | 'bilan'
const mode = ref<Mode>('presentation')
const etat = ref<EtatLectureAPI | null>(null)
const scene = ref<SceneAPI | null>(null)
const narrationFinie = ref(false)
const revelation = ref<RevelationPariAPI | null>(null)
const narration = ref<{ suite: () => Promise<void> } | null>(null)
const titreScene = ref<HTMLElement | null>(null)
const personnage = ref<PersonnageAPI | null>(null)
const ficheOuverte = ref(false)
const bilan = ref<BilanConteAPI | null>(null)
const page = ref<PageVeilleeAPI | null>(null)

const quiz = ref<PresentationAPI | null>(null)
const correction = ref<CorrectionAPI | null>(null)
const selection = ref<number | null>(null)
const choix = ref<number | null>(null)
const carte = ref<{ valider: () => void, pret: boolean } | null>(null)

const envoi = ref(false)
const erreur = ref('')
const annonce = ref('')
const quitterOuvert = ref(false)
const humeur = ref<HumeurGriot>('accueil')
const phraseGriot = ref<string | null>(null)

const action = async <T>(f: () => Promise<T>, defaut: string): Promise<T | null> => {
  erreur.value = ''
  envoi.value = true
  try {
    return await f()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, defaut).replace(/^Conflit\s*:\s*/, '')
    return null
  }
  finally {
    envoi.value = false
  }
}

const ouvrirPersonnage = (p: PersonnageAPI) => {
  personnage.value = p
  ficheOuverte.value = true
}

/** Phrase du griot à l'entrée d'une scène : la formule d'ouverture en scène 1. */
const phraseEntree = (rang: number) => {
  const p = conte.value?.provenance
  if (rang === 1 && p?.formule_ouverture) return p.formule_ouverture
  return null
}

// ── Veillée (sans compte, rien n'est écrit) ────────────────────────────────
const ouvrirPageVeillee = async (rang: number) => {
  const p = await action(() => contes.veillee(slug.value, rang), 'La veillée n\'a pas pu continuer.')
  if (!p) return
  page.value = p
  narrationFinie.value = false
  humeur.value = 'accueil'
  phraseGriot.value = p.scene ? phraseEntree(p.rang) : null
  if (import.meta.client) {
    window.scrollTo({ top: 0 })
    // Le lecteur d'écran annonce la nouvelle scène : le focus va sur son titre.
    nextTick(() => titreScene.value?.focus())
  }
}

const ecouterVeillee = async () => {
  mode.value = 'veillee'
  await ouvrirPageVeillee(1)
}

// ── Lecture d'un membre ────────────────────────────────────────────────────
const detailsRestants = computed(() => scene.value?.details?.filter(d => !d.trouve && !d.passe).length ?? 0)

/** Conte illustré en cases (format webtoon) : la bande remplace la scène. */
const enCases = (s: { fragments: { cases?: unknown[] }[] } | null | undefined) =>
  !!s?.fragments.some(f => f.cases?.length)
/** En cases, la scène ne revient que pour chercher les détails, sous la bande et après elle. */
const sceneSousBande = computed(() => enCases(scene.value) && narrationFinie.value && !!scene.value?.details?.length)
const blocSceneSousBande = ref<HTMLElement | null>(null)
watch(sceneSousBande, async (oui) => {
  if (!oui || !import.meta.client) return
  await nextTick()
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  blocSceneSousBande.value?.scrollIntoView({ behavior: reduit ? 'auto' : 'smooth', block: 'start' })
})
const pariAttendu = computed(() => !!scene.value?.pari && scene.value.pari.mon_choix == null)

const chargerScene = async (rang: number) => {
  if (!etat.value) return
  const s = await action(() => contes.scene(etat.value!.lecture_id, rang), 'La scène n\'a pas pu s\'ouvrir.')
  if (!s) return
  scene.value = s
  revelation.value = null
  // Pari déjà fait (reprise) : la scène arrive complète, rien n'est à attendre.
  narrationFinie.value = s.franchie
  humeur.value = 'accueil'
  phraseGriot.value = phraseEntree(rang)
  annonce.value = ''
  if (import.meta.client) {
    window.scrollTo({ top: 0 })
    // Le lecteur d'écran annonce la nouvelle scène : le focus va sur son titre.
    nextTick(() => titreScene.value?.focus())
  }
}

const allerOuEtat = async (e: EtatLectureAPI) => {
  etat.value = e
  if (e.scene_courante <= e.total) {
    mode.value = 'lecture'
    await chargerScene(e.scene_courante)
  }
  else {
    await lancerQuiz()
  }
}

const commencer = async () => {
  if (!userStore.isAuthenticated) {
    await navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  if (!conte.value) return
  const e = await action(() => contes.commencer(conte.value!.id), 'Le conte n\'a pas pu commencer.')
  if (e) await allerOuEtat(e)
}

const parier = async (choixPari: number) => {
  if (!etat.value || !scene.value) return
  const r = await action(() => contes.parier(etat.value!.lecture_id, scene.value!.id, choixPari), 'Votre pari n\'a pas pu être enregistré.')
  if (!r) return
  revelation.value = r
  if (scene.value.pari) {
    scene.value.pari.mon_choix = r.mon_choix
    scene.value.pari.vraie = r.vraie
  }
  if (!r.deja_fait) jouer(r.juste ? 'juste' : 'faux')
  humeur.value = r.juste ? 'bravo' : 'accueil'
  phraseGriot.value = r.juste ? 'Tu l\'avais deviné !' : 'Écoute plutôt comment on le raconte…'
  const dejaLa = new Set(scene.value.fragments.map(f => f.ordre))
  scene.value.fragments.push(...r.fragments_apres.filter(f => !dejaLa.has(f.ordre)))
  if (r.fragments_apres.length) {
    narrationFinie.value = false
    await nextTick()
    await narration.value?.suite()
  }
}

const viser = async (u: number, v: number) => {
  if (!etat.value || !scene.value || envoi.value || detailsRestants.value === 0) return
  const r = await action(() => contes.viser(etat.value!.lecture_id, scene.value!.id, u, v), 'La visée n\'a pas abouti.')
  if (!r || !scene.value) return
  scene.value.essais_manques = r.essais_manques
  scene.value.peut_passer = r.peut_passer
  if (r.trouve && r.detail) {
    const d = scene.value.details?.find(x => x.id === r.detail!.id)
    if (d) Object.assign(d, { trouve: true, position: r.detail.position, libelle: r.detail.libelle, explication: r.detail.explication })
    jouer('juste')
    humeur.value = 'bravo'
    phraseGriot.value = `Bien vu : ${r.detail.libelle} !`
    annonce.value = `Trouvé : ${r.detail.libelle}. ${r.detail.explication}`
  }
  else {
    jouer('faux')
    humeur.value = 'oups'
    phraseGriot.value = 'Pas là… Cherche encore.'
    annonce.value = 'Rien à cet endroit. Cherchez encore.'
    // L'indice renforcé et le droit de passer arrivent avec la scène relue.
    if (r.essais_manques === 5 || r.peut_passer) {
      const s = await contes.scene(etat.value.lecture_id, scene.value.rang).catch(() => null)
      if (s && scene.value) scene.value.details = s.details
    }
  }
}

const passer = async (detailId: string) => {
  if (!etat.value || !scene.value) return
  const r = await action(() => contes.passer(etat.value!.lecture_id, detailId), 'Le détail n\'a pas pu être passé.')
  if (!r) return
  const d = scene.value.details?.find(x => x.id === r.id)
  if (d) Object.assign(d, { passe: true, position: r.position, libelle: r.libelle, explication: r.explication })
  annonce.value = `${r.libelle} : ${r.explication}`
}

const franchir = async () => {
  if (!etat.value || !scene.value) return
  const e = await action(() => contes.franchir(etat.value!.lecture_id, scene.value!.id), 'Impossible de continuer.')
  if (e) await allerOuEtat(e)
}

/** L'unique bouton de la barre d'action, selon l'avancement de la scène. */
const actionScene = computed(() => {
  if (!narrationFinie.value) return { libelle: 'Écoutez la scène jusqu\'au bout', active: false }
  if (pariAttendu.value) return { libelle: 'Faites votre pari sur la suite', active: false }
  if (detailsRestants.value > 0) {
    return { libelle: `Encore ${detailsRestants.value} détail${detailsRestants.value > 1 ? 's' : ''} à trouver dans la scène`, active: false }
  }
  const derniere = scene.value && etat.value && scene.value.rang >= etat.value.total
  return { libelle: derniere ? 'Vers les questions du griot' : 'Scène suivante', active: true }
})

// ── Quiz final : une partie ordinaire ──────────────────────────────────────
const lancerQuiz = async () => {
  if (!etat.value?.partie_id) return terminer()
  mode.value = 'quiz'
  correction.value = null
  selection.value = null
  choix.value = null
  const p = await action(() => suivante(etat.value!.partie_id!), 'La question n\'a pas pu être posée.')
  if (!p) return
  if (p.terminee || !p.epreuve) {
    quiz.value = null
    await terminer()
    return
  }
  quiz.value = p
  humeur.value = 'accueil'
  phraseGriot.value = null
}

const envoyer = async (reponse: ReponseJoueur | number | null) => {
  if (!quiz.value?.epreuve || correction.value || envoi.value || !etat.value?.partie_id) return
  choix.value = typeof reponse === 'number' ? reponse : null
  const c = await action(() => repondre(etat.value!.partie_id!, quiz.value!.rang, reponse), 'Votre réponse n\'a pas pu être enregistrée.')
  if (!c) return
  correction.value = c
  if (c.issue === 'bonne') {
    jouer('juste')
    humeur.value = 'bravo'
    phraseGriot.value = 'Bravo, c\'est juste !'
  }
  else {
    jouer('faux')
    humeur.value = 'oups'
    phraseGriot.value = c.issue === 'sans_reponse' ? 'Le temps a filé…' : 'Pas cette fois.'
  }
}

const validerQuiz = () => {
  if (!quiz.value?.epreuve) return
  if (quiz.value.epreuve.type_reponse === 'choix') {
    if (selection.value != null) envoyer(selection.value)
  }
  else {
    carte.value?.valider()
  }
}

const passerInjouable = async () => {
  if (!quiz.value || !etat.value?.partie_id) return
  const c = await action(() => declarerInjouable(etat.value!.partie_id!, quiz.value!.rang), 'L\'épreuve n\'a pas pu être passée.')
  if (c) correction.value = c
}

const terminer = async () => {
  if (!etat.value) return
  const b = await action(() => contes.terminer(etat.value!.lecture_id), 'Le conte n\'a pas pu être terminé.')
  if (b) {
    bilan.value = b
    mode.value = 'bilan'
    jouer('fin')
    relirePresentation()
  }
}

// ── HUD et clavier ─────────────────────────────────────────────────────────
const enJeu = computed(() => mode.value === 'lecture' || mode.value === 'quiz')
const hudRang = computed(() => (mode.value === 'quiz' ? (etat.value?.total ?? 0) + 1 : scene.value?.rang ?? 1))
const hudSur = computed(() => (etat.value?.total ?? 0) + 1)
const hudIssues = computed<Record<number, IssueReponse>>(() => {
  const n = mode.value === 'quiz' ? (etat.value?.total ?? 0) + 1 : (scene.value?.rang ?? 1)
  return Object.fromEntries(Array.from({ length: n - 1 }, (_, i) => [i + 1, 'bonne' as IssueReponse]))
})

const surTouche = (e: KeyboardEvent) => {
  if (quitterOuvert.value || ficheOuverte.value) return
  const cible = e.target
  if (mode.value === 'quiz') {
    if (cible instanceof Element && cible.closest('input, textarea, select, [role="dialog"]')) return
    if (e.metaKey || e.ctrlKey || e.altKey) return
    if (e.key === 'Enter') {
      e.preventDefault()
      if (correction.value) lancerQuiz()
      else validerQuiz()
      return
    }
    const epreuve = quiz.value?.epreuve
    if (!epreuve || epreuve.type_reponse !== 'choix' || correction.value) return
    const touche = e.key.toLowerCase()
    const index = '123456'.includes(touche) ? '123456'.indexOf(touche) : 'abcdef'.indexOf(touche)
    const proposition = index >= 0 ? epreuve.propositions[index] : undefined
    if (proposition) {
      e.preventDefault()
      selection.value = proposition.cle
    }
    return
  }
  if (mode.value !== 'lecture') return
  if (e.key === 'Escape') quitterOuvert.value = true
}

onMounted(() => {
  window.addEventListener('keydown', surTouche)
  // Le jeton arrive souvent APRÈS le montage (restauré par le plugin
  // d'authentification) : on relit alors la présentation, pour la lecture en
  // cours et les étoiles du membre.
  watch(() => userStore.accessToken, (jeton) => {
    if (jeton && !etat.value) relirePresentation()
  }, { immediate: true })
})
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))

const quitter = async () => {
  quitterOuvert.value = false
  await navigateTo('/activites/contes')
}

// ── Signaler un conte (FR-032) : jamais de retrait automatique ─────────────
const MOTIFS_SIGNALEMENT = [
  { value: 'sacre', label: 'Ce conte est sacré ou initiatique' },
  { value: 'inexact', label: 'Il est inexact ou mal attribué' },
  { value: 'irrespectueux', label: 'Il manque de respect à sa tradition' },
  { value: 'droits', label: 'Il reprend un texte protégé' },
  { value: 'autre', label: 'Autre raison' },
]
const signalementOuvert = ref(false)
const modaleSignalement = ref<{ setLoading: (v: boolean) => void, setError: (m: string) => void, setSuccess: (m: string) => void } | null>(null)
const ouvrirSignalement = async () => {
  if (!userStore.isAuthenticated) {
    await navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  signalementOuvert.value = true
}
const envoyerSignalement = async ({ motif, description }: { motif: string, description: string }) => {
  if (!conte.value) return
  modaleSignalement.value?.setLoading(true)
  try {
    await contes.signaler(conte.value.id, motif, description)
    modaleSignalement.value?.setSuccess('Merci : l\'équipe va relire ce conte avec sa source.')
  }
  catch (e) {
    modaleSignalement.value?.setError(messageErreurJeu(e, 'Le signalement n\'a pas pu être envoyé.').replace(/^Conflit\s*:\s*/, ''))
  }
}

const revenirPresentation = () => {
  mode.value = 'presentation'
  page.value = null
  relirePresentation()
}
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <JeuHudPartie
      v-if="enJeu && etat"
      :rang="hudRang"
      :sur="hudSur"
      :issues="hudIssues"
      :serie="0"
      :score="0"
      :avec-score="false"
      :son-actif="sonActif"
      @quitter="quitterOuvert = true"
      @basculer-son="basculerSon"
    />
    <header v-else class="border-b border-af-bordure bg-af-fond">
      <div class="mx-auto flex w-full max-w-5xl items-center gap-3 px-4 py-3">
        <NuxtLink
          v-if="mode === 'presentation' || mode === 'bilan'"
          to="/activites/contes"
          class="inline-flex items-center gap-2 rounded px-3 py-2 text-[14px] font-semibold text-af-corps transition-colors duration-150 ease-out hover:text-af-chocolat"
        >
          <font-awesome-icon icon="fa-solid fa-arrow-left" />
          Contes du terroir
        </NuxtLink>
        <button
          v-else
          type="button"
          class="inline-flex items-center gap-2 rounded px-3 py-2 text-[14px] font-semibold text-af-corps transition-colors duration-150 ease-out hover:text-af-chocolat"
          @click="revenirPresentation"
        >
          <font-awesome-icon icon="fa-solid fa-arrow-left" />
          Quitter la veillée
        </button>
        <span v-if="mode === 'veillee' && page" class="ml-auto text-[13px] text-af-atone tabular-nums">
          {{ page.scene ? `Scène ${page.rang} sur ${page.total}` : 'Fin du conte' }}
        </span>
      </div>
    </header>

    <main
      class="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-4 px-4 pt-5"
      :class="mode === 'quiz' ? (correction ? 'pb-[22rem]' : 'pb-32') : mode === 'lecture' ? 'pb-32' : 'pb-16'"
    >
      <p
        v-if="erreur"
        class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- ── Introuvable ─────────────────────────────────────────────── -->
      <div v-if="erreurPresentation || !conte" class="mx-auto flex max-w-md flex-col items-center gap-4 py-16 text-center">
        <JeuLudiqueGriot humeur="oups" phrase="Ce conte n'existe pas, ou il est en cours de relecture." :taille="88" />
        <AfricansBouton vers="/activites/contes" icone="fa-solid fa-book-open">Voir les contes</AfricansBouton>
      </div>

      <!-- ── Présentation ────────────────────────────────────────────── -->
      <section v-else-if="mode === 'presentation'" class="flex flex-col gap-8 py-4">
        <div class="grid gap-8 lg:grid-cols-[1.1fr_.9fr] lg:items-start">
          <div class="overflow-hidden rounded-lg border border-af-bordure bg-af-encre">
            <img
              v-if="conte.couverture_url"
              :src="urlConte(conte.couverture_url) ?? ''"
              alt=""
              class="aspect-[3/2] w-full object-cover"
            >
          </div>
          <div class="flex flex-col gap-5">
            <div class="flex flex-col gap-2">
              <p class="text-[12px] font-semibold tracking-[0.12em] text-af-chocolat uppercase">
                Conte du terroir<template v-if="conte.provenance.peuple"> · {{ conte.provenance.peuple }}</template>
              </p>
              <h1 class="text-[30px]/[1.1] text-balance text-af-encre sm:text-[38px]/[1.05]">{{ conte.titre }}</h1>
              <p v-if="conte.accroche" class="text-[16px]/[1.5] text-af-corps">{{ conte.accroche }}</p>
              <CommonBoutonPartager class="self-start" :texte="`« ${conte.titre} », un conte à écouter à la veillée sur AfricanS`" />
            </div>
            <dl class="flex flex-wrap gap-x-6 gap-y-2 text-[14px] text-af-corps">
              <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-book-open" class="text-af-atone" /><dt class="sr-only">Scènes</dt><dd>{{ conte.nombre_scenes }} scènes</dd></div>
              <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-hourglass-half" class="text-af-atone" /><dt class="sr-only">Durée</dt><dd>{{ conte.duree_minutes }} min</dd></div>
              <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-circle-question" class="text-af-atone" /><dt class="sr-only">Questions</dt><dd>{{ conte.nombre_quiz }} questions</dd></div>
            </dl>
            <div class="flex flex-wrap items-center gap-3">
              <button
                type="button"
                class="h-12 rounded bg-af-chocolat px-6 text-[16px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-encre disabled:opacity-60"
                :disabled="envoi"
                @click="commencer"
              >
                {{ conte.ma_lecture ? `Reprendre (scène ${Math.min(conte.ma_lecture.scenes_franchies + 1, conte.nombre_scenes)})` : conte.terminee ? 'Rejouer ce conte' : 'Jouer ce conte' }}
              </button>
              <button
                type="button"
                class="h-12 rounded border border-af-encre px-5 text-[16px] font-semibold text-af-encre transition-colors duration-150 ease-out hover:bg-af-surface disabled:opacity-60"
                :disabled="envoi"
                @click="ecouterVeillee"
              >
                <font-awesome-icon icon="fa-solid fa-fire" class="mr-2" />
                Écouter la veillée
              </button>
            </div>
            <ClientOnly>
              <p v-if="!userStore.isAuthenticated" class="text-[13px] text-af-atone">
                La veillée s'écoute sans compte. Pour parier sur la suite, chercher les détails et répondre au griot, il faut se connecter.
              </p>
            </ClientOnly>
          </div>
        </div>

        <section class="rounded-lg border border-af-bordure bg-af-surface p-5" aria-labelledby="provenance-titre">
          <h2 id="provenance-titre" class="mb-4 text-[20px] text-af-encre">D'où vient ce conte</h2>
          <JeuConteProvenanceConte :provenance="conte.provenance" :relecture="conte.relecture" />
          <button type="button" class="mt-4 inline-flex items-center gap-2 text-[13px] text-af-atone hover:text-af-chocolat hover:underline" @click="ouvrirSignalement">
            <font-awesome-icon icon="fa-solid fa-flag" />
            Signaler ce conte
          </button>
        </section>
      </section>

      <!-- ── Veillée ─────────────────────────────────────────────────── -->
      <template v-else-if="mode === 'veillee' && page">
        <template v-if="page.scene">
          <h2 ref="titreScene" tabindex="-1" class="text-[24px]/[1.15] text-af-encre focus:outline-none">{{ page.scene.titre }}</h2>
          <JeuLudiqueGriot v-if="phraseGriot" :humeur="humeur" :phrase="phraseGriot" :taille="56" />
          <div v-if="!enCases(page.scene)" class="h-[44svh] min-h-64">
            <JeuConteSceneConte :scene="page.scene" @personnage="ouvrirPersonnage" />
          </div>
          <JeuConteNarrationConte :fragments="page.scene.fragments" :son-actif="sonActif" @fin="ouvrirPageVeillee(page.rang + 1)" />
          <JeuConteSavezVous v-if="page.scene.savez_vous" :savoir="page.scene.savez_vous" />
          <JeuConteCreditsConte :credits="page.scene.credits" />
        </template>
        <section v-else-if="page.fin" class="mx-auto flex w-full max-w-3xl flex-col gap-6 py-4">
          <JeuLudiqueGriot humeur="fin" :phrase="page.fin.formule_cloture ?? 'Ainsi finit le conte.'" :taille="80" />
          <div v-if="page.fin.morale" class="rounded-lg border border-af-bordure bg-af-surface p-5">
            <p class="text-[12px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">La morale</p>
            <p class="mt-1 text-[18px]/[1.5] text-af-encre">{{ page.fin.morale }}</p>
            <p v-if="page.fin.proverbe" class="mt-3 text-[15px]/[1.5] text-af-corps">
              Le proverbe le dit aussi<template v-if="page.fin.proverbe.peuple"> ({{ page.fin.proverbe.peuple }})</template> :
              « {{ page.fin.proverbe.contenu }} »
            </p>
          </div>
          <JeuConteVariantesConte v-if="page.fin.variantes.length" :pays="page.fin.pays" :variantes="page.fin.variantes" />
          <JeuConteCreditsConte :credits="page.fin.credits" />
          <div class="flex flex-wrap justify-center gap-3">
            <AfricansBouton icone="fa-solid fa-feather" @click="commencer">
              {{ userStore.isAuthenticated ? 'Jouer ce conte' : 'Se connecter pour jouer' }}
            </AfricansBouton>
            <AfricansBouton variante="secondaire" vers="/activites/contes" icone="fa-solid fa-book-open">Autres contes</AfricansBouton>
          </div>
        </section>
      </template>

      <!-- ── Lecture ─────────────────────────────────────────────────── -->
      <section v-else-if="mode === 'lecture' && scene && etat" class="flex flex-col gap-4">
        <div class="flex flex-wrap items-baseline justify-between gap-2">
          <h2 ref="titreScene" tabindex="-1" class="text-[24px]/[1.15] text-af-encre focus:outline-none">{{ scene.titre }}</h2>
          <p class="text-[13px] text-af-atone tabular-nums">Scène {{ scene.rang }} sur {{ etat.total }}</p>
        </div>
        <div v-if="!enCases(scene)" class="h-[46svh] min-h-64">
          <JeuConteSceneConte
            :scene="scene"
            :visable="detailsRestants > 0"
            :verrouille="envoi"
            @viser="viser"
            @personnage="ouvrirPersonnage"
          />
        </div>
        <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
          <div class="flex min-w-0 flex-col gap-4">
            <JeuLudiqueGriot v-if="phraseGriot" :humeur="humeur" :phrase="phraseGriot" :taille="56" />
            <JeuConteNarrationConte
              ref="narration"
              :fragments="scene.fragments"
              :son-actif="sonActif"
              @fin="narrationFinie = true"
            />
            <section v-if="sceneSousBande" ref="blocSceneSousBande" class="flex scroll-mt-20 flex-col gap-2" aria-labelledby="titre-chercher">
              <h3 id="titre-chercher" class="text-[18px] text-af-encre">Cherchez dans la scène</h3>
              <div class="h-[46svh] min-h-64">
                <JeuConteSceneConte
                  :scene="scene"
                  :visable="detailsRestants > 0"
                  :verrouille="envoi"
                  @viser="viser"
                  @personnage="ouvrirPersonnage"
                />
              </div>
            </section>
            <JeuContePariSuite
              v-if="scene.pari && ((narrationFinie && pariAttendu) || revelation)"
              :pari="scene.pari"
              :revelation="revelation"
              :envoi="envoi"
              @parier="parier"
            />
          </div>
          <aside class="flex flex-col gap-4">
            <section
              v-if="scene.details?.length"
              class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4"
              aria-labelledby="details-titre"
            >
              <h3 id="details-titre" class="text-[16px] text-af-encre">À trouver dans la scène</h3>
              <ul class="flex flex-col gap-3">
                <li v-for="d in scene.details" :key="d.id" class="flex flex-col gap-1 text-[14px]/[1.45]">
                  <p class="flex items-start gap-2" :class="d.trouve ? 'text-af-vert' : d.passe ? 'text-af-atone' : 'text-af-corps'">
                    <font-awesome-icon
                      :icon="d.trouve ? 'fa-solid fa-check' : d.passe ? 'fa-solid fa-forward' : 'fa-solid fa-magnifying-glass'"
                      class="mt-1"
                    />
                    <span>{{ d.trouve || d.passe ? d.libelle : d.indice }}</span>
                  </p>
                  <p v-if="d.explication" class="pl-6 text-af-corps">{{ d.explication }}</p>
                  <p v-else-if="d.indice_renforce" class="pl-6 text-af-chocolat">Indice : {{ d.indice_renforce }}</p>
                  <button
                    v-if="!d.trouve && !d.passe && scene.peut_passer"
                    type="button"
                    class="ml-6 self-start text-[13px] font-semibold text-af-chocolat hover:underline"
                    @click="passer(d.id)"
                  >
                    Passer ce détail
                  </button>
                </li>
              </ul>
              <p class="text-[12px] text-af-atone">Touchez la scène là où vous pensez le voir. Au clavier : flèches puis Entrée.</p>
              <p class="sr-only" aria-live="polite">{{ annonce }}</p>
            </section>
            <JeuConteSavezVous v-if="scene.savez_vous && narrationFinie" :savoir="scene.savez_vous" />
            <details class="rounded-lg border border-af-bordure bg-af-surface p-4 text-[14px]">
              <summary class="cursor-pointer font-semibold text-af-encre">D'où vient ce conte</summary>
              <div class="mt-3">
                <JeuConteProvenanceConte :provenance="conte.provenance" :relecture="conte.relecture" />
              </div>
            </details>
            <JeuConteCreditsConte :credits="scene.credits" />
          </aside>
        </div>
      </section>

      <!-- ── Quiz du griot ───────────────────────────────────────────── -->
      <template v-else-if="mode === 'quiz' && quiz?.epreuve">
        <p class="text-[13px] font-semibold tracking-[0.06em] text-af-atone uppercase">
          Les questions du griot · <span class="text-af-chocolat tabular-nums">{{ quiz.rang }} / {{ quiz.sur }}</span>
        </p>
        <div class="mx-auto w-full max-w-3xl">
          <JeuCarteEpreuve
            ref="carte"
            immersif
            :epreuve="quiz.epreuve"
            :selection="selection"
            :choix="choix"
            :bonne-cle="correction?.bonne_cle ?? null"
            :verrouillee="envoi || correction != null"
            :solution="correction"
            :jouee="correction?.jouee ?? null"
            @selectionner="(cle: number) => { if (!correction) selection = cle }"
            @repondre="envoyer"
            @injouable="passerInjouable"
          >
            <template #minuteur>
              <JeuMinuteur
                :key="quiz.rang"
                :variante="quiz.epreuve.media_type ? 'anneau' : 'barre'"
                :expire-a="quiz.expire_a ?? quiz.maintenant"
                :maintenant="quiz.maintenant"
                :duree-s="30"
                :arrete="correction != null"
                @expire="envoyer(null)"
              />
            </template>
          </JeuCarteEpreuve>
        </div>
      </template>

      <!-- ── Bilan ───────────────────────────────────────────────────── -->
      <JeuConteBilanConte v-else-if="mode === 'bilan' && bilan" :bilan="bilan" @veillee="ecouterVeillee" />
    </main>

    <!-- Barre d'action de la scène : un seul bouton, toujours au même endroit. -->
    <div v-if="mode === 'lecture' && scene" class="fixed inset-x-0 bottom-0 z-30 border-t border-af-bordure bg-af-fond">
      <div class="mx-auto flex w-full max-w-5xl items-center gap-4 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
        <p class="hidden min-w-0 flex-1 text-[13px] text-af-atone md:block">
          Touchez un personnage pour découvrir qui il est.
        </p>
        <button
          type="button"
          class="h-12 w-full shrink-0 rounded text-[16px] font-semibold transition-colors duration-150 ease-out disabled:cursor-not-allowed md:w-96"
          :class="actionScene.active ? 'bg-af-chocolat text-af-surface hover:bg-af-encre' : 'bg-af-bordure/70 text-af-atone'"
          :disabled="!actionScene.active || envoi"
          @click="franchir"
        >
          <font-awesome-icon v-if="envoi" icon="fa-solid fa-spinner" class="mr-2 animate-spin" />
          {{ actionScene.libelle }}
        </button>
      </div>
    </div>

    <JeuBarreAction
      v-if="mode === 'quiz'"
      :correction="correction"
      :pret="carte?.pret ?? false"
      :envoi="envoi"
      :derniere="quiz ? quiz.rang >= quiz.sur : false"
      :humeur="humeur"
      :phrase="phraseGriot"
      :raccourcis="quiz?.epreuve?.type_reponse === 'choix'"
      @valider="validerQuiz"
      @continuer="lancerQuiz"
    />

    <JeuConteFichePersonnage v-model="ficheOuverte" :personnage="personnage" />

    <AfricansModaleSignalement
      ref="modaleSignalement"
      :is-open="signalementOuvert"
      titre="Signaler ce conte"
      :motifs="MOTIFS_SIGNALEMENT"
      @close="signalementOuvert = false"
      @submit="envoyerSignalement"
    />

    <AfricansModale v-model="quitterOuvert" titre="Quitter le conte ?" ton="chocolat" icone="fa-solid fa-door-open">
      <p class="text-[15px]/[1.5] text-af-corps">
        Votre lecture est gardée : vous reprendrez à la scène où vous en êtes.
      </p>
      <div class="mt-6 flex flex-wrap justify-end gap-3">
        <AfricansBouton variante="secondaire" @click="quitterOuvert = false">Continuer le conte</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-xmark" @click="quitter">Quitter</AfricansBouton>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
