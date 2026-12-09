<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Humantech"
    :sous-titre="t('bibliotheque.humaine.sous_titre')"
    icone="fa-solid fa-chalkboard-user"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="bibliotheque.decouverte.humantech.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque>
            <strong class="font-bold text-af-encre">Humantech</strong>
          </template>
          <template #ecoute>
            <strong class="font-bold text-af-encre">{{ t('bibliotheque.decouverte.humantech.ecoute') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('bibliotheque.decouverte.ce_que_vous_pouvez') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('bibliotheque.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('bibliotheque.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('bibliotheque.decouverte.humantech.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Humantech ? »
 *
 * Contenu repris de `HumainePresentationModal.vue`, sous le nom que le menu
 * emploie : **Humantech** (`navigation-modules.ts`). Le texte disait
 * « HumanTech » et « Bibliothèques Humaines » selon l'endroit.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Titres, textes et outils sont des CLÉS i18n, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-user-tie', titre: 'bibliotheque.decouverte.humantech.fonctionnalites.devenir_titre', texte: 'bibliotheque.decouverte.humantech.fonctionnalites.devenir_texte' },
  { icone: 'fa-solid fa-id-card', titre: 'bibliotheque.decouverte.humantech.fonctionnalites.profils_titre', texte: 'bibliotheque.decouverte.humantech.fonctionnalites.profils_texte' },
  { icone: 'fa-solid fa-magnifying-glass', titre: 'bibliotheque.decouverte.humantech.fonctionnalites.rechercher_titre', texte: 'bibliotheque.decouverte.humantech.fonctionnalites.rechercher_texte' },
  { icone: 'fa-solid fa-comments', titre: 'bibliotheque.decouverte.humantech.fonctionnalites.reagir_titre', texte: 'bibliotheque.decouverte.humantech.fonctionnalites.reagir_texte' }]

const OUTILS = [
  'bibliotheque.decouverte.humantech.outils.repertoire',
  'bibliotheque.decouverte.humantech.outils.recherche',
  'bibliotheque.decouverte.humantech.outils.reactions']
</script>
