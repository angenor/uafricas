<script setup lang="ts">
/**
 * Lecteur média unique des pages Radio et Télé.
 *
 * Route la lecture selon la SOURCE du média, ce qui n'était fait nulle part :
 *   • lien YouTube reconnu → `<iframe>` d'intégration ;
 *   • fichier servi par la plateforme → `<video>` ou `<audio>` natif ;
 *   • lien tiers non reconnu → aucun lecteur, mais un renvoi explicite vers la
 *     source. Une URL YouTube placée dans un `<video>` ne produit AUCUNE erreur
 *     visible : le cadre reste noir et muet. C'est le bug que masquait jusqu'ici
 *     le contenu provisoire codé en dur de la page Télé (FR-010, FR-056).
 */
import { youtubeEmbedUrl, estMediaJouable } from '~/utils/media'

const props = withDefaults(defineProps<{
  url: string | null | undefined
  type?: 'video' | 'audio'
  /** Démarre dès le montage. Le son est alors coupé : sans quoi les
   *  navigateurs refusent purement et simplement la lecture automatique. */
  lectureAuto?: boolean
  sonCoupe?: boolean
  boucle?: boolean
  /** Affiche les contrôles natifs. Les vues qui pilotent le lecteur
   *  elles-mêmes (vedette plein écran, barre persistante) les masquent. */
  controles?: boolean
  poster?: string | null
  volume?: number
  titre?: string | null
  /** `source_media` renvoyé par le backend. Il raisonne sur la donnée brute,
   *  avant absolutisation de l'URL, et fait donc autorité sur l'inspection
   *  du lien côté client. */
  sourceMedia?: string | null
  /** Mode « fond » : la vidéo couvre tout son cadre, comme un `object-cover`,
   *  sans aucune interface du service d'origine. Réservé aux vues qui pilotent
   *  elles-mêmes la lecture (vedette plein écran). */
  couverture?: boolean
}>(), {
  type: 'video',
  lectureAuto: false,
  sonCoupe: false,
  boucle: false,
  controles: true,
  poster: null,
  volume: 0.8,
  titre: null,
  sourceMedia: null,
  couverture: false,
})

const emit = defineEmits<{
  lecture: [positionMs: number]
  fin: []
  erreur: [message: string]
}>()

const { t } = useI18n()

const element = ref<HTMLMediaElement | null>(null)

const urlEmbed = computed(() => youtubeEmbedUrl(props.url))
const estYoutube = computed(() => urlEmbed.value !== null)
const estJouable = computed(() => estMediaJouable(props.url, props.sourceMedia))

/**
 * Paramètres d'intégration YouTube. `mute=1` est indispensable dès que la
 * lecture automatique est demandée : c'est la condition posée par les
 * navigateurs pour l'autoriser.
 */
const srcIframe = computed(() => {
  if (!urlEmbed.value) return ''
  const params = new URLSearchParams({
    autoplay: props.lectureAuto ? '1' : '0',
    mute: props.lectureAuto || props.sonCoupe ? '1' : '0',
    loop: props.boucle ? '1' : '0',
    controls: props.controles ? '1' : '0',
    rel: '0',
    modestbranding: '1',
    playsinline: '1',
    // Autorise le pilotage par `postMessage` (lecture, pause, son) : sans lui,
    // nos propres commandes resteraient sans effet sur l'iframe.
    enablejsapi: '1',
    iv_load_policy: '3',
    cc_load_policy: '0',
    disablekb: props.controles ? '0' : '1',
  })
  // Le bouclage YouTube exige que la playlist reprenne l'identifiant de la vidéo.
  if (props.boucle) {
    const id = urlEmbed.value.split('/').pop()
    if (id) params.set('playlist', id)
  }
  return `${urlEmbed.value}?${params.toString()}`
})

// ── Pilotage du lecteur natif ────────────────────────────────────────
// Exposé au parent : la vedette plein écran et la barre de lecture persistante
// commandent le lecteur sans le posséder.

const iframe = ref<HTMLIFrameElement | null>(null)

/** Commande l'iframe YouTube par son API `postMessage` (`enablejsapi=1`). */
const commanderIframe = (func: 'playVideo' | 'pauseVideo' | 'mute' | 'unMute') => {
  iframe.value?.contentWindow?.postMessage(
    JSON.stringify({ event: 'command', func, args: [] }),
    '*',
  )
}

/** L'iframe a chargé : le poster peut s'effacer derrière la vidéo. */
const iframePrete = ref(false)
const surIframeChargee = () => {
  // `load` précède la première image de près d'une seconde, et YouTube pose
  // ensuite titre et commandes quelques secondes par-dessus la vidéo : le
  // poster tient l'écran jusqu'à ce que cette interface se soit effacée.
  setTimeout(() => { iframePrete.value = true }, props.couverture ? 3200 : 900)
}

const lire = async () => {
  if (estYoutube.value) return commanderIframe('playVideo')
  if (!element.value) return
  try {
    await element.value.play()
  } catch {
    // Lecture automatique refusée par le navigateur, cas normal, pas une
    // erreur à remonter à l'utilisateur.
  }
}

