<script setup lang="ts">
/**
 * Carte de l'Afrique colorée par une valeur numérique par pays.
 *
 * Née dans Africonnect (nombre d'avis de recherche), généralisée pour le
 * Championship (score des pays) plutôt que recopiée une troisième fois : le
 * dépôt en comptait déjà deux copies quasi identiques. Les trois props
 * facultatives ont pour défaut le comportement d'Africonnect, qui n'a rien eu
 * à changer.
 *
 * La carte d'Afripulse (`app/afripulse/CarteAfrique.vue`, maquette du 17/12/2026), couplée aux
 * fiches pays et colorée par région, reste distincte.
 */
import World from '@svg-maps/world'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR, AFRICA_VIEWBOX, PETITES_ILES, couleurChaleurAvis, nomTerritoireLocalise } from '~/utils/carteAfrique'

interface MapLocation {
  id: string
  name: string
  path: string
}

const props = withDefaults(defineProps<{
  /** Valeur par code ISO2 (minuscule) : nombre d'avis, score… */
  comptes: Record<string, number>
  /** Code ISO2 du pays sélectionné (minuscule) ou null. */
  selectedIso: string | null
  /** Couleur d'un pays selon sa valeur. Défaut : l'échelle des avis. */
  couleur?: (valeur: number, iso: string) => string
  /** Seconde ligne de la bulle. Défaut : « N avis · cliquer pour voir ». */
  libelleBulle?: (valeur: number, iso: string) => string
  /** Un pays à 0 est-il cliquable ? Défaut : non (Africonnect n'a rien à y montrer). */
  cliquableAZero?: boolean
  /** viewBox de la carte, pour cadrer une région (feature 020). Défaut : tout le continent. */
  cadrage?: string
  /**
   * Cadre la carte sur ces pays (ISO2) : la viewBox est calculée au montage à
   * partir de leurs contours, avec une marge. Prime sur `cadrage`.
   */
  cadrerSur?: string[]
  /** Remplace la règle « cliquable si valeur > 0 » quand elle est fournie (feature 020). */
  estCliquable?: (iso: string) => boolean
  /** Classes d'état d'un pays (`pays-juste`, `pays-faux`, `pays-ouvert`…), qui portent les animations. */
  classePays?: (iso: string) => string | undefined
  /** Texte de la bulle quand `libelleBulle` ne dit rien. Défaut : « Aucun avis », traduit. */
  bulleVide?: string
  /**
   * Ne jamais écrire le nom du pays survolé, pour un jeu où il faut le trouver
   * (Pose le pays, puzzle) : la bulle ne garde que `libelleBulle` et disparaît
   * s'il ne dit rien.
   */
  masquerNoms?: boolean
  /**
   * Pas d'assombrissement du pays survolé (puzzle) : sur une région de teinte
   * uniforme, sans frontières, il dessinerait la forme exacte du pays.
   */
  survolNeutre?: boolean
}>(), {
  masquerNoms: false,
  survolNeutre: false,
  couleur: undefined,
  libelleBulle: undefined,
  cliquableAZero: false,
  cadrage: undefined,
  cadrerSur: undefined,
  estCliquable: undefined,
  classePays: undefined,
  bulleVide: undefined,
})

const emit = defineEmits<{
  (e: 'select', iso: string): void
  /** Centre de chaque pays dans le repère de la carte, une fois montée : sert les calques. */
  (e: 'centres', centres: Record<string, { x: number, y: number }>): void
}>()

const viewBoxCalculee = ref<string | null>(null)
const viewBox = computed(() => viewBoxCalculee.value ?? props.cadrage ?? AFRICA_VIEWBOX)

/** Union des contours des pays à cadrer, plus 6 % de marge, en repère carte. */
const calculerCadrage = () => {
  const svg = svgRef.value
  const isos = props.cadrerSur
  if (!svg || !isos?.length) {
    viewBoxCalculee.value = null
    return
  }
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity
  for (const iso of isos) {
    const path = svg.querySelector<SVGPathElement>(`path[data-id="${iso.toUpperCase()}"], path[data-id="${iso}"]`)
    if (!path) continue
    const b = path.getBBox()
    x0 = Math.min(x0, b.x)
    y0 = Math.min(y0, b.y)
    x1 = Math.max(x1, b.x + b.width)
    y1 = Math.max(y1, b.y + b.height)
  }
  if (!Number.isFinite(x0)) {
    viewBoxCalculee.value = null
    return
  }
  const marge = Math.max(x1 - x0, y1 - y0) * 0.06
  viewBoxCalculee.value = `${x0 - marge} ${y0 - marge} ${x1 - x0 + 2 * marge} ${y1 - y0 + 2 * marge}`
}

