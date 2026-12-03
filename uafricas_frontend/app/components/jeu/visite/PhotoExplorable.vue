<template>
  <!--
    Une photo d'arrêt, à explorer : agrandir (molette, pincement, boutons),
    déplacer (glisser), viser (toucher, cliquer, ou Entrée sur le réticule
    déplacé aux flèches). La visée part en coordonnées de l'IMAGE SOURCE
    (u, v ∈ [0, 1]) : c'est le serveur qui dit si un détail s'y trouve.
  -->
  <div
    ref="cadre"
    class="relative flex h-full w-full touch-none items-center justify-center overflow-hidden rounded-2xl bg-af-encre select-none"
  >
    <div
      ref="calque"
      class="relative origin-center transition-transform duration-150 ease-out motion-reduce:transition-none"
      :style="styleCalque"
      role="application"
      tabindex="0"
      :aria-label="`${texteAlternatif}. Déplacez le réticule avec les flèches et visez avec Entrée.`"
      :aria-roledescription="'image à explorer'"
      @keydown="surTouche"
      @pointerdown="debut"
      @pointermove="deplacer"
      @pointerup="fin"
      @pointercancel="annuler"
      @wheel.prevent="molette"
    >
      <img
        :src="source"
        :alt="texteAlternatif"
        class="pointer-events-none block h-full w-full"
        draggable="false"
        @load="$emit('charge')"
        @error="$emit('erreur')"
      >

      <!-- Repères des détails trouvés : positionnés en pour cent de l'image. -->
      <span
        v-for="p in reperes"
        :key="p.id"
        class="absolute grid size-8 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-[3px] border-white bg-af-vert text-[13px] text-white shadow-lg"
        :class="p.statut === 'passe' ? 'bg-af-atone' : 'bg-af-vert'"
        :style="{ left: `${p.u * 100}%`, top: `${p.v * 100}%`, scale: `${1 / zoom}` }"
        :title="p.libelle"
      >
        <font-awesome-icon :icon="p.statut === 'passe' ? 'fa-solid fa-eye' : 'fa-solid fa-check'" />
      </span>

      <!-- Dernière visée ratée : un cercle qui s'efface. -->
      <span
        v-if="rate"
        :key="rate.n"
        class="pointer-events-none absolute size-10 -translate-x-1/2 -translate-y-1/2 rounded-full border-[3px] border-af-orange motion-safe:animate-ping"
        :style="{ left: `${rate.u * 100}%`, top: `${rate.v * 100}%`, scale: `${1 / zoom}` }"
      />

      <!-- Réticule clavier : visible quand le calque a le focus clavier. -->
      <span
        v-if="reticuleVisible"
        class="pointer-events-none absolute size-9 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-dashed border-white shadow-[0_0_0_2px_rgba(0,0,0,.45)]"
        :style="{ left: `${reticule.u * 100}%`, top: `${reticule.v * 100}%`, scale: `${1 / zoom}` }"
      />
    </div>

    <div class="absolute right-3 bottom-3 flex flex-col gap-2">
      <button
        type="button"
        class="grid size-10 place-items-center rounded-full bg-black/55 text-white backdrop-blur hover:bg-black/70"
        aria-label="Agrandir"
        @click="zoomer(1.5)"
      >
        <font-awesome-icon icon="fa-solid fa-plus" />
      </button>
      <button
        type="button"
        class="grid size-10 place-items-center rounded-full bg-black/55 text-white backdrop-blur hover:bg-black/70 disabled:opacity-40"
        aria-label="Réduire"
        :disabled="zoom <= 1"
        @click="zoomer(1 / 1.5)"
      >
        <font-awesome-icon icon="fa-solid fa-minus" />
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { PointServiAPI } from '~/composables/useVisites'

const props = defineProps<{
  source: string
  largeur: number
  hauteur: number
  texteAlternatif: string
  points: PointServiAPI[]
  /** Visées refusées (arrêt résolu, requête en vol). */
  verrouille?: boolean
}>()

const emit = defineEmits<{ viser: [u: number, v: number], charge: [], erreur: [] }>()

const cadre = ref<HTMLElement | null>(null)
const calque = ref<HTMLElement | null>(null)

const ZOOM_MAX = 4
const zoom = ref(1)
const decalage = reactive({ x: 0, y: 0 })

/** Taille du calque : l'image entière tient dans le cadre, proportions gardées. */
const taille = reactive({ l: 0, h: 0 })
const mesurer = () => {
  const c = cadre.value
  if (!c) return
  const rapport = props.largeur / props.hauteur
  const l = Math.min(c.clientWidth, c.clientHeight * rapport)
  taille.l = l
  taille.h = l / rapport
}
let observateur: ResizeObserver | null = null
onMounted(() => {
  mesurer()
  observateur = new ResizeObserver(mesurer)
  if (cadre.value) observateur.observe(cadre.value)
})
onBeforeUnmount(() => observateur?.disconnect())

const styleCalque = computed(() => ({
  width: `${taille.l}px`,
  height: `${taille.h}px`,
  transform: `translate(${decalage.x}px, ${decalage.y}px) scale(${zoom.value})`,
}))

