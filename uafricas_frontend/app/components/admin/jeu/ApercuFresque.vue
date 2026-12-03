<script setup lang="ts">
/**
 * Aperçu de l'état courant d'une Fresque d'Afrique (feature 019) et outil
 * « Effacer une zone » : l'administrateur trace un rectangle sur l'aperçu,
 * confirme, et les cases redeviennent vides chez tous (journalisé, audité).
 *
 * L'image vient de la route publique (`GET /api/jeu/fresques/{id}`) : une
 * lettre par case, `0`–`f` index de `PALETTE_FRESQUE`, `.` vide.
 */
import { PALETTE_FRESQUE } from '~/composables/useJeuEvenements'
import { messageErreurDirect } from '~/composables/useAdminDirect'
import {
  LIBELLES_PHASE_FRESQUE,
  dessinerGrille,
  type FresquePubliqueAPI,
} from '~/composables/useAdminJeuEvenements'

const props = defineProps<{ fresqueId: string }>()
const emit = defineEmits<{ efface: [cases: number] }>()

const api = useAdminJeuEvenements()

const donnees = ref<FresquePubliqueAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const enCours = ref(false)
const message = ref('')

const canvas = ref<HTMLCanvasElement | null>(null)
/** Pixels d'écran par case : l'aperçu tient dans ~560 px. */
const taille = computed(() => {
  const f = donnees.value?.fresque
  return f ? Math.max(2, Math.floor(560 / Math.max(f.largeur, f.hauteur))) : 4
})

const COULEUR_DEDANS_VIDE = '#f4efe9'
const COULEUR_DEHORS = '#d6d3d1'

const dessiner = () => {
  const d = donnees.value
  if (!d || !canvas.value) return
  const { largeur, hauteur } = d.fresque
  dessinerGrille(canvas.value, largeur, hauteur, taille.value, (i) => {
    const c = d.image[i]
    if (c && c !== '.') return PALETTE_FRESQUE[Number.parseInt(c, 16)] ?? null
    return d.masque[i] === '1' ? COULEUR_DEDANS_VIDE : COULEUR_DEHORS
  })
}

const charger = async () => {
  erreur.value = ''
  try {
    donnees.value = await api.imageFresque(props.fresqueId) ?? null
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Impossible de charger l\'image de la fresque.')
  }
  finally {
    chargement.value = false
  }
  // Le canvas n'existe qu'une fois le chargement terminé.
  await nextTick()
  dessiner()
}
onMounted(charger)

const pixelsPoses = computed(() => (donnees.value ? [...donnees.value.image].filter(c => c !== '.').length : 0))

// ── Tracé du rectangle (en cases) ───────────────────────
const depart = ref<{ x: number, y: number } | null>(null)
const zone = ref<{ x: number, y: number, largeur: number, hauteur: number } | null>(null)
const traceEnCours = ref(false)

const caseSous = (ev: PointerEvent) => {
  const c = canvas.value
  const f = donnees.value?.fresque
  if (!c || !f) return { x: 0, y: 0 }
  const r = c.getBoundingClientRect()
  const x = Math.floor((ev.clientX - r.left) / r.width * f.largeur)
  const y = Math.floor((ev.clientY - r.top) / r.height * f.hauteur)
  return { x: Math.min(f.largeur - 1, Math.max(0, x)), y: Math.min(f.hauteur - 1, Math.max(0, y)) }
}

const majZone = (a: { x: number, y: number }, b: { x: number, y: number }) => {
  zone.value = {
    x: Math.min(a.x, b.x),
    y: Math.min(a.y, b.y),
    largeur: Math.abs(a.x - b.x) + 1,
    hauteur: Math.abs(a.y - b.y) + 1,
  }
}

const commencer = (ev: PointerEvent) => {
  if (enCours.value) return
  ;(ev.target as HTMLElement).setPointerCapture?.(ev.pointerId)
  depart.value = caseSous(ev)
  majZone(depart.value, depart.value)
  traceEnCours.value = true
}
const deplacer = (ev: PointerEvent) => {
  if (traceEnCours.value && depart.value) majZone(depart.value, caseSous(ev))
}
const finir = () => { traceEnCours.value = false }

