<template>
  <Transition name="modal-fade">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/75"
      @click.self="$emit('close')"
    >
      <div
        class="relative w-full max-w-2xl max-h-[90vh] flex flex-col bg-af-surface shadow-md rounded-lg overflow-hidden"
        @click.stop
      >
        <!-- En-tête -->
        <div class="relative shrink-0 px-6 py-6 text-white bg-custom-chocolat">
          <button
            type="button"
            class="absolute top-4 right-4 text-white/80 hover:text-white transition-colors"
            aria-label="Fermer"
            @click="$emit('close')"
          >
            <font-awesome-icon :icon="['fas', 'xmark']" class="w-5 h-5" />
          </button>

          <div class="flex items-center gap-3">
            <div class="w-12 h-12 rounded-lg bg-white/15 flex items-center justify-center shrink-0">
              <font-awesome-icon :icon="['fas', 'user-tie']" class="w-6 h-6" />
            </div>
            <div>
              <h2 class="text-xl md:text-2xl font-bold leading-tight">Diapertise</h2>
              <p class="text-white/90 text-sm">Les talents africains, réunis et faciles à solliciter</p>
            </div>
          </div>
        </div>

        <!-- Corps défilant -->
        <div class="overflow-y-auto px-6 py-6 space-y-8">
          <!-- L'accroche -->
          <p class="text-af-corps leading-relaxed">
            Partout dans le monde, des Africaines et des Africains, sur le continent comme dans
            les diasporas : portent des savoir-faire précieux. <strong class="text-af-encre">Diapertise</strong>
            les rassemble en un seul endroit pour les rendre <strong class="text-af-encre">visibles
            et faciles à solliciter</strong>, au service du développement du continent.
          </p>

          <!-- Ce que vous pouvez faire -->
          <div>
            <h3 class="text-sm font-bold uppercase tracking-wide text-custom-chocolat mb-4">
              Ce que vous pouvez y faire
            </h3>
            <div class="grid sm:grid-cols-2 gap-3">
              <div
                v-for="item in fonctionnalites"
                :key="item.titre"
                class="flex gap-3 rounded-lg border border-af-bordure bg-af-fond/60 p-4"
              >
                <div class="w-10 h-10 rounded-lg bg-custom-green/10 text-custom-green flex items-center justify-center shrink-0">
                  <font-awesome-icon :icon="['fas', item.icone]" class="w-5 h-5" />
                </div>
                <div class="min-w-0">
                  <p class="font-semibold text-af-encre text-sm">{{ item.titre }}</p>
                  <p class="text-af-atone text-xs mt-0.5 leading-relaxed">{{ item.texte }}</p>
                </div>
              </div>
            </div>
          </div>

          <!-- Les outils -->
          <div>
            <h3 class="text-sm font-bold uppercase tracking-wide text-custom-chocolat mb-4">
              Les outils à votre disposition
            </h3>
            <div class="flex flex-wrap gap-2">
              <span
                v-for="outil in outils"
                :key="outil"
                class="inline-flex items-center gap-1.5 rounded-full bg-custom-chocolat/5 text-custom-chocolat text-xs font-medium px-3 py-1.5"
              >
                <font-awesome-icon :icon="['fas', 'circle-check']" class="w-3 h-3 text-custom-green" />
                {{ outil }}
              </span>
            </div>
          </div>

          <!-- Notre objectif -->
          <div class="rounded-lg bg-custom-green/5 border border-custom-green/15 p-5">
            <h3 class="flex items-center gap-2 text-sm font-bold text-custom-green mb-2">
              <font-awesome-icon :icon="['fas', 'seedling']" class="w-4 h-4" />
              Notre objectif
            </h3>
            <p class="text-af-corps text-sm leading-relaxed">
              Mobiliser la richesse des talents de la diaspora, renforcer les compétences
              techniques, scientifiques et managériales en Afrique, et faire circuler les savoirs
              et les bonnes pratiques.
            </p>
          </div>
        </div>

        <!-- Pied -->
        <div class="shrink-0 border-t border-af-bordure px-6 py-4 bg-af-fond/50">
          <button
            type="button"
            class="w-full sm:w-auto sm:ml-auto sm:block px-6 py-2.5 rounded-full bg-custom-chocolat text-white font-semibold text-sm hover:bg-custom-chocolat/90 transition-colors"
            @click="$emit('close')"
          >
            J'ai compris
          </button>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
defineProps<{ open: boolean }>()
defineEmits<{ close: [] }>()

const fonctionnalites = [
  {
    icone: 'users',
    titre: 'Un répertoire mondial',
    texte: 'Des experts et des professionnels africains et afrodescendants, où qu\'ils soient.',
  },
  {
    icone: 'magnifying-glass',
    titre: 'Une recherche sur mesure',
    texte: 'Filtrez par domaine, territoire ou situation professionnelle et affinez selon vos critères.',
  },
  {
    icone: 'envelope',
    titre: 'Un contact direct',
    texte: 'Consultez la fiche d\'un expert et prenez contact directement avec lui.',
  },
  {
    icone: 'user-plus',
    titre: 'Proposez votre expertise',
    texte: 'Déposez votre candidature et votre CV pour rejoindre le répertoire des experts.',
  },
]

const outils = [
  'Base de données d\'experts',
  'Recherche multicritère',
  'Fiches détaillées',
  'Candidature en ligne',
  'Notation & recommandations',
]
</script>

<style scoped>
.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.25s ease;
}
.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}
</style>
