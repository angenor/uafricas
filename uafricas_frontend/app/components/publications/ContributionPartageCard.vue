<script setup lang="ts">
import type { PartageContributionAPI } from '~/composables/useGouvernance'

const props = defineProps<{
  partage: PartageContributionAPI
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string

const resoudreUrl = (url: string | null | undefined): string | null => {
  if (!url) return null
  return url.startsWith('http') ? url : `${apiBase}${url}`
}

type TypeContribution = 'factcheck' | 'goodhabits' | 'ideaforces'

const STYLES: Record<TypeContribution, {
  label: string
  icon: [string, string]
  bande: string
  badge: string
  iconeBg: string
  titreHover: string
  bordureHover: string
  path: string
}> = {
  factcheck: {
    label: 'Afrofactcheck',
    icon: ['fas', 'magnifying-glass'],
    bande: 'from-af-indigo to-af-indigo',
    badge: 'bg-af-indigo/10 text-af-indigo',
    iconeBg: 'bg-af-indigo/10 text-af-indigo',
    titreHover: 'group-hover:text-af-indigo',
    bordureHover: 'hover:border-af-indigo/40',
    path: '/universite/gouvernance/factcheck',
  },
  ideaforces: {
    label: 'IdeaForces',
    icon: ['fas', 'lightbulb'],
    bande: 'from-af-or to-af-orange',
    badge: 'bg-af-or/15 text-af-chocolat',
    iconeBg: 'bg-af-or/15 text-af-chocolat',
    titreHover: 'group-hover:text-af-chocolat',
    bordureHover: 'hover:border-af-or/40',
    path: '/universite/gouvernance/ideaforces',
  },
  goodhabits: {
    label: 'Goodways',
    icon: ['fas', 'thumbs-up'],
    bande: 'from-af-vert to-af-vert',
    badge: 'bg-af-vert/10 text-af-vert',
    iconeBg: 'bg-af-vert/10 text-af-vert',
    titreHover: 'group-hover:text-af-vert',
    bordureHover: 'hover:border-af-vert/40',
    path: '/universite/gouvernance/goodways',
  },
}

const style = computed(() => STYLES[props.partage.contribution.type_contribution])
const lien = computed(() => props.partage.contribution.type_contribution === 'ideaforces'
  ? `${style.value.path}/idee/${props.partage.contribution.id}`
  : `${style.value.path}?pub=${props.partage.contribution.id}`)
const image = computed(() => resoudreUrl(props.partage.contribution.image_couverture_url))
const photoAuteur = computed(() => resoudreUrl(props.partage.auteur.photo_url))

const nomAuteur = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return `${prenom ?? ''} ${nom ?? ''}`.trim() || t('publications.anonyme')
})

const initialesAuteur = computed(() => {
  const { prenom, nom } = props.partage.auteur
  return ((prenom?.[0] ?? '') + (nom?.[0] ?? '')).toUpperCase() || '?'
})

const dateFormatee = computed(() =>
  formaterDate(props.partage.created_at, { day: 'numeric', month: 'short', year: 'numeric' }),
)
</script>

<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden border border-af-bordure hover:border-af-bordure">
    <!-- Bande colorée -->
    <div class="h-1.5" :class="style.bande"></div>

    <div class="p-6">
      <!-- En-tête auteur du partage -->
      <div class="flex items-center gap-3 mb-4">
        <div class="shrink-0">
          <img
            v-if="photoAuteur"
            :src="photoAuteur"
            :alt="nomAuteur"
            class="w-11 h-11 rounded-full object-cover ring-2 ring-af-bordure"
          >
          <div
            v-else
            class="w-11 h-11 rounded-full flex items-center justify-center text-white font-bold text-sm bg-af-atone"
          >
            {{ initialesAuteur }}
          </div>
        </div>
        <div class="min-w-0">
          <p class="text-sm text-af-encre">
            <span class="font-bold">{{ nomAuteur }}</span>
            <span class="text-af-atone"> {{ $t('publications.partage.a_partage_publication') }}</span>
          </p>
          <p class="flex items-center gap-1.5 text-xs text-af-atone mt-0.5">
            <font-awesome-icon :icon="['fas', 'calendar-days']" />
            {{ dateFormatee }}
          </p>
        </div>
        <span
          class="ms-auto shrink-0 flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-bold uppercase tracking-wide"
          :class="style.badge"
        >
          <font-awesome-icon :icon="style.icon" class="text-[10px]" />
          {{ style.label }}
        </span>
      </div>

      <!-- Légende -->
      <p
        v-if="partage.legende"
        class="text-af-corps text-sm leading-relaxed mb-4 italic border-s-4 border-af-bordure ps-3"
      >
        « {{ partage.legende }} »
      </p>

      <!-- Aperçu cliquable de la contribution -->
      <NuxtLink
        :to="lien"
        class="group block rounded-lg overflow-hidden border border-af-bordure transition-all duration-300"
        :class="style.bordureHover"
      >
        <div class="flex gap-4 p-4 bg-af-fond group-hover:bg-af-fond transition">
          <img
            v-if="image"
            :src="image"
            alt=""
            class="w-16 h-16 rounded-lg object-cover shrink-0"
          >
          <div
            v-else
            class="w-16 h-16 rounded-lg flex items-center justify-center shrink-0"
            :class="style.iconeBg"
          >
            <font-awesome-icon :icon="style.icon" class="text-lg" />
          </div>
          <div class="flex-1 min-w-0">
            <h3 class="font-bold text-af-encre transition-colors line-clamp-1" :class="style.titreHover">
              {{ partage.contribution.titre }}
            </h3>
            <p v-if="partage.contribution.description" class="text-sm text-af-corps line-clamp-2 mt-0.5">
              {{ partage.contribution.description }}
            </p>
            <span
              v-if="partage.contribution.categorie"
              class="inline-flex items-center gap-1 mt-1.5 px-2 py-0.5 bg-af-fond text-af-corps text-xs font-semibold rounded-full"
            >
              <font-awesome-icon :icon="['fas', 'tag']" class="text-[10px]" />
              {{ partage.contribution.categorie }}
            </span>
          </div>
          <div class="flex items-center text-af-atone shrink-0">
            <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="text-xs" />
          </div>
        </div>
      </NuxtLink>
    </div>
  </div>
</template>
