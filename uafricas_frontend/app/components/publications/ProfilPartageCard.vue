<script setup lang="ts">
import type { PartageProfilAPI } from '~/composables/useMembres'

const props = defineProps<{
  partage: PartageProfilAPI
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const resoudreUrl = (url: string | null | undefined): string | null => {
  if (!url) return null
  return url.startsWith('http') ? url : `${apiBase}${url}`
}

const photoAuteur = computed(() => resoudreUrl(props.partage.auteur.photo_url))
const photoProfil = computed(() => resoudreUrl(props.partage.profil.photo_url))

const nomAuteur = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return `${prenom ?? ''} ${nom ?? ''}`.trim() || t('publications.anonyme')
})

const initialesAuteur = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return ((prenom?.[0] ?? '') + (nom?.[0] ?? '')).toUpperCase() || '?'
})

const initialesProfil = computed(() => {
  const { prenom, nom } = props.partage.profil
  return ((prenom?.[0] ?? '') + (nom?.[0] ?? '')).toUpperCase() || '?'
})

const localisation = computed(() => {
  const { pays, ville } = props.partage.profil
  return [ville, pays].filter(Boolean).join(', ')
})

const dateFormatee = computed(() =>
  formaterDate(props.partage.created_at, { day: 'numeric', month: 'short', year: 'numeric' }),
)
</script>

<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden border border-af-bordure hover:border-af-bordure">
    <!-- Bande colorée -->
    <div class="h-1.5 bg-custom-chocolat"></div>

    <div class="p-6">
      <!-- En-tête auteur du partage -->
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
            class="w-11 h-11 rounded-full flex items-center justify-center text-white font-bold text-sm bg-custom-chocolat"
          >
            {{ initialesAuteur }}
          </div>
        </div>
        <div class="min-w-0">
          <p class="text-sm text-af-encre">
            <span class="font-bold">{{ nomAuteur }}</span> <AfricansPointIdentification :membre="partage.auteur.id" />
            <span class="text-af-atone"> {{ $t('publications.partage.a_partage_profil') }}</span>
          </p>
          <p class="flex items-center gap-1.5 text-xs text-af-atone mt-0.5">
            <font-awesome-icon :icon="['fas', 'calendar-days']" />
            {{ dateFormatee }}
          </p>
        </div>
        <span class="ms-auto shrink-0 flex items-center gap-1.5 px-2.5 py-0.5 bg-af-or/15 text-custom-chocolat rounded-full text-xs font-bold uppercase tracking-wide">
          <font-awesome-icon :icon="['fas', 'user']" class="text-[10px]" />
          {{ $t('publications.partage.badge_profil') }}
        </span>
      </div>

      <!-- Légende -->
      <p
        v-if="partage.legende"
        class="text-af-corps text-sm leading-relaxed mb-4 italic border-s-4 border-custom-chocolat/40 ps-3"
      >
        « {{ partage.legende }} »
      </p>

      <!-- Aperçu cliquable du profil -->
      <NuxtLink
        :to="`/profil/${partage.profil.id}`"
        class="group block rounded-lg overflow-hidden border border-af-bordure hover:border-custom-chocolat/40 transition-all duration-300"
      >
        <div class="flex gap-4 p-4 bg-af-fond group-hover:bg-af-fond transition">
          <img
            v-if="photoProfil"
            :src="photoProfil"
            :alt="`${partage.profil.prenom} ${partage.profil.nom}`"
            class="w-16 h-16 rounded-lg object-cover shrink-0"
          >
          <div
            v-else
            class="w-16 h-16 rounded-lg flex items-center justify-center text-white font-bold text-lg shrink-0 bg-custom-chocolat"
          >
            {{ initialesProfil }}
          </div>
          <div class="flex-1 min-w-0">
            <h3 class="font-bold text-af-encre group-hover:text-custom-chocolat transition-colors truncate">
              {{ partage.profil.prenom }} {{ partage.profil.nom }} <AfricansPointIdentification :membre="partage.profil.id" />
            </h3>
            <p v-if="partage.profil.fonction" class="text-sm text-af-corps truncate">{{ partage.profil.fonction }}</p>
            <div class="flex flex-wrap items-center gap-2 mt-1.5">
              <span
                v-if="partage.profil.est_expert"
                class="inline-flex items-center gap-1 px-2 py-0.5 bg-af-vert/10 text-af-vert text-xs font-semibold rounded-full"
              >
                <font-awesome-icon :icon="['fas', 'briefcase']" class="text-[10px]" /> {{ $t('profil.badges.expert') }}
              </span>
              <span
                v-if="partage.profil.est_biblio"
                class="inline-flex items-center gap-1 px-2 py-0.5 bg-custom-chocolat/10 text-custom-chocolat text-xs font-semibold rounded-full"
              >
                <font-awesome-icon :icon="['fas', 'book-open']" class="text-[10px]" /> {{ $t('publications.partage.badge_biblio') }}
              </span>
              <span v-if="localisation" class="text-xs text-af-atone flex items-center gap-1">
                <font-awesome-icon :icon="['fas', 'location-dot']" class="text-custom-chocolat" />
                {{ localisation }}
              </span>
            </div>
          </div>
          <div class="flex items-center text-custom-chocolat shrink-0">
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="text-xs" />
          </div>
        </div>
      </NuxtLink>
    </div>
  </div>
</template>
