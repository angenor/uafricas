<script setup lang="ts">
/**
 * « Puzzle de la carte » (feature 021, US3) : reconstituer une région
 * d'Afrique pièce par pièce, le plus vite possible et avec le moins d'erreurs.
 *
 * Trois écrans dans une seule page : le choix de la zone, le jeu, le bilan.
 *
 *   lancer (le chrono serveur démarre) → toucher une pièce → toucher un pays
 *   → juste : la pièce est posée / faux : une erreur est comptée → … → terminer
 *
 * Le temps qui compte est celui du serveur ; le chrono affiché n'est qu'un
 * repère. Il n'y a aucun score par pièce : seule la première complétion d'une
 * zone rapporte une prime.
 *
 * Accessibilité : chaque pièce est un bouton, et une liste « Où va cette
 * pièce ? » fait la même chose que le toucher sur la carte.
 */
import World from '@svg-maps/world'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'
import { messageErreurJeu } from '~/composables/useJeu'
import { formaterTemps } from '~/composables/usePoseLePays'
import type { BilanPuzzleAPI, PuzzleLanceAPI, ZonePuzzle, ZonePuzzleAPI } from '~/composables/usePuzzle'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'

definePageMeta({ layout: false })

useHead({ title: 'Puzzle de la carte | Activités | AfricanS' })

interface MapLocation {
  id: string
  name: string
  path: string
}

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { chargerZones, lancer, terminer } = usePuzzle()
const { sonActif, basculerSon, jouer } = useSonsJeu()

const connecte = computed(() => !!userStore.accessToken)

// ── Contours des pays ─────────────────────────────────────────────────────
const AFRICAINS = new Set<string>(PAYS_AFRICAINS_ISO2)
const contours: Record<string, string> = Object.fromEntries(
  (World.locations as MapLocation[])
    .filter(l => AFRICAINS.has(l.id.toLowerCase()))
    .map(l => [l.id.toLowerCase(), l.path]),
)

/**
 * viewBox de chaque pièce, cadrée sur son pays : les micro-États (Cap-Vert,
 * Maurice…) remplissent leur tuile comme les autres. Mesurée au montage sur
 * un SVG caché, comme les centres de `CarteAfriqueValeurs`.
 */
const svgMesure = ref<SVGSVGElement | null>(null)
const viewBoxes = ref<Record<string, string>>({})

const mesurerPieces = () => {
  const svg = svgMesure.value
  if (!svg) return
  const sortie: Record<string, string> = {}
  for (const path of svg.querySelectorAll<SVGPathElement>('path[data-iso]')) {
    const b = path.getBBox()
    const cote = Math.max(b.width, b.height)
    const marge = cote * 0.08
    // Carré centré : la pièce garde ses proportions et reste au milieu de sa tuile.
    const x = b.x + b.width / 2 - cote / 2 - marge
    const y = b.y + b.height / 2 - cote / 2 - marge
    sortie[path.dataset.iso ?? ''] = `${x} ${y} ${cote + 2 * marge} ${cote + 2 * marge}`
  }
  viewBoxes.value = sortie
}

// ── Choix ─────────────────────────────────────────────────────────────────
const zones = ref<ZonePuzzleAPI[]>([])
const zone = ref<ZonePuzzle>('ouest')
const chargement = ref(true)
const erreur = ref('')

const zoneChoisie = computed(() => zones.value.find(z => z.code === zone.value) ?? null)
const paysDeZone = computed(() => (zoneChoisie.value?.pays ?? []).filter(iso => contours[iso]))
const libelleZone = computed(() => zoneChoisie.value?.libelle ?? '')

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    zones.value = await chargerZones()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Les zones du puzzle n\'ont pas pu être chargées.')
  }
  finally {
    chargement.value = false
  }
}

const libelleRecord = (z: ZonePuzzleAPI) => {
  if (!z.record) return null
  const e = z.record.erreurs
  return `${formaterTemps(z.record.temps_ms)} · ${e} erreur${e > 1 ? 's' : ''}`
}

