<template>
  <!--
    Panorama 360° d'un arrêt (Photo Sphere Viewer v5, research R1).

    La bibliothèque et three.js ne sont chargés qu'ici, par import dynamique,
    dans le navigateur : la liste des visites et les arrêts photo n'en paient
    jamais le poids (SC-002). Toucher la vue VISE ; glisser la fait tourner.
    Au clavier : les flèches orientent, Entrée vise le centre de la vue.
  -->
  <div class="relative h-full w-full overflow-hidden rounded-2xl bg-af-encre">
    <div
      ref="conteneur"
      class="h-full w-full"
      role="application"
      tabindex="0"
      :aria-label="`${texteAlternatif}. Panorama à 360 degrés : les flèches orientent la vue, Entrée vise le centre.`"
      aria-roledescription="panorama"
      @keydown="surTouche"
    />

    <!-- Viseur central : la cible d'une visée au clavier. -->
    <span
      v-if="pret"
      class="pointer-events-none absolute top-1/2 left-1/2 size-9 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-dashed border-white/80 shadow-[0_0_0_2px_rgba(0,0,0,.35)]"
      aria-hidden="true"
    />

    <p v-if="!pret && !echec" class="absolute inset-0 grid place-items-center text-[14px] text-white/80">
      <span><font-awesome-icon icon="fa-solid fa-spinner" class="mr-2 animate-spin" />Chargement du panorama…</span>
    </p>

    <button
      v-if="pret && gyroscopeDispo"
      type="button"
      class="absolute top-3 left-3 flex items-center gap-2 rounded-full bg-black/55 px-3 py-2 text-[13px] font-bold text-white backdrop-blur hover:bg-black/70"
      :aria-pressed="gyroscopeActif"
      @click="basculerGyroscope"
    >
      <font-awesome-icon icon="fa-solid fa-mobile-screen" />
      {{ gyroscopeActif ? 'Arrêter le mouvement' : 'Activer le mouvement' }}
    </button>
  </div>
</template>

<script setup lang="ts">
import type { PointServiAPI } from '~/composables/useVisites'

const props = defineProps<{
  source: string
  texteAlternatif: string
  points: PointServiAPI[]
  vueU?: number | null
  vueV?: number | null
  verrouille?: boolean
}>()

const emit = defineEmits<{ viser: [u: number, v: number], charge: [], erreur: [] }>()

const conteneur = ref<HTMLElement | null>(null)
const pret = ref(false)
const echec = ref(false)
const gyroscopeDispo = ref(false)
const gyroscopeActif = ref(false)

// Objets de la bibliothèque : non réactifs (three.js n'aime pas les proxys).
let visionneuse: any = null
let marqueurs: any = null
let gyroscope: any = null

/** (u, v) de l'image équirectangulaire ↔ (cap, inclinaison) en radians. */
const versCap = (u: number) => (u - 0.5) * 2 * Math.PI
const versInclinaison = (v: number) => (0.5 - v) * Math.PI
const versU = (cap: number) => {
  const u = cap / (2 * Math.PI) + 0.5
  return ((u % 1) + 1) % 1
}
const versV = (inclinaison: number) => Math.max(0, Math.min(1, 0.5 - inclinaison / Math.PI))

const viser = (cap: number, inclinaison: number) => {
  if (props.verrouille) return
  emit('viser', versU(cap), versV(inclinaison))
}

const dessinerMarqueurs = () => {
  if (!marqueurs) return
  marqueurs.setMarkers(
    props.points
      .filter(p => p.statut !== 'a_trouver' && p.u != null && p.v != null)
      .map(p => ({
        id: p.id,
        position: { yaw: versCap(p.u!), pitch: versInclinaison(p.v!) },
        html: `<span style="display:grid;place-items:center;width:32px;height:32px;border-radius:9999px;border:3px solid #fff;background:${p.statut === 'passe' ? '#8B8BA7' : '#1C8C1C'};color:#fff;font:700 14px sans-serif;box-shadow:0 4px 12px rgba(0,0,0,.4)">${p.statut === 'passe' ? '•' : '✓'}</span>`,
        size: { width: 32, height: 32 },
        anchor: 'center center',
        tooltip: p.libelle ? { content: p.libelle, position: 'top center' } : undefined,
        listContent: p.libelle,
      })),
  )
}