const pause = () => {
  if (estYoutube.value) return commanderIframe('pauseVideo')
  element.value?.pause()
}

const seek = (positionMs: number) => {
  if (element.value) element.value.currentTime = positionMs / 1000
}

defineExpose({ lire, pause, seek, element })

watch(() => props.volume, (v) => {
  if (element.value) element.value.volume = Math.max(0, Math.min(1, v))
})

watch(() => props.sonCoupe, (coupe) => {
  if (estYoutube.value) return commanderIframe(coupe ? 'mute' : 'unMute')
  if (element.value) element.value.muted = coupe
})

watch(() => props.url, () => { iframePrete.value = false })

watch(() => props.url, () => {
  // Changer de source relance la lecture si elle était demandée.
  if (props.lectureAuto) nextTick(lire)
})

onMounted(() => {
  if (!element.value) return
  element.value.volume = Math.max(0, Math.min(1, props.volume))
  element.value.muted = props.sonCoupe || props.lectureAuto
  if (props.lectureAuto) lire()
})

const surTempsEcoule = () => {
  if (element.value) emit('lecture', element.value.currentTime * 1000)
}
</script>

<template>
  <!-- Mode fond : l'iframe 16:9 est agrandie jusqu'à couvrir le cadre, quelle
       qu'en soit la proportion (l'équivalent d'un `object-cover`, qu'une iframe
       ne connaît pas). `cqw`/`cqh` se rapportent au cadre, d'où le
       `container-type: size`. L'agrandissement de 18 % rogne les bords, où
       YouTube pose son titre, son logo et ses sous-titres automatiques. Les clics ne l'atteignent pas : l'interface de
       YouTube resterait sinon accessible par-dessus nos commandes. -->
  <div
    v-if="estYoutube && couverture"
    class="relative w-full h-full overflow-hidden bg-black"
    style="container-type: size"
  >
    <iframe
      ref="iframe"
      :src="srcIframe"
      :title="titre ?? t('media.lecteur.lecteur_video')"
      class="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 scale-[1.18] border-0 pointer-events-none"
      style="width: max(100cqw, 177.78cqh); height: max(100cqh, 56.25cqw)"
      allow="autoplay; encrypted-media; picture-in-picture"
      tabindex="-1"
      @load="surIframeChargee"
    />
    <!-- Le poster tient l'écran pendant le chargement, puis s'efface. -->
    <img
      v-if="poster"
      :src="poster"
      alt=""
      class="absolute inset-0 w-full h-full object-cover transition-opacity duration-1000 pointer-events-none"
      :class="iframePrete ? 'opacity-0' : 'opacity-100'"
    >
  </div>

  <!-- Média tiers reconnu : lecteur du service d'origine -->
  <iframe
    v-else-if="estYoutube"
    ref="iframe"
    :src="srcIframe"
    :title="titre ?? t('media.lecteur.lecteur_video')"
    class="w-full h-full border-0"
    allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
    allowfullscreen
    :loading="lectureAuto ? 'eager' : 'lazy'"
  />

  <!-- Fichier hébergé par la plateforme : lecteur natif -->
  <video
    v-else-if="estJouable && type === 'video'"
    ref="element"
    :src="url ?? undefined"
    :poster="poster ?? undefined"
    :controls="controles"
    :loop="boucle"
    :muted="sonCoupe || lectureAuto"
    playsinline
    preload="metadata"
    class="w-full h-full object-cover"
    @timeupdate="surTempsEcoule"
    @ended="emit('fin')"
    @error="emit('erreur', t('media.lecteur.erreur_video'))"
  />

  <audio
    v-else-if="estJouable"
    ref="element"
    :src="url ?? undefined"
    :controls="controles"
    :loop="boucle"
    :muted="sonCoupe"
    preload="metadata"
    class="w-full"
    @timeupdate="surTempsEcoule"
    @ended="emit('fin')"
    @error="emit('erreur', t('media.lecteur.erreur_contenu'))"
  />

  <!-- Repli : source non lisible ici. Mieux vaut le dire que d'afficher un
       cadre noir dont le visiteur ne saurait pas quoi penser. -->
  <div
    v-else
    class="w-full h-full min-h-40 flex flex-col items-center justify-center gap-3 bg-neutral-900 text-white/80 px-6 text-center"
  >
    <font-awesome-icon :icon="['fas', 'circle-exclamation']" class="text-2xl text-af-orange" />
    <p class="text-sm">
      {{ url ? t('media.lecteur.service_illisible') : t('media.lecteur.aucun_media') }}
    </p>
    <a
      v-if="url"
      :href="url"
      target="_blank"
      rel="noopener noreferrer"
      class="text-sm font-semibold text-af-orange hover:text-af-orange underline underline-offset-4"
    >
      {{ t('media.lecteur.ouvrir_source') }}

    </a>
  </div>
</template>
