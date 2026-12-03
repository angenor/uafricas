<script setup lang="ts">
import type { ProgrammationAPI } from '~/composables/useCentresCulturels'
import { formatDateFrancais, formatHeureFrancais, getModeLabel } from '~/composables/useCentresCulturels'

defineProps<{
  programmation: ProgrammationAPI
  siteId: string
}>()

const cardColors = ['bg-af-orange/30', 'bg-af-faux/20', 'bg-af-indigo/20', 'bg-af-indigo/20', 'bg-af-vert/20']

const getRandomColor = (id: string) => {
  const index = id.charCodeAt(id.length - 1) % cardColors.length
  return cardColors[index]
}
</script>

<template>
  <NuxtLink :to="`/centres/${siteId}/programmations/${programmation.id}`">
    <div
      :class="[
        getRandomColor(programmation.id),
        ' transition-all hover:-rotate-3 cursor-pointer shadow-md m-3 rounded-lg w-72'
      ]"
      data-aos="zoom-in"
      data-aos-duration="600"
    >
      <div class="p-2">
        <div class="rounded-lg h-40 bg-af-bordure/50 w-full overflow-hidden flex items-center justify-center">
          <img
            v-if="programmation.image_couverture_url"
            :src="programmation.image_couverture_url"
            :alt="programmation.titre"
            class="w-full h-full object-cover"
          />
          <font-awesome-icon v-else class="text-af-atone text-4xl" :icon="['fas', 'calendar-days']" />
        </div>
      </div>
      <div class="rounded-r-full text-white bg-black inline-flex px-4 py-0.5 text-sm">
        {{ formatDateFrancais(programmation.date_heure_debut) }}
      </div>
      <div class="m-3">
        <div class="font-bold text-2xl truncate">
          {{ programmation.titre }}
        </div>
        <div class="flex items-center mt-2">
          <font-awesome-icon class="text-af-corps" :icon="['fas', 'location-dot']" />
          <div class="ml-2 truncate text-af-corps">{{ programmation.lieu || 'Lieu non précisé' }}</div>
        </div>
        <div class="flex items-center mt-1">
          <font-awesome-icon class="text-af-corps" :icon="['far', 'clock']" />
          <div class="ml-2 font-bold text-xl text-af-faux">
            {{ formatHeureFrancais(programmation.date_heure_debut) }}
          </div>
        </div>
        <div class="italic text-sm mt-1">
          <span class="text-af-corps">Type:</span>
          {{ getModeLabel(programmation.mode) }}
        </div>
      </div>
    </div>
  </NuxtLink>
</template>
