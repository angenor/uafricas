<script setup lang="ts">
/**
 * La page de jeu : quatre onglets, une partie de dix questions. Le serveur
 * tire les sujets et compte ; ici on montre une question, puis sa vérité.
 */
import type { Choix, Correction, FinPartie, PartieFactcheck, Verite } from '~/composables/useAfrofactcheck'

const { t } = useI18n()
const api = useAfrofactcheck()
const userStore = useUserStore()
const { route, jeu, filtre, aller, lieu } = useEcranFactcheck()
const { ouvrirFiche, lancer } = useContexteFactcheck()
const commencee = usePartieCommencee()

const partie = shallowRef<PartieFactcheck | null>(null)
const etat = ref<'charge' | 'joue' | 'vide' | 'erreur' | 'bilan'>('charge')
const erreur = ref('')
/** Question montrée ; aux perles, le joueur choisit. */
const rang = ref(0)
const notes = ref<Record<string, boolean | null>>({})
const verites = shallowRef<Record<string, Verite>>({})
const correction = shallowRef<Correction | null>(null)
const rates = ref<number[]>([])
const fin = shallowRef<FinPartie | null>(null)
const envoi = ref(false)

const questions = computed(() => partie.value?.questions ?? [])
const question = computed(() => questions.value[rang.value] ?? null)
const verite = computed(() => question.value ? verites.value[question.value.id] ?? null : null)
const listeNotes = computed(() => questions.value.map(q => notes.value[q.id]))
const jouees = computed(() => Object.keys(notes.value).length)

let demande = 0
async function commencer(neuve = false) {
  const n = ++demande
  notes.value = {}; verites.value = {}; correction.value = null; fin.value = null; rates.value = []; rang.value = 0; erreur.value = ''
  if (jeu.value === 'vote') { partie.value = null; etat.value = 'joue'; return }
  const reprise = commencee.value
  commencee.value = null
  if (reprise && !neuve && jeu.value === reprise.partie.jeu) {
    partie.value = reprise.partie
    notes.value = { [reprise.partie.questions[0]!.id]: reprise.note }
    // Une partie d'une seule question se termine sur l'accueil.
    if (reprise.partie.questions.length === 1) return commencer(true)
    rang.value = 1
    etat.value = 'joue'
    return
  }
  etat.value = 'charge'
  try {
    const premier = !neuve && typeof route.query.sujet === 'string' ? route.query.sujet : null
    const p = await api.creerPartie(jeu.value, filtre.value, premier)
    if (n !== demande) return
    partie.value = p
    etat.value = p ? 'joue' : 'vide'
  }
  catch (e) {
    if (n !== demande) return
    erreur.value = messageErreur(e, t('factcheck.commun.erreur'))
    etat.value = 'erreur'
  }
}
// La partie se crée dans le navigateur : au rendu serveur elle serait perdue.
onMounted(() => commencer())
watch(() => [jeu.value, filtre.value.pays, filtre.value.theme, filtre.value.portee, route.query.sujet], (a, b) => {
  if (route.query.vue === 'jeu' && a.join() !== b.join()) commencer()
})

