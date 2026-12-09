<template>
  <div
    class="relative bg-white rounded-2xl overflow-hidden shadow-lg hover:shadow-2xl transition-all duration-300 group cursor-pointer"
    @click="$emit('click', projet)"
  >
    <!-- Image avec overlay -->
    <div class="relative h-48 overflow-hidden">
      <img
        class="w-full h-full object-cover transition-transform duration-500 group-hover:scale-110"
        :src="projet.image_couverture || '/images/investissement-afrique.jpg'"
        :alt="projet.titre"
      />

      <!-- Gradient overlay -->
      <div class="absolute inset-0 bg-gradient-to-t from-black/70 via-black/20 to-transparent" />

      <!-- Badge statut -->
      <div class="absolute top-4 right-4">
        <span :class="['px-3 py-1 rounded-full text-xs font-medium', statutInfo.color]">
          {{ statutInfo.cle ? t(statutInfo.cle) : projet.statut }}
        </span>
      </div>

      <!-- Badge pays -->
      <div v-if="projet.pays" class="absolute top-4 left-4">
        <span class="bg-white/90 backdrop-blur-xs px-3 py-1 rounded-full text-xs font-medium text-gray-700">
          {{ nomTerritoire(projet.pays) }}
        </span>
      </div>

      <!-- Titre en bas de l'image -->
      <div class="absolute bottom-0 left-0 right-0 p-4 text-white">
        <h3 class="text-lg font-bold line-clamp-2">{{ projet.titre }}</h3>
        <p class="text-sm text-white/80">{{ projet.organisation }}</p>
      </div>
    </div>

    <!-- Contenu de la carte -->
    <div class="p-5">
      <!-- Description courte -->
      <p class="text-gray-600 text-sm line-clamp-2 mb-4">
        {{ projet.description }}
      </p>

      <!-- Informations principales -->
      <div class="space-y-2 mb-4">
        <div class="flex items-center gap-2 text-sm text-gray-700">
          <font-awesome-icon :icon="['fas', 'coins']" class="w-4 h-4 text-custom-green" />
          <span class="font-semibold">{{ coutFormate }}</span>
        </div>
        <div class="flex items-center gap-2 text-sm text-gray-600">
          <font-awesome-icon :icon="['fas', 'clock']" class="w-4 h-4 text-gray-400" />
          <span>{{ projet.duree }}</span>
        </div>
        <div v-if="projet.date_debut_souhaitee" class="flex items-center gap-2 text-sm text-gray-600">
          <font-awesome-icon :icon="['fas', 'calendar']" class="w-4 h-4 text-gray-400" />
          <span>{{ t('projets.carte.debut', { date: dateDebutFormatee }) }}</span>
        </div>
      </div>

      <!-- Footer avec avatar et bouton -->
      <div class="flex items-center justify-between pt-4 border-t border-gray-100">
        <div class="flex items-center gap-2">
          <div
            v-if="projet.user?.photo_url"
            class="w-8 h-8 rounded-full overflow-hidden"
          >
            <img
              :src="projet.user.photo_url"
              :alt="projet.user.prenom"
              class="w-full h-full object-cover"
            />
          </div>
          <div
            v-else
            class="w-8 h-8 rounded-full bg-custom-green text-white flex items-center justify-center text-xs font-semibold"
          >
            {{ initiales }}
          </div>
          <span class="text-xs text-gray-500">
            {{ projet.user?.prenom }} {{ projet.user?.nom }}
          </span>
        </div>
        <NuxtLink
          :to="`/financer-projet/${projet.id}`"
          class="px-4 py-2 bg-gradient-to-r from-custom-green to-emerald-600 text-white text-sm rounded-lg font-medium hover:shadow-lg transform hover:scale-[1.02] transition-all"
          @click.stop
        >
          {{ t('commun.actions.voir_plus') }}
        </NuxtLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { getStatutInfo, formatCurrency, formatDate, getInitiales, type ProjetAPI } from '~/composables/useProjets'

const props = defineProps<{
  projet: ProjetAPI
}>()

defineEmits<{
  click: [projet: ProjetAPI]
}>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()

// Computed pour le statut
const statutInfo = computed(() => {
  return getStatutInfo(props.projet.statut)
})

// Computed pour le cout formate
const coutFormate = computed(() => {
  return formatCurrency(props.projet.cout_total, props.projet.devise, localeIntl.value, t('projets.carte.non_specifie'))
})

// Computed pour la date de debut formatee
const dateDebutFormatee = computed(() => {
  if (!props.projet.date_debut_souhaitee) return ''
  return formatDate(props.projet.date_debut_souhaitee, localeIntl.value)
})

// Computed pour les initiales
const initiales = computed(() => {
  return getInitiales(props.projet.user?.nom, props.projet.user?.prenom)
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
