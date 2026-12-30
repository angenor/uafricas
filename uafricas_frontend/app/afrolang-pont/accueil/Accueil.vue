<script setup lang="ts">
// Accueil d'AfroLang : la carte qui dit bonjour (maquette validée le 28/12/2026).
//
// L'Afrique en un seul aplat, les bonjours posés chez eux ; on touche un mot, un
// pays ou une langue, et la carte s'en approche. À droite, la liste des langues,
// la fiche de celle que l'on a choisie, ou la proposition d'un modérateur.
//
// Remplace `app/afrolang/Accueil.vue` de la maquette de l'équipe design, au même
// contrat (`aide`, `entrer`, `annonce`, `creer`) : le raccord est dans
// `scripts/afrolang-integrer.mjs`. Les salles viennent de `COMMUNS`, le collier
// d'`ETAT`, comme partout sur la page.
import { COMMUNS, ETAT } from '../../afrolang/services.js'
import { LANGUES } from '../../afrolang/commun.js'
import { AFRIQUE_ONU } from '../../afrolang/ecrans.js'
import { avancee, PAS } from '../../afrolang/parcours.js'
import Icone from '../../afrolang/Icone.vue'
import { messageErreurLexique } from '~/composables/useLexique'
import type { SuggestionModerateur } from '~/composables/useModerationAfrolang'
import { useUserStore } from '~/stores/user'
import { chargerCarte, type DonneesCarte, type LangueCarte, type SalleCarte } from './donnees'
import { creerMoteur, estEtroit, type EtatCarte, type Moteur } from './moteur'
import { useTextesCarte } from './textes'
import ListeLangues from './ListeLangues.vue'
import FicheLangue from './FicheLangue.vue'
import ModererSalle from './ModererSalle.vue'
import MesPropositions from './MesPropositions.vue'
import BoutonModerer from './BoutonModerer.vue'

const emit = defineEmits<{ aide: [], entrer: [salle: object], annonce: [message: string], creer: [code: string] }>()

const { t, locale } = useI18n()
const { nomPays, nombre } = useTextesCarte()
const route = useRoute()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

const inventaire = LANGUES as unknown as { diaspora: boolean }[]
const NB_LANGUES = inventaire.length
const NB_DIASPORA = inventaire.filter(l => l.diaspora).length
const NB_PAYS = (AFRIQUE_ONU as string[]).length

// ── La carte ────────────────────────────────────────────────────────────────

const etat = reactive<EtatCarte>({ lieu: null, filtre: 'bonjour', choisie: null, visee: null, cadre: [0, 0, 0, 0] })
const donnees = shallowRef<DonneesCarte | null>(null)
const panne = ref(false)
const [carte, titre, mots, chiffres, zone, dessin, survol, cote] = ['carte', 'titre', 'mots', 'chiffres', 'zone', 'dessin', 'survol', 'cote']
  .map(nom => useTemplateRef<HTMLElement>(nom)) as [Ref<HTMLElement>, Ref<HTMLElement>, Ref<HTMLElement>, Ref<HTMLElement>, Ref<HTMLElement>, Ref<unknown>, Ref<HTMLElement>, Ref<HTMLElement>]
let moteur: Moteur | null = null

/** La salle publique de chaque langue qui en a une. */
const salles = computed(() => new Map(
  (COMMUNS.salles as SalleCarte[]).filter(s => s.publique && s.dans <= 0).map(s => [s.code, s])))
const choisie = computed(() => (etat.choisie && donnees.value?.parCode.get(etat.choisie)) || null)
const presentsIci = computed(() => (choisie.value && salles.value.get(choisie.value.code)?.pris) || 0)
const territoire = computed(() => (etat.lieu && donnees.value?.parIso.get(etat.lieu)) || null)
const sallesIci = computed(() => (territoire.value
  ? donnees.value!.langues.filter(l => !l.diaspora && l.pays.includes(etat.lieu!) && salles.value.has(l.code)).length
  : 0))

