<template>
  <!-- Photo : affichée telle quelle. -->
  <img
    v-if="participation.media_type !== 'video'"
    :src="urlMedia(participation.media_url) ?? undefined"
    :alt="alt"
    :class="[classeCadre, recadrer ? 'object-cover' : 'object-contain']"
    loading="lazy"
  >

  <!-- Vidéo lancée : contrôles natifs, cadre entier (verticale ou horizontale), jamais recadrée. -->
  <video
    v-else-if="lancee"
    ref="lecteur"
    :src="urlMedia(participation.media_url) ?? undefined"
    :poster="urlMedia(participation.vignette_url) ?? undefined"
    controls
    playsinline
    preload="none"
    :class="[classeCadre, 'bg-black object-contain']"
    @play="emit('lecture')"
  />

  <!-- Vidéo au repos : son image d'aperçu ; rien n'est chargé avant le clic. -->
  <button
    v-else
    type="button"
    class="group relative block overflow-hidden bg-black focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
    :class="classeCadre"
    :aria-label="`Lire la vidéo${participation.legende ? ' : ' + participation.legende : ''}`"
    @click="lancer"
  >
    <img
      v-if="participation.vignette_url"
      :src="urlMedia(participation.vignette_url) ?? undefined"
      alt=""
      class="size-full"
      :class="recadrer ? 'object-cover' : 'object-contain'"
      loading="lazy"
    >
    <span class="absolute inset-0 grid place-items-center">
      <span class="grid size-12 place-items-center rounded-full bg-black/60 text-white transition group-hover:bg-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-play" class="ml-0.5 text-lg" />
      </span>
    </span>
    <span v-if="participation.duree_ms" class="absolute bottom-2 right-2 rounded bg-black/70 px-1.5 py-0.5 text-[12px] font-bold text-white">
      {{ dureeLisible(participation.duree_ms) }}
    </span>
  </button>
</template>

<script setup lang="ts">
import type { MediaParticipationAPI } from '~/composables/useConcours'

/**
 * Le média d'une participation de concours, photo ou vidéo (spec 015) :
 * galerie, podium, galerie permanente. Une vidéo n'affiche que son image
 * d'aperçu ; elle ne se charge (`preload="none"`) et ne se lit qu'au clic du
 * visiteur, jamais d'elle-même.
 */
withDefaults(defineProps<{
  participation: MediaParticipationAPI
  /** Classes de taille du cadre (largeur, rapport). */
  classeCadre?: string
  alt?: string
  /** Vignette remplie (galerie) plutôt que cadre entier. */
  recadrer?: boolean
}>(), {
  classeCadre: 'aspect-square w-full',
  alt: '',
  recadrer: true,
})

/** `lecture` : la vidéo vient d'être lancée (clic ou reprise) — sert à la lecture exclusive d'un match. */
const emit = defineEmits<{ lecture: [] }>()

const lancee = ref(false)
const lecteur = ref<HTMLVideoElement | null>(null)

/** Le clic du visiteur est le geste qui autorise la lecture avec le son. */
const lancer = async () => {
  lancee.value = true
  emit('lecture')
  await nextTick()
  lecteur.value?.play().catch(() => {})
}

/** Met la vidéo en pause (lecture exclusive : une autre vient d'être lancée). */
const pause = () => lecteur.value?.pause()
defineExpose({ pause })

const dureeLisible = (ms: number) => {
  const s = Math.round(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}
</script>