async function repondre(r: { choix?: Choix, mot?: number }) {
  const q = question.value
  if (!q || !partie.value || envoi.value || verite.value) return
  envoi.value = true
  erreur.value = ''
  try {
    const c = await api.repondre(partie.value.id, q.id, r)
    correction.value = c
    if (!c.trouve) rates.value = [...rates.value, r.mot!]
    else {
      notes.value = { ...notes.value, [q.id]: c.juste }
      if (c.verite) verites.value = { ...verites.value, [q.id]: c.verite }
      fin.value = c.fin
    }
  }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
function suivant() {
  correction.value = null
  rates.value = []
  if (fin.value) { etat.value = 'bilan'; return }
  const reste = questions.value.findIndex((q, i) => i > rang.value && notes.value[q.id] === undefined)
  rang.value = reste >= 0 ? reste : questions.value.findIndex(q => notes.value[q.id] === undefined)
}
function choisir(i: number) { rang.value = i; correction.value = null }
const preuve = () => question.value && ouvrirFiche(question.value, verite.value)

/** Sans compte, la partie attend dans l'onglet : elle rejoint le compte ouvert ensuite. */
function garderScore() {
  if (partie.value) sessionStorage.setItem('factcheck-a-garder', partie.value.id)
  useAuth().redirigerVersConnexion(URL_FACTCHECK)
}
const changer = (j: Jeu) => aller({ vue: 'jeu', jeu: j, sujet: null }, true)
const scene = computed(() => ({ jeu: jeu.value, pret: etat.value === 'joue' && !!question.value }))
</script>

<template>
  <div>
    <div class="mx-auto flex w-full max-w-[1240px] flex-wrap items-center gap-3 px-4 py-3">
      <FactcheckRetour />
      <div class="grid grid-cols-4 gap-1 rounded-lg bg-af-surface p-1 max-md:w-full md:flex" role="group" :aria-label="$t('factcheck.jeu.changer')">
        <button
          v-for="j in JEUX" :key="j" type="button" :aria-pressed="jeu === j"
          class="flex min-h-12 flex-col items-center justify-center gap-1 rounded-lg px-1 text-[13px] font-bold transition-colors duration-150 md:flex-row md:gap-2 md:py-0 md:ps-1 md:pe-4 md:text-[16px]"
          :class="jeu === j ? 'bg-af-sable-fonce' : 'hover:bg-af-fond'" @click="changer(j)"
        >
          <img :src="iconeJeu(j)" alt="" class="size-8 rounded-lg bg-af-surface p-0.5 md:size-11">{{ $t(`factcheck.jeux.${j}.court`) }}
        </button>
      </div>
      <p v-if="filtre.pays || filtre.theme || filtre.portee" class="text-[16px] font-bold text-af-atone">{{ filtre.theme ? `${$t(cleTheme(filtre.theme))}, ` : '' }}{{ lieu }}</p>
    </div>

    <p v-if="erreur && etat === 'joue'" class="mx-auto max-w-[1240px] px-4 pb-3 font-semibold text-af-faux" role="alert">{{ erreur }}</p>

    <div v-if="etat === 'charge'" class="h-[640px] animate-pulse bg-af-bordure" role="status"><span class="sr-only">{{ $t('commun.etats.chargement') }}</span></div>

    <section v-else-if="etat === 'vide' || etat === 'erreur'" class="grid min-h-[560px] place-items-center px-4 text-center" :style="{ background: `url(${dessin('pagne-kita-2')}) 0 0/360px` }">
      <div class="max-w-[620px] rounded-lg bg-af-surface p-8">
        <FilAnimal nom="bizarre" :taille="110" class="mx-auto" />
        <h2 class="mt-3 text-[28px]/[1.2]">{{ etat === 'vide' ? $t('factcheck.jeu.vide', { lieu }) : erreur }}</h2>
        <p v-if="etat === 'vide'" class="mt-2 text-[17px]">{{ $t('factcheck.jeu.vide_aide') }}</p>
        <div class="mt-5 flex flex-wrap justify-center gap-3">
          <template v-if="etat === 'vide'">
            <FactcheckBouton ton="plein" @click="lancer({ theme: filtre.theme ?? undefined, pays: filtre.pays, afro: filtre.portee === 'afrodescendants' })">{{ $t('factcheck.nav.lancer') }}</FactcheckBouton>
            <FactcheckBouton @click="aller({ pays: null, theme: null, portee: null, sujet: null }, true)">{{ $t('factcheck.jeu.toute_afrique') }}</FactcheckBouton>
          </template>
          <FactcheckBouton v-else ton="plein" @click="commencer()">{{ $t('factcheck.commun.reessayer') }}</FactcheckBouton>
        </div>
      </div>
    </section>

    <FactcheckVote v-else-if="jeu === 'vote'" />

    <FactcheckResultat v-else-if="etat === 'bilan' && fin" :fin="fin" :notes="listeNotes" :connecte="userStore.isAuthenticated" @rejouer="commencer(true)" @garder="garderScore" />

    <template v-else-if="scene.pret && question">
      <FactcheckPagne v-if="jeu === 'pagne'" :key="question.id" :sujet="question" :verite="verite" :juste="notes[question.id]" :rang="rang" :total="questions.length" :bloque="envoi" :dernier="!!fin" @choisir="choix => repondre({ choix })" @suivant="suivant" @preuve="preuve" />
      <FactcheckMot v-else-if="jeu === 'mot'" :key="question.id" :sujet="question" :morceaux="partie?.mots[question.id] ?? []" :verite="verite" :rates="rates" :rang="rang" :total="questions.length" :bloque="envoi" :dernier="!!fin" @toucher="mot => repondre({ mot })" @suivant="suivant" @preuve="preuve" />
      <FactcheckPerles v-else :sujets="questions" :rang="rang" :notes="listeNotes" :verite="verite" :bloque="envoi" :dernier="!!fin" @choisir="choix => repondre({ choix })" @perle="choisir" @suivant="suivant" @preuve="preuve" />
    </template>

    <FactcheckReactions v-if="verite && question && etat === 'joue'" :key="`r-${question.id}`" :sujet="question.id" class="border-t border-af-bordure bg-af-surface py-4" />
    <p v-if="etat === 'joue' && jeu !== 'vote' && questions.length" class="sr-only" aria-live="polite">{{ $t('factcheck.jeu.avancee', { n: jouees, total: questions.length }) }}</p>
  </div>
</template>