const reperes = computed(() =>
  props.points.filter(p => p.statut !== 'a_trouver' && p.u != null && p.v != null) as Array<PointServiAPI & { u: number, v: number }>,
)

/** Garde l'image dans le cadre : on ne peut pas la pousser hors champ. */
const borner = () => {
  const maxX = (taille.l * (zoom.value - 1)) / 2
  const maxY = (taille.h * (zoom.value - 1)) / 2
  decalage.x = Math.max(-maxX, Math.min(maxX, decalage.x))
  decalage.y = Math.max(-maxY, Math.min(maxY, decalage.y))
}

const zoomer = (facteur: number) => {
  zoom.value = Math.max(1, Math.min(ZOOM_MAX, zoom.value * facteur))
  borner()
}
const molette = (e: WheelEvent) => zoomer(e.deltaY < 0 ? 1.2 : 1 / 1.2)

// ── Glisser, pincer, toucher ────────────────────────────────────────────────
const pointeurs = new Map<number, { x: number, y: number }>()
let depart: { x: number, y: number, dx: number, dy: number } | null = null
let aBouge = false
let ecartPincement = 0

const debut = (e: PointerEvent) => {
  calque.value?.setPointerCapture(e.pointerId)
  pointeurs.set(e.pointerId, { x: e.clientX, y: e.clientY })
  if (pointeurs.size === 1) {
    depart = { x: e.clientX, y: e.clientY, dx: decalage.x, dy: decalage.y }
    aBouge = false
  }
  else if (pointeurs.size === 2) {
    const [a, b] = [...pointeurs.values()]
    ecartPincement = Math.hypot(a!.x - b!.x, a!.y - b!.y)
    aBouge = true
  }
}

const deplacer = (e: PointerEvent) => {
  if (!pointeurs.has(e.pointerId)) return
  pointeurs.set(e.pointerId, { x: e.clientX, y: e.clientY })
  if (pointeurs.size === 2) {
    const [a, b] = [...pointeurs.values()]
    const ecart = Math.hypot(a!.x - b!.x, a!.y - b!.y)
    if (ecartPincement > 0) zoomer(ecart / ecartPincement)
    ecartPincement = ecart
    return
  }
  if (!depart) return
  const dx = e.clientX - depart.x
  const dy = e.clientY - depart.y
  if (Math.hypot(dx, dy) > 6) aBouge = true
  if (aBouge && zoom.value > 1) {
    decalage.x = depart.dx + dx
    decalage.y = depart.dy + dy
    borner()
  }
}

const fin = (e: PointerEvent) => {
  pointeurs.delete(e.pointerId)
  if (pointeurs.size > 0) return
  const clic = !aBouge
  depart = null
  if (clic) viserEcran(e.clientX, e.clientY)
}

const annuler = (e: PointerEvent) => {
  pointeurs.delete(e.pointerId)
  depart = null
}

/** Point d'écran → coordonnées de l'image source. */
const viserEcran = (x: number, y: number) => {
  const r = calque.value?.getBoundingClientRect()
  if (!r || r.width === 0) return
  const u = (x - r.left) / r.width
  const v = (y - r.top) / r.height
  if (u < 0 || u > 1 || v < 0 || v > 1) return
  tirer(u, v)
}

const rate = ref<{ u: number, v: number, n: number } | null>(null)
let compteur = 0
const tirer = (u: number, v: number) => {
  if (props.verrouille) return
  rate.value = { u, v, n: ++compteur }
  emit('viser', u, v)
}

// ── Clavier ────────────────────────────────────────────────────────────────
const reticule = reactive({ u: 0.5, v: 0.5 })
const reticuleVisible = ref(false)
const PAS = 0.02

const surTouche = (e: KeyboardEvent) => {
  const deplacements: Record<string, [number, number]> = {
    ArrowLeft: [-PAS, 0], ArrowRight: [PAS, 0], ArrowUp: [0, -PAS], ArrowDown: [0, PAS],
  }
  const d = deplacements[e.key]
  if (d) {
    e.preventDefault()
    e.stopPropagation()
    reticuleVisible.value = true
    reticule.u = Math.max(0, Math.min(1, reticule.u + d[0]))
    reticule.v = Math.max(0, Math.min(1, reticule.v + d[1]))
    return
  }
  if (e.key === 'Enter' || e.key === ' ') {
    e.preventDefault()
    e.stopPropagation()
    reticuleVisible.value = true
    tirer(reticule.u, reticule.v)
    return
  }
  if (e.key === '+' || e.key === '=') zoomer(1.5)
  if (e.key === '-') zoomer(1 / 1.5)
}

// Nouvel arrêt : vue d'ensemble, réticule au centre.
watch(() => props.source, () => {
  zoom.value = 1
  decalage.x = 0
  decalage.y = 0
  reticule.u = 0.5
  reticule.v = 0.5
  rate.value = null
  nextTick(mesurer)
})
// Une visée réussie efface le cercle d'échec.
watch(() => reperes.value.length, () => { rate.value = null })
</script>
