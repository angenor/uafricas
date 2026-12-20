<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    :titre="t('media.nav.tele')"
    :sous-titre="t('media.presentation_tele.sous_titre')"
    icone="fa-solid fa-tv"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t v-if="etape === 0" keypath="media.presentation_tele.intro" tag="p" scope="global" class="text-[14px]/[1.4] text-af-corps">
          <template #marque><strong class="font-bold text-af-encre">{{ t('media.nav.tele') }}</strong></template>
          <template #unite><strong class="font-bold text-af-encre">{{ t('media.presentation_tele.unite') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('media.presentation.ce_que_vous_pouvez') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-lg border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ item.titre }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ item.texte }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('media.presentation.outils') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ outil }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('media.presentation.objectif') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('media.presentation.objectif_texte') }}

          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Africans Télé ? » : contenu repris mot pour mot de
 * `MediaTelePresentationModal`, redécoupé en trois écrans pour entrer dans le
 * composant partagé.
 *
 * La page qui la monte est encore hors gabarit ; la modale, elle, est une
 * surface autonome : elle n'a pas à attendre le portage de sa page.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

const FONCTIONNALITES = computed(() => [
  {
    icone: 'fa-solid fa-tv',
    titre: t('media.presentation_tele.regarder_titre'),
    texte: t('media.presentation_tele.regarder_texte'),
  },
  {
    icone: 'fa-solid fa-magnifying-glass',
    titre: t('media.presentation_tele.explorer_titre'),
    texte: t('media.presentation_tele.explorer_texte'),
  }])

const OUTILS = computed(() => [
  t('media.presentation_tele.outil_streaming'),
  t('media.presentation_tele.outil_grille'),
  t('media.presentation_tele.outil_une'),
  t('media.presentation_tele.outil_filtres')])
</script>
