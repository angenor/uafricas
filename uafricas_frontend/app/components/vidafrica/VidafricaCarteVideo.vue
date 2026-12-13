<script setup lang="ts">
import type { VideoAfrica } from '~/composables/useVidafrica'
import { LANGUES_LABELS, formaterDuree } from '~/mocks/vidafrica'

const props = defineProps<{
  video: VideoAfrica
}>()

const { t, te } = useI18n()
/** Libellé traduit d'une langue de sous-titre, repli sur la table du mock puis le code. */
const libelleLangue = (code: string): string =>
  te(`vidafrica.langues.${code}`) ? t(`vidafrica.langues.${code}`) : (LANGUES_LABELS[code] || code)
</script>

<template>
  <NuxtLink
    :to="`/vidafrica/${video.slug}`"
    class="group block bg-af-surface rounded-lg overflow-hidden shadow-sm hover:shadow-md transition-shadow"
  >
    <!-- Vignette -->
    <div class="aspect-video bg-af-bordure relative overflow-hidden">
      <img
        v-if="video.vignetteUrl"
        :src="video.vignetteUrl"
        :alt="video.titre"
        class="w-full h-full object-cover transition-transform duration-300"
      />
      <div v-else class="w-full h-full flex items-center justify-center">
        <font-awesome-icon icon="video" class="text-4xl text-af-atone-2" />
      </div>

      <!-- Icône lecture (indique qu'il s'agit d'une vidéo) -->
      <div class="absolute inset-0 flex items-center justify-center">
        <span class="w-14 h-14 rounded-full bg-black/50 flex items-center justify-center group-hover:bg-custom-chocolat/80 transition-colors">
          <font-awesome-icon icon="play" class="text-white text-lg ms-0.5" />
        </span>
      </div>

      <!-- Durée -->
      <span v-if="video.dureeSecondes" class="absolute bottom-2 right-2 bg-black/75 text-white text-xs px-2 py-1 rounded">
        {{ formaterDuree(video.dureeSecondes) }}
      </span>
    </div>

    <!-- Infos -->
    <div class="p-4">
      <h3 class="font-semibold text-af-encre line-clamp-2 group-hover:text-custom-chocolat transition-colors">
        {{ video.titre }}
      </h3>

      <!-- Badges langues -->
      <div v-if="video.languesDisponibles.length > 0" class="flex flex-wrap gap-1 mt-2">
        <span
          v-for="lang in video.languesDisponibles.slice(0, 3)" :key="lang"
          class="text-xs bg-af-fond text-af-corps px-2 py-0.5 rounded-full"
        >
          {{ libelleLangue(lang) }}
        </span>
        <span v-if="video.languesDisponibles.length > 3" class="text-xs text-af-atone">
          +{{ video.languesDisponibles.length - 3 }}
        </span>
      </div>
    </div>
  </NuxtLink>
</template>
