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

const couleurJeu = (_v: number, iso: string) => {
  if (posees.value.includes(iso)) return '#228B22'
  if (iso === paysFaux.value) return '#dc2626'
  return dansLaZone(iso) ? '#d6d3d1' : '#e5e7eb'
}

const classeJeu = (iso: string) => {
  if (!dansLaZone(iso)) return 'pays-hors-zone'
  if (iso === paysFaux.value) return 'pays-faux'
  if (iso === paysJuste.value) return 'pays-juste'
  return undefined
}

const cliquable = (iso: string) =>
  !!selection.value && !envoi.value && dansLaZone(iso) && !posees.value.includes(iso)

const bulleJeu = (_v: number, iso: string) => {
  if (!dansLaZone(iso)) return ''
  if (posees.value.includes(iso)) return 'Posé'
  return selection.value ? 'Poser ici' : 'Choisissez d\'abord une pièce'
}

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
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Puzzle de la carte' }]" />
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

    <div class="mx-auto flex w-full max-w-4xl flex-col gap-5 pb-24">
      <p
        v-if="erreur"
        class="flex flex-wrap items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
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
        <header class="flex flex-col gap-4 rounded-[14px] border border-af-bordure bg-af-surface p-5 sm:flex-row sm:items-center">
          <JeuLudiqueGriot
            humeur="accueil"
            phrase="La carte s'est défaite ! Remettez chaque pays à sa place, le plus vite possible."
          />
        </header>

        <div v-if="chargement" class="h-64 animate-pulse rounded-[14px] bg-af-bordure" />

        <template v-else-if="zones.length">
          <section class="flex flex-col gap-3">
            <h1 class="text-[22px]/[1.2] font-bold text-af-encre">Puzzle de la carte</h1>
            <h2 class="text-[15px]/[1.4] font-bold text-af-encre">Choisissez une zone</h2>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
              <button
                v-for="z in zones"
                :key="z.code"
                type="button"
                class="flex flex-col gap-0.5 rounded-[10px] border px-3 py-3 text-left text-[14px]/[1.3] transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
                :class="zone === z.code
                  ? 'border-af-chocolat bg-af-chocolat/10 font-bold text-af-encre'
                  : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat/50'"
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

          <div class="flex flex-wrap items-center justify-between gap-3">
            <p class="text-[14px]/[1.4] text-af-corps">
              {{ libelleZone }} · {{ paysDeZone.length }} pièces
            </p>
            <AfricansBouton
              v-if="connecte"
              icone="fa-solid fa-puzzle-piece"
              :desactive="envoi || !paysDeZone.length"
              :tourne="envoi"
              @click="demarrer"
            >
              Commencer
            </AfricansBouton>
            <AfricansBouton v-else variante="secondaire" @click="redirigerVersConnexion()">
              Se connecter pour jouer
            </AfricansBouton>
          </div>
        </template>
      </template>

      <!-- ═══ Jeu ═══ -->
      <template v-else-if="ecran === 'jeu'">
        <div class="sticky top-[calc(var(--spacing-af-barre)+8px)] z-10 flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface/95 p-3 backdrop-blur sm:p-4">
          <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 text-[14px]/[1.3] text-af-corps">
            <span class="font-bold text-af-encre">{{ posees.length }} / {{ total }} pièces posées</span>
            <span class="flex items-center gap-4">
              <span class="tabular-nums" aria-label="Temps écoulé">
                <font-awesome-icon icon="fa-solid fa-stopwatch" class="text-af-atone" /> {{ formaterTemps(chronoMs) }}
              </span>
              <span class="tabular-nums" :class="erreurs ? 'text-af-live' : ''" aria-label="Erreurs">
                <font-awesome-icon icon="fa-solid fa-xmark" /> {{ erreurs }}
              </span>
              <button
                type="button"
                class="text-af-atone hover:text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
                :aria-label="sonActif ? 'Couper le son' : 'Rétablir le son'"
                :aria-pressed="!sonActif"
                @click="basculerSon"
              >
                <font-awesome-icon :icon="sonActif ? 'fa-solid fa-volume-high' : 'fa-solid fa-volume-xmark'" />
              </button>
            </span>
          </div>

          <!-- Le plateau : les pièces restantes, mélangées, sans leur nom. -->
          <ul
            class="-mx-1 flex gap-2 overflow-x-auto px-1 pb-1 lg:max-h-44 lg:flex-wrap lg:overflow-y-auto lg:overflow-x-visible"
            aria-label="Pièces à poser"
          >
            <!-- Une pièce posée laisse sa case vide : le plateau garde sa hauteur
                 et la carte ne se déplace pas sous le doigt. -->
            <li v-for="iso in pieces" :key="iso" class="shrink-0">
              <span
                v-if="posees.includes(iso)"
                class="block size-14 rounded-[10px] border border-dashed border-af-bordure sm:size-16"
                aria-hidden="true"
              />
              <button
                v-else
                type="button"
                class="flex size-14 items-center justify-center rounded-[10px] border p-1.5 transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat sm:size-16"
                :class="selection === iso
                  ? 'border-af-chocolat bg-af-chocolat/10 ring-2 ring-af-chocolat ring-offset-2'
                  : 'border-af-bordure bg-af-surface hover:border-af-chocolat/50'"
                :aria-label="`Pièce ${numeroPiece(iso)} sur ${total}`"
                :aria-pressed="selection === iso"
                @click="choisirPiece(iso)"
              >
                <svg
                  v-if="viewBoxes[iso]"
                  :viewBox="viewBoxes[iso]"
                  class="size-full"
                  aria-hidden="true"
                >
                  <path
                    :d="contours[iso]"
                    :fill="selection === iso ? '#A54A1C' : '#8b6a55'"
                    stroke="#fff"
                    stroke-width="1"
                    vector-effect="non-scaling-stroke"
                  />
                </svg>
              </button>
            </li>
          </ul>

          <p class="min-h-5 text-[13px]/[1.4] text-af-atone" aria-live="polite">
            <span v-if="annonce" class="font-bold text-af-vert">
              <font-awesome-icon icon="fa-solid fa-check" /> {{ annonce }}
            </span>
            <template v-else-if="selection">Pièce {{ numeroPiece(selection) }} choisie : touchez sa place sur la carte.</template>
            <template v-else-if="restantes.length">Touchez une pièce pour la prendre.</template>
            <template v-else>Enregistrement…</template>
          </p>
        </div>

        <!-- Carte d'abord, pleine largeur : la colonne du gabarit est trop étroite
             pour lui retrancher une colonne latérale. -->
        <div class="flex flex-col gap-4">
          <div class="min-w-0 rounded-[14px] border border-af-bordure bg-af-surface p-2">
            <CommonCarteAfriqueValeurs
              :comptes="{}"
              :selected-iso="null"
              :cadrer-sur="zone === 'afrique' ? undefined : paysDeZone"
              :couleur="couleurJeu"
              :est-cliquable="cliquable"
              :classe-pays="classeJeu"
              :libelle-bulle="bulleJeu"
              bulle-vide=""
              @select="poser"
            />
          </div>

          <aside class="flex flex-col gap-4">
            <JeuLudiqueGriot :humeur="humeur" :phrase="phraseGriot" :taille="72" />

            <!-- La liste fait la même chose que la carte, sans pointeur. -->
            <template v-if="selection">
              <label class="flex flex-col gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
                Où va cette pièce ?
                <select
                  v-model="choixListe"
                  :disabled="envoi"
                  class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] font-normal text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:text-af-atone"
                >
                  <option :value="null" disabled>Sélectionnez un pays</option>
                  <option v-for="p in paysListe" :key="p.iso" :value="p.iso">{{ p.nom }}</option>
                </select>
              </label>
              <AfricansBouton
                icone="fa-solid fa-check"
                variante="secondaire"
                :desactive="envoi || !choixListe"
                @click="poser(choixListe)"
              >
                Poser
              </AfricansBouton>
            </template>
            <button type="button" class="text-left text-[13px] text-af-atone underline hover:text-af-encre" @click="changerDeZone">
              Abandonner le puzzle
            </button>
          </aside>
        </div>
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

        <div class="rounded-[14px] border border-af-bordure bg-af-surface p-2">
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
