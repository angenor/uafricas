<template>
  <NuxtLink
    :to="`/africantives/${africantive.id}`"
    class="group flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat"
  >
    <!-- Image container -->
    <div class="relative aspect-[16/10] shrink-0 overflow-hidden">
      <img
        v-if="africantive.image_couverture_url"
        :src="africantive.image_couverture_url"
        :alt="africantive.titre"
        class="w-full h-full object-cover transition-transform duration-500"
      />
  <!-- Pas de `<img src="…placeholder.jpg">` : ce fichier n'a jamais existé, si
       bien qu'une annonce sans photo affichait une image CASSÉE avec son texte
       de remplacement en travers. Un repli qui doit exister sur le disque est un
       repli qui peut manquer ; celui-ci est du balisage, il ne peut pas
       échouer. -->
      <div v-else class="grid h-full w-full place-items-center bg-af-fond">
        <font-awesome-icon icon="fa-solid fa-lightbulb" class="text-4xl text-af-atone-2" />
      </div>

      <!-- Thème -->
      <span
        v-if="libelleTheme"
        class="absolute top-3 left-3 rounded-full bg-af-chocolat px-3 py-1.5 text-xs font-bold text-white"
      >
        {{ libelleTheme }}
      </span>

      <!-- Overlay gradient -->
      <div class="absolute inset-0 opacity-0 group-hover:opacity-100 transition-opacity duration-300 bg-black/50"></div>
    </div>

    <!-- Contenu -->
    <div class="flex flex-1 flex-col p-4">
      <!-- Localisation -->
      <div class="flex items-center text-sm text-af-atone mb-2">
        <font-awesome-icon :icon="['fas', 'location-dot']" class="w-3 h-3 me-1.5 text-af-vert" />
        <span>{{ africantive.pays ? nomTerritoire(africantive.pays) : t('africantives.carte.afrique') }}</span>
        <span v-if="africantive.ville" class="text-af-bordure mx-1">&bull;</span>
        <span v-if="africantive.ville" class="text-af-atone-2">{{ africantive.ville }}</span>
      </div>

      <!-- Titre -->
      <h3 class="font-semibold text-af-encre line-clamp-2 mb-2 group-hover:text-af-chocolat transition-colors">
        {{ africantive.titre }}
      </h3>

      <!-- Description tronquee -->
      <p class="text-sm text-af-atone line-clamp-2 mb-3">
        {{ africantive.description }}
      </p>

      <!-- Auteur + date -->
      <div class="mt-auto flex items-center justify-between border-t border-af-bordure pt-3">
        <div class="flex items-center gap-2">
          <div class="w-7 h-7 bg-af-degrade rounded-full flex items-center justify-center text-white text-xs font-bold">
            {{ africantive.user.prenom.charAt(0) }}{{ africantive.user.nom.charAt(0) }}
          </div>
          <span class="text-xs text-af-corps">{{ africantive.user.prenom }} {{ africantive.user.nom }}</span>
        </div>
        <div class="flex items-center text-xs text-af-atone-2">
          <font-awesome-icon :icon="['fas', 'calendar-days']" class="w-3 h-3 me-1.5" />
          {{ dateFormatee }}
        </div>
      </div>
    </div>
  </NuxtLink>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { AfricantiveAPI } from '~/composables/useAfricantives'

const props = defineProps<{
  africantive: AfricantiveAPI
}>()

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { libelleInitiative } = useThemesAfricalive()
const libelleTheme = computed(() => libelleInitiative(props.africantive.theme, props.africantive.domaine))

const dateFormatee = computed(() => {
  return formaterDate(props.africantive.created_at, { day: 'numeric', month: 'short', year: 'numeric' })
})

// Nom de territoire affiché dans la langue courante (la donnée reste le nom fr).
const nomTerritoire = useNomTerritoire()
</script>

<style scoped>
.line-clamp-2 {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
