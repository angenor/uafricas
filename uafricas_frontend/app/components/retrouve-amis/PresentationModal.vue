<template>
  <Transition name="modal-fade">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/75 backdrop-blur-xs"
      @click.self="$emit('close')"
    >
      <div
        class="relative w-full max-w-2xl max-h-[90vh] flex flex-col bg-white shadow-2xl rounded-3xl overflow-hidden"
        @click.stop
      >
        <!-- En-tête -->
        <div class="relative shrink-0 bg-linear-to-r from-af-chocolat to-af-chocolat/80 px-6 py-6 text-white">
          <button
            type="button"
            class="absolute top-4 right-4 text-white/80 hover:text-white transition-colors"
            :aria-label="t('commun.actions.fermer')"
            @click="$emit('close')"
          >
            <font-awesome-icon :icon="['fas', 'xmark']" class="w-5 h-5" />
          </button>

          <div class="flex items-center gap-3">
            <div class="w-12 h-12 rounded-2xl bg-white/15 flex items-center justify-center shrink-0">
              <font-awesome-icon :icon="['fas', 'users']" class="w-6 h-6" />
            </div>
            <div>
              <h2 class="text-xl md:text-2xl font-bold leading-tight">Africonnect</h2>
              <p class="text-white/90 text-sm">{{ t('amis.decouverte.sous_titre') }}</p>
            </div>
          </div>
        </div>

        <!-- Corps défilant -->
        <div class="overflow-y-auto px-6 py-6 space-y-8">
          <!-- Le pourquoi -->
          <p class="text-af-corps leading-relaxed">
            <i18n-t keypath="amis.decouverte.intro" scope="global">
              <template #marque><strong class="text-af-encre">Africonnect</strong></template>
              <template #retrouver><strong class="text-af-encre">{{ t('amis.decouverte.intro_retrouver') }}</strong></template>
            </i18n-t>
          </p>

          <!-- Ce que vous pouvez faire -->
          <div>
            <h3 class="text-sm font-bold uppercase tracking-wide text-af-chocolat mb-4">
              {{ t('amis.decouverte.que_faire') }}
            </h3>
            <div class="grid sm:grid-cols-2 gap-3">
              <div
                v-for="item in fonctionnalites"
                :key="item.titre"
                class="flex gap-3 rounded-2xl border border-af-bordure bg-af-fond/60 p-4"
              >
                <div class="w-10 h-10 rounded-lg bg-af-vert/10 text-af-vert flex items-center justify-center shrink-0">
                  <font-awesome-icon :icon="['fas', item.icone]" class="w-5 h-5" />
                </div>
                <div class="min-w-0">
                  <p class="font-semibold text-af-encre text-sm">{{ t(item.titre) }}</p>
                  <p class="text-af-atone text-xs mt-0.5 leading-relaxed">{{ t(item.texte) }}</p>
                </div>
              </div>
            </div>
          </div>

          <!-- Les outils -->
          <div>
            <h3 class="text-sm font-bold uppercase tracking-wide text-af-chocolat mb-4">
              {{ t('amis.decouverte.outils') }}
            </h3>
            <div class="flex flex-wrap gap-2">
              <span
                v-for="outil in outils"
                :key="outil"
                class="inline-flex items-center gap-1.5 rounded-full bg-af-chocolat/5 text-af-chocolat text-xs font-medium px-3 py-1.5"
              >
                <font-awesome-icon :icon="['fas', 'circle-check']" class="w-3 h-3 text-af-vert" />
                {{ t(outil) }}
              </span>
            </div>
          </div>

          <!-- Notre objectif -->
          <div class="rounded-2xl bg-af-vert/5 border border-af-vert/15 p-5">
            <h3 class="flex items-center gap-2 text-sm font-bold text-af-vert mb-2">
              <font-awesome-icon :icon="['fas', 'seedling']" class="w-4 h-4" />
              {{ t('amis.decouverte.objectif') }}
            </h3>
            <p class="text-af-corps text-sm leading-relaxed">
              {{ t('amis.decouverte.objectif_texte') }}
            </p>
          </div>
        </div>

        <!-- Pied -->
        <div class="shrink-0 border-t border-af-bordure px-6 py-4 bg-af-fond/50">
          <button
            type="button"
            class="w-full sm:w-auto sm:ms-auto sm:block px-6 py-2.5 rounded-full bg-af-chocolat text-white font-semibold text-sm hover:bg-af-chocolat/90 transition-colors"
            @click="$emit('close')"
          >
            {{ t('amis.j_ai_compris') }}
          </button>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
defineProps<{ open: boolean }>()
defineEmits<{ close: [] }>()
const { t } = useI18n()

// Clés de traduction (module `amis`), traduites à l'affichage.

const fonctionnalites = [
  {
    icone: 'magnifying-glass',
    titre: 'amis.decouverte.f_recherche_titre',
    texte: 'amis.decouverte.f_recherche_texte',
  },
  {
    icone: 'bullhorn',
    titre: 'amis.decouverte.f_avis_titre',
    texte: 'amis.decouverte.f_avis_texte',
  },
  {
    icone: 'handshake',
    titre: 'amis.decouverte.f_confiance_titre',
    texte: 'amis.decouverte.f_confiance_texte',
  },
  {
    icone: 'user-check',
    titre: 'amis.decouverte.f_valider_titre',
    texte: 'amis.decouverte.f_valider_texte',
  },
]

const outils = [
  'amis.decouverte.o_moteur',
  'amis.decouverte.o_profils',
  'amis.decouverte.o_notifications',
  'amis.decouverte.o_validation',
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
