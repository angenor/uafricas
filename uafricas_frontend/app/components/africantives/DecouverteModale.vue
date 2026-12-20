<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Africans International"
    :sous-titre="t('africantives.presentation.sous_titre')"
    icone="fa-solid fa-lightbulb"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="africantives.presentation.accroche" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque><strong class="font-bold text-af-encre">Africans International</strong></template>
          <template #publier><strong class="font-bold text-af-encre">{{ t('africantives.presentation.accroche_publier') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('africantives.presentation.titre_fonctionnalites') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('africantives.presentation.titre_outils') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ outil }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('africantives.presentation.titre_objectif') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('africantives.presentation.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Africans International ? » : contenu repris mot pour mot de
 * `AfricantivesPresentationModal`, redécoupé en trois écrans pour entrer dans
 * le composant partagé.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

const FONCTIONNALITES = computed(() => [
  {
    icone: 'fa-solid fa-lightbulb',
    titre: t('africantives.presentation.fonctionnalites.publier_titre'),
    texte: t('africantives.presentation.fonctionnalites.publier_texte'),
  },
  {
    icone: 'fa-solid fa-magnifying-glass',
    titre: t('africantives.presentation.fonctionnalites.explorer_titre'),
    texte: t('africantives.presentation.fonctionnalites.explorer_texte'),
  },
  {
    icone: 'fa-solid fa-file-lines',
    titre: t('africantives.presentation.fonctionnalites.fiche_titre'),
    texte: t('africantives.presentation.fonctionnalites.fiche_texte'),
  },
  {
    icone: 'fa-solid fa-bullhorn',
    titre: t('africantives.presentation.fonctionnalites.visibilite_titre'),
    texte: t('africantives.presentation.fonctionnalites.visibilite_texte'),
  },
])

const OUTILS = computed(() => [
  t('africantives.presentation.outils.fiches'),
  t('africantives.presentation.outils.recherche'),
  t('africantives.presentation.outils.image'),
  t('africantives.presentation.outils.coordonnees'),
])
</script>
