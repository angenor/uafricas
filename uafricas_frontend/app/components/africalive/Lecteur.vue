<template>
  <div v-if="youtube" class="aspect-video w-full overflow-hidden rounded-lg bg-black">
    <MediaLecteurMedia :url="url" :titre="titre" />
  </div>
  <!-- Les téléphones filment souvent debout : l'image entière, jamais recadrée. -->
  <video
    v-else
    :src="url"
    :poster="poster ?? undefined"
    :aria-label="titre"
    controls
    playsinline
    preload="metadata"
    class="max-h-[75svh] w-full rounded-lg bg-black object-contain"
  />
</template>

<script setup lang="ts">
import { youtubeEmbedUrl } from '~/utils/media'

const props = defineProps<{ url: string, titre: string, poster?: string | null }>()
const youtube = computed(() => youtubeEmbedUrl(props.url) !== null)
</script>
