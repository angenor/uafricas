<script setup lang="ts">
/**
 * Une scène de conte : un décor en trois couches plus large que l'écran, que
 * l'on parcourt (doigt, souris, flèches), et les personnages posés dessus
 * (feature 027, research R6).
 *
 * Toutes les positions (personnages, détails) sont relatives au PLAN MÉDIAN,
 * qui défile à la vitesse du doigt. Le fond défile deux fois moins vite,
 * l'avant-plan un peu plus vite : c'est l'effet de profondeur. Il disparaît
 * quand le système demande moins d'animations (FR-029).
 *
 * En lecture (`visable`), un clic hors personnage est une visée ; Entrée vise
 * le centre de ce qui est à l'écran. Seul le serveur dit si un détail est là.
 */
import type { DetailServiAPI, PersonnageAPI, SceneAPI } from '~/composables/useContes'
import { urlConte } from '~/composables/useContes'

const props = defineProps<{
  scene: SceneAPI
  /** Les visées sont acceptées (lecture d'un membre, détails restants). */
  visable?: boolean
  verrouille?: boolean
}>()

const emit = defineEmits<{ viser: [u: number, v: number], personnage: [p: PersonnageAPI] }>()

const defileur = ref<HTMLElement | null>(null)
const plan = ref<HTMLElement | null>(null)
const decalage = ref(0)
const maxDecalage = ref(0)
const reduit = ref(false)

let image = 0
const surDefilement = () => {
  if (image) return
  image = requestAnimationFrame(() => {
    image = 0
    if (!defileur.value) return
    decalage.value = defileur.value.scrollLeft
    maxDecalage.value = defileur.value.scrollWidth - defileur.value.clientWidth
  })
}

let media: MediaQueryList | null = null
const majReduit = () => { reduit.value = media?.matches ?? false }
let observateur: ResizeObserver | null = null
onMounted(() => {
  media = window.matchMedia('(prefers-reduced-motion: reduce)')
  majReduit()
  media.addEventListener('change', majReduit)
  observateur = new ResizeObserver(surDefilement)
  if (defileur.value) observateur.observe(defileur.value)
  surDefilement()
})
onBeforeUnmount(() => {
  media?.removeEventListener('change', majReduit)
  observateur?.disconnect()
  if (image) cancelAnimationFrame(image)
})
// Nouvelle scène : on repart du début du décor.
watch(() => props.scene.id, () => {
  defileur.value?.scrollTo({ left: 0 })
  decalage.value = 0
})

const styleFond = computed(() => (reduit.value ? {} : { transform: `translateX(${decalage.value * 0.5}px)` }))
// L'avant-plan défile 1,3 fois plus vite : il est élargi d'autant pour ne
// jamais laisser voir son bord.
const styleAvant = computed(() =>
  reduit.value
    ? {}
    : { transform: `translateX(${-decalage.value * 0.3}px)`, width: `calc(100% + ${maxDecalage.value * 0.3}px)` },
)

const coordonnees = (clientX: number, clientY: number) => {
  const r = plan.value?.getBoundingClientRect()
  if (!r || r.width === 0 || r.height === 0) return null
  const u = (clientX - r.left) / r.width
  const v = (clientY - r.top) / r.height
  if (u < 0 || u > 1 || v < 0 || v > 1) return null
  return { u, v }
}

const surClic = (e: MouseEvent) => {
  if (!props.visable || props.verrouille) return
  const c = coordonnees(e.clientX, e.clientY)
  if (c) emit('viser', c.u, c.v)
}

const surTouche = (e: KeyboardEvent) => {
  // Flèches, début et fin : parcourir la scène. Le défilement natif aux
  // flèches n'est pas garanti sur un conteneur qui a le focus.
  const d = defileur.value
  if (d && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) {
    e.preventDefault()
    const pas = d.clientWidth * 0.25
    const cible = e.key === 'Home' ? 0 : e.key === 'End' ? d.scrollWidth : d.scrollLeft + (e.key === 'ArrowRight' ? pas : -pas)
    d.scrollTo({ left: cible, behavior: reduit.value ? 'auto' : 'smooth' })
    return
  }
  if (e.key !== 'Enter' || !props.visable || props.verrouille || !defileur.value) return
  e.preventDefault()
  const r = defileur.value.getBoundingClientRect()
  const c = coordonnees(r.left + r.width / 2, r.top + r.height / 2)
  if (c) emit('viser', c.u, c.v)
}

