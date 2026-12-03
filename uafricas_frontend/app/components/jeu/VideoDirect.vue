<template>
  <!-- Les deux créateurs d'un match vidéo (feature 018, US3), côte à côte.
       Le score ne dépend jamais de la vidéo : si elle ne charge pas, la barre
       de score reste là. Un créateur publie sa caméra ; les autres regardent. -->
  <section class="flex flex-col gap-2">
    <div class="grid grid-cols-2 gap-2">
      <div
        v-for="(tuile, i) in tuiles"
        :key="i"
        class="relative aspect-[3/4] overflow-hidden rounded-[10px] bg-af-encre sm:aspect-video"
      >
        <video
          v-if="tuile.piste"
          :ref="el => attacher(el as HTMLVideoElement | null, tuile.piste)"
          autoplay
          playsinline
          :muted="tuile.locale"
          class="size-full object-cover"
        />
        <div v-else class="grid size-full place-items-center px-3 text-center text-[13px]/[1.4] text-white/70">
          {{ connexion === 'connecte' ? 'En attente du créateur…' : messageConnexion }}
        </div>
        <span class="absolute bottom-2 left-2 rounded bg-black/60 px-2 py-0.5 text-[12px]/[1.4] font-semibold text-white">
          {{ tuile.nom || (i === 0 ? createurA : createurB) || 'Créateur' }}
        </span>
      </div>
    </div>
    <p v-if="peutPublier" class="text-center text-[12px]/[1.4] text-af-atone">
      Vous êtes en direct : votre caméra et votre micro sont diffusés.
    </p>
  </section>
</template>

<script setup lang="ts">
import { Room, RoomEvent, Track, type Participant } from 'livekit-client'
import { messageErreurDirect } from '~/composables/useDirect'

const props = defineProps<{
  matchId: string
  createurA: string | null
  createurB: string | null
}>()

const { jeton } = useDirect()

interface Tuile { nom: string, piste: MediaStreamTrack | null, locale: boolean }

const room = shallowRef<Room | null>(null)
const tuiles = ref<Tuile[]>([{ nom: '', piste: null, locale: false }, { nom: '', piste: null, locale: false }])
const connexion = ref<'attente' | 'connecte' | 'erreur'>('attente')
const messageConnexion = ref('Connexion à la vidéo…')
const peutPublier = ref(false)

const attacher = (el: HTMLVideoElement | null, piste: MediaStreamTrack | null) => {
  if (!el || !piste) return
  const flux = el.srcObject as MediaStream | null
  if (flux?.getVideoTracks()[0] === piste) return
  el.srcObject = new MediaStream([piste])
}

/** Recompose les deux tuiles : au plus deux participants qui publient une caméra. */
const recomposer = () => {
  const r = room.value
  if (!r) return
  const diffuseurs: Tuile[] = []
  const cameraDe = (p: Participant) => p.getTrackPublication(Track.Source.Camera)?.track?.mediaStreamTrack ?? null
  if (peutPublier.value) {
    diffuseurs.push({ nom: r.localParticipant.name || 'Vous', piste: cameraDe(r.localParticipant), locale: true })
  }
  for (const p of r.remoteParticipants.values()) {
    if (p.permissions?.canPublish || cameraDe(p)) diffuseurs.push({ nom: p.name || '', piste: cameraDe(p), locale: false })
  }
  diffuseurs.sort((x, y) => x.nom.localeCompare(y.nom))
  tuiles.value = [0, 1].map(i => diffuseurs[i] ?? { nom: '', piste: null, locale: false })
}

const connecter = async () => {
  try {
    const j = await jeton(props.matchId)
    if (!j) return
    peutPublier.value = j.peut_publier
    const r = new Room({ adaptiveStream: true, dynacast: true })
    for (const ev of [RoomEvent.ParticipantConnected, RoomEvent.ParticipantDisconnected, RoomEvent.TrackSubscribed,
      RoomEvent.TrackUnsubscribed, RoomEvent.LocalTrackPublished, RoomEvent.LocalTrackUnpublished, RoomEvent.TrackMuted,
      RoomEvent.TrackUnmuted, RoomEvent.ParticipantPermissionsChanged]) {
      r.on(ev, recomposer)
    }
    r.on(RoomEvent.Disconnected, () => {
      connexion.value = 'erreur'
      messageConnexion.value = 'Vidéo interrompue.'
    })
    await r.connect(j.url, j.jeton)
    room.value = r
    if (j.peut_publier) {
      await r.localParticipant.setCameraEnabled(true)
      await r.localParticipant.setMicrophoneEnabled(true)
    }
    connexion.value = 'connecte'
    recomposer()
  }
  catch (e) {
    connexion.value = 'erreur'
    messageConnexion.value = (e as { data?: unknown })?.data ? messageErreurDirect(e) : 'La vidéo ne se charge pas : le score continue.'
  }
}

onMounted(connecter)
onBeforeUnmount(() => { room.value?.disconnect() })
</script>
