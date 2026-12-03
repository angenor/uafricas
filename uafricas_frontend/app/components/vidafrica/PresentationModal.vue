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
              <font-awesome-icon :icon="['fas', 'closed-captioning']" class="w-6 h-6" />
            </div>
            <div>
              <h2 class="text-xl md:text-2xl font-bold leading-tight">Vidafrica</h2>
              <p class="text-white/90 text-sm">Vos vidéos, dans toutes nos langues</p>
            </div>
          </div>
        </div>

        <!-- Corps défilant -->
        <div class="overflow-y-auto px-6 py-6 space-y-8">
          <!-- Le pourquoi -->
          <p class="text-af-corps leading-relaxed">
            <strong class="text-af-encre">Vidafrica</strong> met à l'honneur la musique, les clips
            et les films africains, et surtout les langues dans lesquelles ils sont créés. Grâce au
            sous-titrage et à la traduction <strong class="text-af-encre">faits à plusieurs</strong>,
            ces œuvres deviennent accessibles à tous et notre patrimoine artistique voyage bien
            au-delà de ses frontières.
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
              Faire rayonner les langues africaines, renforcer la compréhension entre les cultures
              et promouvoir les œuvres audiovisuelles du continent et de sa diaspora.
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
    icone: 'language',
    titre: 'Traduire & sous-titrer',
    texte: 'Sous-titrez ensemble chansons, films et documentaires pour les rendre accessibles dans d\'autres langues.',
  },
  {
    icone: 'play',
    titre: 'Découvrir des œuvres',
    texte: 'Explorez des vidéos en langues africaines et afrodescendantes, sous-titrées mot à mot.',
  },
  {
    icone: 'thumbs-up',
    titre: 'Aimer & partager',
    texte: 'Réagissez aux vidéos et partagez vos coups de cœur avec votre communauté.',
  },
]

const outils = [
  'Lecteur vidéo intégré',
  'Sous-titrage collaboratif',
  'Réactions & partage',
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
