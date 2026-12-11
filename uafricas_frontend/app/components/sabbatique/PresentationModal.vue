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
              <font-awesome-icon :icon="['fas', 'hand-holding-heart']" class="w-6 h-6" />
            </div>
            <div>
              <h2 class="text-xl md:text-2xl font-bold leading-tight">Sabbafrica</h2>
              <p class="text-white/90 text-sm">{{ t('sabbatique.presentation.sous_titre') }}</p>
            </div>
          </div>
        </div>

        <!-- Corps défilant -->
        <div class="overflow-y-auto px-6 py-6 space-y-8">
          <!-- L'accroche -->
          <i18n-t scope="global" keypath="sabbatique.presentation.accroche" tag="p" class="text-af-corps leading-relaxed">
            <template #marque><strong class="text-af-encre">Sabbafrica</strong></template>
            <template #service><strong class="text-af-encre">{{ t('sabbatique.presentation.accroche_service') }}</strong></template>
          </i18n-t>

          <!-- Ce que vous pouvez faire -->
          <div>
            <h3 class="text-sm font-bold uppercase tracking-wide text-af-chocolat mb-4">
              {{ t('sabbatique.presentation.ce_que_vous_pouvez') }}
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
              {{ t('sabbatique.presentation.outils_titre') }}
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
              {{ t('sabbatique.presentation.objectif_titre') }}
            </h3>
            <p class="text-af-corps text-sm leading-relaxed">
              {{ t('sabbatique.presentation.objectif_texte') }}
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
            {{ t('sabbatique.presentation.compris') }}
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

const fonctionnalites = [
  {
    icone: 'bullhorn',
    titre: 'sabbatique.presentation.fonctionnalites.publier_titre',
    texte: 'sabbatique.presentation.fonctionnalites.publier_texte',
  },
  {
    icone: 'clipboard-list',
    titre: 'sabbatique.presentation.fonctionnalites.organiser_titre',
    texte: 'sabbatique.presentation.fonctionnalites.organiser_texte',
  },
  {
    icone: 'paper-plane',
    titre: 'sabbatique.presentation.fonctionnalites.candidater_titre',
    texte: 'sabbatique.presentation.fonctionnalites.candidater_texte',
  },
  {
    icone: 'user-check',
    titre: 'sabbatique.presentation.fonctionnalites.trouver_titre',
    texte: 'sabbatique.presentation.fonctionnalites.trouver_texte',
  },
]

const outils = [
  'sabbatique.presentation.outils.mise_en_relation',
  'sabbatique.presentation.outils.carte',
  'sabbatique.presentation.outils.recherche',
  'sabbatique.presentation.outils.candidature_cv',
  'sabbatique.presentation.outils.fiche_pdf',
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