/** Rectangle superposé, en pourcentage de l'aperçu (suit le redimensionnement). */
const styleZone = computed(() => {
  const z = zone.value
  const f = donnees.value?.fresque
  if (!z || !f) return {}
  return {
    left: `${z.x / f.largeur * 100}%`,
    top: `${z.y / f.hauteur * 100}%`,
    width: `${z.largeur / f.largeur * 100}%`,
    height: `${z.hauteur / f.hauteur * 100}%`,
  }
})

/** Pixels colorés dans la zone tracée (ce que l'effacement retirera). */
const pixelsDansZone = computed(() => {
  const z = zone.value
  const d = donnees.value
  if (!z || !d) return 0
  let n = 0
  for (let y = z.y; y < z.y + z.hauteur; y++) {
    for (let x = z.x; x < z.x + z.largeur; x++) {
      if (d.image[y * d.fresque.largeur + x] !== '.') n++
    }
  }
  return n
})

const effacer = async () => {
  const z = zone.value
  if (!z) return
  if (!confirm(`Effacer la zone de ${z.largeur} × ${z.hauteur} cases à partir de (${z.x}, ${z.y}) ? Ses pixels redeviendront vides chez tous ; l'effacement est journalisé.`)) return
  enCours.value = true
  erreur.value = ''
  try {
    const r = await api.effacerZone(props.fresqueId, z)
    const n = r?.cases_effacees ?? 0
    message.value = n ? `${n} case${n > 1 ? 's' : ''} effacée${n > 1 ? 's' : ''}.` : 'Aucun pixel dans cette zone.'
    zone.value = null
    emit('efface', n)
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'La zone n\'a pas pu être effacée.')
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <section class="card bg-base-100 shadow-sm">
    <div class="card-body gap-3">
      <div class="flex flex-wrap items-center gap-2">
        <h2 class="card-title text-base">Fresque en cours</h2>
        <span v-if="donnees" class="badge badge-outline badge-sm">{{ LIBELLES_PHASE_FRESQUE[donnees.phase] }}</span>
        <span v-if="donnees" class="text-xs text-base-content/60">
          {{ pixelsPoses.toLocaleString('fr-FR') }} pixel{{ pixelsPoses > 1 ? 's' : '' }} visibles · {{ donnees.participants }} participant{{ donnees.participants > 1 ? 's' : '' }}
        </span>
        <button type="button" class="btn btn-ghost btn-xs ml-auto" :disabled="chargement || enCours" @click="charger">
          <font-awesome-icon icon="arrows-rotate" class="mr-1" /> Actualiser
        </button>
      </div>

      <div v-if="message" class="alert alert-success text-sm">{{ message }}</div>
      <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
      <div v-if="chargement" class="skeleton h-80 w-full" />

      <template v-else-if="donnees">
        <p class="text-xs text-base-content/60">
          Effacer une zone : tracez un rectangle sur l'aperçu (cliquer-glisser), vérifiez-le, puis confirmez.
        </p>
        <div class="flex flex-wrap items-start gap-4">
          <div class="relative inline-block max-w-full touch-none select-none">
            <canvas
              ref="canvas"
              class="block max-w-full cursor-crosshair rounded border border-base-300 [image-rendering:pixelated]"
              role="img"
              aria-label="État courant de la fresque"
              @pointerdown="commencer"
              @pointermove="deplacer"
              @pointerup="finir"
              @pointercancel="finir"
            />
            <div
              v-if="zone"
              class="pointer-events-none absolute border-2 border-dashed border-error bg-error/20"
              :style="styleZone"
            />
          </div>
          <div v-if="zone" class="flex min-w-48 flex-col gap-2 text-sm">
            <p>
              Zone : <strong class="tabular-nums">{{ zone.largeur }} × {{ zone.hauteur }}</strong> cases
              depuis ({{ zone.x }}, {{ zone.y }})
            </p>
            <p class="text-base-content/70">{{ pixelsDansZone }} pixel{{ pixelsDansZone > 1 ? 's' : '' }} à effacer.</p>
            <div class="flex gap-2">
              <button type="button" class="btn btn-error btn-sm" :disabled="enCours || traceEnCours" @click="effacer">Effacer la zone</button>
              <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="zone = null">Annuler</button>
            </div>
          </div>
        </div>
      </template>
    </div>
  </section>
</template>