// ── Jeu ───────────────────────────────────────────────────────────────────
type Ecran = 'choix' | 'jeu' | 'fin'
const ecran = ref<Ecran>('choix')
const partie = ref<PuzzleLanceAPI | null>(null)
const bilan = ref<BilanPuzzleAPI | null>(null)
const envoi = ref(false)

/** Les pièces, mélangées une fois au lancement ; leur numéro reste fixe. */
const pieces = ref<string[]>([])
const posees = ref<string[]>([])
const selection = ref<string | null>(null)
const erreurs = ref(0)
/** Pays touché à tort, le temps de son animation. */
const paysFaux = ref<string | null>(null)
/** Pays tout juste posé, le temps de son animation. */
const paysJuste = ref<string | null>(null)
/** Nom du pays tout juste posé, affiché brièvement. */
const annonce = ref<string | null>(null)
/** Pays choisi dans la liste accessible, en attente de « Poser ». */
const choixListe = ref<string | null>(null)
/** La liste nomme les pays : elle ne s'ouvre qu'à la demande (clavier, lecteur d'écran). */
const listeOuverte = ref(false)
const quitterOuvert = ref(false)

const humeur = ref<HumeurGriot>('accueil')
const phraseGriot = ref<string | null>(null)

// Chrono d'affichage : le temps officiel est celui du serveur.
const debutMs = ref(0)
const maintenantMs = ref(0)
let horloge: ReturnType<typeof setInterval> | null = null
let minuterieFaux: ReturnType<typeof setTimeout> | null = null
let minuterieJuste: ReturnType<typeof setTimeout> | null = null
const chronoMs = computed(() => (debutMs.value ? maintenantMs.value - debutMs.value : 0))

const arreterMinuteries = () => {
  if (horloge) clearInterval(horloge)
  if (minuterieFaux) clearTimeout(minuterieFaux)
  if (minuterieJuste) clearTimeout(minuterieJuste)
  horloge = null
  minuterieFaux = null
  minuterieJuste = null
}
onBeforeUnmount(arreterMinuteries)

const total = computed(() => pieces.value.length)
const restantes = computed(() => pieces.value.filter(iso => !posees.value.includes(iso)))

const melanger = (liste: string[]) => {
  const copie = [...liste]
  for (let i = copie.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[copie[i], copie[j]] = [copie[j]!, copie[i]!]
  }
  return copie
}

const demarrer = async () => {
  if (!connecte.value) {
    redirigerVersConnexion()
    return
  }
  erreur.value = ''
  envoi.value = true
  try {
    partie.value = await lancer(zone.value)
    if (!partie.value) return
    pieces.value = melanger(paysDeZone.value)
    posees.value = []
    selection.value = null
    choixListe.value = null
    erreurs.value = 0
    paysFaux.value = null
    paysJuste.value = null
    annonce.value = null
    bilan.value = null
    humeur.value = 'accueil'
    phraseGriot.value = `${libelleZone.value} : touchez une pièce, puis l'endroit où elle va sur la carte.`
    listeOuverte.value = false
    ecran.value = 'jeu'
    arreterMinuteries()
    debutMs.value = Date.now()
    maintenantMs.value = debutMs.value
    horloge = setInterval(() => { maintenantMs.value = Date.now() }, 100)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Le puzzle n\'a pas pu être lancé.')
  }
  finally {
    envoi.value = false
  }
}

const choisirPiece = (iso: string) => {
  selection.value = selection.value === iso ? null : iso
  choixListe.value = null
}

const numeroPiece = (iso: string) => pieces.value.indexOf(iso) + 1