const monter = async () => {
  if (!conteneur.value) return
  try {
    const [{ Viewer }, { MarkersPlugin }, { GyroscopePlugin }] = await Promise.all([
      import('@photo-sphere-viewer/core'),
      import('@photo-sphere-viewer/markers-plugin'),
      import('@photo-sphere-viewer/gyroscope-plugin'),
      import('@photo-sphere-viewer/core/index.css'),
      import('@photo-sphere-viewer/markers-plugin/index.css'),
    ])
    visionneuse = new Viewer({
      container: conteneur.value,
      panorama: props.source,
      defaultYaw: versCap(props.vueU ?? 0.5),
      defaultPitch: versInclinaison(props.vueV ?? 0.5),
      navbar: ['zoom', 'fullscreen'],
      keyboard: 'always',
      mousewheel: true,
      touchmoveTwoFingers: false,
      loadingTxt: '',
      lang: {
        zoom: 'Zoom', zoomOut: 'Réduire', zoomIn: 'Agrandir', fullscreen: 'Plein écran',
        twoFingers: 'Utilisez deux doigts', ctrlZoom: 'Ctrl + molette pour zoomer',
        loadError: 'Le panorama ne se charge pas',
      } as Record<string, string>,
      plugins: [[MarkersPlugin, {}], [GyroscopePlugin, { touchmove: true }]],
    })
    marqueurs = visionneuse.getPlugin(MarkersPlugin)
    gyroscope = visionneuse.getPlugin(GyroscopePlugin)

    visionneuse.addEventListener('ready', () => {
      pret.value = true
      dessinerMarqueurs()
      emit('charge')
      gyroscope?.isSupported().then((ok: boolean) => { gyroscopeDispo.value = ok }).catch(() => {})
    }, { once: true })
    visionneuse.addEventListener('panorama-error', () => {
      echec.value = true
      emit('erreur')
    })
    visionneuse.addEventListener('click', (e: { data: { yaw: number, pitch: number, rightclick: boolean } }) => {
      if (!e.data.rightclick) viser(e.data.yaw, e.data.pitch)
    })
  }
  catch {
    // WebGL indisponible, bibliothèque introuvable : l'arrêt bascule sur la
    // photo à plat de la même image (cas limite de la spec).
    echec.value = true
    emit('erreur')
  }
}

const surTouche = (e: KeyboardEvent) => {
  if (!visionneuse || (e.key !== 'Enter' && e.key !== ' ')) return
  e.preventDefault()
  e.stopPropagation()
  const { yaw, pitch } = visionneuse.getPosition()
  viser(yaw, pitch)
}

/** iOS demande la permission au geste : on ne démarre qu'au clic (FR-019). */
const basculerGyroscope = async () => {
  if (!gyroscope) return
  try {
    if (gyroscopeActif.value) {
      gyroscope.stop()
      gyroscopeActif.value = false
    }
    else {
      await gyroscope.start()
      gyroscopeActif.value = true
    }
  }
  catch {
    gyroscopeActif.value = false
  }
}

onMounted(monter)
onBeforeUnmount(() => {
  visionneuse?.destroy()
  visionneuse = null
  marqueurs = null
  gyroscope = null
})

watch(() => props.points, dessinerMarqueurs, { deep: true })
watch(() => props.source, (source) => {
  if (!visionneuse) return
  pret.value = false
  visionneuse.setPanorama(source, {
    position: { yaw: versCap(props.vueU ?? 0.5), pitch: versInclinaison(props.vueV ?? 0.5) },
    transition: false,
  }).then(() => {
    pret.value = true
    dessinerMarqueurs()
  }).catch(() => {
    echec.value = true
    emit('erreur')
  })
})
</script>
