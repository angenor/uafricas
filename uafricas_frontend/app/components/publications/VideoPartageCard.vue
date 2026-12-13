<script setup lang="ts">
import type { PartageVideoAPI } from '~/composables/useVidafrica'
import { formaterDuree } from '~/mocks/vidafrica'

const props = defineProps<{
  partage: PartageVideoAPI
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const resoudreUrl = (url: string | null | undefined): string | null => {
  if (!url) return null
  if (url.startsWith('http')) return url
  return `${apiBase}${url}`
}

const photoAuteur = computed(() => resoudreUrl(props.partage.auteur.photo_url))
const vignette = computed(() => resoudreUrl(props.partage.video.vignette_url))

const nomAuteur = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return `${prenom ?? ''} ${nom ?? ''}`.trim() || t('publications.anonyme')
})

const initiales = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return ((prenom ?? '').charAt(0) + (nom ?? '').charAt(0)).toUpperCase() || '?'
})

const dateFormatee = computed(() =>
  formaterDate(props.partage.created_at, { day: 'numeric', month: 'short', year: 'numeric' }),
)
</script>

<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden border border-af-bordure hover:border-af-bordure">
    <!-- Bande colorée -->
    <div class="h-1.5 bg-af-indigo"></div>

    <div class="p-6">
      <!-- En-tête auteur -->
      <div class="flex items-center gap-3 mb-4">
        <div class="shrink-0">
          <img
            v-if="photoAuteur"
            :src="photoAuteur"
            :alt="nomAuteur"
            class="w-11 h-11 rounded-full object-cover ring-2 ring-af-indigo/20"
          >
          <div
            v-else
            class="w-11 h-11 rounded-full flex items-center justify-center text-white font-bold text-sm bg-af-indigo"
          >
            {{ initiales }}
          </div>
        </div>
        <div class="min-w-0">
          <p class="text-sm text-af-encre">
            <span class="font-bold">{{ nomAuteur }}</span>
            <span class="text-af-atone"> {{ $t('publications.partage.a_partage_video') }}</span>
          </p>
          <p class="flex items-center gap-1.5 text-xs text-af-atone mt-0.5">
            <font-awesome-icon :icon="['fas', 'calendar-days']" />
            {{ dateFormatee }}
          </p>
        </div>
        <span class="ms-auto shrink-0 flex items-center gap-1.5 px-2.5 py-0.5 bg-af-indigo/10 text-af-indigo rounded-full text-xs font-bold uppercase tracking-wide">
          <font-awesome-icon :icon="['fas', 'share-nodes']" class="text-[10px]" />
          {{ $t('commun.general.video') }}
        </span>
      </div>

      <!-- Légende -->
      <p v-if="partage.legende" class="text-af-corps text-sm leading-relaxed mb-4 italic border-s-4 border-af-indigo/40 ps-3">
        « {{ partage.legende }} »
      </p>

      <!-- Aperçu cliquable de la vidéo -->
      <NuxtLink
        :to="`/vidafrica/${partage.video.slug}`"
        class="group block rounded-lg overflow-hidden border border-af-bordure hover:border-af-indigo/40 transition-all duration-300"
      >
        <!-- Vignette -->
        <div class="relative aspect-video bg-af-bordure overflow-hidden">
          <img
            v-if="vignette"
            :src="vignette"
            :alt="partage.video.titre"
            class="w-full h-full object-cover transition-transform duration-500"
          >
          <div v-else class="w-full h-full flex items-center justify-center bg-af-indigo">
            <font-awesome-icon :icon="['fas', 'video']" class="text-4xl text-white/70" />
          </div>

          <!-- Icône lecture -->
          <div class="absolute inset-0 flex items-center justify-center">
            <span class="w-14 h-14 rounded-full bg-black/50 flex items-center justify-center group-hover:bg-af-indigo/80 transition-colors">
              <font-awesome-icon :icon="['fas', 'play']" class="text-white text-lg ms-0.5" />
            </span>
          </div>

          <!-- Durée -->
          <span v-if="partage.video.duree_secondes" class="absolute bottom-2 right-2 bg-black/75 text-white text-xs px-2 py-1 rounded">
            {{ formaterDuree(partage.video.duree_secondes) }}
          </span>
        </div>

        <!-- Pied : titre -->
        <div class="flex items-center justify-between gap-2 px-4 py-3 bg-af-fond">
          <h3 class="text-sm font-semibold text-af-encre line-clamp-1 group-hover:text-af-indigo transition-colors">
            {{ partage.video.titre }}
          </h3>
          <span class="shrink-0 flex items-center gap-1.5 text-xs font-semibold text-af-indigo group-hover:gap-2.5 transition-all">
            {{ $t('commun.actions.regarder') }}
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="text-[10px]" />
          </span>
        </div>
      </NuxtLink>
    </div>
  </div>
</template>
