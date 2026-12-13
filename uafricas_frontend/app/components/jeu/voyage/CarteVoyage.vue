<template>
  <!--
    La carte du voyage (feature 025, US1) : le continent sur fond de nuit, le
    pion du griot sur le dernier pays atteint, les pays où l'on peut aller qui
    brillent, les pays réussis tamponnés. Toucher un pays ouvert fait partir le
    pion le long d'un trajet en pointillés (research R4).

    Tout l'état vient du serveur (plateau calculé) : ce composant ne décide
    d'aucune règle. Il colore, anime et rapporte ce que le joueur a touché.
  -->
  <div class="relative" :aria-busy="enRoute">
    <CommonCarteAfriqueValeurs
      :comptes="{}"
      :selected-iso="null"
      :couleur="couleur"
      :libelle-bulle="libelleBulle"
      :est-cliquable="estCliquable"
      :classe-pays="classePays"
      bulle-vide=""
      class="carte-voyage"
      @select="toucher"
      @centres="c => { centres = c }"
    >
      <template #calque>
        <g class="pointer-events-none" aria-hidden="true">
          <!-- Tampons des pays réussis -->
          <template v-for="p in reussis" :key="`t-${p.iso}`">
            <g v-if="centre(p.iso) && p.iso.toLowerCase() !== isoPion" :transform="`translate(${centre(p.iso)!.x} ${centre(p.iso)!.y}) rotate(-12)`">
              <circle r="3.4" fill="rgb(20 19 28 / 0.35)" stroke="#FFC24B" stroke-width="0.55" stroke-dasharray="1 0.8" />
              <text text-anchor="middle" dy="1.1" font-size="3" fill="#FFC24B" font-weight="800">{{ '★'.repeat(p.etoiles) }}</text>
            </g>
          </template>

          <!-- Trajet en cours : pointillés révélés au fil du voyage -->
          <template v-if="trajet">
            <defs>
              <mask id="masque-trajet" maskUnits="userSpaceOnUse">
                <path
                  :d="trajet.d"
                  fill="none"
                  stroke="#fff"
                  stroke-width="3"
                  :stroke-dasharray="`${trajet.longueur} ${trajet.longueur}`"
                  :stroke-dashoffset="trajet.longueur * (1 - progression)"
                />
              </mask>
            </defs>
            <path
              :d="trajet.d"
              fill="none"
              stroke="#FFC24B"
              stroke-width="1.1"
              stroke-linecap="round"
              stroke-dasharray="2.2 2"
              mask="url(#masque-trajet)"
            />
          </template>

          <!-- Le pion -->
          <g v-if="positionPion" :transform="`translate(${positionPion.x} ${positionPion.y})`">
            <ellipse cx="0" cy="1.5" rx="5" ry="1.6" fill="rgb(0 0 0 / 0.35)" />
            <image
              href="/images/jeu/griot/accueil.svg"
              x="-8"
              y="-15"
              width="16"
              height="16"
              :class="enRoute ? '' : 'pion-repos'"
            />
          </g>
        </g>
      </template>
    </CommonCarteAfriqueValeurs>
    <p class="sr-only" aria-live="polite">{{ annonce }}</p>
  </div>
</template>

<script setup lang="ts">
import type { PaysPlateauAPI, PlateauAPI } from '~/composables/useTourAfrique'

const props = defineProps<{
  /** Plateau du membre ; `null` pour un visiteur (aucun pion). */
  plateau: PlateauAPI | null
  /** Pays où poser le pion au montage (retour d'étape), sinon `plateau.pion`. */
  pionInitial?: string | null
  /** Pays qui viennent de s'ouvrir : ils pulsent. */
  nouveauxPays?: string[]
}>()

const emit = defineEmits<{
  /** Le pion est arrivé dans ce pays (après le trajet, ou tout de suite). */
  arrive: [pays: PaysPlateauAPI]
  /** Un pays non jouable a été touché (voilé ou bientôt disponible). */
  inaccessible: [pays: PaysPlateauAPI]
  /** Visiteur : il faut se connecter pour voyager. */
  connexion: []
}>()

const { jouer } = useSonsJeu()

const centres = ref<Record<string, { x: number, y: number }>>({})
const centre = (iso: string) => centres.value[iso.toLowerCase()]

const parIso = computed(() => {
  const table: Record<string, PaysPlateauAPI> = {}
  for (const p of props.plateau?.pays ?? []) table[p.iso.toLowerCase()] = p
  return table
})
const reussis = computed(() => (props.plateau?.pays ?? []).filter(p => p.etat === 'reussi'))
const nouveaux = computed(() => new Set((props.nouveauxPays ?? []).map(i => i.toLowerCase())))