function marquerSalles() {
  for (const l of donnees.value?.langues ?? []) l.salle = salles.value.has(l.code)
  moteur?.rafraichir()
}
watch(salles, marquerSalles)
watch(locale, () => moteur?.rafraichir())
watch(() => etat.visee, () => moteur?.planifier())

async function ouvrirCarte() {
  panne.value = false
  try {
    donnees.value = await chargerCarte()
  }
  catch {
    panne.value = true
    return
  }
  if (!zone.value) return
  marquerSalles()
  moteur = creerMoteur({
    donnees: donnees.value, etat, carte: carte.value, titre: titre.value, mots: mots.value, chiffres: chiffres.value, zone: zone.value,
    svg: dessin.value as SVGSVGElement, survol: survol.value, nomPays,
    nbLangues: n => t('afrolang.carte.nb_langues', { n: nombre(n) }, n),
    surLangue: toucherLangue, surPays: allerPays, surOutre: allerAmeriques,
  })
  suivreAdresse()
}

// ── Le côté : liste, fiche, modération ──────────────────────────────────────

type Panneau = 'liste' | 'langue' | 'moderer' | 'propositions'
const panneau = ref<Panneau>('liste')
const recherche = ref('')
const depart = shallowRef<LangueCarte | null>(null)
const formulaire = useTemplateRef<{ basculer: (code: string) => void }>('formulaire')
const flottant = computed(() => panneau.value !== 'liste')

function montrer(p: Panneau) {
  panneau.value = p
  nextTick(() => {
    const e = cote.value?.querySelector<HTMLElement>('.ac-fiche') ?? cote.value
    e?.scrollTo({ top: 0 })
    e?.focus({ preventScroll: true })
  })
}
function fermer() {
  etat.choisie = null
  montrer('liste')
  moteur?.planifier()
}

const lecteur = import.meta.client ? new Audio() : null
function ecouter(l: LangueCarte | null) {
  if (!l?.voix || !lecteur) return
  lecteur.src = l.voix[0]
  lecteur.play().catch(() => {})
}

/** Sur un écran étroit la liste est sous la carte : on y remonte avant de s'approcher. */
function voirLaCarte() {
  const r = carte.value.getBoundingClientRect()
  if (window.innerWidth <= 1240 && (r.bottom < window.innerHeight * 0.6 || r.top > window.innerHeight * 0.4)) carte.value.scrollIntoView({ block: 'start' })
}
function ouvrir(code: string) {
  voirLaCarte()
  montrer('langue')
  moteur?.choisir(code)
  ecouter(choisie.value)
}
/** Dans la liste, une salle se choisit sans bouger la carte : son bonjour, et « Entrer » en bas. */
function choisirSalle(code: string) {
  etat.choisie = code
  etat.visee = null
  moteur?.planifier()
  ecouter(choisie.value)
}
/** Formulaire ouvert, toucher une langue ajoute ou retire sa salle au lieu d'ouvrir sa fiche. */
function toucherLangue(code: string) {
  if (panneau.value === 'moderer' && formulaire.value) formulaire.value.basculer(code)
  else ouvrir(code)
}
function changerLieu(aller: () => void) {
  if (panneau.value === 'moderer') return
  recherche.value = ''
  voirLaCarte()
  if (flottant.value) montrer('liste')
  aller()
}
const allerPays = (iso: string) => changerLieu(() => moteur?.allerPays(iso))
const allerAmeriques = () => changerLieu(() => moteur?.allerAmeriques())
const rentrer = () => changerLieu(() => moteur?.rentrer())

type Vue = 'salles' | 'pays' | 'ameriques'
const vueActive = computed<Vue | null>(() => (etat.lieu === 'ameriques' ? 'ameriques' : territoire.value || etat.filtre === 'bonjour' ? null : etat.filtre))
function changerVue(v: Vue) {
  changerLieu(() => {
    if (v === 'ameriques') return etat.lieu === 'ameriques' ? moteur?.rentrer() : moteur?.allerAmeriques()
    if (etat.lieu) return moteur?.rentrer(v)
    etat.choisie = null
    etat.filtre = etat.filtre === v ? 'bonjour' : v
    moteur?.planifier()
  })
}
function surprendre() {
  const ls = donnees.value?.langues.filter(l => l.salle && l.placee && l.code !== etat.choisie) ?? []
  if (ls.length) ouvrir(ls[Math.floor(Math.random() * ls.length)]!.code)
}