/** Pose la pièce sélectionnée sur le pays désigné. */
const poser = (cible: string | null) => {
  const piece = selection.value
  if (!piece || !cible || envoi.value || posees.value.includes(cible)) return
  if (cible === piece) {
    posees.value.push(piece)
    selection.value = null
    choixListe.value = null
    paysJuste.value = piece
    annonce.value = nomPays(piece)
    humeur.value = 'bravo'
    phraseGriot.value = `${nomPays(piece)}, bien placé !`
    jouer('juste')
    if (minuterieJuste) clearTimeout(minuterieJuste)
    minuterieJuste = setTimeout(() => {
      paysJuste.value = null
      annonce.value = null
    }, 1600)
    if (posees.value.length === total.value) finir()
  }
  else {
    erreurs.value += 1
    paysFaux.value = cible
    humeur.value = 'oups'
    phraseGriot.value = 'Ce n\'est pas sa place. Regardez bien la forme et les voisins.'
    jouer('faux')
    if (minuterieFaux) clearTimeout(minuterieFaux)
    minuterieFaux = setTimeout(() => { paysFaux.value = null }, 450)
  }
}

const finir = async () => {
  if (!partie.value) return
  if (horloge) clearInterval(horloge)
  horloge = null
  envoi.value = true
  erreur.value = ''
  try {
    bilan.value = await terminer(partie.value.id, erreurs.value)
    if (!bilan.value) return
    ecran.value = 'fin'
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Votre puzzle n\'a pas pu être enregistré.')
  }
  finally {
    envoi.value = false
  }
}

const changerDeZone = () => {
  arreterMinuteries()
  ecran.value = 'choix'
  partie.value = null
  bilan.value = null
}

// ── Carte ─────────────────────────────────────────────────────────────────
const nomPays = (iso: string) => NOMS_PAYS_FR[iso] ?? iso.toUpperCase()
const dansLaZone = (iso: string) => paysDeZone.value.includes(iso)

/**
 * Carte de nuit. Les pays libres de la zone ont TOUS la même teinte et un
 * contour de cette teinte (classe `pays-libre`) : on ne voit que la silhouette
 * de la région, pas ses frontières. Un pays posé reprend ses frontières.
 */
const couleurJeu = (_v: number, iso: string) => {
  if (posees.value.includes(iso)) return '#5fa86b'
  if (iso === paysFaux.value) return '#dc2626'
  return dansLaZone(iso) ? '#56675c' : '#26332c'
}

const classeJeu = (iso: string) => {
  if (!dansLaZone(iso)) return 'pays-hors-zone'
  if (iso === paysFaux.value) return 'pays-faux'
  if (iso === paysJuste.value) return 'pays-juste'
  if (!posees.value.includes(iso)) return 'pays-libre'
  return undefined
}

const cliquable = (iso: string) =>
  !!selection.value && !envoi.value && dansLaZone(iso) && !posees.value.includes(iso)

/**
 * Pas de bulle pendant le puzzle : apparaissant au-dessus des seuls pays de
 * la zone et réapparaissant à chaque frontière franchie, elle dessinerait la
 * carte au bout du curseur. La consigne est dans la barre du bas.
 */
const bulleJeu = () => ''

/** Les pays encore libres : sans leur nom sur la carte, la liste les nomme. */
const paysListe = computed(() =>
  restantes.value
    .map(iso => ({ iso, nom: nomPays(iso) }))
    .sort((a, b) => a.nom.localeCompare(b.nom, 'fr')),
)

const couleurFin = (_v: number, iso: string) => (dansLaZone(iso) ? '#228B22' : '#e5e7eb')
const bulleFin = () => ''

const titreFin = computed(() => {
  const b = bilan.value
  if (!b) return 'Puzzle complété'
  if (b.nouveau_record) return 'Nouveau record !'
  return b.erreurs === 0 ? 'Sans faute !' : 'Puzzle complété !'
})

const phraseFin = computed(() => {
  const b = bilan.value
  if (!b) return null
  if (b.etat === 'suspecte') return 'Si vite ? Rejouez à votre rythme pour que le temps compte.'
  if (b.nouveau_record) return `Votre meilleur temps sur ${libelleZone.value} !`
  return 'Chaque frontière posée reste dans la mémoire.'
})