// ── Couleurs : la nuit, les pays à atteindre en orange, les réussis en vert ──
const COULEURS = { reussi: '#5fa86b', ouvert: '#f3a56e', bientot: '#3d4a44', voile: '#26332c', neutre: '#2b3a31' } as const
const couleur = (_v: number, iso: string): string => {
  const p = parIso.value[iso]
  return p ? COULEURS[p.etat] : COULEURS.neutre
}
const LIBELLES: Record<PaysPlateauAPI['etat'], string> = {
  reussi: 'Déjà visité',
  ouvert: 'Toucher pour y aller',
  bientot: 'Bientôt sur la route',
  voile: 'Voilé : visitez un pays voisin',
}
const libelleBulle = (_v: number, iso: string) => {
  const p = parIso.value[iso]
  if (!p) return props.plateau ? '' : 'Connectez-vous pour voyager'
  return p.etat === 'reussi' ? `${LIBELLES.reussi} · ${'★'.repeat(p.etoiles)}` : LIBELLES[p.etat]
}
const estCliquable = (iso: string) => !enRoute.value && (!props.plateau || !!parIso.value[iso])
const classePays = (iso: string) => {
  if (nouveaux.value.has(iso)) return 'pays-nouveau'
  if (parIso.value[iso]?.etat === 'ouvert') return 'voyage-ouvert'
  return undefined
}

// ── Le pion et le trajet ─────────────────────────────────────────────────────
const isoPion = ref<string | null>(null)
watch(
  () => [props.plateau?.pion, props.pionInitial] as const,
  ([pion, initial]) => {
    if (!isoPion.value) isoPion.value = (initial || pion || null)?.toLowerCase() ?? null
  },
  { immediate: true },
)

const enRoute = ref(false)
const progression = ref(0)
const pointCourant = ref<{ x: number, y: number } | null>(null)
const trajet = ref<{ d: string, longueur: number, vers: string } | null>(null)
const annonce = ref('')

const positionPion = computed(() => {
  if (pointCourant.value) return pointCourant.value
  return isoPion.value ? centre(isoPion.value) ?? null : null
})

const DUREE_MS = 2000

const animationsReduites = () =>
  import.meta.client && window.matchMedia('(prefers-reduced-motion: reduce)').matches

/** Courbe douce entre deux centres : le point de contrôle est décalé sur la normale. */
const courbe = (a: { x: number, y: number }, b: { x: number, y: number }) => {
  const mx = (a.x + b.x) / 2
  const my = (a.y + b.y) / 2
  const dx = b.x - a.x
  const dy = b.y - a.y
  const k = 0.25
  return `M ${a.x} ${a.y} Q ${mx - dy * k} ${my + dx * k} ${b.x} ${b.y}`
}

const arriver = (p: PaysPlateauAPI) => {
  isoPion.value = p.iso.toLowerCase()
  pointCourant.value = null
  trajet.value = null
  enRoute.value = false
  annonce.value = `Arrivée : ${p.nom}`
  emit('arrive', p)
}

const voyager = async (p: PaysPlateauAPI) => {
  const depart = isoPion.value ? centre(isoPion.value) : null
  const arrivee = centre(p.iso)
  if (!depart || !arrivee || animationsReduites()) return arriver(p)

  enRoute.value = true
  annonce.value = `En route vers ${p.nom}`
  const d = courbe(depart, arrivee)
  // La longueur se mesure sur un tracé du DOM : on le crée hors écran.
  const mesure = document.createElementNS('http://www.w3.org/2000/svg', 'path')
  mesure.setAttribute('d', d)
  const longueur = mesure.getTotalLength()
  trajet.value = { d, longueur, vers: p.iso }
  progression.value = 0
  jouer('trajet')

  const debut = performance.now()
  const pas = (t: number) => {
    const brut = Math.min((t - debut) / DUREE_MS, 1)
    // Démarrage et arrivée en douceur.
    const p2 = brut < 0.5 ? 2 * brut * brut : 1 - (-2 * brut + 2) ** 2 / 2
    progression.value = p2
    const pt = mesure.getPointAtLength(longueur * p2)
    pointCourant.value = { x: pt.x, y: pt.y }
    if (brut < 1) requestAnimationFrame(pas)
    else arriver(p)
  }
  requestAnimationFrame(pas)
}

const toucher = (iso: string) => {
  if (enRoute.value) return
  if (!props.plateau) return emit('connexion')
  const p = parIso.value[iso]
  if (!p) return
  if (p.etat === 'voile' || p.etat === 'bientot') return emit('inaccessible', p)
  if (isoPion.value === p.iso.toLowerCase()) return arriver(p)
  voyager(p)
}

/** Voyager depuis la liste alternative (clavier, lecteur d'écran). */
defineExpose({ toucher })
</script>

<style scoped>
/* Les pays où l'on peut aller respirent ; le pion se balance au repos. */
@media (prefers-reduced-motion: no-preference) {
  .carte-voyage :deep(.voyage-ouvert) {
    animation: voyage-ouvert 1.8s ease-in-out infinite;
  }
  .pion-repos {
    animation: pion-repos 2.4s ease-in-out infinite;
    transform-origin: center bottom;
    transform-box: fill-box;
  }
}
.carte-voyage :deep(.map-path) {
  stroke: rgb(255 255 255 / 0.18);
}
.carte-voyage :deep(.voyage-ouvert) {
  stroke: #ffd2a8;
}

@keyframes voyage-ouvert {
  50% { opacity: 0.7; }
}
@keyframes pion-repos {
  50% { transform: translateY(-1.2px); }
}
</style>
