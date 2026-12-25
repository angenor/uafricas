<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden">
    <!-- Header avec type -->
    <div class="px-6 py-4 border-b border-af-bordure">
      <div class="flex items-center justify-between">
        <span class="px-3 py-1 rounded-full text-sm font-medium"
              :class="getTypeClasses(contribution.type)">
          {{ getTypeLabel(contribution.type) }}
        </span>
        <span v-if="contribution.verified"
              class="flex items-center text-af-vert text-sm">
          <svg class="w-4 h-4 me-1" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M6.267 3.455a3.066 3.066 0 001.745-.723 3.066 3.066 0 013.976 0 3.066 3.066 0 001.745.723 3.066 3.066 0 012.812 2.812c.051.643.304 1.254.723 1.745a3.066 3.066 0 010 3.976 3.066 3.066 0 00-.723 1.745 3.066 3.066 0 01-2.812 2.812 3.066 3.066 0 00-1.745.723 3.066 3.066 0 01-3.976 0 3.066 3.066 0 00-1.745-.723 3.066 3.066 0 01-2.812-2.812 3.066 3.066 0 00-.723-1.745 3.066 3.066 0 010-3.976 3.066 3.066 0 00.723-1.745 3.066 3.066 0 012.812-2.812zm7.44 5.252a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd"></path>
          </svg>
          {{ $t('commun.etats.verifie') }}
        </span>
      </div>
    </div>

    <!-- Contenu -->
    <div class="p-6">
      <h3 class="text-xl font-bold text-af-encre mb-2">{{ contribution.titre }}</h3>
      <p class="text-af-corps mb-4 line-clamp-2">{{ contribution.description }}</p>

      <!-- Auteur -->
      <div class="flex items-center mb-4">
        <img v-if="contribution.auteur.photoURL"
             :src="contribution.auteur.photoURL"
             :alt="`${contribution.auteur.prenom} ${contribution.auteur.nom}`"
             class="w-8 h-8 rounded-full me-2 object-cover">
        <div v-else class="w-8 h-8 rounded-full me-2 bg-af-bordure flex items-center justify-center">
          <svg class="w-4 h-4 text-af-atone" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M10 9a3 3 0 100-6 3 3 0 000 6zm-7 9a7 7 0 1114 0H3z" clip-rule="evenodd"></path>
          </svg>
        </div>
        <div class="text-sm">
          <span class="font-medium">{{ `${contribution.auteur.prenom} ${contribution.auteur.nom}`.trim() || $t('publications.anonyme') }}</span>
          <AfricansPointIdentification class="ms-1" :membre="contribution.auteur.id" />
          <span class="text-af-atone ms-2">{{ formatDate(contribution.dateCreation) }}</span>
        </div>
      </div>

      <!-- Localisation -->
      <div class="flex items-center text-sm text-af-atone mb-4">
        <svg class="w-4 h-4 me-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17.657 16.657L13.414 20.9a1.998 1.998 0 01-2.827 0l-4.244-4.243a8 8 0 1111.314 0z"></path>
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 11a3 3 0 11-6 0 3 3 0 016 0z"></path>
        </svg>
        <span>{{ [contribution.localisation.ville, contribution.localisation.pays].filter(Boolean).join(', ') }}</span>
      </div>

      <!-- Tags -->
      <div v-if="contribution.tags?.length" class="flex flex-wrap gap-1 mb-4">
        <span v-for="tag in contribution.tags.slice(0, 3)" :key="tag"
              class="px-2 py-1 bg-af-fond text-af-corps text-xs rounded">
          #{{ tag }}
        </span>
      </div>

      <!-- Stats -->
      <div class="flex items-center justify-between text-sm text-af-atone pt-4 border-t border-af-bordure">
        <div class="flex items-center gap-4">
          <span class="flex items-center">
            <svg class="w-4 h-4 me-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"></path>
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"></path>
            </svg>
            {{ formaterNombreCompact(contribution.stats.vues) }}
          </span>
          <span class="flex items-center">
            <svg class="w-4 h-4 me-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.318-1.318a4.5 4.5 0 00-6.364 0z"></path>
            </svg>
            {{ formaterNombreCompact(contribution.stats.likes) }}
          </span>
          <span class="flex items-center">
            <svg class="w-4 h-4 me-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z"></path>
            </svg>
            {{ formaterNombreCompact(contribution.stats.commentaires) }}
          </span>
        </div>
        <!-- `contribution.type` est transmis tel quel : seul `factcheck` figure
             parmi les familles éligibles, le bouton se masque donc de lui-même
             pour les bonnes pratiques et les idées-forces. -->
        <span @click.stop>
          <EngagementOffrirCadeauBouton
            :type-objet="contribution.type"
            :objet-id="contribution.id"
            :auteur-id="contribution.auteur.id"
            :destinataire="`${contribution.auteur.prenom} ${contribution.auteur.nom}`"
            taille="sm"
          />
        </span>
        <span class="text-af-indigo font-medium hover:text-af-indigo">
          {{ $t('commun.actions.voir_plus') }} →
        </span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { ContributionCitoyenne } from '~/types/gouvernance'

defineProps<{
  contribution: ContributionCitoyenne
}>()

const getTypeLabel = (type: string) => {
  const labels: Record<string, string> = {
    factcheck: 'Afrofactcheck',
    goodhabits: 'Goodways',
    ideaforces: 'IdeaForces'
  }
  return labels[type] || type
}

const getTypeClasses = (type: string) => {
  const classes: Record<string, string> = {
    factcheck: 'bg-af-indigo/10 text-af-indigo',
    goodhabits: 'bg-af-vert/10 text-af-vert',
    ideaforces: 'bg-af-or/15 text-af-chocolat'
  }
  return classes[type] || 'bg-af-fond text-af-encre'
}

const { formaterDate, formaterNombreCompact } = useFormatLocale()
const formatDate = (date: Date) => formaterDate(date, {
  day: 'numeric',
  month: 'short',
  year: 'numeric'
})
</script>

<style scoped>
.line-clamp-2 {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
