<template>
  <div class="min-h-screen bg-gray-50">
    <!-- Hero Section (compact, titre ↔ description au survol) -->
    <div class="group relative bg-gradient-to-br from-custom-green via-emerald-600 to-teal-600 overflow-hidden">
      <div class="absolute inset-0 opacity-10">
        <div class="absolute inset-0" style="background-image: url('data:image/svg+xml,%3Csvg width=&quot;60&quot; height=&quot;60&quot; viewBox=&quot;0 0 60 60&quot; xmlns=&quot;http://www.w3.org/2000/svg&quot;%3E%3Cg fill=&quot;none&quot; fill-rule=&quot;evenodd&quot;%3E%3Cg fill=&quot;%23ffffff&quot; fill-opacity=&quot;0.4&quot;%3E%3Cpath d=&quot;M36 34v-4h-2v4h-4v2h4v4h2v-4h4v-2h-4zm0-30V0h-2v4h-4v2h4v4h2V6h4V4h-4zM6 34v-4H4v4H0v2h4v4h2v-4h4v-2H6zM6 4V0H4v4H0v2h4v4h2V6h4V4H6z&quot;/%3E%3C/g%3E%3C/g%3E%3C/svg%3E');" />
      </div>

      <div class="relative max-w-4xl mx-auto px-4 pt-16 pb-8 text-center text-white select-none">
        <div class="inline-flex items-center gap-2 bg-white/20 backdrop-blur-xs px-4 py-1.5 rounded-full text-sm font-medium mb-4">
          <font-awesome-icon :icon="['fas', 'rocket']" class="w-4 h-4" />
          {{ t('apropos.mission.badge') }}
        </div>
        <!-- Conteneur fixe : le titre et la description se superposent (crossfade au survol) -->
        <div class="relative flex items-center justify-center min-h-10 md:min-h-12">
          <h1 class="absolute inset-0 flex items-center justify-center text-2xl md:text-4xl font-bold font-display transition-opacity duration-300 group-hover:opacity-0">
            {{ t('coquille.pied.mission') }}
          </h1>
          <p class="absolute inset-0 flex items-center justify-center text-white/95 text-sm md:text-base px-2 opacity-0 transition-opacity duration-300 group-hover:opacity-100">
            {{ t('apropos.mission.intro') }}
          </p>
        </div>
      </div>

      <div class="absolute bottom-0 left-0 right-0">
        <svg class="w-full h-12 md:h-16" viewBox="0 0 1440 54" fill="none" xmlns="http://www.w3.org/2000/svg" preserveAspectRatio="none">
          <path d="M0 22L60 16.7C120 11 240 1 360 0.7C480 1 600 11 720 16.7C840 22 960 22 1080 16.7C1200 11 1320 1 1380 0.7L1440 0V54H1380C1320 54 1200 54 1080 54C960 54 840 54 720 54C600 54 480 54 360 54C240 54 120 54 60 54H0V22Z" fill="#f9fafb"/>
        </svg>
      </div>
    </div>

    <!-- Breadcrumb -->
    <div class="bg-gray-50">
      <div class="max-w-7xl mx-auto px-4 py-4">
        <CommonBreadcrumbNav />
      </div>
    </div>

    <!-- Qui sommes-nous -->
    <section class="max-w-7xl mx-auto px-4 md:px-8 py-12">
      <div class="flex flex-col md:flex-row gap-10">
        <!-- Texte principal -->
        <div class="w-full md:w-8/12">
          <h2 class="text-custom-green text-2xl sm:text-3xl lg:text-4xl font-display mb-6">
            <span class="font-bold">{{ titreQui.charAt(0) }}</span>{{ titreQui.slice(1) }}
          </h2>
          <div class="text-justify text-sm sm:text-base space-y-4 leading-relaxed text-gray-700">
            <p>{{ t('apropos.mission.qui.p1') }}</p>
            <p>{{ t('apropos.mission.qui.p2') }}</p>
            <p>{{ t('apropos.mission.qui.p3') }}</p>
            <p>{{ t('apropos.mission.qui.p4') }}</p>
          </div>
        </div>

        <!-- Responsable -->
        <div class="w-full md:w-4/12 flex flex-col items-center justify-start pt-4">
          <img
            class="h-36 w-36 sm:h-44 sm:w-44 lg:h-52 lg:w-52 object-cover rounded-full shadow-lg"
            :src="responsable.photo"
            :alt="responsable.nom"
            loading="lazy"
          />
          <p class="font-serif font-semibold mt-3 text-center">{{ responsable.nom }}</p>
          <p class="text-sm text-gray-600 text-center">{{ t('apropos.mission.responsable_role') }}</p>
        </div>
      </div>
    </section>

    <!-- Nos Objectifs -->
    <section class="bg-white py-12">
      <div class="max-w-7xl mx-auto px-4 md:px-8">
        <h2 class="text-custom-chocolat text-2xl sm:text-3xl font-display mb-8 text-center">
          <span class="font-bold">{{ titreObjectifs.charAt(0) }}</span>{{ titreObjectifs.slice(1) }}
        </h2>
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
          <div
            v-for="(objectif, index) in objectifs"
            :key="index"
            class="flex items-start gap-4 p-5 bg-gray-50 rounded-xl border border-gray-100"
          >
            <div class="w-10 h-10 rounded-full flex items-center justify-center flex-shrink-0"
              :class="index % 2 === 0 ? 'bg-custom-green/10 text-custom-green' : 'bg-custom-chocolat/10 text-custom-chocolat'"
            >
              <font-awesome-icon :icon="objectif.icone" class="w-5 h-5" />
            </div>
            <p class="text-sm text-gray-700 leading-relaxed">{{ t(`apropos.mission.objectifs.${objectif.texte}`) }}</p>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { responsable } from '~/mocks/homepage'

const { t } = useI18n()
// Première lettre mise en gras par le gabarit, quelle que soit la langue.
const titreQui = computed(() => t('apropos.mission.qui.titre'))
const titreObjectifs = computed(() => t('apropos.mission.objectifs.titre'))

useHead({
  title: () => t('apropos.mission.titre_page'),
  meta: [
    { name: 'description', content: () => t('apropos.mission.meta_description') }
  ]
})

useAOS()

// `texte` = suffixe de clé `apropos.mission.objectifs.*`.
const objectifs = [
  {
    icone: 'fa-solid fa-masks-theater',
    texte: 'o1'
  },
  {
    icone: 'fa-solid fa-users',
    texte: 'o2'
  },
  {
    icone: 'fa-solid fa-plane-arrival',
    texte: 'o3'
  },
  {
    icone: 'fa-solid fa-store',
    texte: 'o4'
  },
  {
    icone: 'fa-solid fa-graduation-cap',
    texte: 'o5'
  },
  {
    icone: 'fa-solid fa-earth-africa',
    texte: 'o6'
  }
]
</script>