onMounted(async () => {
  await nextTick()
  mesurerPieces()
  await charger()
})
</script>

<template>
  <!-- La partie se joue en plein écran, sur la carte de nuit (comme le Tour). -->
  <NuxtLayout :name="ecran === 'jeu' ? 'africans-jeu' : 'africans'">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Puzzle de la carte' }]" />
    </template>

    <template v-if="ecran === 'choix'" #rail>
      <section v-if="zones.length" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-records-puzzle">
        <h2 id="titre-records-puzzle" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" /> Vos records
        </h2>
        <ul class="flex flex-col gap-2" role="list">
          <li v-for="z in zones" :key="z.code" class="flex items-center gap-2 text-[13px]">
            <span class="flex-1 text-af-corps">{{ z.libelle }}</span>
            <span v-if="libelleRecord(z)" class="font-bold tabular-nums text-af-encre">{{ libelleRecord(z) }}</span>
            <span v-else class="text-af-atone-2">—</span>
          </li>
        </ul>
      </section>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regles-puzzle">
        <h2 id="titre-regles-puzzle" class="text-[15px]/[1.4] font-bold text-af-encre">Sans aide</h2>
        <ul class="flex flex-col gap-2.5 text-[13px]/[1.45] text-af-corps" role="list">
          <li class="flex gap-2.5"><font-awesome-icon icon="fa-solid fa-eye-slash" class="mt-0.5 text-af-chocolat" />Aucun nom de pays sur la carte.</li>
          <li class="flex gap-2.5"><font-awesome-icon icon="fa-solid fa-draw-polygon" class="mt-0.5 text-af-chocolat" />Pas de frontières : seule la silhouette de la région est dessinée. Chaque pièce posée trace les siennes.</li>
          <li class="flex gap-2.5"><font-awesome-icon icon="fa-solid fa-stopwatch" class="mt-0.5 text-af-chocolat" />Le temps et les erreurs comptent pour le record.</li>
        </ul>
      </section>
    </template>

    <!-- Mesure des contours, hors de la vue : sert à cadrer chaque pièce. -->
    <svg
      ref="svgMesure"
      aria-hidden="true"
      class="pointer-events-none invisible absolute size-0 overflow-hidden"
      viewBox="0 0 1000 1000"
    >
      <path v-for="(d, iso) in contours" :key="iso" :data-iso="iso" :d="d" />
    </svg>

    <div class="mx-auto flex w-full flex-col gap-5" :class="ecran === 'jeu' ? 'min-h-svh flex-1 bg-[#12241a] text-white' : 'max-w-4xl pb-24'">
      <p
        v-if="erreur"
        class="flex flex-wrap items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
        <button
          v-if="ecran === 'jeu' && total > 0 && posees.length === total"
          type="button"
          class="font-bold underline"
          @click="finir"
        >
          Réessayer
        </button>
      </p>

      <!-- ═══ Choix de la zone ═══ -->
      <template v-if="ecran === 'choix'">
        <JeuEnTeteJeu
          sur-titre="Jeu de carte"
          titre="Puzzle de la carte"
          accroche="La carte s'est défaite ! Remettez chaque pays à sa place, sans nom ni frontière pour vous guider."
          :images="['/medias-jeu/sites/mg-allee-baobabs.jpg', '/medias-jeu/sites/ma-ait-ben-haddou.jpg']"
          :regles="['Une pièce', 'Sa place', 'Le plus vite possible']"
        >
          <template #scene>
            <img src="/images/jeu/griot/accueil.svg" alt="" class="mx-auto w-40 drop- sm:w-48" aria-hidden="true">
          </template>
        </JeuEnTeteJeu>

        <div v-if="chargement" class="h-64 animate-pulse rounded-lg bg-af-bordure" />

        <template v-else-if="zones.length">
          <section class="flex flex-col gap-3">
            <h2 class="text-[18px]/[1.3] font-extrabold text-af-encre">La région à reconstituer</h2>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
              <button
                v-for="z in zones"
                :key="z.code"
                type="button"
                class="flex flex-col gap-0.5 rounded-lg border-2 px-3.5 py-3 text-left text-[14.5px]/[1.3] font-bold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-0.5"
                :class="zone === z.code
                  ? 'border-af-orange bg-af-orange/15 text-af-encre'
                  : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-orange/60'"
                :aria-pressed="zone === z.code"
                @click="zone = z.code"
              >
                {{ z.libelle }}
                <span class="text-[12px] font-normal text-af-atone">{{ z.pays.length }} pièces</span>
                <span v-if="libelleRecord(z)" class="flex items-center gap-1 text-[12px] font-normal text-af-chocolat">
                  <font-awesome-icon icon="fa-solid fa-stopwatch" />
                  {{ libelleRecord(z) }}
                </span>
              </button>
            </div>
          </section>

          <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg bg-af-surface p-4 shadow-sm">
            <p class="text-[14px]/[1.4] font-semibold text-af-corps">
              {{ libelleZone }} · {{ paysDeZone.length }} pièces
            </p>
            <JeuBoutonJeu
              v-if="connecte"
              icone="fa-solid fa-puzzle-piece"
              :desactive="envoi || !paysDeZone.length"
              @click="demarrer"
            >
              {{ envoi ? 'Préparation…' : 'Commencer' }}
            </JeuBoutonJeu>
            <AfricansBouton v-else variante="secondaire" @click="redirigerVersConnexion()">
              Se connecter pour jouer
            </AfricansBouton>
          </div>
        </template>
      </template>

      <!-- ═══ Jeu (plein écran, carte de nuit) ═══ -->
      <template v-else-if="ecran === 'jeu'">
        <header class="relative z-10 flex items-center gap-2 px-3 py-3 sm:px-5">
          <button
            type="button"
            class="grid size-10 place-items-center rounded-full bg-white/10 text-white/80 hover:bg-white/20"
            aria-label="Abandonner le puzzle"
            @click="quitterOuvert = true"
          >
            <font-awesome-icon icon="fa-solid fa-xmark" />
          </button>
          <div class="mx-2 h-3 min-w-0 flex-1 overflow-hidden rounded-full bg-white/15" role="progressbar" :aria-valuenow="posees.length" :aria-valuemax="total" aria-label="Pièces posées">
            <div class="h-full rounded-full bg-[#5fa86b] transition-[width] duration-300" :style="{ width: `${total ? (posees.length / total) * 100 : 0}%` }" />
          </div>
          <span class="rounded-full bg-black/35 px-3 py-1.5 text-[13px] font-extrabold tabular-nums">{{ posees.length }}/{{ total }}</span>
          <span class="rounded-full bg-black/35 px-3 py-1.5 text-[13px] font-extrabold tabular-nums" aria-label="Temps écoulé">
            <font-awesome-icon icon="fa-solid fa-stopwatch" class="text-af-or" /> {{ formaterTemps(chronoMs) }}
          </span>
          <span class="rounded-full bg-black/35 px-3 py-1.5 text-[13px] font-extrabold tabular-nums" :class="erreurs ? 'text-[#ff8a80]' : ''" aria-label="Erreurs">
            <font-awesome-icon icon="fa-solid fa-xmark" /> {{ erreurs }}
          </span>
          <button
            type="button"
            class="grid size-10 place-items-center rounded-full bg-white/10 hover:bg-white/20"
            :aria-label="sonActif ? 'Couper le son' : 'Rétablir le son'"
            :aria-pressed="!sonActif"
            @click="basculerSon"
          >
            <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
          </button>
        </header>

        <!-- La carte : sans nom ni frontière intérieure tant qu'un pays n'est pas posé. -->
        <main class="puzzle-carte relative flex flex-1 items-center justify-center px-2 pb-52 [&_svg.africa-map]:max-h-[calc(100svh-17rem)]!">
          <CommonCarteAfriqueValeurs
            class="w-full max-w-5xl"
            :comptes="{}"
            :selected-iso="null"
            :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
            :couleur="couleurJeu"
            :est-cliquable="cliquable"
            :classe-pays="classeJeu"
            :libelle-bulle="bulleJeu"
            bulle-vide=""
            masquer-noms
            survol-neutre
            @select="poser"
          />
        </main>

        <!-- Le plateau de pièces, en bas comme une main de cartes. -->
        <footer class="fixed inset-x-0 bottom-0 z-20 border-t border-white/10 bg-[#0d1a14]">
          <div class="mx-auto flex w-full max-w-4xl flex-col gap-2 px-3 pt-2.5 pb-3">
            <p class="flex min-h-6 items-center gap-2 text-[14px] font-bold" aria-live="polite">
              <img :src="`/images/jeu/griot/${humeur}.svg`" alt="" class="size-7" aria-hidden="true">
              <span v-if="annonce" class="text-[#8fe3a0]"><font-awesome-icon icon="fa-solid fa-check" /> {{ annonce }}</span>
              <span v-else-if="selection">Pièce choisie : touchez sa place sur la carte.</span>
              <span v-else-if="phraseGriot && humeur === 'oups'" class="text-[#ffb4a8]">{{ phraseGriot }}</span>
              <span v-else-if="restantes.length">Touchez une pièce pour la prendre.</span>
              <span v-else>Enregistrement…</span>
              <button type="button" class="ml-auto shrink-0 rounded-full bg-white/10 px-3 py-1 text-[12px] font-semibold text-white/80 hover:bg-white/20" @click="listeOuverte = !listeOuverte">
                <font-awesome-icon icon="fa-solid fa-keyboard" /> Placer sans la carte
              </button>
            </p>
            <ul class="flex gap-2 overflow-x-auto pb-1" aria-label="Pièces à poser">
              <li v-for="iso in restantes" :key="iso" class="shrink-0">
                <button
                  type="button"
                  class="flex size-16 items-center justify-center rounded-lg border-2 p-1.5 transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-or sm:size-[4.5rem]"
                  :class="selection === iso
                    ? '-translate-y-2 border-af-or bg-af-or/20'
                    : 'border-white/15 bg-white/5 hover:-translate-y-1 hover:border-white/40'"
                  :aria-label="`Pièce ${numeroPiece(iso)} sur ${total}`"
                  :aria-pressed="selection === iso"
                  @click="choisirPiece(iso)"
                >
                  <svg v-if="viewBoxes[iso]" :viewBox="viewBoxes[iso]" class="size-full" aria-hidden="true">
                    <path
                      :d="contours[iso]"
                      :fill="selection === iso ? '#FFC24B' : '#c9a27e'"
                      stroke="#0d1a14"
                      stroke-width="1"
                      vector-effect="non-scaling-stroke"
                    />
                  </svg>
                </button>
              </li>
            </ul>
            <!-- La liste fait la même chose que la carte, sans pointeur : elle nomme
                 les pays, elle n'est donc ouverte qu'à la demande. -->
            <div v-if="listeOuverte && selection" class="flex flex-wrap items-center gap-2">
              <label class="sr-only" for="puzzle-liste">Où va cette pièce ?</label>
              <select
                id="puzzle-liste"
                v-model="choixListe"
                :disabled="envoi"
                class="min-w-0 flex-1 rounded-full border border-white/25 bg-white/10 px-3 py-2 text-[14px] text-white focus-visible:outline-2 focus-visible:outline-af-or [&>option]:text-af-encre"
              >
                <option :value="null" disabled>Où va cette pièce ?</option>
                <option v-for="p in paysListe" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
              </select>
              <JeuBoutonJeu icone="fa-solid fa-check" :desactive="envoi || !choixListe" @click="poser(choixListe)">Poser</JeuBoutonJeu>
            </div>
          </div>
        </footer>

        <AfricansModale v-model="quitterOuvert" titre="Abandonner le puzzle ?" icone="fa-solid fa-flag">
          <p class="text-[15px]/[1.5] text-af-corps">Le temps ne comptera pas pour votre record.</p>
          <template #actions>
            <button type="button" class="text-base font-bold text-af-chocolat hover:opacity-70" @click="quitterOuvert = false">Continuer</button>
            <JeuBoutonJeu variante="contour" icone="fa-solid fa-flag" @click="quitterOuvert = false; changerDeZone()">Abandonner</JeuBoutonJeu>
          </template>
        </AfricansModale>
        <JeuAstuceGriot cle="puzzle" texte="Touchez une pièce, puis sa place : ni nom ni frontière pour vous aider !" />
      </template>

      <!-- ═══ Bilan ═══ -->
      <template v-else-if="ecran === 'fin' && bilan">
        <JeuLudiqueEcranFin :titre="titreFin" :score="bilan.prime" :phrase="phraseFin">
          <dl class="grid grid-cols-2 gap-4 text-center">
            <div>
              <dt class="text-[12px] text-af-atone">Temps</dt>
              <!-- Le temps du serveur : c'est celui que le record compare. -->
              <dd class="text-[20px] font-bold tabular-nums text-af-encre">{{ formaterTemps(bilan.temps_ms) }}</dd>
            </div>
            <div>
              <dt class="text-[12px] text-af-atone">Erreurs</dt>
              <dd class="text-[20px] font-bold tabular-nums text-af-encre">{{ bilan.erreurs }}</dd>
            </div>
          </dl>
          <p v-if="bilan.etat === 'suspecte'" class="text-[13px]/[1.4] font-bold text-af-live">
            Trop rapide pour compter : ni record ni prime.
          </p>
          <p v-if="bilan.prime > 0" class="text-[14px] font-bold text-af-vert">
            Prime de première complétion : +{{ bilan.prime }}
          </p>
          <p v-if="bilan.record && !bilan.nouveau_record" class="text-[13px] text-af-atone">
            Record : {{ formaterTemps(bilan.record.temps_ms) }} · {{ bilan.record.erreurs }}
            erreur{{ bilan.record.erreurs > 1 ? 's' : '' }}
          </p>
          <p v-if="bilan.prime === 0 && bilan.etat !== 'suspecte'" class="text-[13px]/[1.4] text-af-atone">
            La prime n'est versée que la première fois qu'une zone est complétée.
          </p>

          <template #actions>
            <AfricansBouton icone="fa-solid fa-rotate-right" :desactive="envoi" :tourne="envoi" @click="demarrer">Rejouer</AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-earth-africa" @click="changerDeZone">
              Changer de zone
            </AfricansBouton>
          </template>
        </JeuLudiqueEcranFin>

        <div class="rounded-lg border border-af-bordure bg-af-surface p-2">
          <CommonCarteAfriqueValeurs
            :comptes="{}"
            :selected-iso="null"
            :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
            :couleur="couleurFin"
            :est-cliquable="() => false"
            :classe-pays="(iso: string) => (dansLaZone(iso) ? undefined : 'pays-hors-zone')"
            :libelle-bulle="bulleFin"
            bulle-vide=""
          />
        </div>
      </template>
    </div>
  </NuxtLayout>
</template>

<style scoped>
/* Pays libres : contour de la même teinte que le fond, donc sans frontière. */
.puzzle-carte :deep(.map-path.pays-libre) {
  stroke: #56675c;
}
/* Le survol atténuerait le seul pays pointé et dessinerait sa forme : pas ici. */
.puzzle-carte :deep(.map-path.pays-libre:hover) {
  opacity: 1;
}
.puzzle-carte :deep(.map-path.pays-hors-zone) {
  stroke: rgb(255 255 255 / 0.08);
}
.puzzle-carte :deep(.map-path) {
  stroke: rgb(255 255 255 / 0.35);
}
</style>