// ── Locations africaines filtrées depuis la carte du monde ────
const PAYS_AFRICAINS = new Set<string>(PAYS_AFRICAINS_ISO2)
const africaLocations = computed<MapLocation[]>(() =>
  (World.locations as MapLocation[]).filter(loc => PAYS_AFRICAINS.has(loc.id.toLowerCase())),
)

// ── Agrandissement des petites îles ───────────────────────────
const svgRef = ref<SVGSVGElement | null>(null)
const mapTransforms = ref<Record<string, string>>({})

/** Centres des pays (îles agrandies comprises), pour les calques superposés. */
const centres = ref<Record<string, { x: number, y: number }>>({})

const calculerCentres = () => {
  const svg = svgRef.value
  if (!svg) return
  const sortie: Record<string, { x: number, y: number }> = {}
  for (const path of svg.querySelectorAll<SVGPathElement>('path[data-id]')) {
    const b = path.getBBox()
    sortie[(path.dataset.id ?? '').toLowerCase()] = { x: b.x + b.width / 2, y: b.y + b.height / 2 }
  }
  centres.value = sortie
  emit('centres', sortie)
}

const calculerTransformsIles = () => {
  const svg = svgRef.value
  if (!svg) return
  const transforms: Record<string, string> = {}
  for (const [id, facteur] of Object.entries(PETITES_ILES)) {
    const path = svg.querySelector<SVGPathElement>(`path[data-id="${id}"]`)
    if (!path) continue
    const bbox = path.getBBox()
    const cx = bbox.x + bbox.width / 2
    const cy = bbox.y + bbox.height / 2
    transforms[id] = `translate(${cx} ${cy}) scale(${facteur}) translate(${-cx} ${-cy})`
  }
  mapTransforms.value = transforms
}

onMounted(async () => {
  await nextTick()
  calculerTransformsIles()
  calculerCentres()
  calculerCadrage()
})
watch(() => props.cadrerSur?.join(','), calculerCadrage)
watch(africaLocations, async () => {
  await nextTick()
  calculerTransformsIles()
})

// ── Survol / tooltip ──────────────────────────────────────────
const hoveredCountry = ref<MapLocation | null>(null)
const mousePos = ref({ x: 0, y: 0 })

const handleMapMouseMove = (event: MouseEvent) => {
  const container = event.currentTarget as HTMLElement
  const rect = container.getBoundingClientRect()
  mousePos.value = { x: event.clientX - rect.left, y: event.clientY - rect.top }
}

// ── Comptes / couleurs ────────────────────────────────────────
const compteFor = (iso: string): number => props.comptes[iso.toLowerCase()] || 0

/** Assombrit une couleur hex d'un pourcentage donné (négatif = plus foncé). */
const adjustBrightness = (hex: string, percent: number): string => {
  const num = parseInt(hex.replace('#', ''), 16)
  const amt = Math.round(2.55 * percent)
  const R = Math.min(255, Math.max(0, (num >> 16) + amt))
  const G = Math.min(255, Math.max(0, ((num >> 8) & 0x00ff) + amt))
  const B = Math.min(255, Math.max(0, (num & 0x0000ff) + amt))
  return `#${((1 << 24) + (R << 16) + (G << 8) + B).toString(16).slice(1)}`
}

/** Échelle de chaleur ambre selon le nombre d'avis. */
// L'échelle vit dans `utils/carteAfrique.ts` : la légende du rail la lit aussi,
// et deux tables séparées finiraient par diverger.
const couleurChaleur = couleurChaleurAvis

const getMapColor = (id: string): string => {
  const iso = id.toLowerCase()
  const compte = compteFor(iso)
  const isHovered = !props.survolNeutre && hoveredCountry.value?.id.toLowerCase() === iso
  const isSelected = props.selectedIso === iso

  if (isSelected) return '#A54A1C' // af-chocolat
  if (props.couleur) {
    const base = props.couleur(compte, iso)
    return isHovered ? adjustBrightness(base, -12) : base
  }
  if (compte > 0) {
    const base = couleurChaleur(compte)
    return isHovered ? adjustBrightness(base, -12) : base
  }
  return isHovered ? '#d1d5db' : '#e5e7eb'
}

const { t } = useI18n()
const { localeIntl } = useFormatLocale()

const estCliquable = (id: string) =>
  props.estCliquable ? props.estCliquable(id.toLowerCase()) : props.cliquableAZero || compteFor(id) > 0

const handleMapClick = (location: MapLocation) => {
  if (estCliquable(location.id)) emit('select', location.id.toLowerCase())
}

const bulle = (id: string): string | null => {
  const compte = compteFor(id)
  if (props.libelleBulle) return props.libelleBulle(compte, id.toLowerCase())
  return compte > 0 ? t('coquille.carte_afrique.bulle', { n: compte }, compte) : null
}
</script>