/** Une langue sans salle reçoit la sienne au premier qui entre (`pub-{code}`, `afrolang-pont/salle.js`). */
function entrer(l: LangueCarte) {
  emit('entrer', salles.value.get(l.code) ?? {
    id: `pub-${l.code}`, code: l.code, type: 'pratique', titre: 'Salle publique', guide: 'afrolang',
    dans: 0, pris: 0, places: 5000, niveau: 'Tous niveaux', publique: true,
  })
}

const VUES = computed<[Vue, number, string][]>(() => [
  ['salles', salles.value.size, 'salles_live'],
  ['pays', NB_PAYS, 'pays_africains'],
  ['ameriques', NB_DIASPORA, 'langues_afro'],
])

// ── Proposer un modérateur ──────────────────────────────────────────────────

const moderation = useModerationAfrolang()
const connecte = computed(() => userStore.isAuthenticated)
const miennes = ref<SuggestionModerateur[] | null>(null)
const enCours = ref(false)

async function lireMiennes() {
  if (!connecte.value) {
    miennes.value = null
    return
  }
  try {
    miennes.value = await moderation.listerMiennes()
  }
  catch {
    // La carte reste entière : seul « Mes propositions » manque, et le serveur refuse un doublon.
    miennes.value ??= []
  }
}
watch(connecte, lireMiennes, { immediate: true })

function moderer(l: LangueCarte | null) {
  depart.value = l
  montrer('moderer')
}
function finModerer() {
  if (depart.value) etat.choisie = depart.value.code
  montrer(depart.value ? 'langue' : 'liste')
}
/** L'action reprend après la connexion : formulaire rouvert, salle choisie. */
const seConnecter = () => redirigerVersConnexion(
  panneau.value === 'propositions' ? '/afrolang?moderation=moi' : `/afrolang?moderer=${depart.value?.code ?? ''}`)

async function agir(action: () => Promise<unknown>, message = '') {
  enCours.value = true
  try {
    await action()
    if (message) emit('annonce', message)
  }
  catch (e: unknown) {
    emit('annonce', messageErreurLexique(e) ?? t('commun.etats.erreur_generique'))
  }
  // Relues même après un refus : la proposition a pu être tranchée entre-temps.
  await lireMiennes()
  enCours.value = false
}
const retirer = (s: SuggestionModerateur) => agir(() => moderation.retirer(s.id), t('afrolang.moderer.retiree'))
const repondre = (s: SuggestionModerateur, accepte: boolean) =>
  agir(() => moderation.repondre(s.id, accepte), t(accepte ? 'afrolang.moderer.accord_donne' : 'afrolang.moderer.accord_refuse'))

/** `?moderation=moi` (notifications) et `?moderer=wol` (retour de connexion). */
function suivreAdresse() {
  if (route.query.moderation === 'moi') return montrer('propositions')
  if (typeof route.query.moderer !== 'string') return
  const l = donnees.value?.parCode.get(route.query.moderer) ?? null
  if (l) moteur?.choisir(l.code)
  moderer(l)
}
watch(() => route.query, suivreAdresse)

onMounted(ouvrirCarte)
onBeforeUnmount(() => {
  moteur?.detruire()
  lecteur?.pause()
})

// ── Sous la carte ───────────────────────────────────────────────────────────

const pasFaits = computed(() => avancee() as number)
const PORTES = computed(() => [
  { cle: 'aines', icone: 'transmettre', href: '#/transmettre' },
  { cle: 'mot', icone: 'livre', href: `#/dictionnaire${ETAT.maLangue ? `/${ETAT.maLangue}` : ''}` },
  { cle: 'cousins', icone: 'alliances', href: '#/alliances' },
  { cle: 'cinq', icone: 'ecouter', href: '#/parcours' },
  { cle: 'jeux', icone: 'jouer', href: '#/jouer' },
])
</script>

