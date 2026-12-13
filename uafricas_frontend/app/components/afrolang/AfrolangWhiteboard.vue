<template>
  <div class="relative flex flex-col h-full bg-af-surface rounded-lg overflow-hidden">
    <div class="flex items-center gap-2 p-2 bg-af-fond border-b border-af-bordure">
      <font-awesome-icon :icon="['fas', 'chalkboard-user']" class="w-4 h-4 text-custom-chocolat" />
      <span class="font-semibold text-sm text-af-encre">{{ $t('afrolang.seance.controles.tableau_blanc') }}</span>
      <div class="flex-1" />
      <button
        type="button"
        class="inline-flex items-center gap-1 px-2 py-1 rounded text-xs text-af-corps hover:bg-af-bordure focus:outline-none focus:ring-2 focus:ring-af-bordure transition"
        :title="$t('afrolang.seance.tableau.recadrer_titre')"
        @click="recadrer"
      >
        <font-awesome-icon :icon="['fas', 'expand']" class="w-3 h-3" />
        {{ $t('afrolang.seance.tableau.recadrer') }}
      </button>
      <button
        v-if="estModerateur"
        type="button"
        class="inline-flex items-center gap-1 px-2 py-1 rounded text-xs text-af-faux hover:bg-af-faux/10 focus:outline-none focus:ring-2 focus:ring-af-faux/30 transition"
        @click="effacerTout"
      >
        <font-awesome-icon :icon="['fas', 'trash']" class="w-3 h-3" />
        {{ $t('afrolang.seance.tableau.effacer_tout') }}
      </button>
      <button
        type="button"
        class="inline-flex items-center justify-center w-6 h-6 rounded text-af-corps hover:bg-af-bordure focus:outline-none focus:ring-2 focus:ring-af-bordure transition"
        :aria-label="$t('afrolang.seance.tableau.fermer')"
        @click="$emit('fermer')"
      >
        <font-awesome-icon :icon="['fas', 'xmark']" class="w-3 h-3" />
      </button>
    </div>

    <div ref="whiteboardContainer" class="relative flex-1 w-full">
      <iframe
        ref="whiteboardFrame"
        src="/whiteboard/index.html"
        class="w-full h-full border-0"
        :class="{ 'pointer-events-none opacity-60': !ecritureAutorisee }"
        allow="clipboard-read; clipboard-write"
      />
      <div
        v-if="!ecritureAutorisee"
        class="absolute top-3 left-1/2 -translate-x-1/2 z-10 pointer-events-none px-3 py-1 rounded-full bg-af-encre/80 text-white text-xs font-medium flex items-center gap-2 shadow"
        role="status"
        aria-live="polite"
      >
        <font-awesome-icon :icon="['fas', 'eye']" class="w-3 h-3" />
        {{ $t('afrolang.seance.tableau.lecture_seule') }}
      </div>
    </div>

    <Transition
      enter-active-class="transition ease-out duration-200"
      enter-from-class="opacity-0 translate-y-2"
      enter-to-class="opacity-100 translate-y-0"
      leave-active-class="transition ease-in duration-150"
      leave-from-class="opacity-100"
      leave-to-class="opacity-0"
    >
      <div
        v-if="toastMessage"
        class="absolute bottom-4 left-1/2 -translate-x-1/2 z-50 bg-af-faux text-white text-sm px-4 py-2 rounded-lg shadow-md max-w-md text-center"
        role="status"
        aria-live="polite"
      >
        {{ toastMessage }}
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import type { Room } from 'livekit-client'

const props = withDefaults(defineProps<{
  sessionId: string
  estModerateur: boolean
  room: Room | null
  ecritureAutorisee?: boolean
}>(), {
  ecritureAutorisee: true,
})

defineEmits<{
  fermer: []
}>()

const { obtenirTableauBlanc, sauvegarderTableauBlanc, effacerTableauBlanc } = useAfrolang()
const { t } = useI18n()

const whiteboardFrame = ref<HTMLIFrameElement | null>(null)
const whiteboardContainer = ref<HTMLElement | null>(null)
const toastMessage = ref<string>('')
let snapshotInterval: ReturnType<typeof setInterval> | null = null
let toastTimer: ReturnType<typeof setTimeout> | null = null
let resizeObserver: ResizeObserver | null = null
let recadrerTimer: ReturnType<typeof setTimeout> | null = null

const encoder = new TextEncoder()
const decoder = new TextDecoder()

interface MessagePayloadOperation {
  elements: unknown[]
  appState?: Record<string, unknown>
}

interface WireMessage {
  type: 'whiteboard'
  payload: MessagePayloadOperation | { __clear: true }
}

function envoyerAIframe(message: Record<string, unknown>): void {
  const fenetre = whiteboardFrame.value?.contentWindow
  if (!fenetre) return
  fenetre.postMessage(message, '*')
}

function roomEstConnectee(): boolean {
  const r = props.room
  if (!r) return false
  const etat = (r as unknown as { state?: string }).state
  return etat === 'connected'
}

function publierSurRoom(payload: WireMessage['payload']): void {
  if (!roomEstConnectee()) return
  const wire: WireMessage = { type: 'whiteboard', payload }
  try {
    props.room?.localParticipant.publishData(
      encoder.encode(JSON.stringify(wire)),
      { reliable: false } as unknown as never,
    )
  }
  catch (e: unknown) {
    console.error('Erreur publishData whiteboard:', e)
  }
}

function afficherToast(message: string): void {
  toastMessage.value = message
  if (toastTimer) clearTimeout(toastTimer)
  toastTimer = setTimeout(() => { toastMessage.value = '' }, 4000)
}