<template>
  <div class="map-container relative p-0 sm:p-1" @mousemove="handleMapMouseMove">
    <svg
      ref="svgRef"
      :viewBox="viewBox"
      class="africa-map w-full h-auto"
      xmlns="http://www.w3.org/2000/svg"
    >
      <path
        v-for="location in africaLocations"
        :key="location.id"
        :data-id="location.id"
        :d="location.path"
        :fill="getMapColor(location.id)"
        stroke="#fff"
        :stroke-width="0.5 / (PETITES_ILES[location.id] ?? 1)"
        class="map-path"
        :class="[{ 'cursor-pointer': estCliquable(location.id) }, classePays?.(location.id.toLowerCase())]"
        :transform="mapTransforms[location.id]"
        @mouseenter="hoveredCountry = location"
        @mouseleave="hoveredCountry = null"
        @click="handleMapClick(location)"
      />
      <!-- Limite Maroc / Sahara occidental en pointillé, comme sur la carte de l'ONU. -->
      <CommonFrontiereSaharaOccidental :remplissage="getMapColor" :classe="iso => classePays?.(iso)" classe-trait="map-path" />
      <!-- Calque superposé (étoiles, cadenas…), placé dans le repère de la carte. -->
      <slot name="calque" :centres="centres" />
    </svg>

    <!-- Tooltip -->
    <Transition name="map-fade">
      <div
        v-if="hoveredCountry && (!masquerNoms || bulle(hoveredCountry.id))"
        class="map-tooltip"
        :class="{ 'map-tooltip-clickable': estCliquable(hoveredCountry.id) }"
        :style="{ left: mousePos.x + 15 + 'px', top: mousePos.y - 10 + 'px' }"
      >
        <span v-if="!masquerNoms" class="font-semibold">
          {{ nomTerritoireLocalise(hoveredCountry.id.toLowerCase(), localeIntl, NOMS_PAYS_FR[hoveredCountry.id.toLowerCase()] || hoveredCountry.name) }}
        </span>
        <span v-if="bulle(hoveredCountry.id)" class="text-xs opacity-80">
          {{ bulle(hoveredCountry.id) }}
        </span>
        <span v-else-if="!masquerNoms" class="text-xs opacity-70">{{ bulleVide ?? t('coquille.carte_afrique.aucun_avis') }}</span>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.map-container {
  position: relative;
  width: 100%;
}

.africa-map {
  display: block;
  width: 100%;
  height: auto;
  max-height: 92vh;
  margin: 0 auto;
}

.map-path {
  transition: fill 0.2s ease, opacity 0.2s ease;
}

.map-path:hover {
  opacity: 0.9;
}

.map-tooltip {
  position: absolute;
  background: rgba(0, 0, 0, 0.85);
  color: #fff;
  padding: 8px 14px;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 500;
  pointer-events: none;
  z-index: 50;
  white-space: nowrap;
  transform: translateY(-50%);
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.map-tooltip-clickable {
  pointer-events: auto;
  cursor: pointer;
  padding: 10px 16px;
  transition: all 0.2s ease;
}

.map-tooltip-clickable:hover {
  background: rgba(165, 74, 28, 0.95);
  transform: translateY(-50%) scale(1.05);
}

/* États de jeu (feature 020). Les couleurs viennent de `couleur` : ces classes
   n'ajoutent que le MOUVEMENT, et seulement si l'appareil ne demande pas de
   réduire les animations. L'information reste portée par la couleur.
   Pas de `transform-box`/`transform-origin` sur `.map-path` : l'agrandissement
   des petites îles est un attribut `transform` calculé pour l'origine par
   défaut, et la déplacer les enverrait hors de la carte. Les animations
   n'utilisent que `filter` et `translate`, insensibles à l'origine. */
@media (prefers-reduced-motion: no-preference) {
  .pays-juste {
    animation: pays-juste 0.5s ease-out;
  }
  .pays-faux {
    animation: pays-faux 0.4s ease-in-out;
  }
  .pays-nouveau {
    animation: pays-nouveau 1.2s ease-out 2;
  }
}

@keyframes pays-juste {
  0% { filter: brightness(1.6); }
  100% { filter: brightness(1); }
}

@keyframes pays-faux {
  0%, 100% { translate: 0 0; }
  25% { translate: -0.6px 0; }
  75% { translate: 0.6px 0; }
}

@keyframes pays-nouveau {
  0% { filter: brightness(1.5)(0 0 1px #A54A1C); }
  100% { filter: brightness(1); }
}

.pays-hors-zone {
  opacity: 0.45;
}

.map-fade-enter-active,
.map-fade-leave-active {
  transition: opacity 0.2s ease;
}

.map-fade-enter-from,
.map-fade-leave-to {
  opacity: 0;
}
</style>
