<template>
  <div class="bg-af-surface rounded-lg shadow-md hover:shadow-md transition-all duration-300 overflow-hidden cursor-pointer"
       @click="$emit('click', faculte)">
    <!-- Image de couverture ou placeholder -->
    <div class="h-48 relative overflow-hidden bg-af-indigo">
      <img v-if="faculte.imageCouverture"
           :src="faculte.imageCouverture"
           :alt="faculte.titre"
           class="w-full h-full object-cover">
      <div v-else class="w-full h-full flex items-center justify-center">
        <svg class="w-24 h-24 text-white opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l9-5-9-5-9 5 9 5z"></path>
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14v7"></path>
        </svg>
      </div>

      <!-- Logo de la faculté -->
      <div v-if="faculte.logo" class="absolute bottom-4 right-4 w-16 h-16 bg-af-surface rounded-full p-2 shadow-md">
        <img :src="faculte.logo" :alt="faculte.acronyme" class="w-full h-full object-contain">
      </div>
    </div>

    <!-- Contenu -->
    <div class="p-6">
      <div class="flex items-start justify-between mb-3">
        <div>
          <h3 class="text-xl font-bold text-af-encre">{{ faculte.titre }}</h3>
          <p class="text-sm text-af-corps mt-1">{{ faculte.acronyme }}</p>
        </div>
        <span v-if="faculte.accepteNouveauxInscrits"
              class="px-2 py-1 bg-af-vert/10 text-af-vert text-xs rounded-full font-medium">
          {{ t('universite.formation.statuts.inscriptions_ouvertes') }}
        </span>
      </div>

      <p class="text-af-corps mb-4 line-clamp-2">{{ faculte.description }}</p>

      <!-- École partenaire -->
      <div class="mb-4">
        <p class="text-sm text-af-atone">{{ t('universite.faculte.ecole_partenaire') }}</p>
        <p class="font-medium">{{ faculte.ecolePartenaire.nom }}</p>
        <p class="text-sm text-af-corps">{{ faculte.ecolePartenaire.ville }}, {{ faculte.ecolePartenaire.pays }}</p>
      </div>

      <!-- Programmes résumé -->
      <div class="mb-4">
        <div class="flex flex-wrap gap-2">
          <span v-if="faculte.programmesResume.licence.length > 0"
                class="px-2 py-1 bg-af-indigo/10 text-af-indigo text-xs rounded">
            {{ t('universite.faculte.licences', faculte.programmesResume.licence.length) }}
          </span>
          <span v-if="faculte.programmesResume.master.length > 0"
                class="px-2 py-1 bg-af-indigo/10 text-af-indigo text-xs rounded">
            {{ t('universite.faculte.masters', faculte.programmesResume.master.length) }}
          </span>
          <span v-if="faculte.programmesResume.doctorat.length > 0"
                class="px-2 py-1 bg-af-faux/10 text-af-faux text-xs rounded">
            {{ t('universite.faculte.doctorats', faculte.programmesResume.doctorat.length) }}
          </span>
          <span v-if="faculte.programmesResume.certificats.length > 0"
                class="px-2 py-1 bg-af-vert/10 text-af-vert text-xs rounded">
            {{ t('universite.faculte.certificats', faculte.programmesResume.certificats.length) }}
          </span>
        </div>
      </div>

      <!-- Statistiques -->
      <div class="flex items-center justify-between text-sm text-af-atone">
        <span class="flex items-center">
          <svg class="w-4 h-4 me-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z"></path>
          </svg>
          {{ t('universite.faculte.interesses', faculte.stats?.nombreInscritsTotal || 0) }}
        </span>
        <button @click.stop="$emit('manifester-interet', faculte)"
                class="text-af-indigo hover:text-af-indigo font-medium">
          {{ t('universite.faculte.manifester_interet') }} →
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Faculte } from '~/mocks/inuda/facultes'

defineProps<{
  faculte: Faculte
}>()

const { t } = useI18n()

defineEmits<{
  (e: 'click', faculte: Faculte): void
  (e: 'manifester-interet', faculte: Faculte): void
}>()
</script>

<style scoped>
.line-clamp-2 {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