async function handleIframeMessage(event: MessageEvent): Promise<void> {
  if (event.source !== whiteboardFrame.value?.contentWindow) return
  const data = event.data as { type?: string; payload?: unknown } | null
  if (!data || typeof data !== 'object' || typeof data.type !== 'string') return

  switch (data.type) {
    case 'excalidraw-ready': {
      await chargerSnapshotDepuisBackend()
      envoyerAIframe({ type: 'set-readonly', value: !props.ecritureAutorisee })
      break
    }

    case 'excalidraw-operation': {
      const payload = data.payload as MessagePayloadOperation | undefined
      if (!payload || !Array.isArray(payload.elements)) return
      publierSurRoom(payload)
      break
    }

    case 'excalidraw-snapshot': {
      const payload = data.payload as {
        elements: unknown[]
        appState?: Record<string, unknown>
        files?: Record<string, unknown>
      } | undefined
      if (!payload) return
      await sauvegarderTableauBlanc(props.sessionId, {
        type: 'excalidraw',
        version: 1,
        elements: payload.elements,
        appState: payload.appState ?? {},
        files: payload.files ?? {},
      })
      break
    }

    case 'excalidraw-image-rejected': {
      afficherToast(t('afrolang.seance.tableau.image_refusee'))
      break
    }

    default:
      break
  }
}

function handleDataReceived(data: Uint8Array): void {
  let message: WireMessage
  try {
    message = JSON.parse(decoder.decode(data)) as WireMessage
  }
  catch {
    return
  }
  if (!message || message.type !== 'whiteboard' || !message.payload) return

  const payload = message.payload as MessagePayloadOperation & { __clear?: boolean }
  if (payload.__clear === true) {
    envoyerAIframe({ type: 'clear' })
    return
  }
  if (!Array.isArray(payload.elements)) return
  envoyerAIframe({ type: 'apply-operation', payload })
}

async function chargerSnapshotDepuisBackend(): Promise<void> {
  const { donnees } = await obtenirTableauBlanc(props.sessionId)
  envoyerAIframe({ type: 'load-snapshot', snapshot: donnees })
}

async function effacerTout(): Promise<void> {
  envoyerAIframe({ type: 'clear' })
  publierSurRoom({ __clear: true })
  await effacerTableauBlanc(props.sessionId)
}

/** Recadre le tableau pour rendre tout le contenu visible (canvas partagé). */
function recadrer(): void {
  envoyerAIframe({ type: 'fit-content' })
}

/** Demande un recadrage différé (au redimensionnement du panneau). */
function recadrerDebounce(): void {
  if (recadrerTimer) clearTimeout(recadrerTimer)
  recadrerTimer = setTimeout(() => envoyerAIframe({ type: 'fit-content' }), 180)
}

function declencherSnapshotModerateur(): void {
  if (!props.estModerateur) return
  envoyerAIframe({ type: 'get-snapshot' })
}

function demarrerIntervalleSnapshot(): void {
  if (snapshotInterval !== null) return
  if (!props.estModerateur) return
  snapshotInterval = setInterval(() => {
    if (!roomEstConnectee()) return
    declencherSnapshotModerateur()
  }, 30_000)
}

function arreterIntervalleSnapshot(): void {
  if (snapshotInterval !== null) {
    clearInterval(snapshotInterval)
    snapshotInterval = null
  }
}

watch(
  () => (props.room as unknown as { state?: string } | null)?.state,
  async (nouveauEtat, ancienEtat) => {
    if (nouveauEtat === 'connected' && ancienEtat && ancienEtat !== 'connected') {
      await chargerSnapshotDepuisBackend()
    }
  },
)

// FR-018 : propager le mode lecture seule à Excalidraw (iframe) à chaque
// changement de la prop `ecritureAutorisee`.
// `immediate: true` couvre le cas où la prop passe à true via listerPermissions
// AVANT que le composant Whiteboard soit monté (l'iframe sera notifiée dès qu'elle
// répondra excalidraw-ready, mais le watch garantit aussi une notification en cas
// de changement ultérieur : y compris si l'iframe n'est pas encore prête, le
// message sera mis en file via postMessage et délivré dès qu'elle l'est).
watch(
  () => props.ecritureAutorisee,
  (value) => {
    envoyerAIframe({ type: 'set-readonly', value: !value })
  },
  { immediate: true },
)

function handleBeforeUnload(): void {
  if (props.estModerateur) {
    declencherSnapshotModerateur()
  }
}

onMounted(() => {
  window.addEventListener('message', handleIframeMessage)
  window.addEventListener('beforeunload', handleBeforeUnload)

  if (props.room) {
    props.room.on('dataReceived', handleDataReceived)
  }

  // Recadrer le contenu quand le panneau (donc l'iframe) change de largeur, 
  // garantit que chacun voit tout le contenu quelle que soit sa largeur.
  if (whiteboardContainer.value && typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => recadrerDebounce())
    resizeObserver.observe(whiteboardContainer.value)
  }

  demarrerIntervalleSnapshot()
})

onBeforeUnmount(() => {
  if (props.estModerateur) {
    declencherSnapshotModerateur()
  }
  window.removeEventListener('message', handleIframeMessage)
  window.removeEventListener('beforeunload', handleBeforeUnload)

  if (props.room) {
    props.room.off('dataReceived', handleDataReceived)
  }

  arreterIntervalleSnapshot()
  if (resizeObserver) {
    resizeObserver.disconnect()
    resizeObserver = null
  }
  if (recadrerTimer) {
    clearTimeout(recadrerTimer)
    recadrerTimer = null
  }
  if (toastTimer) {
    clearTimeout(toastTimer)
    toastTimer = null
  }
})
</script>