/** Hauteur d'une silhouette : un tiers de la scène à l'échelle 1. */
const stylePersonnage = (p: PersonnageAPI) => ({
  left: `${p.u * 100}%`,
  top: `${p.v * 100}%`,
  height: `${32 * p.echelle}%`,
  transform: `translate(-50%, -100%)${p.miroir ? ' scaleX(-1)' : ''}`,
})

const detailsReveles = computed<DetailServiAPI[]>(() => (props.scene.details ?? []).filter(d => d.position))
</script>

<template>
  <div class="relative h-full w-full overflow-hidden rounded-lg border border-af-bordure bg-af-encre">
    <div
      ref="defileur"
      class="h-full w-full overflow-x-auto overflow-y-hidden overscroll-x-contain focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat"
      tabindex="0"
      role="group"
      :aria-label="`${scene.titre}. ${scene.texte_alternatif}`"
      :aria-roledescription="visable ? 'scène à explorer : flèches pour parcourir, Entrée pour viser le centre' : 'scène à parcourir avec les flèches'"
      @scroll.passive="surDefilement"
      @keydown="surTouche"
    >
      <div
        ref="plan"
        class="relative h-full"
        :class="visable && !verrouille ? 'cursor-crosshair' : ''"
        :style="{ aspectRatio: `${scene.largeur} / ${scene.hauteur}` }"
        @click="surClic"
      >
        <img
          v-if="scene.couches.fond"
          :src="urlConte(scene.couches.fond) ?? ''"
          alt=""
          class="pointer-events-none absolute inset-0 h-full w-full object-cover select-none"
          :style="styleFond"
          draggable="false"
        >
        <img
          v-if="scene.couches.milieu"
          :src="urlConte(scene.couches.milieu) ?? ''"
          alt=""
          class="pointer-events-none absolute inset-0 h-full w-full object-cover select-none"
          draggable="false"
        >

        <button
          v-for="p in scene.personnages"
          :key="p.id"
          type="button"
          class="absolute aspect-square rounded-sm transition-opacity duration-200 ease-out hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-surface"
          :style="stylePersonnage(p)"
          :aria-label="`${p.nom}, ${p.trait} : ouvrir sa fiche`"
          @click.stop="emit('personnage', p)"
        >
          <img
            v-if="p.silhouette_url"
            :src="urlConte(p.silhouette_url) ?? ''"
            alt=""
            class="h-full w-full object-contain object-bottom select-none"
            draggable="false"
          >
          <span v-else class="grid h-full w-full place-items-center rounded-full bg-af-encre text-af-surface">
            <font-awesome-icon icon="fa-solid fa-user" />
          </span>
        </button>

        <span
          v-for="d in detailsReveles"
          :key="d.id"
          class="pointer-events-none absolute flex -translate-x-1/2 -translate-y-1/2 items-center gap-1.5 rounded-full px-2.5 py-1 text-[12px] font-semibold shadow-md"
          :class="d.trouve ? 'bg-af-vert text-white' : 'bg-af-surface text-af-encre'"
          :style="{ left: `${d.position!.u * 100}%`, top: `${d.position!.v * 100}%` }"
        >
          <font-awesome-icon :icon="d.trouve ? 'fa-solid fa-check' : 'fa-solid fa-eye'" />
          {{ d.libelle }}
        </span>

        <img
          v-if="scene.couches.avant"
          :src="urlConte(scene.couches.avant) ?? ''"
          alt=""
          class="pointer-events-none absolute inset-y-0 left-0 h-full max-w-none object-cover object-left select-none"
          :class="reduit ? 'w-full' : ''"
          :style="styleAvant"
          draggable="false"
        >
      </div>
    </div>

    <p
      v-if="maxDecalage > 8 && decalage < 8"
      class="pointer-events-none absolute right-3 bottom-3 flex items-center gap-2 rounded-full bg-black/60 px-3 py-1.5 text-[12px] text-white"
      aria-hidden="true"
    >
      Faites glisser pour parcourir la scène
      <font-awesome-icon icon="fa-solid fa-arrow-right" />
    </p>
  </div>
</template>
