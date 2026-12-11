<script setup lang="ts">
// Carte du mur /publications pour un média radio ou télé partagé (FR-025).
// Modèle : publications/VideoPartageCard.vue.

import type { PartageMediaAPI, TypeMedia } from '~/composables/useMediaSocial'

const props = defineProps<{
  partage: PartageMediaAPI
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

// Chaque type a son vocabulaire et son icône : « a partagé une chaîne » ne se
// dit pas de la même façon que « a partagé une émission de radio ».
// Les libellés sont des CLÉS de traduction, résolues à l'affichage.
const HABILLAGE: Record<TypeMedia, { verbe: string; badge: string; icone: string[] }> = {
  chaine_tv: { verbe: 'publications.media.chaine_tv.verbe', badge: 'publications.media.chaine_tv.badge', icone: ['fas', 'tv'] },
  station_radio: { verbe: 'publications.media.station_radio.verbe', badge: 'publications.media.station_radio.badge', icone: ['fas', 'radio'] },
  emission_tele: { verbe: 'publications.media.emission_tele.verbe', badge: 'publications.media.emission_tele.badge', icone: ['fas', 'layer-group'] },
  emission_radio: { verbe: 'publications.media.emission_radio.verbe', badge: 'publications.media.emission_radio.badge', icone: ['fas', 'layer-group'] },
  episode_tele: { verbe: 'publications.media.episode_tele.verbe', badge: 'publications.media.episode_tele.badge', icone: ['fas', 'tv'] },
  episode_radio: { verbe: 'publications.media.episode_radio.verbe', badge: 'publications.media.episode_radio.badge', icone: ['fas', 'microphone'] },
}

const habillage = computed(() => HABILLAGE[props.partage.media.type_media])
const photoAuteur = computed(() => resoudreUrl(props.partage.auteur.photo_url))
const illustration = computed(() => resoudreUrl(props.partage.media.image_url))

// Le serveur calcule l'URL de détail ; sans slug, la carte reste non cliquable
// plutôt que de renvoyer vers une page inexistante.
const lien = computed(() => props.partage.media.url)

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
  <div class="bg-white rounded-xl shadow-md hover:shadow-xl transition-all duration-300 overflow-hidden border border-gray-100 hover:border-gray-200">
    <!-- Bande colorée -->
    <div class="h-1.5 bg-linear-to-r from-custom-chocolat to-amber-600"></div>

    <div class="p-6">
      <!-- En-tête auteur -->
      <div class="flex items-center gap-3 mb-4">
        <div class="shrink-0">
          <img
            v-if="photoAuteur"
            :src="photoAuteur"
            :alt="nomAuteur"
            class="w-11 h-11 rounded-full object-cover ring-2 ring-custom-chocolat/20"
          >
          <div
            v-else
            class="w-11 h-11 rounded-full bg-linear-to-br from-custom-chocolat to-amber-600 flex items-center justify-center text-white font-bold text-sm"
          >
            {{ initiales }}
          </div>
        </div>
        <div class="min-w-0">
          <p class="text-sm text-gray-900">
            <span class="font-bold">{{ nomAuteur }}</span>
            <span class="text-gray-500"> {{ $t(habillage.verbe) }}</span>
          </p>
          <p class="flex items-center gap-1.5 text-xs text-gray-400 mt-0.5">
            <font-awesome-icon :icon="['fas', 'calendar-days']" />
            {{ dateFormatee }}
          </p>
        </div>
        <span class="ms-auto shrink-0 flex items-center gap-1.5 px-2.5 py-0.5 bg-amber-100 text-custom-chocolat rounded-full text-xs font-bold uppercase tracking-wide">
          <font-awesome-icon :icon="habillage.icone" class="text-[10px]" />
          {{ $t(habillage.badge) }}
        </span>
      </div>

      <!-- Légende -->
      <p v-if="partage.legende" class="text-gray-700 text-sm leading-relaxed mb-4 italic border-s-4 border-custom-chocolat/40 ps-3">
        « {{ partage.legende }} »
      </p>

      <!-- Aperçu du média -->
      <!-- `component :is` avec la chaîne « NuxtLink » ne résout PAS le composant
           à l'exécution : il doit l'être au rendu. D'où les deux branches
           explicites, comme dans `media/CarteContenu.vue`. -->
      <NuxtLink
        v-if="lien"
        :to="lien"
        class="group block rounded-xl overflow-hidden border border-gray-100 hover:border-custom-chocolat/40 transition-all duration-300"
      >
        <div class="relative aspect-video bg-gray-200 overflow-hidden">
          <img
            v-if="illustration"
            :src="illustration"
            :alt="partage.media.titre"
            class="w-full h-full object-cover transition-transform duration-500 group-hover:scale-105"
          >
          <div v-else class="w-full h-full flex items-center justify-center bg-linear-to-br from-custom-chocolat to-amber-700">
            <font-awesome-icon :icon="habillage.icone" class="text-4xl text-white/70" />
          </div>

          <div v-if="true" class="absolute inset-0 flex items-center justify-center">
            <span class="w-14 h-14 rounded-full bg-black/50 backdrop-blur-sm flex items-center justify-center group-hover:bg-custom-chocolat/80 transition-colors">
              <font-awesome-icon :icon="['fas', 'play']" class="text-white text-lg ms-0.5" />
            </span>
          </div>
        </div>

        <!-- Pied : titre -->
        <div class="flex items-center justify-between gap-2 px-4 py-3 bg-gray-50">
          <h3 class="text-sm font-semibold text-gray-800 line-clamp-1 group-hover:text-custom-chocolat transition-colors">
            {{ partage.media.titre }}
          </h3>
          <span v-if="true" class="shrink-0 flex items-center gap-1.5 text-xs font-semibold text-custom-chocolat group-hover:gap-2.5 transition-all">
            {{ $t('publications.partage.decouvrir') }}
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="text-[10px]" />
          </span>
        </div>
      </NuxtLink>

      <!-- Sans slug, aucune page de détail à viser : la carte reste inerte. -->
      <div
        v-else
        class="block rounded-xl overflow-hidden border border-gray-100"
      >
        <div class="relative aspect-video bg-gray-200 overflow-hidden">
          <img
            v-if="illustration"
            :src="illustration"
            :alt="partage.media.titre"
            class="w-full h-full object-cover transition-transform duration-500 group-hover:scale-105"
          >
          <div v-else class="w-full h-full flex items-center justify-center bg-linear-to-br from-custom-chocolat to-amber-700">
            <font-awesome-icon :icon="habillage.icone" class="text-4xl text-white/70" />
          </div>

          <div v-if="false" class="absolute inset-0 flex items-center justify-center">
            <span class="w-14 h-14 rounded-full bg-black/50 backdrop-blur-sm flex items-center justify-center group-hover:bg-custom-chocolat/80 transition-colors">
              <font-awesome-icon :icon="['fas', 'play']" class="text-white text-lg ms-0.5" />
            </span>
          </div>
        </div>

        <!-- Pied : titre -->
        <div class="flex items-center justify-between gap-2 px-4 py-3 bg-gray-50">
          <h3 class="text-sm font-semibold text-gray-800 line-clamp-1">
            {{ partage.media.titre }}
          </h3>
          <span v-if="false" class="shrink-0 flex items-center gap-1.5 text-xs font-semibold text-custom-chocolat group-hover:gap-2.5 transition-all">
            {{ $t('publications.partage.decouvrir') }}
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="text-[10px]" />
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