<template>
  <div class="ac" :class="{ 'ac-ailleurs': etat.lieu, 'ac-membre': connecte }">
    <div class="ac-cadre">
      <section ref="carte" class="ac-carte" :aria-label="t('afrolang.carte.libelle')">
        <div ref="zone" class="ac-zone">
          <svg ref="dessin" preserveAspectRatio="none" role="group" :aria-label="t('afrolang.carte.description')">
            <g data-couche="outre" /><g data-couche="pays" /><g data-couche="sahara" pointer-events="none" />
            <g data-couche="points" /><g data-couche="noms" /><g data-couche="saluts" />
            <circle data-cible class="ac-cible" r="0" vector-effect="non-scaling-stroke" pointer-events="none" />
          </svg>
          <p v-if="!donnees" class="ac-etat" role="status">
            {{ panne ? t('commun.etats.erreur_chargement') : t('commun.etats.chargement') }}
            <button v-if="panne" type="button" class="ac-texte" @click="ouvrirCarte">{{ t('commun.actions.reessayer') }}</button>
          </p>
        </div>

        <div ref="titre" class="ac-titre">
          <div ref="mots" class="ac-mots">
            <h1 tabindex="-1">{{ t('afrolang.carte.titre', { n: nombre(NB_LANGUES) }) }}</h1>
            <p class="ac-promesse">{{ t('afrolang.carte.promesse') }}</p>
            <p class="ac-conseil">{{ t(etat.lieu ? 'afrolang.carte.conseil_loin' : 'afrolang.carte.conseil_pres') }}</p>
          </div>
          <ul ref="chiffres" class="ac-vues">
            <li v-for="[v, n, cle] in VUES" :key="v">
              <button type="button" :aria-pressed="vueActive === v" @click="changerVue(v)">
                <b>{{ nombre(n) }}</b><span>{{ t(`afrolang.carte.${cle}`) }}</span>
              </button>
            </li>
          </ul>
          <div v-if="etat.lieu" class="ac-lieu" :class="{ 'ac-sous-fiche': flottant }">
            <template v-if="territoire">
              <h2>{{ nomPays(territoire.iso) }}</h2>
              <p>
                {{ t('afrolang.carte.nb_langues', { n: nombre(territoire.langues) }, territoire.langues) }}<template v-if="sallesIci">, {{ t('afrolang.carte.nb_salles', { n: sallesIci }, sallesIci) }}</template>
              </p>
            </template>
            <h2 v-else-if="etat.lieu === 'ameriques'">{{ t('afrolang.carte.ameriques') }}</h2>
            <button type="button" @click="rentrer">{{ t('afrolang.carte.toute_la_carte') }}</button>
          </div>
        </div>

        <div ref="survol" class="ac-survol" hidden />
        <div class="ac-zoom">
          <button type="button" :aria-label="t('afrolang.carte.zoomer')" @click="moteur?.zoomer(1.7)">+</button>
          <button type="button" :aria-label="t('afrolang.carte.dezoomer')" @click="moteur?.zoomer(1 / 1.7)">−</button>
        </div>
      </section>

      <nav class="ac-portes" :aria-label="t('afrolang.carte.portes')">
        <button type="button" @click="surprendre">
          <span class="ac-rond"><Icone nom="langues" /></span>
          <span><b>{{ t('afrolang.carte.porte_surprise') }}</b><small>{{ t('afrolang.carte.porte_surprise_texte') }}</small></span>
        </button>
        <a v-for="p in PORTES" :key="p.cle" :href="p.href">
          <span class="ac-rond"><Icone :nom="p.icone" /></span>
          <span><b>{{ t(`afrolang.carte.porte_${p.cle}`) }}</b><small>{{ p.cle === 'cinq' && pasFaits
            ? t('afrolang.carte.pas_faits', { n: pasFaits, total: PAS.length })
            : t(`afrolang.carte.porte_${p.cle}_texte`) }}</small></span>
        </a>
      </nav>

      <aside ref="cote" class="ac-cote" :class="{ 'ac-flottant': flottant, 'ac-haute': panneau === 'moderer' || panneau === 'propositions' }" tabindex="-1" :aria-label="t('afrolang.carte.langues')">
        <template v-if="donnees">
          <template v-if="panneau === 'liste'">
            <div class="ac-cherche">
              <svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="8.5" cy="8.5" r="6" /><path d="M13 13l5 5" /></svg>
              <input v-model="recherche" type="search" :placeholder="t('afrolang.carte.chercher')" :aria-label="t('afrolang.carte.chercher_aide')" autocomplete="off">
              <button v-if="recherche" type="button" :aria-label="t('commun.actions.effacer')" @click="recherche = ''">
                <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M2 2l10 10M12 2L2 12" /></svg>
              </button>
            </div>
            <ListeLangues :donnees="donnees" :etat="etat" :salles="salles" :recherche="recherche" @ouvrir="ouvrir" @choisir="choisirSalle" @pays="allerPays" />
            <div v-if="choisie && salles.has(choisie.code)" class="ac-bas ac-choix" @keydown.esc="fermer">
              <button type="button" class="ac-qui" @click="ouvrir(choisie.code)">
                <b>{{ choisie.nom }}<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg></b>
                <small>{{ nomPays(choisie.principal) }}, {{ t('afrolang.carte.presents', { n: presentsIci }, presentsIci) }}</small>
              </button>
              <button type="button" class="ac-plein" @click="entrer(choisie)">{{ t('afrolang.carte.entrer_court') }}</button>
              <button type="button" class="ac-croix" :aria-label="t('commun.actions.fermer')" @click="fermer">
                <svg width="16" height="16" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M2 2l10 10M12 2L2 12" /></svg>
              </button>
            </div>
            <div v-else class="ac-bas">
              <BoutonModerer @click="moderer(null)" />
              <button v-if="miennes?.length" type="button" class="ac-texte" @click="montrer('propositions')">{{ t('afrolang.moderer.mes_propositions') }}</button>
            </div>
          </template>

          <article v-else class="ac-fiche" tabindex="-1" @keydown.esc="panneau === 'moderer' ? finModerer() : fermer()">
            <FicheLangue
              v-if="panneau === 'langue' && choisie"
              :key="choisie.code"
              :donnees="donnees"
              :langue="choisie"
              :salle="salles.get(choisie.code)"
              :miennes="miennes ?? []"
              @fermer="fermer"
              @entrer="entrer(choisie)"
              @ecouter="ecouter(choisie)"
              @ouvrir="ouvrir"
              @moderer="moderer(choisie)"
              @retirer="retirer"
            />
            <ModererSalle
              v-else-if="panneau === 'moderer'"
              ref="formulaire"
              :donnees="donnees"
              :salles="salles"
              :miennes="miennes ?? []"
              :depart="depart"
              :connecte="connecte"
              @fermer="finModerer"
              @envoye="lireMiennes"
              @connexion="seConnecter"
            />
            <MesPropositions
              v-else-if="panneau === 'propositions'"
              :miennes="miennes"
              :connecte="connecte"
              :en-cours="enCours"
              @fermer="fermer"
              @connexion="seConnecter"
              @repondre="repondre"
              @retirer="retirer"
            />
          </article>
        </template>
      </aside>
    </div>

    <footer class="ac-pied">
      <button type="button" class="ac-texte" @click="emit('aide')">{{ t('afrolang.carte.quoi') }}</button>
      <p>{{ t('afrolang.carte.sources') }}</p>
      <details v-if="donnees">
        <summary>{{ t('afrolang.carte.credits_photos') }}</summary>
        <ul>
          <li v-for="p in donnees.photos" :key="p.fichier"><a :href="p.source" target="_blank" rel="noopener">{{ p.lieu }}</a> : {{ p.auteur }}, {{ p.licence }}</li>
        </ul>
      </details>
    </footer>

    <svg v-if="donnees" width="0" height="0" class="ac-formes" aria-hidden="true"><defs><path v-for="(f, k) in donnees.terres" :id="`ac-t${k}`" :key="k" :d="f.d" /></defs></svg>
  </div>
</template>

<style src="./accueil.css"></style>
