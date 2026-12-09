<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Sabbafrica"
    :sous-titre="t('sabbatique.presentation.sous_titre')"
    icone="fa-solid fa-plane"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="sabbatique.presentation.accroche" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque><strong class="font-bold text-af-encre">Sabbafrica</strong></template>
          <template #service><strong class="font-bold text-af-encre">{{ t('sabbatique.presentation.accroche_service') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('sabbatique.presentation.ce_que_vous_pouvez') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-[10px] border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ t(item.titre) }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ t(item.texte) }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('sabbatique.presentation.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('sabbatique.presentation.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('sabbatique.presentation.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi Sabbafrica ? » : contenu repris de `PresentationModal.vue`. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

const FONCTIONNALITES = [
  { icone: 'fa-solid fa-bullhorn', titre: 'sabbatique.presentation.fonctionnalites.publier_titre', texte: 'sabbatique.presentation.fonctionnalites.publier_texte' },
  { icone: 'fa-solid fa-clipboard-list', titre: 'sabbatique.presentation.fonctionnalites.organiser_titre', texte: 'sabbatique.presentation.fonctionnalites.organiser_texte' },
  { icone: 'fa-solid fa-paper-plane', titre: 'sabbatique.presentation.fonctionnalites.candidater_titre', texte: 'sabbatique.presentation.fonctionnalites.candidater_texte' },
  { icone: 'fa-solid fa-user-check', titre: 'sabbatique.presentation.fonctionnalites.trouver_titre', texte: 'sabbatique.presentation.fonctionnalites.trouver_texte' }]

const OUTILS = [
  'sabbatique.presentation.outils.mise_en_relation',
  'sabbatique.presentation.outils.carte',
  'sabbatique.presentation.outils.recherche',
  'sabbatique.presentation.outils.candidature_cv']
</script>
